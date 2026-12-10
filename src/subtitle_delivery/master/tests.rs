//! Synthetic declared-profile controls only, never accepted media or review.
use super::*;
use crate::subtitle_delivery::{CaptionFont, CaptionMode, CaptionStyle};
use serde_json::json;
fn request() -> CaptionRequest {
    let tools = crate::destination::video::share::tests::operation().intent.payload.request.configuration.tools;
    CaptionRequest { creator_image:None,
        creator_text: None,
        schema: MASTER_REQUEST_SCHEMA.into(), video_run_directory: "/synthetic/master".into(),
        artifact_id: "lossless_master".into(), lyrics_run_directory: "/synthetic/lyrics".into(),
        lyrics_delivery_directory: "/synthetic/srt".into(),
        configuration: CaptionConfiguration {
            schema: MASTER_CONFIGURATION_SCHEMA.into(), mode: CaptionMode::BurnIn, settings: tools,
            font: CaptionFont { file: "/synthetic/font's Ω.ttf".into(), sha256: "c".repeat(64) },
            style: CaptionStyle { font_size: 8, bottom_margin: 4, foreground: "ffffff".into(),
                box_color: "000000".into(), box_opacity: 180 },
            preview_cue_indices: vec![],
        },
    }
}
fn source() -> FinalVideoArtifact {
    crate::destination::video::share::tests::operation().intent.payload.artifact
}
#[test]
fn source_profile_is_explicit_master_rgb_burn_in_with_no_lossy_parent_fallback() {
    let selected = request();
    selected.validate().unwrap();
    check_master_source(&source(), &selected.configuration).unwrap();
    for case in 0..6 {
        let mut changed = source();
        match case {
            0 => changed.variant = FinalVideoVariant::DestinationCopy,
            1 => changed.video_codec = "h264".into(),
            2 => changed.color_range = "tv".into(),
            3 => changed.pixel_format = "yuv420p".into(),
            4 => changed.width = 1919,
            _ => changed.orientation_degrees = 90,
        }
        assert!(check_master_source(&changed, &selected.configuration).is_err());
    }
}
#[test]
fn legacy_and_master_versions_cannot_be_silently_mixed_or_soft_muxed() {
    let selected = request();
    for case in 0..5 {
        let mut changed = selected.clone();
        match case {
            0 => changed.schema = "aniflow.caption-request/v1".into(),
            1 => changed.configuration.schema = "aniflow.caption-configuration/v1".into(),
            2 => changed.configuration.mode = CaptionMode::SoftMux,
            3 => changed.configuration.settings.delivery_metadata = None,
            _ => changed.configuration.preview_cue_indices = vec![64],
        }
        assert!(changed.validate().is_err());
    }
    let mut legacy = selected;
    legacy.schema = "aniflow.caption-request/v1".into();
    legacy.configuration.schema = "aniflow.caption-configuration/v1".into();
    legacy.configuration.settings.delivery_metadata = None;
    legacy.validate().unwrap();
    let value = serde_json::to_value(&legacy).unwrap();
    assert_eq!(value["schema"], "aniflow.caption-request/v1");
    assert_eq!(value["configuration"]["schema"], "aniflow.caption-configuration/v1");
    assert!(value.get("metadata").is_none());
}
#[test]
fn master_json_refuses_positional_records_object_modes_duplicate_fields_and_private_echoes() {
    let value = serde_json::to_value(request()).unwrap();
    CaptionRequest::from_json_slice(&serde_json::to_vec(&value).unwrap()).unwrap();
    for path in ["/configuration", "/configuration/settings", "/configuration/style", "/configuration/font"] {
        let mut bad = value.clone();
        *bad.pointer_mut(path).unwrap() = json!([]);
        assert!(CaptionRequest::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    for path in ["/configuration/mode", "/configuration/settings/delivery_metadata/mode"] {
        let mut bad = value.clone();
        *bad.pointer_mut(path).unwrap() = json!({"preserve":null});
        assert!(CaptionRequest::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    let mut bad = value;
    bad["configuration"]["style"]["font_size"] = json!("private-caption-value-canary");
    let error = CaptionRequest::from_json_slice(&serde_json::to_vec(&bad).unwrap()).unwrap_err();
    assert!(!error.to_string().contains("private-caption-value-canary"));
    let duplicate = serde_json::to_string(&request()).unwrap()
        .replacen("\"schema\":", "\"schema\":\"wrong\",\"schema\":", 1);
    assert!(CaptionRequest::from_json_slice(duplicate.as_bytes()).is_err());
}
#[test]
fn master_paths_refuse_controls_and_raw_dot_components_without_reading_assets() {
    for path in ["relative", "/synthetic/../master", "/synthetic/./master", "/synthetic/\nmaster"] {
        let mut selected = request();
        selected.video_run_directory = path.into();
        assert!(selected.validate().is_err());
    }
}
#[test]
fn selected_caption_program_reuses_delivery_conversion_and_keeps_authored_words_outside_grammar() {
    let selected = request();
    let source = source();
    let cues = vec![CaptionCue {
        id: "cue".into(), text: "literal é : '%\\\\ words".into(), first_frame: 3, end_frame: 9,
    }];
    let program = crate::video_assembly::media::captions::master_filter_parameters(
        &source, &cues, &selected.configuration.style).unwrap();
    assert!(program.starts_with("scale="));
    assert!(program.contains("out_range=limited"));
    assert!(program.contains("format=yuv420p") || program.contains("format=pix_fmts=yuv420p"));
    assert!(program.contains("textfile=cue-0000.txt:expansion=none"));
    assert!(program.contains("gte(n\\,3)*lt(n\\,9)"));
    assert!(!program.contains(&cues[0].text));
    assert!(!program.contains(selected.configuration.font.file.to_str().unwrap()));
}
#[test]
fn cancellation_precedes_master_renderer_or_source_observation() {
    let token = crate::CancellationToken::default();
    token.cancel();
    let selected = CaptionRunRequest { request: request(), provider_executable: "/nonexistent/renderer".into() };
    assert_eq!(preview_plan(&selected, &token).unwrap_err().category(), crate::ErrorCategory::Execution);
}
#[test]
fn loose_master_report_never_becomes_native_caption_acceptance_or_creates_output() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let path = root.join("private.json");
    std::fs::write(&path, br#"{"schema":"aniflow.caption-master-delivery-report/v1"}"#).unwrap();
    assert!(master_delivery_report(&root, &crate::CancellationToken::default()).is_err());
    assert!(observe_delivery(&root, &crate::CancellationToken::default()).is_err());
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
    assert_eq!(std::fs::read(path).unwrap(), br#"{"schema":"aniflow.caption-master-delivery-report/v1"}"#);
}

#[test]
fn legacy_finishing_container_keeps_its_original_caption_configuration_gate() {
    let selected = request();
    let finishing = crate::music_video_recipe::finishing::FinishingRequest {
        schema: "aniflow.finishing-request/v1".into(),
        video_run_directory: selected.video_run_directory,
        artifact_id: selected.artifact_id, provider_executable: "/synthetic/renderer".into(),
        captions: Some(crate::music_video_recipe::finishing::FinishingCaptions {
            lyrics_run_directory: selected.lyrics_run_directory,
            lyrics_delivery_directory: selected.lyrics_delivery_directory,
            configuration: selected.configuration,
        }), metadata: None,
    };
    assert!(finishing.validate().is_err());
}
