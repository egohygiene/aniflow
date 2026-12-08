//! Authored console privacy/wire controls, NOT RUN.
use std::process::Command;
#[test]
fn malformed_private_scalar_yields_fixed_machine_failure_without_creating_output() {
    let temporary=tempfile::tempdir().unwrap();
    let request=temporary.path().join("request.json");
    let mut value:serde_json::Value=serde_json::from_slice(include_bytes!("../docs/contracts/examples/upscayl-storage-remaining-request-v1.example.json")).unwrap();
    value["execution_bounds"]["maximum_stdout_bytes"]=serde_json::json!("/private-canary/service-body");
    std::fs::write(&request,serde_json::to_vec(&value).unwrap()).unwrap();
    let before=std::fs::read_dir(temporary.path()).unwrap().count();
    let output=Command::new(env!("CARGO_BIN_EXE_aniflow")).args(["--json","video","upscale-storage-remaining","--request"])
        .arg(&request).output().unwrap();
    assert!(!output.status.success());
    let stdout=String::from_utf8(output.stdout).unwrap();
    let stderr=String::from_utf8(output.stderr).unwrap();
    assert!(!stdout.contains("private-canary") && !stderr.contains("private-canary"));
    let envelope:serde_json::Value=serde_json::from_str(&stdout).unwrap();
    assert_eq!(envelope["command"],"video_upscale_storage_remaining");
    assert_eq!(std::fs::read_dir(temporary.path()).unwrap().count(),before);
}
