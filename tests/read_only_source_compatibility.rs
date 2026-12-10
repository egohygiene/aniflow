//! Authored synthetic FFprobe protocols; not executed/native media qualification.
#![cfg(unix)]
#[path = "support/read_only_source_fixture.rs"]
mod source_fixture;
use source_fixture::{Fixture, Mode};
use aniflow::temporal::read_only::{self, compatibility::{self, State}};
use aniflow::{CancellationToken, ErrorCategory};

#[test]
fn full_profile_observation_uses_native_coded_geometry_and_preserves_originals() {
    let fixture = Fixture::new();
    let request = fixture.request(Mode::Valid);
    let before = fixture.inventory();
    let report = compatibility::observe(&request, &CancellationToken::default()).unwrap();
    assert_eq!(report.state, State::ProfileObserved);
    assert!(report.coded_geometry_checked);
    assert!(!report.selected_audio_packet_profile_checked);
    assert!(!report.conversion_performed && !report.processing_authorized && !report.native_qualified);
    assert_eq!(report.observation.as_ref().unwrap().cost.tool_invocations, 5);
    assert_eq!(before, fixture.inventory());
}

#[test]
fn hdr_alpha_rotation_audio_and_vfr_refusals_keep_the_native_reason() {
    for mode in [Mode::Hdr, Mode::Alpha, Mode::Rotation, Mode::UnsupportedAudio, Mode::VariableClock] {
        let fixture = Fixture::new();
        let request = fixture.request(mode);
        let before = fixture.inventory();
        let report = compatibility::observe(&request, &CancellationToken::default()).unwrap();
        assert_eq!(report.state, State::Refused, "{mode:?}");
        assert!(report.observation.is_none());
        assert_eq!(report.diagnostics.len(), 1);
        assert!(!report.diagnostics[0].detail.is_empty());
        assert!(!report.coded_geometry_checked && !report.conversion_performed);
        assert_eq!(before, fixture.inventory());
    }
}

#[test]
fn legacy_observation_does_not_silently_add_the_coded_probe() {
    let fixture = Fixture::new();
    let report = read_only::inspect(&fixture.request(Mode::Valid), &CancellationToken::default()).unwrap();
    assert_eq!(report.cost.tool_invocations, 4);
}

#[test]
fn cancellation_and_wrong_tool_identity_remain_errors() {
    let fixture = Fixture::new();
    let request = fixture.request(Mode::Valid);
    let token = CancellationToken::default(); token.cancel();
    assert_eq!(compatibility::observe(&request, &token).unwrap_err().category(), ErrorCategory::Execution);
    let wrong = fixture.request(Mode::BadVersion);
    assert_eq!(compatibility::observe(&wrong, &CancellationToken::default()).unwrap_err().category(), ErrorCategory::State);
}
