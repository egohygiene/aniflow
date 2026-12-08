//! Historical wire/fingerprint regression anchored to d5290bef8ec77901010ac9e69be541fc122c21ac.
//! No filesystem/tool observation occurs in this control.
use aniflow::upscayl_recovery::UpscaylRecoveryConfiguration;

#[test]
fn runtime_guard_does_not_change_existing_default_settings_or_canonical_fingerprint_bytes() {
    let input = br#"{"schema":"aniflow.upscayl-recovery-configuration/v1","import":{"schema":"aniflow.frame-import-configuration/v1","ffmpeg":{"executable":"/synthetic/ffmpeg","version":"1.0.0","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},"tool_timeout_milliseconds":2000,"maximum_source_bytes":1048576,"maximum_frame_bytes":1024,"maximum_total_frame_bytes":1048576,"maximum_pixels":1},"upscayl":{"executable":"/synthetic/upscayl","version":"1.0.0","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},"model":{"name":"fixture_model","native_scale":4,"param":{"path":"/synthetic/model.param","sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"},"weights":{"path":"/synthetic/model.bin","sha256":"cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"}},"output_scale":2}"#;
    let configuration = UpscaylRecoveryConfiguration::from_json_slice(input).unwrap();
    let expected = include_str!("fixtures/runtime-storage-default-baseline.json").trim_end();
    // Existing default/omitted execution and runtime fields retain their exact
    // canonical bytes. Runtime policy is not a new serialized configuration.
    let value = serde_json::to_value(configuration).unwrap();
    let canonical = serde_json::to_vec(&value).unwrap();
    assert_eq!(canonical, expected.as_bytes());
    assert!(value.get("runtime_storage_guard").is_none());
    assert!(value.get("execution").is_none());
    assert!(value.get("managed_runtime").is_none());
}
