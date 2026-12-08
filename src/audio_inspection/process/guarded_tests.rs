//! Synthetic pinned shell children only; no native/media or physical fault proof.
use super::*;
use crate::cache_v3::storage_guard::StorageGuard;
use crate::{Error, ErrorCategory};
use std::cell::RefCell;
use std::path::PathBuf;
use std::os::unix::fs::PermissionsExt as _;
thread_local! { static MARKER: RefCell<Option<PathBuf>> = const { RefCell::new(None) }; }
fn sampled_capacity(_: &File) -> crate::Result<u64> {
    Ok(MARKER.with(|value| if value.borrow().as_ref().is_some_and(|path| path.exists()) { 0 } else { u64::MAX }))
}
fn fixture() -> (tempfile::TempDir, PathBuf, AudioToolPin, AudioInspectionConfiguration) {
    let temp = tempfile::tempdir().unwrap(); let root = temp.path().canonicalize().unwrap();
    let executable = root.join("synthetic-tool");
    let script = b"#!/bin/sh\nprintf '%s' partial > \"$1\"\nprintf '%s' \"$$\" > \"$2\"\nif [ -n \"$3\" ]; then : > \"$3\"; fi\nwhile :; do :; done\n";
    std::fs::write(&executable, script).unwrap();
    std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755)).unwrap();
    let pin = AudioToolPin { executable, version: "1.0.0".into(), sha256: format!("{:x}", Sha256::digest(script)) };
    let config = AudioInspectionConfiguration {
        schema: super::super::types::AUDIO_INSPECTION_CONFIGURATION_SCHEMA_V1.into(),
        ffmpeg: pin.clone(), ffprobe: pin.clone(),
        tool_timeout_milliseconds: 5_000, maximum_tool_output_bytes: 1024,
    };
    (temp, root, pin, config)
}
fn drop_control(policy: GroupPolicy) {
    let (_temp, root, pin, config) = fixture();
    let partial = root.join("partial"); let pid_file = root.join("pid");
    let ready = root.join("ready-after-complete-partial-and-pid");
    MARKER.with(|value| *value.borrow_mut() = Some(ready.clone()));
    let guard = StorageGuard::with_test_sampler(&root, 1, sampled_capacity).unwrap();
    let arguments = vec![partial.clone().into_os_string(), pid_file.clone().into_os_string(), ready.into_os_string()];
    let result = run_tool_isolated_with_limits_guarded(&pin, "synthetic", &arguments,
        &config, &CancellationToken::default(), policy, Some(&root), 5_000, 1024,
        &|| guard.poll());
    match result {
        Err(GuardedToolFailure::Guard(error)) => assert_eq!(error.category(), ErrorCategory::Execution),
        Err(GuardedToolFailure::Tool(error)) => panic!("unexpected tool failure: {error:?}"),
        Ok(_) => panic!("reserve drop must not accept a running tool"),
    }
    assert_eq!(std::fs::read(&partial).unwrap(), b"partial");
    let pid: i32 = std::fs::read_to_string(&pid_file).unwrap().parse().unwrap();
    assert_eq!(nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid), None).unwrap_err(), nix::errno::Errno::ESRCH);
    MARKER.with(|value| *value.borrow_mut() = None);
}
#[test]
fn low_reserve_stops_and_waits_inherited_direct_child_without_deleting_partial() {
    drop_control(GroupPolicy::Inherit);
}
#[test]
fn low_reserve_uses_existing_owned_group_stop_scope() {
    drop_control(GroupPolicy::Own);
}
#[test]
fn typed_guard_refusal_before_spawn_never_starts_the_tool() {
    let (_temp, root, pin, config) = fixture();
    let marker = root.join("never-created"); let pid = root.join("pid");
    let result = run_tool_isolated_guarded(&pin, "synthetic",
        &[marker.clone().into_os_string(), pid.into_os_string()], &config,
        &CancellationToken::default(), GroupPolicy::Inherit, Some(&root),
        &|| Err(Error::new(ErrorCategory::State, "synthetic directory drift")));
    match result {
        Err(GuardedToolFailure::Guard(error)) => assert_eq!(error.category(), ErrorCategory::State),
        _ => panic!("must retain typed primary refusal"),
    }
    assert!(!marker.exists());
}

#[test]
fn existing_cancellation_reason_keeps_priority_over_the_next_guard_poll() {
    let (_temp, root, pin, config) = fixture();
    let marker = root.join("cancel-marker"); let pid = root.join("pid");
    let cancellation = CancellationToken::default();
    let callback = || {
        if cancellation.is_cancelled() {
            return Err(Error::new(ErrorCategory::Execution, "would mask cancellation"));
        }
        if marker.exists() { cancellation.cancel(); }
        Ok(())
    };
    let result = run_tool_isolated_with_limits_guarded(&pin, "synthetic",
        &[marker.into_os_string(), pid.into_os_string()], &config, &cancellation,
        GroupPolicy::Inherit, Some(&root), 5_000, 1024, &callback);
    match result {
        Err(GuardedToolFailure::Tool(error)) => assert_eq!(error.code, Code::Cancelled),
        _ => panic!("existing cancellation must retain reason priority"),
    }
}
