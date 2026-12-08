//! Live cooperative reserve checks over the actual work/write filesystem.
//! No reservation, cleanup, new configuration field or checkpoint authority.
use crate::{Error, ErrorCategory, Result};
use std::cell::Cell;
use std::path::Path;
use std::time::{Duration, Instant};
#[cfg(unix)]
use std::fs::File;
#[cfg(unix)]
use std::path::PathBuf;

const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// An ephemeral descriptor-bound guard; never serialized into plans/configuration.
pub(crate) struct StorageGuard {
    minimum_free_bytes: u64,
    last_polled: Cell<Option<Instant>>,
    #[cfg(unix)]
    directory: File,
    #[cfg(unix)]
    requested: PathBuf,
    #[cfg(unix)]
    canonical: PathBuf,
    #[cfg(unix)]
    device: u64,
    #[cfg(unix)]
    inode: u64,
    #[cfg(unix)]
    available: fn(&File) -> Result<u64>,
}

impl std::fmt::Debug for StorageGuard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StorageGuard")
            .field("minimum_free_bytes", &self.minimum_free_bytes)
            .field("poll_interval_milliseconds", &POLL_INTERVAL.as_millis())
            .finish_non_exhaustive()
    }
}

#[cfg(unix)]
fn changed() -> Error {
    Error::new(ErrorCategory::State, "runtime storage directory identity or resolution changed")
}
#[cfg(unix)]
fn unavailable() -> Error {
    Error::new(ErrorCategory::Io, "runtime storage availability cannot be observed; retained work is not accepted")
}
#[cfg(not(unix))]
fn unsupported() -> Error {
    Error::new(ErrorCategory::Dependency, "runtime storage guard requires the existing Unix storage backend")
}

#[cfg(any(unix, test))]
fn require_available(available: u64, minimum: u64, next_write_bytes: u64) -> Result<()> {
    let required = minimum.checked_add(next_write_bytes)
        .ok_or_else(|| Error::new(ErrorCategory::Execution, "runtime reserve and write allowance overflow"))?;
    if available < required {
        return Err(Error::new(
            ErrorCategory::Execution,
            "runtime minimum free-space reserve is unavailable; stop and retain partial work before explicit resume",
        ));
    }
    Ok(())
}

impl StorageGuard {
    /// Resolve an already admitted internal directory, preserving stable host
    /// aliases (for example macOS /var). This does not admit a new output path.
    pub(crate) fn new(directory: &Path, minimum_free_bytes: u64) -> Result<Self> {
        #[cfg(not(unix))]
        {
            let _ = (directory, minimum_free_bytes);
            Err(unsupported())
        }
        #[cfg(unix)]
        {
            use std::fs::OpenOptions;
            use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
            if !directory.is_absolute() {
                return Err(changed());
            }
            let requested_metadata = std::fs::symlink_metadata(directory).map_err(|_| changed())?;
            if !requested_metadata.is_dir() || requested_metadata.file_type().is_symlink() {
                return Err(changed());
            }
            let canonical = directory.canonicalize().map_err(|_| changed())?;
            let before = std::fs::symlink_metadata(&canonical).map_err(|_| changed())?;
            let opened = OpenOptions::new().read(true)
                .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_DIRECTORY | nix::libc::O_NONBLOCK)
                .open(&canonical).map_err(|_| unavailable())?;
            let metadata = opened.metadata().map_err(|_| unavailable())?;
            if !metadata.is_dir() || metadata.dev() != before.dev() || metadata.ino() != before.ino() {
                return Err(changed());
            }
            let guard = Self {
                minimum_free_bytes, last_polled: Cell::new(None),
                directory: opened, requested: directory.to_path_buf(), canonical,
                device: metadata.dev(), inode: metadata.ino(),
                available: crate::cache_v3::available_storage_on,
            };
            guard.check()?;
            Ok(guard)
        }
    }

    #[cfg(unix)]
    fn binding(&self) -> Result<()> {
        use std::os::unix::fs::MetadataExt;
        let resolution = self.requested.canonicalize().map_err(|_| changed())?;
        let path = std::fs::symlink_metadata(&self.requested).map_err(|_| changed())?;
        let descriptor = self.directory.metadata().map_err(|_| changed())?;
        if resolution.as_os_str() != self.canonical.as_os_str()
            || path.file_type().is_symlink() || !path.is_dir()
            || descriptor.dev() != self.device || descriptor.ino() != self.inode
            || path.dev() != self.device || path.ino() != self.inode
        {
            return Err(changed());
        }
        Ok(())
    }

    /// Force a fresh descriptor-bound sample at an operation boundary.
    pub(crate) fn check(&self) -> Result<()> {
        #[cfg(not(unix))]
        { Err(unsupported()) }
        #[cfg(unix)]
        {
            self.binding()?;
            let available = (self.available)(&self.directory).map_err(|_| unavailable())?;
            self.binding()?;
            require_available(available, self.minimum_free_bytes, 0)?;
            self.last_polled.set(Some(Instant::now()));
            Ok(())
        }
    }

    /// Best-effort polling, not a filesystem quota or hard kernel-I/O deadline.
    pub(crate) fn poll(&self) -> Result<()> {
        if self.last_polled.get().is_none_or(|last| last.elapsed() >= POLL_INTERVAL) {
            self.check()?;
        }
        Ok(())
    }

    /// Check the actual opened destination, not an inferred source/root volume.
    /// One bounded upcoming write is included without introducing a hidden floor.
    pub(crate) fn check_destination(&self, file: &std::fs::File, next_write_bytes: u64) -> Result<()> {
        #[cfg(not(unix))]
        {
            let _ = (file, next_write_bytes);
            Err(unsupported())
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            self.binding()?;
            let destination = file.metadata().map_err(|_| unavailable())?;
            if !destination.is_file() || destination.dev() != self.device {
                return Err(changed());
            }
            let available = (self.available)(file).map_err(|_| unavailable())?;
            self.binding()?;
            require_available(available, self.minimum_free_bytes, next_write_bytes)?;
            self.last_polled.set(Some(Instant::now()));
            Ok(())
        }
    }

    #[cfg(all(test, unix))]
    pub(crate) fn with_test_sampler(
        directory: &Path, minimum_free_bytes: u64, available: fn(&File) -> Result<u64>,
    ) -> Result<Self> {
        let mut guard = Self::new(directory, 0)?;
        guard.minimum_free_bytes = minimum_free_bytes;
        guard.available = available;
        guard.last_polled.set(None);
        guard.check()?;
        Ok(guard)
    }
}

#[cfg(test)]
mod tests;
