//! Authored controls only, NOT RUN; no accepted workspace or native evidence is fabricated.
use super::*;
use serde_json::json;

fn request() -> Request {
    Request::from_json_slice(include_bytes!("../../docs/contracts/examples/source-video-import-request-v1.example.json")).unwrap()
}
#[test]
fn source_request_is_closed_and_audio_is_an_explicit_string() {
    let value=serde_json::to_value(request()).unwrap();
    for pointer in ["/configuration","/configuration/tools","/configuration/tools/ffmpeg",
        "/configuration/tools/ffprobe","/configuration/tools/delivery_metadata",
        "/configuration/tools/delivery_metadata/approved"] {
        let mut bad=value.clone();
        *bad.pointer_mut(pointer).unwrap()=json!([]);
        assert!(Request::from_json_slice(&canonical_json_bytes(&bad).unwrap()).is_err(),"{pointer}");
    }
    for audio in [json!(null),json!({"aac_stream1":null}),json!("automatic"),json!("transcode")] {
        let mut bad=value.clone();bad["configuration"]["audio"]=audio;
        assert!(Request::from_json_slice(&canonical_json_bytes(&bad).unwrap()).is_err());
    }
    let mut bad=value.clone();bad["configuration"]["filter"]=json!("arbitrary");
    assert!(Request::from_json_slice(&canonical_json_bytes(&bad).unwrap()).is_err());
    assert_eq!(Request::from_json_slice(&canonical_json_bytes(&request()).unwrap()).unwrap(),request());
}
#[test]
fn imported_master_requires_all_decoded_frame_identities_not_just_count() {
    let mut frames=FrameIdentity { schema:"aniflow.imported-master-frame-identity/v1".into(),frame_count:2,
        source_decoded_rgb8_sha256:"a".repeat(64),master_decoded_rgb8_sha256:"a".repeat(64) };
    frames.validate(2).unwrap();
    assert!(frames.validate(1).is_err());
    frames.master_decoded_rgb8_sha256="b".repeat(64);
    assert!(frames.validate(2).is_err());
    frames.master_decoded_rgb8_sha256="a".repeat(64);frames.frame_count=0;
    assert!(frames.validate(0).is_err());
}
#[test]
fn source_change_refuses_current_intent_without_reusing_old_identity() {
    let temp=tempfile::tempdir().unwrap();
    let source=temp.path().join("source.mp4");
    std::fs::write(&source,b"synthetic original only; not a media fixture").unwrap();
    let mut r=request();r.source_video=source;
    let original=std::fs::read(&r.source_video).unwrap();
    let token=CancellationToken::default();
    let selected=intent(&r,&token).unwrap();
    recheck(&selected,&token).unwrap();
    assert_eq!(std::fs::read(&r.source_video).unwrap(),original);
    std::fs::write(&r.source_video,b"changed source").unwrap();
    assert!(recheck(&selected,&token).is_err());
}
#[test]
fn operation_pin_and_finite_working_bound_are_required() {
    let payload=IntentPayload {request:request(),source_sha256:"a".repeat(64),source_bytes:1024};
    let mut op=Operation {schema:OPERATION_SCHEMA.into(),intent:Intent {schema:INTENT_SCHEMA.into(),
        intent_sha256:canonical_sha256(&payload).unwrap(),payload}};
    op.validate().unwrap();op.working_bytes().unwrap();
    assert_eq!(op.selection().audio_stream,Some(1));
    op.intent.payload.source_bytes+=1;
    assert!(op.validate().is_err());
}
