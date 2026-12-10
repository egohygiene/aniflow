use super::*;

#[test]
fn declaration_validation_is_bounded_and_requires_no_files() {
    let mut limits = Limits::default();
    limits.maximum_source_bytes = 0;
    assert!(limits.validate().is_err());
    limits = Limits::default(); limits.maximum_capture_bytes = 8191;
    assert!(limits.validate().is_err());
    limits = Limits::default(); limits.maximum_video_frames = 100_001;
    assert!(limits.validate().is_err());
    limits = Limits::default(); limits.maximum_observations = 1_000_001;
    assert!(limits.validate().is_err());
    limits = Limits::default(); limits.timeout_milliseconds = 21_600_001;
    assert!(limits.validate().is_err());
}

#[test]
fn fixed_arguments_close_demuxer_protocol_alias_and_decoder_pixel_policy() {
    let args = probe_arguments(Path::new("/private/synthetic source.mp4"), Some(7), &["-show_frames"], 2048);
    let values = args.iter().map(|s| s.to_str().unwrap()).collect::<Vec<_>>();
    for pair in [
        ["-protocol_whitelist", "file"], ["-f", "mov"],
        ["-enable_drefs", "0"], ["-use_absolute_path", "0"],
        ["-threads", "1"], ["-max_pixels", "2048"],
        ["-select_streams", "7"],
    ] {
        assert!(values.windows(2).any(|window| window == pair));
    }
    assert_eq!(&values[values.len() - 2..], ["-i", "/private/synthetic source.mp4"]);
    assert!(!values.contains(&"-report"));
    assert!(!values.contains(&"-o"));
    let inventory = probe_arguments(Path::new("/private/source.mp4"), None, &["-show_streams"], 2048);
    assert!(inventory.iter().any(|a| a == "-nofind_stream_info"));
}

#[test]
fn row_limit_is_applied_before_temporal_materialization() {
    let value = serde_json::json!({"frames": [{}, {}, {}]});
    assert!(rows(&value, "frames", 2).is_err());
    assert!(rows(&value, "frames", 3).is_ok());
    assert!(rows(&serde_json::json!({"frames": null}), "frames", 3).is_err());
}

#[test]
fn cancellation_is_checked_before_any_source_or_tool_observation() {
    let token = CancellationToken::default();
    token.cancel();
    let budget = Budget {
        started: Instant::now(), deadline: Duration::from_secs(1),
        maximum_capture_bytes: 8192, captured_bytes: 0, invocations: 0, maximum_invocations: 6,
    };
    assert_eq!(budget.check(&token).unwrap_err().category(), ErrorCategory::Execution);
}

#[test]
fn controlled_hash_can_stop_between_bounded_reads_without_mutating_source() {
    use std::cell::Cell;
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("source");
    let bytes = vec![42_u8; 262_144];
    std::fs::write(&path, &bytes).unwrap();
    let calls = Cell::new(0_usize);
    let error = hash_regular_controlled(&path, 1_000_000, &|| {
        calls.set(calls.get() + 1);
        calls.get() >= 5
    }).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Interrupted);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn contradictory_selection_is_rejected_without_a_fake_probe() {
    let mut selection = StreamSelection::default();
    selection.no_audio = true; selection.audio_stream = Some(1);
    assert!(validate_selection_intent(&selection).is_err());
    selection = StreamSelection::default();
    selection.discard_streams = vec![1, 1];
    assert!(validate_selection_intent(&selection).is_err());
    selection = StreamSelection::default();
    selection.video_stream = Some(7); selection.discard_streams = vec![7];
    assert!(validate_selection_intent(&selection).is_err());
    selection = StreamSelection::default();
    selection.video_stream = Some(7); selection.audio_stream = Some(7);
    assert!(validate_selection_intent(&selection).is_err());
    selection = StreamSelection::default();
    selection.discard_streams = vec![7];
    assert!(validate_selection_intent(&selection).is_ok());
}
