//! Pure declared legacy carriers for a private dispatch regression.
//! These values do not establish font inspection, native media or human review.
//! Authored only; compiler and tests remain NOT RUN.
use super::*;
use serde_json::json;

fn request() -> Request {
    serde_json::from_value(json!({
        "schema":REQUEST_SCHEMA,
        "source_run_directory":"/synthetic/accepted",
        "artifact_id":"lossless_master",
        "provider_executable":"/synthetic/aniflow",
        "configuration":{
            "schema":"aniflow.creator-text-configuration/v1",
            "tools":{
                "schema":"aniflow.video-assembly-configuration/v1",
                "ffmpeg":{"executable":"/synthetic/ffmpeg","version":"8.0.1","sha256":"a".repeat(64)},
                "ffprobe":{"executable":"/synthetic/ffprobe","version":"8.0.1","sha256":"b".repeat(64)},
                "delivery_crf":18,"preset":"medium",
                "delivery_metadata":{"schema":"aniflow.delivery-metadata-policy/v1","mode":"preserve","approved":{}}
            },
            "text":{"text":"Incompris","font":{"file":"/synthetic/font.ttf","sha256":"c".repeat(64)}}
        }
    })).unwrap()
}
fn master() -> FinalVideoArtifact {
    serde_json::from_value(json!({
        "artifact_id":"lossless_master","variant":"clean_archival_master",
        "locator":"/synthetic/accepted/master.mp4","sha256":"d".repeat(64),"byte_count":4096,
        "width":1920,"height":1080,"frame_count":24,
        "frame_rate":{"numerator":24,"denominator":1},
        "video_interval":{"start":{"numerator":0,"denominator":1},"end":{"numerator":1,"denominator":1}},
        "video_duration":{"numerator":1,"denominator":1},
        "video_codec":"ffv1","pixel_format":"bgr0","color_primaries":"bt709","color_transfer":"bt709",
        "color_matrix":"gbr","color_range":"pc","sample_aspect_ratio":"1/1","orientation_degrees":0,
        "audio":null,"metadata":null,"producer_lock_sha256":"e".repeat(64),
        "stage_invocation_sha256":"f".repeat(64),"stage_checkpoint_sha256":"a".repeat(64),
        "private_report_sha256":"b".repeat(64)
    })).unwrap()
}


fn declared_operation() -> Operation {
    let request = request();
    let artifact = master();
    let program = "drawtext=fontfile=watermark-font.ttf:textfile=watermark.txt:expansion=none:fontsize=76:fontcolor=0xffffff@0.4500:x=w-text_w-38:y=h-text_h-38:box=0:boxcolor=0x000000@0.0000:boxborderw=0:borderw=0:bordercolor=0x000000";
    let mut payload = text::TextPayload {
        settings: request.configuration.text.clone(),
        width: artifact.width,
        height: artifact.height,
        font_byte_count: 64,
        text_byte_count: 9,
        text_sha256: local::hash(b"Incompris"),
        font_facts: text::FontFacts {
            units_per_em: 1000,
            maximum_advance_units: 600,
            bounding_width_units: 1000,
            bounding_height_units: 1000,
            mapped_characters: 9,
            cmap_format: 12,
        },
        font_size_pixels: 76,
        margin_x_pixels: 38,
        margin_y_pixels: 38,
        planning_text_width_pixels: 487,
        planning_text_height_pixels: 76,
        filter_program_sha256: local::hash(program.as_bytes()),
        filter_sha256: String::new(),
    };
    payload.filter_sha256 = canonical_sha256(&(
        "aniflow.creator-text-filter/v1",
        &payload.filter_program_sha256,
        &payload.settings.font.sha256,
        payload.font_byte_count,
        &payload.text_sha256,
        payload.text_byte_count,
        payload.width,
        payload.height,
    )).unwrap();
    let binding = text::TextBinding {
        schema: text::BINDING_SCHEMA.into(),
        binding_sha256: canonical_sha256(&(text::BINDING_SCHEMA, &payload)).unwrap(),
        payload,
    };
    binding.validate().unwrap();
    let source = FinalVideoHandoff {
        schema: crate::final_video::FINAL_VIDEO_HANDOFF_V1.into(),
        completion_id: "1".repeat(64),
        plan_sha256: "2".repeat(64),
        run_manifest_sha256: "3".repeat(64),
        delivery_acceptance_sha256: "4".repeat(64),
        source_lineage: Vec::new(),
        artifacts: vec![artifact.clone()],
        creative_approval: "not_performed".into(),
        publication_authority: "none".into(),
        proof_state: "not_asserted".into(),
    };
    let payload = IntentPayload {
        request,
        source,
        geometry: intent::geometry(&artifact).unwrap(),
        artifact,
        text: binding,
    };
    Operation {
        schema: OPERATION_SCHEMA.into(),
        intent: Intent {
            schema: INTENT_SCHEMA.into(),
            intent_sha256: canonical_sha256(&payload).unwrap(),
            payload,
            drawtext_capability: "not_probed_by_read_only_intent".into(),
            creative_review: "awaiting; cmap/metrics are not shaping or visual approval".into(),
            publication_authority: "none".into(),
        },
    }
}

