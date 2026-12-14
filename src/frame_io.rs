//! Confined bounded frame-file observations shared by import and interpolation.
//! Structural PNG checks are distinct from a native full decode.
use crate::audio_inspection::process::{hash_regular, open_regular};
use crate::{CancellationToken, Error, ErrorCategory, Result};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
const MAXIMUM_PNG_CHUNKS: u64 = 65_536;
fn fail(message: impl Into<String>) -> Error {
    Error::new(ErrorCategory::Media, message)
}

pub(crate) fn ensure_canonical_directory(path: &Path) -> Result<()> {
    if path.canonicalize().ok().as_deref() != Some(path)
        || std::fs::symlink_metadata(path).map_or(true, |metadata| !metadata.file_type().is_dir())
    {
        return Err(fail("frame requires a canonical nonsymlink directory"));
    }
    Ok(())
}

/// Select only the existing v3 attempt's retained sibling work directory.
/// Standalone callers keep their assigned-parent behavior. This does not adopt
/// another attempt, create directories or weaken canonical path admission.
pub(crate) fn provider_work_parent(parent: &Path) -> Result<PathBuf> {
    let working = std::env::current_dir().map_err(|_| {
        Error::new(ErrorCategory::Io, "cannot inspect current provider work directory")
    })?;
    provider_work_parent_at(parent, &working)
}

fn provider_work_parent_at(parent: &Path, working: &Path) -> Result<PathBuf> {
    let selected = if working.file_name().is_some_and(|name| name == "provider-work") {
        let candidate = working.parent().map(|attempt| attempt.join("candidate"));
        match candidate {
            Some(candidate)
                if parent.starts_with(&candidate)
                    && candidate.canonicalize().ok().as_deref() == Some(candidate.as_path()) =>
            {
                working.to_path_buf()
            }
            _ => parent.to_path_buf(),
        }
    } else {
        parent.to_path_buf()
    };
    ensure_canonical_directory(&selected)?;
    Ok(selected)
}

/// Preserve a failed disposable collection view without allocating another
/// full image set. Only a same-filesystem rename into a freshly generated work
/// directory is attempted. Confined work paths are assumed; this is not an
/// adversarial atomic no-replace or cross-filesystem copy protocol.
pub(crate) fn retain_partial_directory(directory: &Path, private_parent: &Path) -> Result<()> {
    #[cfg(not(unix))]
    {
        let _ = (directory, private_parent);
        Err(Error::new(ErrorCategory::Dependency, "partial collection retention requires Unix filesystem identity"))
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        ensure_canonical_directory(directory)?;
        ensure_canonical_directory(private_parent)?;
        let before = std::fs::symlink_metadata(directory)
            .map_err(|_| Error::new(ErrorCategory::Io, "cannot inspect partial collection view"))?;
        let parent = std::fs::metadata(private_parent)
            .map_err(|_| Error::new(ErrorCategory::Io, "cannot inspect retained collection filesystem"))?;
        if before.dev() != parent.dev() {
            return Err(Error::new(ErrorCategory::State, "partial collection retention crosses filesystems; no copy attempted"));
        }
        let retained = tempfile::Builder::new().prefix(".collection-failure-")
            .tempdir_in(private_parent)
            .map_err(|_| Error::new(ErrorCategory::Io, "cannot reserve collection failure directory"))?
            .keep();
        let target = retained.join("partial-frames");
        require_absent(&target)?;
        let current = std::fs::symlink_metadata(directory)
            .map_err(|_| Error::new(ErrorCategory::Io, "cannot recheck partial collection view"))?;
        if !current.is_dir() || current.file_type().is_symlink()
            || current.dev() != before.dev() || current.ino() != before.ino()
            || std::fs::metadata(&retained).map_or(true, |meta| meta.dev() != before.dev())
        {
            return Err(Error::new(ErrorCategory::State, "partial collection identity changed before retention"));
        }
        std::fs::rename(directory, &target)
            .map_err(|_| Error::new(ErrorCategory::Io, "cannot retain partial collection view without copying"))?;
        let moved = std::fs::symlink_metadata(&target)
            .map_err(|_| Error::new(ErrorCategory::Io, "cannot inspect retained partial collection view"))?;
        if moved.dev() != before.dev() || moved.ino() != before.ino() || !moved.is_dir() {
            return Err(Error::new(ErrorCategory::State, "retained collection identity differs"));
        }
        Ok(())
    }
}

