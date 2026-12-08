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

#[test]
fn named_reference_profile_preserves_explicit_encode_metadata_and_audio_policy() {
    let baseline = request();
    baseline.validate().unwrap();
    assert_eq!(baseline.configuration.text.style.size_width_basis_points,400);
    for kind in 0..3 {
        let mut changed=baseline.clone();
        match kind {
            0=>changed.configuration.tools.delivery_crf=22,
            1=>changed.configuration.tools.preset="slow".into(),
            _=>changed.configuration.tools.delivery_metadata=None,
        }
        assert!(changed.validate().is_err());
    }
}

#[test]
fn request_json_rejects_positional_records_object_enum_and_unknown_modes() {
    let value=serde_json::to_value(request()).unwrap();
    Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).unwrap();
    for kind in 0..7 {
        let mut changed=value.clone();
        match kind {
            0=>changed=json!([]),
            1=>changed["configuration"]=json!([]),
            2=>changed["configuration"]["tools"]=json!([]),
            3=>changed["configuration"]["text"]["font"]=json!([]),
            4=>changed["configuration"]["text"]["style"]["position"]=json!({"bottom_right":null}),
            5=>changed["configuration"]["tools"]["delivery_metadata"]["mode"]=json!({"preserve":null}),
            _=>changed["configuration"]["image"]=json!({"file":"/private/unrequested-image.png"}),
        }
        assert!(Request::from_json_slice(&serde_json::to_vec(&changed).unwrap()).is_err());
    }
}

#[test]
fn malformed_private_values_do_not_echo_into_the_fixed_request_diagnostic() {
    let mut value=serde_json::to_value(request()).unwrap();
    let secret="private-font-or-project-value";
    value["configuration"]["text"]["style"]["position"]=json!(secret);
    let error=Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).unwrap_err();
    assert!(!error.to_string().contains(secret));
    let mut duplicate=serde_json::to_string(&request()).unwrap();
    duplicate=duplicate.replacen("\"schema\":", "\"schema\":\"wrong\",\"schema\":",1);
    assert!(Request::from_json_slice(duplicate.as_bytes()).is_err());
}

#[test]
fn only_the_clean_supported_parent_is_selected_without_scaling_or_audio_fallback() {
    let request=request();
    let source=master();
    intent::check_source(&source,&request.configuration).unwrap();
    let geometry=intent::geometry(&source).unwrap();
    assert_eq!((geometry.width,geometry.height),(source.width,source.height));
    assert_eq!((geometry.scaled_width,geometry.scaled_height),(source.width,source.height));
    assert_eq!((geometry.pad_left,geometry.pad_right,geometry.pad_top,geometry.pad_bottom),(0,0,0,0));
    for kind in 0..5 {
        let mut changed=source.clone();
        match kind {
            0=>changed.variant=crate::final_video::FinalVideoVariant::DestinationCopy,
            1=>changed.video_codec="h264".into(),
            2=>changed.width=1919,
            3=>changed.color_transfer="smpte2084".into(),
            _=>changed.orientation_degrees=90,
        }
        assert!(intent::check_source(&changed,&request.configuration).is_err());
    }
}

#[test]
fn an_arbitrary_file_or_authored_source_directory_is_not_native_acceptance() {
    let temporary=tempfile::tempdir().unwrap();
    let root=temporary.path().canonicalize().unwrap();
    let source=root.join("source");
    std::fs::create_dir(&source).unwrap();
    let original=source.join("original.mp4");
    std::fs::write(&original,b"synthetic unaccepted bytes").unwrap();
    let mut selected=request();
    selected.source_run_directory=source.clone();
    assert!(intent(&selected,&crate::CancellationToken::default()).is_err());
    assert_eq!(std::fs::read(original).unwrap(),b"synthetic unaccepted bytes");
    assert_eq!(std::fs::read_dir(source).unwrap().count(),1);
    assert_eq!(std::fs::read_dir(root).unwrap().count(),1);
}

#[test]
fn cancellation_is_execution_failure_before_source_or_font_inspection() {
    let token=crate::CancellationToken::default();
    token.cancel();
    assert_eq!(intent(&request(),&token).unwrap_err().category(),crate::ErrorCategory::Execution);
}
