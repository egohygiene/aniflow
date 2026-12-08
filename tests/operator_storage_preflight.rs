//! Synthetic protocol console/library controls; no native media/model qualification.
#![cfg(unix)]
#[path = "support/read_only_source_fixture.rs"]
mod source_fixture;

use aniflow::upscayl_recovery::operator_preflight::{
    self, ObservationStatus, Request, Reserves, WorkspacePaths,
};
use aniflow::upscayl_recovery::storage_preflight::AdditionalAllowances;
use aniflow::{CancellationToken, ErrorCategory};
use source_fixture::{Fixture, Mode};
use std::process::Command;

fn request(fixture: &Fixture, mode: Mode) -> Request {
    let source = fixture.request(mode);
    let root = fixture.source.parent().unwrap();
    Request {
        schema: operator_preflight::REQUEST_SCHEMA.into(),
        source_video: source.source_video,
        ffprobe: Some(source.ffprobe),
        stream_selection: source.selection,
        source_limits: source.limits,
        maximum_elapsed_milliseconds: 180_000,
        native_scale: 4,
        output_scale: 2,
        frames_per_checkpoint: 2,
        selected_component_bytes: 1_000,
        workspaces: WorkspacePaths {
            extracted: root.join("future-extracted"),
            upscaled: root.join("future-upscaled"),
            assembly: root.join("future-assembly"),
            components: root.join("future-components"),
        },
        reserves: Reserves { extracted: 10, upscaled: 20, assembly: 30, components: 40 },
        additional_allowances: AdditionalAllowances {
            source_copy_bytes: 100,
            master_bytes: 1000,
            delivery_bytes: 200,
            mux_and_faststart_bytes: 300,
            future_retained_failure_bytes: 400,
        },
    }
}

#[test]
fn synthetic_library_composes_source_then_physical_storage_without_application_files() {
    let fixture = Fixture::new();
    let selected = request(&fixture, Mode::Valid);
    let before = fixture.inventory();
    let report = operator_preflight::observe(&selected, &CancellationToken::default()).unwrap();
    assert_eq!(report.observation_status, ObservationStatus::Observed);
    let source = report.source_observation.as_ref().unwrap();
    assert_eq!((source.width, source.height, source.frame_count), (16, 16, 4));
    assert_eq!((source.frame_rate_numerator, source.frame_rate_denominator), (30, 1));
    assert_eq!(source.cost.source_hash_passes, 2);
    assert_eq!(source.cost.source_hash_bytes, 2 * source.source_byte_count);
    assert_eq!(source.cost.media_probe_calls, 3);
    assert_eq!(source.applied_limits.maximum_capture_bytes, selected.source_limits.maximum_capture_bytes);
    assert!(source.applied_limits.timeout_milliseconds <= selected.source_limits.timeout_milliseconds);
    assert!(!source.processing_compatibility_established);
    assert!(!source.decoded_pixel_acceptance_performed);
    let declared = report.declared_estimate.as_ref().unwrap();
    assert_eq!((declared.geometry.native_width, declared.geometry.native_height), (64, 64));
    assert_eq!((declared.geometry.requested_width, declared.geometry.requested_height), (32, 32));
    assert_eq!(declared.input_basis, "declared_not_inspected");
    assert!(!declared.source_scan_performed);
    assert!(!declared.free_space_observed);
    assert!(declared.filesystems.iter().all(|f| f.declared_available_bytes.is_none()));
    let comparison = report.observed_comparison.as_ref().unwrap();
    assert_eq!(comparison.filesystems.len(), 1);
    assert_eq!(comparison.filesystems[0].reserve_bytes, 40);
    assert!(!comparison.processing_authorized);
    assert!(!report.processing_authorized);
    assert!(!report.checkpoint_validation_performed);
    assert!(!report.acquisition_performed);
    assert!(!report.application_outputs_created);
    assert_eq!(fixture.inventory(), before);
}

#[test]
fn wrong_pin_banner_source_profile_and_capture_failures_are_not_unavailable_success() {
    for mode in [Mode::BadVersion, Mode::MalformedInventory, Mode::WrongFormat, Mode::OversizedGeometry, Mode::VariableClock, Mode::Diagnostic] {
        let fixture = Fixture::new();
        let selected = request(&fixture, mode);
        let error = operator_preflight::observe(&selected, &CancellationToken::default()).unwrap_err();
        assert_eq!(
            error.category(),
            if matches!(mode, Mode::BadVersion) { ErrorCategory::State } else { ErrorCategory::Media }
        );
        assert!(!error.to_string().contains("private-diagnostic-sentinel"));
    }
    let fixture = Fixture::new();
    let mut selected = request(&fixture, Mode::Valid);
    selected.ffprobe.as_mut().unwrap().sha256 = "f".repeat(64);
    assert_eq!(
        operator_preflight::observe(&selected, &CancellationToken::default()).unwrap_err().category(),
        ErrorCategory::State
    );
    selected = request(&fixture, Mode::Flood);
    selected.source_limits.maximum_capture_bytes = 8192;
    assert_eq!(
        operator_preflight::observe(&selected, &CancellationToken::default()).unwrap_err().category(),
        ErrorCategory::Media
    );
}

