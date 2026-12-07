//! Synthetic console journey. No processor, model or source video is prepared.
use std::process::Command;

fn files(root: &std::path::Path) -> Vec<std::ffi::OsString> {
    let mut names = std::fs::read_dir(root).unwrap()
        .map(|e| e.unwrap().file_name()).collect::<Vec<_>>();
    names.sort();
    names
}

#[test]
fn declared_console_estimate_preserves_request_and_creates_no_local_state() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("request words Ω.json");
    let bytes = include_bytes!("../docs/contracts/examples/upscayl-storage-preflight-request-v1.example.json");
    std::fs::write(&path, bytes).unwrap();
    let before = files(temp.path());
    let output = Command::new(env!("CARGO_BIN_EXE_aniflow"))
        .current_dir(temp.path()).env_clear()
        .args(["--output", "json", "video", "upscale-storage-estimate", "--request"])
        .arg(&path).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(output.stderr.is_empty());
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(envelope["command"], "video_upscale_storage_estimate");
    assert_eq!(envelope["result"]["schema"], "aniflow.upscayl-storage-preflight-report/v1");
    assert_eq!(envelope["result"]["input_basis"], "declared_not_inspected");
    assert_eq!(envelope["result"]["processing_authorized"], false);
    assert_eq!(envelope["result"]["output_reuse_authority"], "none");
    assert_eq!(envelope["result"]["source_scan_performed"], false);
    assert_eq!(envelope["result"]["free_space_observed"], false);
    assert_eq!(files(temp.path()), before);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn console_has_no_output_directory_or_execution_authority_option() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("request.json");
    std::fs::write(&path, include_bytes!(
        "../docs/contracts/examples/upscayl-storage-preflight-request-v1.example.json"
    )).unwrap();
    let unwanted = temp.path().join("must-not-exist");
    let output = Command::new(env!("CARGO_BIN_EXE_aniflow"))
        .current_dir(temp.path()).env_clear()
        .args(["video", "upscale-storage-estimate", "--request"])
        .arg(path).arg("--output-directory").arg(&unwanted)
        .output().unwrap();
    assert!(!output.status.success());
    assert!(!unwanted.exists());
}
