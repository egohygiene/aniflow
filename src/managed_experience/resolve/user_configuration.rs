//! Stable, bounded capture of an explicitly selected managed settings file.
//! No fallback, path discovery, directory creation, acquisition or native work.
use super::{configuration, dependency};
use crate::Result;
use std::{
    fs::{self, Metadata, OpenOptions},
    io::Read,
    path::Path,
};

const MAXIMUM_BYTES: u64 = 65_536;

pub(super) fn read(path: &Path) -> Result<Vec<u8>> {
    capture(path, || {})
}

fn same_source(before: &Metadata, after: &Metadata) -> bool {
    if !before.is_file() || !after.is_file()
        || before.len() != after.len()
        || before.modified().ok().is_none()
        || before.modified().ok() != after.modified().ok()
    {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        before.dev() == after.dev() && before.ino() == after.ino()
            && before.nlink() == after.nlink()
            && before.ctime() == after.ctime() && before.ctime_nsec() == after.ctime_nsec()
            && before.mode() == after.mode() && before.uid() == after.uid()
            && before.gid() == after.gid()
    }
    #[cfg(not(unix))]
    {
        true
    }
}

// Private hook permits deterministic pre-open substitutions in authored tests.
fn capture(path: &Path, before_open: impl FnOnce()) -> Result<Vec<u8>> {
    let before = fs::symlink_metadata(path)
        .map_err(|_| dependency("cannot inspect explicitly selected managed user configuration"))?;
    if !before.is_file() || before.len() > MAXIMUM_BYTES {
        return Err(configuration("managed user configuration must be a regular file of at most64KiB"));
    }
    before_open();
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK | nix::libc::O_CLOEXEC);
    }
    let mut file = options.open(path)
        .map_err(|_| dependency("cannot open explicitly selected managed user configuration"))?;
    if !same_source(&before, &file.metadata().map_err(|_| dependency("cannot observe opened managed configuration"))?) {
        return Err(configuration("managed user configuration changed before capture; no fallback selected"));
    }
    let mut bytes = Vec::new();
    (&mut file).take(MAXIMUM_BYTES + 1).read_to_end(&mut bytes)
        .map_err(|_| dependency("cannot capture explicitly selected managed user configuration"))?;
    if bytes.len() as u64 != before.len() || bytes.len() as u64 > MAXIMUM_BYTES
        || !same_source(&before, &file.metadata().map_err(|_| dependency("cannot reobserve managed configuration"))?)
        || !same_source(&before, &fs::symlink_metadata(path)
            .map_err(|_| configuration("managed user configuration disappeared during capture"))?)
    {
        return Err(configuration("managed user configuration changed during capture; no fallback selected"));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_unicode_named_configuration_is_captured_without_rewriting() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings 作品.json");
        let bytes = br#"{"schema":"aniflow.managed-options/v1","options":{"offline":true}}"#;
        fs::write(&path, bytes).unwrap();
        assert_eq!(read(&path).unwrap(), bytes);
        assert!(super::super::load_user_configuration(&path).unwrap().offline);
    }

    #[test]
    fn oversized_input_is_refused_before_open_and_original_is_preserved() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("large.json");
        fs::File::create(&path).unwrap().set_len(MAXIMUM_BYTES + 1).unwrap();
        assert!(capture(&path, || panic!("oversize must refuse before opening")).is_err());
        assert_eq!(fs::metadata(&path).unwrap().len(), MAXIMUM_BYTES + 1);
    }

    #[cfg(unix)]
    #[test]
    fn pre_open_regular_file_replacement_cannot_supply_different_settings() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        let replacement = root.path().join("replacement.json");
        fs::write(&path, b"first").unwrap();
        fs::write(&replacement, b"other").unwrap();
        assert!(capture(&path, || fs::rename(&replacement, &path).unwrap()).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"other");
    }

    #[cfg(unix)]
    #[test]
    fn pre_open_link_and_fifo_substitutions_refuse_without_following_or_blocking() {
        use nix::{sys::stat::Mode, unistd::mkfifo};
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        let target = root.path().join("target.json");
        fs::write(&target, b"private target").unwrap();
        fs::write(&path, b"first").unwrap();
        assert!(capture(&path, || {
            fs::remove_file(&path).unwrap();
            std::os::unix::fs::symlink(&target, &path).unwrap();
        }).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"private target");
        fs::remove_file(&path).unwrap();
        fs::write(&path, b"first").unwrap();
        assert!(capture(&path, || {
            fs::remove_file(&path).unwrap();
            mkfifo(path.as_path(), Mode::S_IRUSR | Mode::S_IWUSR).unwrap();
        }).is_err());
        assert!(root.path().read_dir().unwrap().count() == 2);
    }

    #[test]
    fn positional_settings_records_are_refused_before_role_resolution() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        for json in [
            r#"["aniflow.managed-options/v1",{}]"#,
            r#"{"schema":"aniflow.managed-options/v1","options":[null,false,false,{},{}]}"#,
            r#"{"schema":"aniflow.managed-options/v1","options":{"upscayl":[null,null,null,null,null,null]}}"#,
            r#"{"schema":"aniflow.managed-options/v1","options":{"rife":[null,null,null,null,null,null]}}"#,
            r#"{"schema":"aniflow.managed-options/v1","options":{"rife":null}}"#,
        ] {
            fs::write(&path, json).unwrap();
            assert!(super::super::load_user_configuration(&path).is_err(), "{json}");
        }
        assert_eq!(root.path().read_dir().unwrap().count(), 1);
    }

    #[test]
    fn object_settings_keep_duplicate_and_unknown_field_refusal() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        for json in [
            r#"{"schema":"aniflow.managed-options/v1","schema":"aniflow.managed-options/v1","options":{}}"#,
            r#"{"schema":"aniflow.managed-options/v1","options":{"offline":false,"offline":true}}"#,
            r#"{"schema":"aniflow.managed-options/v1","options":{"upscayl":{"version":null,"version":"2.15.0"}}}"#,
            r#"{"schema":"aniflow.managed-options/v1","options":{"unexpected":true}}"#,
        ] {
            fs::write(&path, json).unwrap();
            assert!(super::super::load_user_configuration(&path).is_err(), "{json}");
        }
        fs::write(&path,
            r#"{"schema":"aniflow.managed-options/v1","options":{"offline":true,"upscayl":{},"rife":{}}}"#
        ).unwrap();
        assert!(super::super::load_user_configuration(&path).unwrap().offline);
        assert_eq!(root.path().read_dir().unwrap().count(), 1);
    }

}