#[test]
fn private_text_selection_preserves_the_legacy_wire_configuration_and_manifest() {
    let operation = declared_operation();
    operation.validate().unwrap();
    let selected = NativeOperation::Text(operation.clone());
    let wire = serde_json::to_value(&operation).unwrap();
    assert_eq!(selected.value().unwrap(), wire);
    assert_eq!(canonical_json_bytes(&selected.value().unwrap()).unwrap(),
        canonical_json_bytes(&operation).unwrap());
    assert_eq!(NativeOperation::from_value(&wire).unwrap(), selected);
    assert_eq!(selected.configuration().unwrap(), operation.configuration().unwrap());
    assert_eq!(selected.manifest().unwrap(), operation.manifest().unwrap());
    assert_eq!(selected.selection(), operation.selection());
    assert_eq!(selected.output_limit(), operation.output_limit());
    assert_eq!(selected.working_bytes().unwrap(), operation.working_bytes().unwrap());
    assert!(!selected.is_image());
    assert_eq!(selected.configuration().unwrap().configuration_schema.id, OPERATION_SCHEMA);
}

#[test]
fn private_text_profile_keeps_original_asset_ports_and_four_percent_style() {
    let operation = declared_operation();
    let selected = NativeOperation::Text(operation.clone());
    let profile = selected.profile();
    assert_eq!(profile.pipeline, "creator-text-watermark");
    assert_eq!(profile.stage, "creator_text");
    assert_eq!(profile.provider, PROVIDER_ID);
    assert_eq!(profile.capability, CAPABILITY_ID);
    assert_eq!(profile.registration_label, "aniflow-creator-text-v1");
    assert_eq!((profile.asset_id, profile.asset_port, profile.asset_type),
        ("creator_font", "font", "application/octet-stream"));
    assert_eq!(profile.evidence_type, "application/vnd.aniflow.creator-text-report+json");
    let asset = selected.asset();
    assert_eq!(asset.path, operation.intent.payload.request.configuration.text.font.file.as_path());
    assert_eq!(asset.sha256, operation.intent.payload.request.configuration.text.font.sha256.as_str());
    assert_eq!((asset.bytes, asset.maximum), (64, text::MAXIMUM_FONT_BYTES));
    assert_eq!(selected.filter_sha256(), operation.intent.payload.text.filter_sha256());
    assert_eq!(operation.intent.payload.request.configuration.text.style.size_width_basis_points, 400);
    assert_eq!(text::filter(&operation.intent.payload.text).unwrap(),
        "drawtext=fontfile=watermark-font.ttf:textfile=watermark.txt:expansion=none:fontsize=76:fontcolor=0xffffff@0.4500:x=w-text_w-38:y=h-text_h-38:box=0:boxcolor=0x000000@0.0000:boxborderw=0:borderw=0:bordercolor=0x000000");
    assert!(!serde_json::to_string(&operation).unwrap().contains("creator-logo"));
}
