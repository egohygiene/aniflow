//! Synthetic copy/retention controls. Real filesystem capacity is not faulted.
use super::*;
use crate::cache_v3::storage_guard::StorageGuard;
use std::cell::Cell;
use std::fs::File;
thread_local! { static SAMPLES: Cell<u32> = const { Cell::new(0) }; }
fn drop_after_first_write(_: &File) -> Result<u64> {
    Ok(SAMPLES.with(|value| {
        let n = value.get(); value.set(n + 1);
        if n < 4 { u64::MAX } else { 0 }
    }))
}
fn fixture() -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    (temp, root)
}

#[test]
fn live_drop_retains_partial_copy_and_preserves_pinned_source() {
    let (_temp, root) = fixture();
    let source = root.join("source"); let destination = root.join("partial");
    std::fs::write(&source, vec![42_u8; 3 * 1_048_576]).unwrap();
    let expected = identity(&source, 4 * 1_048_576).unwrap();
    SAMPLES.with(|value| value.set(0));
    let guard = StorageGuard::with_test_sampler(&root, 1, drop_after_first_write).unwrap();
    let error = copy_pinned_controlled(&source, &destination, &expected, 4 * 1_048_576,
        &CancellationToken::default(), Some(&guard)).unwrap_err();
    assert_eq!(error.category(), ErrorCategory::Execution);
    let partial_bytes = std::fs::metadata(&destination).unwrap().len();
    assert!((1..=1_048_576).contains(&partial_bytes));
    assert_eq!(identity(&source, 4 * 1_048_576).unwrap(), expected);
    // A failed partial is not adopted or overwritten by either copy entry.
    assert!(copy_pinned(&source, &destination, &expected, 4 * 1_048_576,
        &CancellationToken::default()).is_err());
    assert_eq!(std::fs::metadata(&destination).unwrap().len(), partial_bytes);
}

#[test]
fn exact_legacy_copy_and_guarded_zero_floor_produce_the_same_pinned_bytes() {
    let (_temp, root) = fixture();
    let source = root.join("source"); std::fs::write(&source, b"synthetic pinned bytes").unwrap();
    let expected = identity(&source, 1024).unwrap();
    copy_pinned(&source, &root.join("legacy"), &expected, 1024, &CancellationToken::default()).unwrap();
    copy_pinned_with_reserve(&source, &root.join("guarded"), &expected, 1024,
        &CancellationToken::default(), 0).unwrap();
    assert_eq!(identity(&root.join("legacy"), 1024).unwrap(), expected);
    assert_eq!(identity(&root.join("guarded"), 1024).unwrap(), expected);
}

#[test]
fn retained_context_requires_the_exact_existing_attempt_sibling() {
    let (_temp, root) = fixture();
    let candidate = root.join("attempt/candidate"); let work = root.join("attempt/provider-work");
    std::fs::create_dir_all(&candidate).unwrap(); std::fs::create_dir(&work).unwrap();
    assert_eq!(provider_work_parent_at(&candidate, &work).unwrap(), work);
    let outside = root.join("outside"); std::fs::create_dir(&outside).unwrap();
    assert_eq!(provider_work_parent_at(&outside, &work).unwrap(), outside);
    assert_eq!(provider_work_parent_at(&candidate, &outside).unwrap(), candidate);
}

#[test]
fn collection_failure_retains_partial_inodes_without_another_full_copy() {
    use std::os::unix::fs::MetadataExt as _;
    let (_temp, root) = fixture();
    let candidate = root.join("candidate"); let work = root.join("provider-work");
    std::fs::create_dir(&candidate).unwrap(); std::fs::create_dir(&work).unwrap();
    let view = candidate.join("frames"); std::fs::create_dir(&view).unwrap();
    let accepted = root.join("accepted.png"); std::fs::write(&accepted, b"accepted source").unwrap();
    let partial = view.join("frame.png"); std::fs::write(&partial, b"unaccepted partial").unwrap();
    let before = std::fs::metadata(&partial).unwrap();
    let primary = Error::new(ErrorCategory::Execution, "synthetic reserve drop");
    let error = collection_failure(primary, &view, &work);
    assert_eq!(error.category(), ErrorCategory::Execution);
    assert_eq!(error.message(), "synthetic reserve drop");
    let failure = std::fs::read_dir(&work).unwrap().next().unwrap().unwrap().path();
    let retained = failure.join("partial-frames/frame.png");
    let after = std::fs::metadata(&retained).unwrap();
    assert_eq!((after.dev(), after.ino()), (before.dev(), before.ino()));
    // Model the existing generic candidate cleanup; retained work stays outside it.
    std::fs::remove_dir_all(&candidate).unwrap();
    assert_eq!(std::fs::read(&retained).unwrap(), b"unaccepted partial");
    assert_eq!(std::fs::read(&accepted).unwrap(), b"accepted source");
}

#[test]
fn retention_failure_does_not_mask_the_primary_category() {
    let (_temp, root) = fixture();
    let missing = root.join("missing");
    let error = collection_failure(Error::new(ErrorCategory::Execution, "reserve drop"), &missing, &root);
    assert_eq!(error.category(), ErrorCategory::Execution);
    assert!(error.message().starts_with("reserve drop;"));
    assert!(error.message().contains("retention unavailable"));
}
