#![cfg(unix)]
#[path = "support/read_only_source_fixture.rs"]
mod source_fixture;
use aniflow::temporal::read_only::{inspect, REPORT_SCHEMA};
use aniflow::{CancellationToken, ErrorCategory};
use source_fixture::{Fixture, Mode};

#[test]
fn synthetic_protocol_observation_is_volatile_sanitized_and_creates_no_application_files() {
    let fixture = Fixture::new();
    let request = fixture.request(Mode::Valid);
    let before = fixture.inventory();
    let report = inspect(&request, &CancellationToken::default()).unwrap();
    assert_eq!((report.width, report.height, report.frame_count), (16, 16, 4));
    assert_eq!((report.frame_rate_numerator, report.frame_rate_denominator), (30, 1));
    assert_eq!(report.schema, REPORT_SCHEMA);
    assert_eq!(report.cost.source_hash_passes, 2);
    assert_eq!(report.cost.source_hash_bytes, 2 * report.source_byte_count);
    assert_eq!((report.cost.tool_invocations, report.cost.media_probe_calls), (4, 3));
    assert!(report.cost.captured_bytes <= request.limits.maximum_capture_bytes);
    assert!(!report.cost.probe_io_bytes_measured);
    assert_eq!(report.input_basis, "volatile_before_after_identity");
    assert!(!report.snapshot_created);
    assert!(!report.processing_authorized);
    assert!(!report.application_outputs_created);
    assert!(!report.native_qualified);
    assert_eq!(report.output_reuse_authority, "none");
    assert_eq!(fixture.inventory(), before);
    let public = serde_json::to_string(&report).unwrap();
    assert!(!public.contains(fixture.root.path().to_str().unwrap()));
    assert!(!public.contains("fake-ffprobe"));
    assert!(!public.contains("source words"));
}

#[test]
fn missing_probe_is_dependency_but_hash_and_observed_banner_drift_are_state() {
    let fixture = Fixture::new();
    let mut request = fixture.request(Mode::Valid);
    std::fs::remove_file(&fixture.probe).unwrap();
    assert_eq!(inspect(&request, &CancellationToken::default()).unwrap_err().category(), ErrorCategory::Dependency);
    request = fixture.request(Mode::Valid);
    request.ffprobe.sha256 = "f".repeat(64);
    assert_eq!(inspect(&request, &CancellationToken::default()).unwrap_err().category(), ErrorCategory::State);
    request = fixture.request(Mode::BadVersion);
    assert_eq!(inspect(&request, &CancellationToken::default()).unwrap_err().category(), ErrorCategory::State);
    request.ffprobe.version = "8.0.2".into();
    assert_eq!(inspect(&request, &CancellationToken::default()).unwrap_err().category(), ErrorCategory::Configuration);
}

#[test]
fn malformed_container_profile_and_variable_clock_remain_failures() {
    for mode in [Mode::MalformedInventory, Mode::WrongFormat, Mode::OversizedGeometry, Mode::VariableClock] {
        let fixture = Fixture::new();
        let request = fixture.request(mode);
        let error = inspect(&request, &CancellationToken::default()).unwrap_err();
        assert_eq!(error.category(), ErrorCategory::Media);
        if matches!(mode, Mode::OversizedGeometry) {
            assert!(error.message().contains("inventory"));
        }
    }
}

#[test]
fn source_and_observation_caps_refuse_before_claiming_a_report() {
    let fixture = Fixture::new();
    let mut request = fixture.request(Mode::Valid);
    request.limits.maximum_source_bytes = 1;
    assert_eq!(inspect(&request, &CancellationToken::default()).unwrap_err().category(), ErrorCategory::Input);
    request = fixture.request(Mode::Valid);
    request.limits.maximum_video_frames = 3;
    assert_eq!(inspect(&request, &CancellationToken::default()).unwrap_err().category(), ErrorCategory::Media);
    request = fixture.request(Mode::Valid);
    request.limits.maximum_observations = 7;
    assert_eq!(inspect(&request, &CancellationToken::default()).unwrap_err().category(), ErrorCategory::Media);
}

#[test]
fn aggregate_capture_and_private_diagnostic_refusals_do_not_export_raw_output() {
    let fixture = Fixture::new();
    let mut request = fixture.request(Mode::Flood);
    request.limits.maximum_capture_bytes = 8192;
    let error = inspect(&request, &CancellationToken::default()).unwrap_err();
    assert_eq!(error.category(), ErrorCategory::Media);
    assert!(error.message().contains("capture"));
    request = fixture.request(Mode::Diagnostic);
    let error = inspect(&request, &CancellationToken::default()).unwrap_err();
    assert_eq!(error.category(), ErrorCategory::Media);
    assert!(!error.to_string().contains("private-diagnostic-sentinel"));
}

#[test]
fn overall_deadline_and_callback_cancellation_request_existing_owner_stop() {
    let fixture = Fixture::new();
    let mut request = fixture.request(Mode::Busy);
    request.limits.timeout_milliseconds = 20;
    assert_eq!(inspect(&request, &CancellationToken::default()).unwrap_err().category(), ErrorCategory::Execution);
    request = fixture.request(Mode::Busy);
    let token = CancellationToken::default();
    let trigger = token.clone();
    let thread = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(30));
        trigger.cancel();
    });
    let result = inspect(&request, &token);
    thread.join().unwrap();
    assert_eq!(result.unwrap_err().category(), ErrorCategory::Execution);
}

#[test]
fn source_change_is_not_promoted_to_snapshot_or_processing_acceptance() {
    let fixture = Fixture::new();
    let request = fixture.request(Mode::MutateSource);
    let error = inspect(&request, &CancellationToken::default()).unwrap_err();
    assert_eq!(error.category(), ErrorCategory::Media);
    assert!(error.message().contains("changed"));
}

#[test]
fn final_source_and_probe_symlinks_are_refused_without_unavailable_promotion() {
    let fixture = Fixture::new();
    let mut request = fixture.request(Mode::Valid);
    let link = fixture.root.path().join("source-link");
    std::os::unix::fs::symlink(&fixture.source, &link).unwrap();
    request.source_video = link;
    assert_eq!(inspect(&request, &CancellationToken::default()).unwrap_err().category(), ErrorCategory::Input);
    request = fixture.request(Mode::Valid);
    let probe_link = fixture.root.path().join("probe-link");
    std::os::unix::fs::symlink(&fixture.probe, &probe_link).unwrap();
    request.ffprobe.executable = probe_link;
    assert_eq!(inspect(&request, &CancellationToken::default()).unwrap_err().category(), ErrorCategory::Configuration);
}

#[test]
fn synchronized_audio_uses_all_six_calls_without_losing_aggregate_capture_or_clock() {
    let fixture = Fixture::new();
    let request = fixture.request(Mode::ValidAudio);
    let before = fixture.inventory();
    let report = inspect(&request, &CancellationToken::default()).unwrap();
    assert_eq!((report.cost.tool_invocations, report.cost.media_probe_calls), (6, 5));
    assert_eq!((report.frame_rate_numerator, report.frame_rate_denominator), (24000, 1001));
    assert!(report.cost.captured_bytes <= request.limits.maximum_capture_bytes);
    assert_eq!(report.temporal_inspection.selected.as_ref().unwrap().audio, Some(8));
    let audio = report.temporal_inspection.timeline(8).unwrap();
    assert_eq!(audio.frames.len(), 4);
    assert_eq!(audio.source_time.as_ref().unwrap().end,
               aniflow::temporal::RationalTime::new(8008, 48000).unwrap());
    assert_eq!(fixture.inventory(), before);
    assert!(!report.processing_authorized);
}
