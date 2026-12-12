//! Synthetic contracts/arguments only; no native preview, approval or encoding.
use super::*;
use crate::subtitle_delivery as caption;

pub(crate) fn operation() -> (tempfile::TempDir, tempfile::TempDir, ShareOperation) {
    let (fonts, mut op) = super::super::captioned::tests::operation(false);
    let (images, image_op) = super::super::image::tests::operation();
    let payload = &mut op.intent.payload;
    payload.artifact.color_matrix = "gbr".into();
    payload.artifact.color_range = "pc".into();
    payload.source.artifacts = vec![payload.artifact.clone()];
    let mut selected = image_op.intent.payload.request.creator_image.unwrap();
    selected.tools = payload.request.configuration.tools.clone();
    selected.image.style.position = crate::creator_watermark::text::Position::TopRight;
    payload.request.schema = REQUEST_SCHEMA_V4.into();
    payload.request.creator_image = Some(selected.clone());
    let captions = payload.captions.as_mut().unwrap();
    captions.source.artifact = payload.artifact.clone();
    captions.schema = caption::PNG_OPERATION_SCHEMA.into();
    captions.request.schema = caption::PNG_REQUEST_SCHEMA.into();
    captions.request.creator_image = Some(selected);
    captions.creator_image = caption::image::capture(&captions.request,
        &captions.source.artifact, &captions.cues, &CancellationToken::default()).unwrap();
    let context = captions.context().unwrap();
    captions.preview.as_mut().unwrap().context_sha256 = context.clone();
    captions.declaration.as_mut().unwrap().context_sha256 = context;
    let selection = payload.request.captions.as_mut().unwrap();
    selection.request = captions.request.clone();
    selection.declaration = captions.declaration.clone().unwrap();
    payload.creator_image = image::capture(&payload.request, &payload.artifact, &CancellationToken::default()).unwrap();
    payload.filter_identity_sha256 = intent::filter_identity(payload).unwrap();
    op.schema = OPERATION_SCHEMA_V4.into();
    op.intent.schema = INTENT_SCHEMA_V4.into();
    op.intent.intent_sha256 = canonical_sha256(&op.intent.payload).unwrap();
    op.validate().unwrap();
    (fonts, images, op)
}
#[test]
fn current_combined_preview_and_one_identical_png_are_mandatory() {
    let (_fonts, _images, op) = operation();
    for case in 0..6 {
        let mut request = op.intent.payload.request.clone();
        match case {
            0 => request.captions = None,
            1 => request.creator_image = None,
            2 => request.captions.as_mut().unwrap().request.schema = caption::MASTER_REQUEST_SCHEMA.into(),
            3 => request.captions.as_mut().unwrap().declaration.decision = crate::music_video_recipe::manual::ReviewDecision::Reject,
            4 => request.creator_image.as_mut().unwrap().image.style.opacity_basis_points = 5000,
            _ => request.configuration.policy.exclusive_maximum_bytes = 105_000_001,
        }
        assert!(request.validate().is_err(), "case {case}");
    }
}
#[test]
fn exact_wire_version_never_widens_legacy_profiles_or_admits_null_extensions() {
    let (_fonts, _images, op) = operation();
    let bytes = canonical_json_bytes(&op.intent.payload.request).unwrap();
    assert_eq!(ShareRequest::from_json_slice(&bytes).unwrap(), op.intent.payload.request);
    for version in [REQUEST_SCHEMA, REQUEST_SCHEMA_V2, REQUEST_SCHEMA_V3] {
        let mut raw = serde_json::to_value(&op.intent.payload.request).unwrap();
        raw["schema"] = version.into();
        assert!(ShareRequest::from_json_slice(&canonical_json_bytes(&raw).unwrap()).is_err());
    }
    for key in ["captions", "creator_image"] {
        let mut raw = serde_json::to_value(&op.intent.payload.request).unwrap();
        raw[key] = serde_json::Value::Null;
        assert!(ShareRequest::from_json_slice(&canonical_json_bytes(&raw).unwrap()).is_err());
    }
}
#[test]
fn program_changes_only_the_fixed_logo_input_and_binds_the_review() {
    let (_fonts, _images, op) = operation();
    let p = &op.intent.payload;
    let native = crate::video_assembly::media::captions::selected_filter(p.captions.as_ref().unwrap()).unwrap();
    assert_eq!(filter(p).unwrap(), native.replacen("[2:v:0]", "[1:v:0]", 1));
    assert!(filter(p).unwrap().ends_with("[caption_image]"));
    assert!(filter(p).unwrap().contains("textfile=cue-0000.txt:expansion=none"));
    let mut changed = p.clone();
    changed.captions.as_mut().unwrap().preview.as_mut().unwrap().subject_sha256 = "e".repeat(64);
    assert_ne!(intent::filter_identity(&changed).unwrap(), p.filter_identity_sha256);
    assert_eq!(captioned::inputs(&op).len(), 3);
    assert_eq!(captioned::assets(&op).len(), 4);
    assert_eq!(op.output_limit(), 104_999_999);
    assert!(!is_under_cap(&p.request.configuration.policy, 105_000_000));
}
#[test]
fn exact_logo_and_cue_snapshots_keep_existing_tamper_and_freshness_refusals() {
    let (_fonts, _images, op) = operation();
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path().canonicalize().unwrap();
    captioned::materialize(&op, &root, &CancellationToken::default(), 0).unwrap();
    captioned::verify_materialized(&op, &root, &CancellationToken::default()).unwrap();
    std::fs::write(root.join("cue-0000.txt"), b"stale").unwrap();
    assert!(captioned::verify_materialized(&op, &root, &CancellationToken::default()).is_err());
    let mut changed = op.clone();
    changed.intent.payload.creator_image.as_mut().unwrap().payload.settings.style.opacity_basis_points = 5000;
    changed.intent.intent_sha256 = canonical_sha256(&changed.intent.payload).unwrap();
    assert!(changed.validate().is_err());
}
