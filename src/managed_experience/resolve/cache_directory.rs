//! Product cache override and platform defaults; no filesystem writes.
use super::{absolute, configuration};
use crate::Result;
use std::{ffi::OsStr, path::{Path, PathBuf}};

pub(super) fn resolve() -> Result<PathBuf> {
    let managed = std::env::var_os("ANIFLOW_MANAGED_CACHE");
    let home = std::env::var_os("HOME");
    let xdg = std::env::var_os("XDG_CACHE_HOME");
    let local = std::env::var_os("LOCALAPPDATA");
    select(std::env::consts::OS, managed.as_deref(), home.as_deref(),
        xdg.as_deref(), local.as_deref())
}

fn platform_root(value: Option<&OsStr>) -> Option<PathBuf> {
    value.filter(|v| !v.is_empty() && Path::new(v).is_absolute()).map(PathBuf::from)
}

fn select(os: &str, managed: Option<&OsStr>, home: Option<&OsStr>,
    xdg: Option<&OsStr>, local: Option<&OsStr>) -> Result<PathBuf>
{
    if let Some(path) = managed.filter(|v| !v.is_empty()) {
        // Keep explicitly selected nonempty relative product overrides compatible.
        return absolute(PathBuf::from(path));
    }
    let home = || platform_root(home).ok_or_else(|| configuration(
        "set --managed-cache-directory or a valid platform cache root when HOME is unavailable"));
    let root = match os {
        "macos" => home()?.join("Library/Caches"),
        "windows" => match platform_root(local) {
            Some(root) => root,
            None => home()?.join("AppData/Local"),
        },
        _ => match platform_root(xdg) {
            Some(root) => root,
            None => home()?.join(".cache"),
        },
    };
    absolute(root.join("aniflow/managed"))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn value(s: &str) -> Option<&OsStr> { Some(OsStr::new(s)) }

    #[cfg(unix)]
    #[test]
    fn absolute_xdg_does_not_need_home_or_the_working_directory() {
        assert_eq!(select("linux", None, None, value("/cache 作品"), None).unwrap(),
            PathBuf::from("/cache 作品/aniflow/managed"));
        assert_eq!(select("linux", None, value(""), value("/cache"), None).unwrap(),
            PathBuf::from("/cache/aniflow/managed"));
    }

    #[cfg(unix)]
    #[test]
    fn invalid_or_empty_xdg_uses_home_instead_of_cwd() {
        for xdg in [None, value(""), value("relative/cache")] {
            assert_eq!(select("linux", None, value("/home/artist"), xdg, None).unwrap(),
                PathBuf::from("/home/artist/.cache/aniflow/managed"));
            assert!(select("linux", None, None, xdg, None).is_err());
        }
    }

    #[cfg(unix)]
    #[test]
    fn product_override_has_priority_and_empty_override_means_unset() {
        assert_eq!(select("linux", value("/chosen"), None, value("/xdg"), None).unwrap(),
            PathBuf::from("/chosen"));
        assert_eq!(select("linux", value(""), None, value("/xdg"), None).unwrap(),
            PathBuf::from("/xdg/aniflow/managed"));
    }

    #[cfg(unix)]
    #[test]
    fn mac_default_is_retained_and_needs_a_valid_home_only_when_used() {
        assert_eq!(select("macos", None, value("/Users/artist"), value("/xdg"), None).unwrap(),
            PathBuf::from("/Users/artist/Library/Caches/aniflow/managed"));
        assert!(select("macos", None, value(""), value("/xdg"), None).is_err());
        assert!(select("macos", None, value("relative"), None, None).is_err());
        assert_eq!(select("macos", value("/explicit"), None, None, None).unwrap(),
            PathBuf::from("/explicit"));
    }

    #[cfg(unix)]
    #[test]
    fn traversal_is_not_normalized_into_a_different_cache_selection() {
        assert!(select("linux", None, None, value("/cache/../other"), None).is_err());
        assert!(select("linux", value("/cache/../other"), None, None, None).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn local_appdata_does_not_need_home() {
        assert_eq!(select("windows", None, None, None, value(r"C:\Local")).unwrap(),
            PathBuf::from(r"C:\Local").join("aniflow/managed"));
        assert!(select("windows", None, None, None, value("relative")).is_err());
    }
}
