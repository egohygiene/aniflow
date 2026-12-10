//! Authored synthetic controls only; no native decode/encoding or real media.
use super::*;
pub(crate) fn operation()->(tempfile::TempDir,ShareOperation) {
    let (temporary,selected)=logo::tests::selected();
    let mut op=crate::destination::video::share::tests::operation();
    let p=&mut op.intent.payload;
    p.artifact.width=1920;p.artifact.height=1080;p.artifact.color_matrix="gbr".into();p.artifact.color_range="pc".into();
    p.source.artifacts=vec![p.artifact.clone()];
    p.geometry=crate::destination::video::resolve_geometry(1920,1080,
        &crate::destination::video::GeometryRule::ExactAspect {width:1920,height:1080},false).unwrap();
    p.request.schema=REQUEST_SCHEMA_V3.into();p.request.configuration.tools.delivery_crf=18;
    p.request.creator_image=Some(logo::Configuration {schema:"aniflow.creator-image-configuration/v1".into(),
        tools:p.request.configuration.tools.clone(),image:selected});
    p.creator_image=capture(&p.request,&p.artifact,&CancellationToken::default()).unwrap();
    p.filter_identity_sha256=intent::filter_identity(p).unwrap();
    op.intent.intent_sha256=canonical_sha256(&op.intent.payload).unwrap();
    op.intent.schema=INTENT_SCHEMA_V3.into();op.schema=OPERATION_SCHEMA_V3.into();
    op.validate().unwrap();(temporary,op)
}
#[test]
fn explicit_v3_wire_keeps_legacy_image_fields_absent_and_rejects_null_extensions() {
    let legacy=crate::destination::video::share::tests::operation();
    let old=serde_json::to_value(&legacy).unwrap();
    assert!(old["intent"]["payload"].get("creator_image").is_none());
    let mut request=serde_json::to_value(&legacy.intent.payload.request).unwrap();
    assert!(request.get("creator_image").is_none());
    request["creator_image"]=serde_json::Value::Null;
    assert!(ShareRequest::from_json_slice(&canonical_json_bytes(&request).unwrap()).is_err());
    let (_temporary,op)=operation();
    let bytes=canonical_json_bytes(&op.intent.payload.request).unwrap();
    assert_eq!(ShareRequest::from_json_slice(&bytes).unwrap(),op.intent.payload.request);
}
#[test]
fn png_share_requires_exact_tools_and_never_adopts_a_text_or_caption_program() {
    let (_temporary,op)=operation();
    for case in 0..4 {
        let mut bad=op.intent.payload.request.clone();
        match case {
            0=>bad.creator_image.as_mut().unwrap().tools.ffmpeg.sha256="e".repeat(64),
            1=>bad.configuration.policy.exclusive_maximum_bytes=105_000_001,
            2=>bad.schema=REQUEST_SCHEMA.into(),
            _=>bad.creator_image=None,
        }
        assert!(bad.validate().is_err());
    }
    let mut wire=serde_json::to_value(&op.intent.payload.request).unwrap();wire["captions"]=serde_json::Value::Null;
    assert!(ShareRequest::from_json_slice(&canonical_json_bytes(&wire).unwrap()).is_err());
}
#[test]
fn both_passes_use_one_fixed_renumbered_logo_program() {
    let (_temporary,op)=operation();
    let b=op.intent.payload.creator_image.as_ref().unwrap();
    let original=logo::filter(b).unwrap();let selected=filter(b).unwrap();
    assert!(original.contains("[2:v:0]")&&selected.contains("[1:v:0]")&&!selected.contains("[2:v:0]"));
    assert_eq!(selected,original.replacen("[2:v:0]","[1:v:0]",1));
    assert!(selected.contains("alpha=straight")&&selected.contains("transferin=iec61966-2-1"));
    assert!(!selected.contains(b.payload.settings.file.to_str().unwrap()));
}
#[test]
fn changed_png_style_and_filter_identity_invalidate_resolved_work() {
    let (_temporary,op)=operation();
    let mut changed=op.clone();changed.intent.payload.request.creator_image.as_mut().unwrap().image.style.opacity_basis_points=5000;
    changed.intent.intent_sha256=canonical_sha256(&changed.intent.payload).unwrap();
    assert!(changed.validate().is_err());
    let mut changed=op;changed.intent.payload.filter_identity_sha256="e".repeat(64);
    changed.intent.intent_sha256=canonical_sha256(&changed.intent.payload).unwrap();
    assert!(changed.validate().is_err());
}
#[test]
fn declared_non_rgb_range_is_refused_before_native_asset_work() {
    let (_temporary,op)=operation();let mut source=op.intent.payload.artifact.clone();source.color_range="tv".into();
    assert!(capture(&op.intent.payload.request,&source,&CancellationToken::default()).is_err());
}
#[test]
fn native_decode_record_requires_exact_complete_rgba_shape_and_png_subject() {
    let (_temporary,op)=operation();let binding=op.intent.payload.creator_image.as_ref().unwrap();
    let p=&binding.payload;
    let record=logo::DecodedImage {source_sha256:p.settings.sha256.clone(),rgba_sha256:"d".repeat(64),
        rgba_byte_count:u64::from(p.settings.width)*u64::from(p.settings.height)*4,
        width:p.settings.width,height:p.settings.height,pixel_format:"rgba".into(),alpha_mode:"straight".into(),
        color_intent:"explicit_srgb_declaration".into()};
    validate_decode(binding,&record).unwrap();
    for case in 0..5 {
        let mut bad=record.clone();match case {0=>bad.source_sha256="e".repeat(64),1=>bad.rgba_byte_count-=1,
            2=>bad.width+=1,3=>bad.pixel_format="rgb24".into(),_=>bad.alpha_mode="premultiplied".into()}
        assert!(validate_decode(binding,&bad).is_err());
    }
}
#[test]
fn png_native_inputs_and_per_attempt_assets_are_finite_and_storage_accounted() {
    let (_temporary,op)=operation();
    let pins=captioned::inputs(&op);assert_eq!(pins.len(),1);
    assert_eq!((pins[0].id,pins[0].port,pins[0].media),("share_creator_logo","creator_logo","image/png"));
    let members=captioned::assets(&op);assert_eq!(members.len(),2);
    assert!(members.iter().any(|(name,bytes)|name=="creator-logo.rgba"&&*bytes==32));
    assert_eq!(captioned::retained_input_bytes(&op).unwrap(),pins[0].bytes);
    assert!(captioned::asset_bytes(&op).unwrap()>pins[0].bytes);
}
#[test]
fn final_cap_is_exclusive_even_when_rendering_program_is_selected() {
    let (_temporary,op)=operation();let policy=&op.intent.payload.request.configuration.policy;
    assert_eq!(op.output_limit(),104_999_999);
    assert!(is_under_cap(policy,104_999_999));assert!(!is_under_cap(policy,105_000_000));
    assert!(!is_under_cap(policy,0));
}
#[test]
fn changed_png_bytes_refuse_recheck_without_adopting_new_identity() {
    let (_temporary,op)=operation();let path=&op.intent.payload.request.creator_image.as_ref().unwrap().image.file;
    let mut bytes=std::fs::read(path).unwrap();bytes.push(0);std::fs::write(path,&bytes).unwrap();
    assert!(recheck(&op,&CancellationToken::default()).is_err());
}