#[test]
fn overall_deadline_and_source_mutation_remain_errors() {
    let fixture = Fixture::new();
    let mut selected = request(&fixture, Mode::Busy);
    selected.source_limits.timeout_milliseconds = 20;
    let error = operator_preflight::observe(&selected, &CancellationToken::default()).unwrap_err();
    assert_eq!(error.category(), ErrorCategory::Execution);
    selected = request(&fixture, Mode::MutateSource);
    let error = operator_preflight::observe(&selected, &CancellationToken::default()).unwrap_err();
    assert_eq!(error.category(), ErrorCategory::Media);
}

#[test]
fn console_preflight_emits_bounded_summary_and_preserves_fixture_and_request() {
    let fixture = Fixture::new();
    let selected = request(&fixture, Mode::Valid);
    let path = fixture.source.parent().unwrap().join("operator request Ω.json");
    let bytes = serde_json::to_vec(&selected).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    let before = fixture.inventory();
    let output = Command::new(env!("CARGO_BIN_EXE_aniflow"))
        .current_dir(fixture.root.path())
        .env_clear()
        .env("HOME", "/private-home-configuration-canary")
        .env("FFREPORT", "file=private-report-canary.log")
        .args(["--output", "json", "video", "upscale-storage-preflight", "--request"])
        .arg(&path)
        .output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(output.stderr.is_empty());
    assert!(output.stdout.len() < 65_536);
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(envelope["command"], "video_upscale_storage_preflight");
    let report = &envelope["result"];
    assert_eq!(report["schema"], operator_preflight::REPORT_SCHEMA);
    assert_eq!(report["observation_status"], "observed");
    assert_eq!(report["processing_authorized"], false);
    assert_eq!(report["native_qualified"], false);
    assert!(report["source_observation"].get("temporal_inspection").is_none());
    assert_eq!(report["declared_estimate"]["input_basis"], "declared_not_inspected");
    let text = String::from_utf8(output.stdout).unwrap();
    for private in [
        fixture.source.parent().unwrap().to_str().unwrap(),
        "source words", "fake-ffprobe", "private-home-configuration-canary", "private-report-canary",
    ] {
        assert!(!text.contains(private));
    }
    assert_eq!(fixture.inventory(), before);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn console_unavailable_probe_is_explicit_but_observed_drift_is_failure() {
    let fixture = Fixture::new();
    let mut selected = request(&fixture, Mode::Valid);
    selected.ffprobe = None;
    let path = fixture.source.parent().unwrap().join("operator.json");
    std::fs::write(&path, serde_json::to_vec(&selected).unwrap()).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_aniflow"))
        .current_dir(fixture.root.path()).env_clear()
        .args(["--output", "json", "video", "upscale-storage-preflight", "--request"])
        .arg(&path).output().unwrap();
    assert!(result.status.success());
    let value: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(value["result"]["observation_status"], "unavailable");
    assert_eq!(value["result"]["diagnostics"][0]["reason"], "required_probe_not_selected");
    assert_eq!(value["result"]["source_observation"], serde_json::Value::Null);
    assert_eq!(value["result"]["processing_authorized"], false);
    selected = request(&fixture, Mode::BadVersion);
    std::fs::write(&path, serde_json::to_vec(&selected).unwrap()).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_aniflow"))
        .current_dir(fixture.root.path()).env_clear()
        .args(["--output", "json", "video", "upscale-storage-preflight", "--request"])
        .arg(&path).output().unwrap();
    assert_eq!(result.status.code(), Some(i32::from(ErrorCategory::State.exit_code())));
}

#[test]
fn console_malformed_request_failure_does_not_echo_private_scalar_values() {
    let fixture = Fixture::new();
    let selected = request(&fixture, Mode::Valid);
    let mut value = serde_json::to_value(&selected).unwrap();
    value["source_limits"]["maximum_source_bytes"] = "/private/operator-value-canary".into();
    let path = fixture.source.parent().unwrap().join("malformed-operator.json");
    std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    let before = fixture.inventory();
    let output = Command::new(env!("CARGO_BIN_EXE_aniflow"))
        .current_dir(fixture.root.path()).env_clear()
        .args(["--output", "json", "video", "upscale-storage-preflight", "--request"])
        .arg(path).output().unwrap();
    assert_eq!(output.status.code(), Some(i32::from(ErrorCategory::Configuration.exit_code())));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("operator-value-canary"));
    assert!(!String::from_utf8_lossy(&output.stderr).contains("operator-value-canary"));
    assert_eq!(fixture.inventory(), before);
}

#[test]
fn synchronized_audio_observation_retains_exact_clock_without_audio_acceptance_claim() {
    let fixture = Fixture::new();
    let selected = request(&fixture, Mode::ValidAudio);
    let before = fixture.inventory();
    let report = operator_preflight::observe(&selected, &CancellationToken::default()).unwrap();
    let source = report.source_observation.as_ref().unwrap();
    assert_eq!(source.selected_audio_stream, Some(8));
    assert_eq!((source.frame_rate_numerator, source.frame_rate_denominator), (24000, 1001));
    assert_eq!((source.cost.tool_invocations, source.cost.media_probe_calls), (6, 5));
    let estimate = report.declared_estimate.as_ref().unwrap();
    assert_eq!(estimate.geometry.frame_rate_numerator, 24000);
    assert_eq!(estimate.geometry.frame_rate_denominator, 1001);
    assert!(!source.processing_compatibility_established);
    assert!(!source.decoded_pixel_acceptance_performed);
    assert!(!report.native_qualified);
    assert!(!report.processing_authorized);
    assert_eq!(fixture.inventory(), before);
}
