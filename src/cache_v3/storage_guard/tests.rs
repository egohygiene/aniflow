//! Synthetic availability controls only; no native/storage qualification.
use super::*;

#[test]
fn reserve_is_exact_including_zero_and_next_bounded_write() {
    assert!(require_available(0, 0, 0).is_ok());
    assert!(require_available(17, 17, 0).is_ok());
    assert!(require_available(22, 17, 5).is_ok());
    assert_eq!(require_available(21, 17, 5).unwrap_err().category(), ErrorCategory::Execution);
    assert_eq!(require_available(u64::MAX, u64::MAX, 1).unwrap_err().category(), ErrorCategory::Execution);
}

#[cfg(not(unix))]
#[test]
fn unsupported_backend_is_explicit() {
    assert_eq!(StorageGuard::new(Path::new("/unused"), 0).unwrap_err().category(), ErrorCategory::Dependency);
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::cell::Cell;
    use std::os::unix::fs::symlink;
    thread_local! { static SAMPLES: Cell<u32> = const { Cell::new(0) }; }
    fn high(_: &File) -> Result<u64> { Ok(u64::MAX) }
    fn drop_after_admission(_: &File) -> Result<u64> {
        Ok(SAMPLES.with(|value| {
            let n = value.get(); value.set(n + 1);
            if n == 0 { 100 } else { 9 }
        }))
    }
    fn unavailable_sample(_: &File) -> Result<u64> {
        Err(Error::new(ErrorCategory::Io, "synthetic capacity failure"))
    }
    fn directory() -> (tempfile::TempDir, PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        (temp, root)
    }

    #[test]
    fn fresh_drop_preserves_typed_execution_refusal() {
        let (_temp, root) = directory();
        SAMPLES.with(|value| value.set(0));
        let guard = StorageGuard::with_test_sampler(&root, 10, drop_after_admission).unwrap();
        assert_eq!(guard.check().unwrap_err().category(), ErrorCategory::Execution);
    }

    #[test]
    fn unobservable_capacity_is_io_not_zero_capacity_or_success() {
        let (_temp, root) = directory();
        let mut guard = StorageGuard::with_test_sampler(&root, 0, high).unwrap();
        guard.available = unavailable_sample;
        assert_eq!(guard.check().unwrap_err().category(), ErrorCategory::Io);
    }

    #[test]
    fn stable_ancestor_alias_is_supported_but_retarget_is_refused() {
        let (_temp, root) = directory();
        let a = root.join("a"); let b = root.join("b");
        std::fs::create_dir_all(a.join("work")).unwrap();
        std::fs::create_dir_all(b.join("work")).unwrap();
        let alias = root.join("alias"); symlink(&a, &alias).unwrap();
        let guard = StorageGuard::with_test_sampler(&alias.join("work"), 0, high).unwrap();
        assert!(guard.check().is_ok());
        std::fs::remove_file(&alias).unwrap(); symlink(&b, &alias).unwrap();
        assert_eq!(guard.check().unwrap_err().category(), ErrorCategory::State);
    }

    #[test]
    fn same_path_replacement_cannot_rebind_the_open_descriptor() {
        let (_temp, root) = directory();
        let work = root.join("work"); std::fs::create_dir(&work).unwrap();
        let guard = StorageGuard::with_test_sampler(&work, 0, high).unwrap();
        std::fs::rename(&work, root.join("old-work")).unwrap();
        std::fs::create_dir(&work).unwrap();
        assert_eq!(guard.check().unwrap_err().category(), ErrorCategory::State);
    }

    #[test]
    fn replaced_with_leaf_symlink_is_refused_even_to_the_same_inode() {
        let (_temp, root) = directory();
        let work = root.join("work"); std::fs::create_dir(&work).unwrap();
        let guard = StorageGuard::with_test_sampler(&work, 0, high).unwrap();
        let original = root.join("original"); std::fs::rename(&work, &original).unwrap();
        symlink(&original, &work).unwrap();
        assert_eq!(guard.check().unwrap_err().category(), ErrorCategory::State);
    }

    #[test]
    fn actual_destination_metadata_and_next_write_are_checked() {
        let (_temp, root) = directory();
        let guard = StorageGuard::with_test_sampler(&root, 0, high).unwrap();
        assert_eq!(guard.check_destination(&File::open(&root).unwrap(), 1).unwrap_err().category(), ErrorCategory::State);
        let output = std::fs::OpenOptions::new().create_new(true).write(true).open(root.join("output")).unwrap();
        assert!(guard.check_destination(&output, u64::MAX).is_ok());
        let mut bounded = guard; bounded.minimum_free_bytes = 1;
        assert_eq!(bounded.check_destination(&output, u64::MAX).unwrap_err().category(), ErrorCategory::Execution);
    }

    #[test]
    fn debug_does_not_reveal_private_directory() {
        let (_temp, root) = directory();
        let guard = StorageGuard::with_test_sampler(&root, 0, high).unwrap();
        assert!(!format!("{guard:?}").contains(root.to_str().unwrap()));
    }
}