/// Never mask the typed primary refusal when best-effort retention fails.
pub(crate) fn collection_failure(error: Error, directory: &Path, private_parent: &Path) -> Error {
    match retain_partial_directory(directory, private_parent) {
        Ok(()) => error,
        Err(_) => Error::new(error.category(), format!(
            "{}; partial collection retention unavailable; the outer runtime may remove the assigned view",
            error.message()
        )),
    }
}

pub(crate) fn ensure_parent(parent: &Path) -> Result<()> {
    if !parent.is_absolute() {
        return Err(fail(
            "frame output parent must be an absolute workspace path",
        ));
    }
    let mut existing = parent;
    loop {
        match std::fs::symlink_metadata(existing) {
            Ok(metadata) => {
                if !metadata.file_type().is_dir() {
                    return Err(fail(
                        "frame output ancestors must be nonsymlink directories",
                    ));
                }
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                existing = existing
                    .parent()
                    .ok_or_else(|| fail("frame output ancestor is unavailable"))?;
            }
            Err(_) => return Err(fail("cannot inspect assigned frame workspace")),
        }
    }
    ensure_canonical_directory(existing)?;
    std::fs::create_dir_all(parent).map_err(|_| fail("cannot create assigned frame workspace"))?;
    ensure_canonical_directory(parent)
}

pub(crate) fn require_absent(path: &Path) -> Result<()> {
    match std::fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        _ => Err(fail(
            "assigned frame output already exists or is unreadable",
        )),
    }
}

pub(crate) fn inventory(directory: &Path, expected: &[OsString]) -> Result<()> {
    ensure_canonical_directory(directory)?;
    let mut names = BTreeSet::new();
    for item in std::fs::read_dir(directory)
        .map_err(|_| fail("cannot inspect frame directory inventory"))?
    {
        let item = item.map_err(|_| fail("cannot inspect frame directory entry"))?;
        if names.len() >= expected.len()
            || !item
                .file_type()
                .map_err(|_| fail("cannot inspect frame entry type"))?
                .is_file()
        {
            return Err(fail(
                "frame directory contains an undeclared or special entry",
            ));
        }
        names.insert(item.file_name());
    }
    if names != expected.iter().cloned().collect() {
        return Err(fail(
            "frame directory inventory differs from its exact declared files",
        ));
    }
    Ok(())
}

pub(crate) fn identity(path: &Path, maximum: u64) -> Result<(String, u64)> {
    if path.canonicalize().ok().as_deref() != Some(path) {
        return Err(fail("frame inputs must remain canonical and symlink-free"));
    }
    hash_regular(path, maximum)
        .map_err(|_| fail("frame input must remain a bounded nonsymlink regular file"))
}

pub(crate) fn copy_pinned(
    source: &Path,
    destination: &Path,
    expected: &(String, u64),
    maximum: u64,
    cancellation: &CancellationToken,
) -> Result<()> {
    copy_pinned_controlled(source, destination, expected, maximum, cancellation, None)
}

/// Stage a new pinned file while observing the actual destination filesystem.
/// Existing unguarded callers retain their original copy/policy behavior.
pub(crate) fn copy_pinned_with_reserve(
    source: &Path,
    destination: &Path,
    expected: &(String, u64),
    maximum: u64,
    cancellation: &CancellationToken,
    minimum_free_bytes: u64,
) -> Result<()> {
    let parent = destination.parent().ok_or_else(|| fail("frame snapshot has no destination parent"))?;
    let guard = crate::cache_v3::storage_guard::StorageGuard::new(parent, minimum_free_bytes)?;
    copy_pinned_controlled(source, destination, expected, maximum, cancellation, Some(&guard))
}

/// Additive cooperative operation guard through the existing copy/hash owner.
/// Legacy callers keep the same buffers, policy and identity checks.
pub(crate) fn copy_pinned_with_reserve_guarded(
    source:&Path,destination:&Path,expected:&(String,u64),maximum:u64,
    cancellation:&CancellationToken,minimum_free_bytes:u64,control:&dyn Fn()->Result<()>,
)->Result<()>{
    control()?;
    let parent=destination.parent().ok_or_else(||fail("frame snapshot has no parent"))?;
    let guard=crate::cache_v3::storage_guard::StorageGuard::new(parent,minimum_free_bytes)?;
    copy_pinned_guarded_controlled(source,destination,expected,maximum,cancellation,Some(&guard),Some(control))
}

