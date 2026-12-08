//! Finite read-only observation controls. No workspace, lock or durable state is created.
use crate::{CancellationToken, Error, ErrorCategory, Result};
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::io::Read;
use std::path::Path;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub maximum_read_bytes: u64,
    pub maximum_files: u64,
    pub maximum_entries: u64,
    pub maximum_evidence_bytes: u64,
    pub maximum_single_evidence_bytes: u64,
    pub maximum_file_bytes: u64,
    pub maximum_elapsed_milliseconds: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self { maximum_read_bytes: 1_099_511_627_776, maximum_files: 400_000,
            maximum_entries: 800_000, maximum_evidence_bytes: 1_073_741_824,
            maximum_single_evidence_bytes: 67_108_864, maximum_file_bytes: 68_719_476_736,
            maximum_elapsed_milliseconds: 600_000 }
    }
}
impl Limits {
    pub fn validate(self) -> Result<()> {
        if !(1..=140_737_488_355_328).contains(&self.maximum_read_bytes)
            || !(1..=2_000_000).contains(&self.maximum_files)
            || !(1..=4_000_000).contains(&self.maximum_entries)
            || !(1..=4_294_967_296).contains(&self.maximum_evidence_bytes)
            || !(1..=67_108_864).contains(&self.maximum_single_evidence_bytes)
            || !(1..=1_099_511_627_776).contains(&self.maximum_file_bytes)
            || !(1..=21_600_000).contains(&self.maximum_elapsed_milliseconds)
        {
            return Err(Error::new(ErrorCategory::Configuration, "unsupported finite checkpoint observation limits"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Cost {
    pub read_bytes: u64, pub evidence_bytes: u64, pub files: u64, pub entries: u64,
    pub elapsed_milliseconds: u64,
}
pub(crate) struct Budget<'a> {
    limits: Limits,
    token: &'a CancellationToken,
    started: Instant,
    exhausted: Cell<bool>,
    bytes: Cell<u64>, evidence: Cell<u64>, files: Cell<u64>, entries: Cell<u64>,
}
impl<'a> Budget<'a> {
    pub(crate) fn new(limits: Limits, token: &'a CancellationToken) -> Result<Self> {
        limits.validate()?;
        Ok(Self { limits, token, started: Instant::now(), exhausted: Cell::new(false),
            bytes: Cell::new(0), evidence: Cell::new(0), files: Cell::new(0), entries: Cell::new(0) })
    }
    pub(crate) fn token(&self) -> &CancellationToken { self.token }
    pub(crate) fn check(&self) -> Result<()> {
        if self.token.is_cancelled() { return Err(Error::new(ErrorCategory::Execution, "checkpoint observation cancelled")); }
        if self.exhausted.get() { return Err(Error::new(ErrorCategory::Execution, "checkpoint observation read allowance exhausted")); }
        if self.started.elapsed() >= Duration::from_millis(self.limits.maximum_elapsed_milliseconds) {
            return Err(Error::new(ErrorCategory::Execution, "checkpoint observation cooperative deadline exhausted"));
        }
        Ok(())
    }
    fn charge(&self, target: &Cell<u64>, amount: u64, limit: u64) -> Result<()> {
        self.check()?;
        match target.get().checked_add(amount).filter(|next| *next <= limit) {
            Some(next) => { target.set(next); Ok(()) }
            None => { self.exhausted.set(true); self.check() }
        }
    }
    pub(crate) fn bytes(&self, count: u64) -> Result<()> { self.charge(&self.bytes, count, self.limits.maximum_read_bytes) }
    pub(crate) fn file(&self) -> Result<()> { self.charge(&self.files, 1, self.limits.maximum_files) }
    pub(crate) fn entry(&self) -> Result<()> { self.charge(&self.entries, 1, self.limits.maximum_entries) }
    pub(crate) fn read_capacity(&self, requested: usize) -> Result<usize> {
        self.check()?;
        let remaining = self.limits.maximum_read_bytes.saturating_sub(self.bytes.get());
        if remaining == 0 { self.exceeded()?; }
        Ok(requested.min(usize::try_from(remaining).unwrap_or(usize::MAX)))
    }
    pub(crate) fn file_limit(&self) -> u64 { self.limits.maximum_file_bytes }
    pub(crate) fn exceeded(&self) -> Result<()> { self.exhausted.set(true); self.check() }
    pub(crate) fn cost(&self) -> Cost {
        Cost { read_bytes: self.bytes.get(), evidence_bytes: self.evidence.get(),
            files: self.files.get(), entries: self.entries.get(),
            elapsed_milliseconds: u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX) }
    }
    pub(crate) fn read_evidence(&self, path: &Path) -> Result<Vec<u8>> {
        self.check()?;
        let mut input = crate::audio_inspection::process::open_regular(path)
            .map_err(|_| Error::new(ErrorCategory::State, "checkpoint evidence requires a readable regular nonsymlink file"))?;
        let before = input.metadata().map_err(|_| Error::new(ErrorCategory::State, "checkpoint evidence metadata unavailable"))?;
        if before.len() > self.limits.maximum_single_evidence_bytes {
            self.exceeded()?;
        }
        self.file()?;
        let mut bytes = Vec::new();
        let mut buffer = [0_u8; 65_536];
        loop {
            self.check()?;
            let remaining = before.len().saturating_sub(bytes.len() as u64);
            if remaining == 0 { break; }
            let evidence_remaining = self.limits.maximum_evidence_bytes.saturating_sub(self.evidence.get());
            if evidence_remaining == 0 { self.exceeded()?; }
            let cap = self.read_capacity(buffer.len())?
                .min(usize::try_from(remaining.min(evidence_remaining)).unwrap_or(usize::MAX));
            let read = input.read(&mut buffer[..cap]).map_err(|_| Error::new(ErrorCategory::State, "checkpoint evidence read failed"))?;
            if read == 0 { break; }
            self.bytes(read as u64)?;
            self.charge(&self.evidence, read as u64, self.limits.maximum_evidence_bytes)?;
            if (bytes.len() as u64).checked_add(read as u64)
                .is_none_or(|length| length > self.limits.maximum_single_evidence_bytes) { self.exceeded()?; }
            bytes.extend_from_slice(&buffer[..read]);
        }
        let after = input.metadata().map_err(|_| Error::new(ErrorCategory::State, "checkpoint evidence metadata unavailable"))?;
        let bound = std::fs::symlink_metadata(path)
            .map_err(|_| Error::new(ErrorCategory::State, "checkpoint evidence binding changed"))?;
        if !same_metadata(&before, &after) || !same_metadata(&after, &bound)
            || bound.file_type().is_symlink() || bytes.len() as u64 != after.len() {
            return Err(Error::new(ErrorCategory::State, "checkpoint evidence changed while reading"));
        }
        self.check()?;
        Ok(bytes)
    }
}
pub(crate) fn same_metadata(a: &std::fs::Metadata, b: &std::fs::Metadata) -> bool {
    let common = a.len() == b.len() && a.is_file() == b.is_file()
        && a.modified().ok() == b.modified().ok();
    #[cfg(unix)] {
        use std::os::unix::fs::MetadataExt;
        common && a.dev() == b.dev() && a.ino() == b.ino() && a.mode() == b.mode()
            && a.mtime_nsec() == b.mtime_nsec() && a.ctime() == b.ctime() && a.ctime_nsec() == b.ctime_nsec()
    }
    #[cfg(not(unix))] { common }
}