fn copy_pinned_controlled(
    source: &Path,
    destination: &Path,
    expected: &(String, u64),
    maximum: u64,
    cancellation: &CancellationToken,
    guard: Option<&crate::cache_v3::storage_guard::StorageGuard>,
) -> Result<()> {
    copy_pinned_guarded_controlled(source,destination,expected,maximum,cancellation,guard,None)
}
fn copy_pinned_guarded_controlled(
    source:&Path,destination:&Path,expected:&(String,u64),maximum:u64,
    cancellation:&CancellationToken,guard:Option<&crate::cache_v3::storage_guard::StorageGuard>,
    control:Option<&dyn Fn()->Result<()>>,
)->Result<()> {
    let check=||{if let Some(check)=control{check()?;}Ok::<(),Error>(())};
    let observed=|file:&Path|->Result<(String,u64)>{
        check()?;
        if control.is_none(){return identity(file,maximum);}
        crate::audio_inspection::process::hash_regular_controlled(file,maximum,&||{
            cancellation.is_cancelled()||check().is_err()
        }).map_err(|_|Error::new(ErrorCategory::Execution,"guarded snapshot identity observation stopped or refused"))
    };
    check()?;
    if observed(source)? != *expected {
        return Err(fail("frame input bytes differ from their pinned identity"));
    }
    let mut input = open_regular(source)
        .map_err(|_| fail("cannot safely open frame input"))?
        .take(maximum.saturating_add(1));
    if let Some(guard) = guard { guard.check()?; }
    let mut output = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(destination)
        .map_err(|_| fail("cannot reserve private frame snapshot"))?;
    if let Some(guard) = guard { guard.check_destination(&output, 0)?; }
    let mut digest = Sha256::new();
    let mut total = 0_u64;
    // Legacy copies retain their buffer and policy. Guarded copies check each
    // bounded 1 MiB write, avoiding per-64 KiB filesystem sampling overhead.
    let mut buffer = vec![0_u8; if guard.is_some() { 1_048_576 } else { 65_536 }];
    loop {
        check()?;
        if cancellation.is_cancelled() {
            return Err(Error::new(
                ErrorCategory::Execution,
                "frame staging cancelled",
            ));
        }
        let count = input
            .read(&mut buffer)
            .map_err(|_| fail("cannot read frame snapshot input"))?;
        if count == 0 {
            break;
        }
        total = total
            .checked_add(count as u64)
            .filter(|value| *value <= maximum)
            .ok_or_else(|| fail("frame snapshot exceeds its configured byte bound"))?;
        check()?;
        if let Some(guard) = guard { guard.check_destination(&output, count as u64)?; }
        digest.update(&buffer[..count]);
        output
            .write_all(&buffer[..count])
            .map_err(|_| fail("cannot write frame snapshot"))?;
        if let Some(guard) = guard { guard.check_destination(&output, 0)?; }
    }
    output
        .sync_all()
        .map_err(|_| fail("cannot synchronize frame snapshot"))?;
    if let Some(guard) = guard { guard.check_destination(&output, 0)?; }
    if (format!("{:x}", digest.finalize()), total) != *expected
        || observed(destination)? != *expected
    {
        return Err(fail("frame snapshot identity changed during staging"));
    }
    check()?;Ok(())
}

const fn crc32_table() -> [u32; 256] {
    let mut table = [0_u32; 256];
    let mut index = 0;
    while index < table.len() {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = (value >> 1) ^ (0xedb8_8320 & (0_u32.wrapping_sub(value & 1)));
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
}
const CRC32_TABLE: [u32; 256] = crc32_table();
pub(crate) fn crc32_update(mut crc: u32, bytes: &[u8]) -> u32 {
    for byte in bytes {
        crc = (crc >> 8) ^ CRC32_TABLE[((crc ^ u32::from(*byte)) & 255) as usize];
    }
    crc
}

/// Check bounded PNG structure without allocating a decompressed image.
/// This does not establish decoded image fidelity or the truth of an SDR declaration.
pub(crate) fn inspect_png(path: &Path, width: u32, height: u32, maximum: u64) -> Result<(String, u64)> {
    inspect_png_profile(path, width, height, maximum, false)
}
/// Selected creator-logo PNG: straight RGBA8, static bounded structure and
/// explicit sRGB intent. Untagged samples require the caller's sRGB declaration.
pub(crate) fn inspect_creator_png(path: &Path, width: u32, height: u32, maximum: u64) -> Result<(String, u64)> {
    inspect_png_profile(path, width, height, maximum, true)
}
fn inspect_png_profile(path: &Path, width: u32, height: u32, maximum: u64, rgba: bool) -> Result<(String, u64)> {
    let observed = identity(path, maximum)?;
    let mut file = open_regular(path).map_err(|_| fail("cannot open bounded frame PNG"))?;
    let mut signature = [0_u8; 8];
    file.read_exact(&mut signature)
        .map_err(|_| fail("frame PNG is truncated"))?;
    if signature != [137, 80, 78, 71, 13, 10, 26, 10] {
        return Err(fail("frame must be a PNG file"));
    }
    let mut consumed = 8_u64;
    let mut data_seen = false;
    let mut data_finished = false;
    let mut gamma = None;
    let mut singleton_chunks = BTreeSet::new();
    for ordinal in 0..MAXIMUM_PNG_CHUNKS {
        let mut header = [0_u8; 8];
        file.read_exact(&mut header)
            .map_err(|_| fail("frame PNG chunk is truncated"))?;
        let length = u32::from_be_bytes(header[..4].try_into().expect("four-byte length"));
        let kind: [u8; 4] = header[4..].try_into().expect("four-byte chunk type");
        consumed = consumed
            .checked_add(u64::from(length) + 12)
            .filter(|value| *value <= observed.1)
            .ok_or_else(|| fail("frame PNG chunk exceeds its bounded file"))?;
        if (ordinal == 0) != (kind == *b"IHDR") {
            return Err(fail("frame PNG requires exactly one initial IHDR"));
        }
        match &kind {
            b"IHDR" if length == 13 => (),
            b"IDAT" if !data_finished => data_seen = true,
            b"IEND" if length == 0 && data_seen => (),
            b"sRGB" if length == 1 && !data_seen => (),
            b"gAMA" if length == 4 && !data_seen => (),
            b"cHRM" if length == 32 && !data_seen => (),
            b"cICP" if length == 4 && !data_seen => (),
            b"pHYs" if length == 9 && !data_seen => (),
            _ => return Err(fail("frame PNG contains unsupported chunks or ordering")),
        }
        if kind != *b"IDAT" && !singleton_chunks.insert(kind) {
            return Err(fail("frame PNG contains duplicate singleton chunks"));
        }
        if data_seen && kind != *b"IDAT" {
            data_finished = true;
        }
        let mut crc = crc32_update(u32::MAX, &kind);
        let mut remaining = u64::from(length);
        let mut small = [0_u8; 32];
        let mut buffer = [0_u8; 65_536];
        while remaining > 0 {
            let count = usize::try_from(remaining.min(buffer.len() as u64))
                .expect("bounded PNG read count");
            file.read_exact(&mut buffer[..count])
                .map_err(|_| fail("frame PNG payload is truncated"))?;
            crc = crc32_update(crc, &buffer[..count]);
            if kind != *b"IDAT" {
                small[..count].copy_from_slice(&buffer[..count]);
            }
            remaining -= count as u64;
        }
        let mut checksum = [0_u8; 4];
        file.read_exact(&mut checksum)
            .map_err(|_| fail("frame PNG checksum is truncated"))?;
        if !crc != u32::from_be_bytes(checksum) {
            return Err(fail("frame PNG chunk checksum differs"));
        }
        match &kind {
            b"IHDR" => {
                let actual_width = u32::from_be_bytes(small[..4].try_into().expect("PNG width"));
                let actual_height = u32::from_be_bytes(small[4..8].try_into().expect("PNG height"));
                if actual_width != width
                    || actual_height != height
                    || small[8..13] != [8, if rgba { 6 } else { 2 }, 0, 0, 0]
                {
                    return Err(fail(
                        "frame PNG must match declared unrotated RGB8 geometry",
                    ));
                }
            }
            b"sRGB" if small[0] > 3 => return Err(fail("frame PNG has invalid sRGB intent")),
            b"cICP" if small[..4] != [1, if rgba { 13 } else { 1 }, 0, 1] => {
                return Err(fail(
                    "frame PNG cICP must declare BT.709 primaries/transfer, RGB and full range",
                ));
            }
            b"gAMA" => {
                let value = u32::from_be_bytes(small[..4].try_into().expect("PNG gamma"));
                if !matches!(value, 45455 | 50994) || (rgba && value != 45455) {
                    return Err(fail(
                        "frame PNG gamma differs from the supported SDR profile",
                    ));
                }
                gamma = Some(value);
            }
            b"cHRM" => {
                let expected = [31270_u32, 32900, 64000, 33000, 30000, 60000, 15000, 6000];
                if small
                    .chunks_exact(4)
                    .zip(expected)
                    .any(|(bytes, expected)| bytes != expected.to_be_bytes())
                {
                    return Err(fail("frame PNG chromaticities differ from the SDR profile"));
                }
            }
            b"pHYs" if small[..4] == [0, 0, 0, 0] || small[..4] != small[4..8] || small[8] > 1 => {
                return Err(fail("frame PNG requires square pixels"));
            }
            b"IEND" => {
                // FFmpeg 8.0.1 writes cICP BT.709 together with its documented
                // approximate gamma (1 / 1.961). Legacy sRGB-style PNGs retain
                // their prior profile, but conflicting declarations are refused.
                let bt709 = singleton_chunks.contains(b"cICP");
                if !rgba && ((bt709
                    && (singleton_chunks.contains(b"sRGB")
                        || gamma.is_some_and(|value| value != 50994)))
                    || (!bt709 && gamma == Some(50994)))
                {
                    return Err(fail(
                        "frame PNG color declarations conflict with the supported cICP/legacy SDR profiles",
                    ));
                }
                let mut tail = [0_u8; 1];
                if consumed != observed.1
                    || file
                        .read(&mut tail)
                        .map_err(|_| fail("cannot inspect PNG tail"))?
                        != 0
                    || identity(path, maximum)? != observed
                {
                    return Err(fail(
                        "frame PNG has trailing data or changed during inspection",
                    ));
                }
                return Ok(observed);
            }
            _ => (),
        }
    }
    Err(fail("frame PNG exceeds the bounded chunk count"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(bytes: &mut Vec<u8>, kind: &[u8; 4], payload: &[u8]) {
        bytes.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        bytes.extend_from_slice(kind);
        bytes.extend_from_slice(payload);
        let crc = crc32_update(crc32_update(u32::MAX, kind), payload);
        bytes.extend_from_slice(&(!crc).to_be_bytes());
    }

    fn png(cicp: Option<[u8; 4]>, gamma: Option<u32>, srgb: bool) -> Vec<u8> {
        let mut bytes = vec![137, 80, 78, 71, 13, 10, 26, 10];
        let mut header = Vec::new();
        header.extend_from_slice(&1_u32.to_be_bytes());
        header.extend_from_slice(&1_u32.to_be_bytes());
        header.extend_from_slice(&[8, 2, 0, 0, 0]);
        chunk(&mut bytes, b"IHDR", &header);
        if let Some(value) = cicp {
            chunk(&mut bytes, b"cICP", &value);
        }
        if let Some(value) = gamma {
            chunk(&mut bytes, b"gAMA", &value.to_be_bytes());
        }
        if srgb {
            chunk(&mut bytes, b"sRGB", &[1]);
        }
        // One RGB pixel [1,2,3], uncompressed DEFLATE scanline and Adler-32.
        chunk(
            &mut bytes,
            b"IDAT",
            &[0x78, 0x01, 0x01, 4, 0, 0xfb, 0xff, 0, 1, 2, 3, 0, 14, 0, 7],
        );
        chunk(&mut bytes, b"IEND", &[]);
        bytes
    }

    #[test]
    fn bt709_cicp_requires_exact_full_range_profile_and_consistent_gamma() {
        let directory = tempfile::tempdir().expect("synthetic directory");
        let root = directory
            .path()
            .canonicalize()
            .expect("canonical directory");
        let path = root.join("frame.png");
        for valid in [
            png(Some([1, 1, 0, 1]), Some(50994), false),
            png(Some([1, 1, 0, 1]), None, false),
            png(None, Some(45455), true),
            png(None, None, false),
        ] {
            std::fs::write(&path, &valid).expect("synthetic PNG");
            assert!(inspect_png(&path, 1, 1, 1024).is_ok());
        }
        for invalid in [
            png(Some([1, 1, 0, 0]), Some(50994), false),
            png(Some([9, 16, 0, 1]), None, false),
            png(Some([1, 1, 1, 1]), None, false),
            png(Some([1, 1, 0, 1]), Some(45455), false),
            png(Some([1, 1, 0, 1]), None, true),
            png(None, Some(50994), false),
        ] {
            std::fs::write(&path, &invalid).expect("synthetic PNG");
            assert!(inspect_png(&path, 1, 1, 1024).is_err());
        }
    }
}

#[cfg(all(test, unix))]
mod reserve_tests;

#[cfg(test)]
mod controlled_copy_tests{
    use super::*;
    #[test]
    fn refused_operation_guard_creates_no_output_and_preserves_source(){
        let root=tempfile::tempdir().unwrap();let root=root.path().canonicalize().unwrap();
        let input=root.join("input");let output=root.join("output");
        std::fs::write(&input,b"unchanged source").unwrap();
        let pin=identity(&input,1024).unwrap();
        let result=copy_pinned_with_reserve_guarded(&input,&output,&pin,1024,
            &CancellationToken::default(),0,&||Err(Error::new(ErrorCategory::Execution,"selected guard refusal")));
        assert!(result.is_err());assert!(!output.exists());
        assert_eq!(std::fs::read(input).unwrap(),b"unchanged source");
    }
}
