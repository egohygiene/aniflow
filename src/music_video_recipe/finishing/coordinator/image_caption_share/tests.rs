//! Synthetic request/identity controls only, never native or human acceptance.
use super::*;
fn request()->(tempfile::TempDir,tempfile::TempDir,Request){
    let (fonts,images,operation)=share::image_captioned::tests::operation();
    let p=&operation.intent.payload;let selected=p.request.captions.as_ref().unwrap();
    let mut result:Request=serde_json::from_slice(include_bytes!("../../../../../docs/contracts/examples/finishing-coordinator-request-v9.example.json")).unwrap();
    result.project.video_run_directory=p.request.source_run_directory.clone();
    result.project.master_artifact_id=p.request.artifact_id.clone();
    result.project.delivery=p.request.configuration.tools.clone();
    result.project.captions=Some(crate::music_video_recipe::finishing::FinishingCaptions {
        lyrics_run_directory:selected.request.lyrics_run_directory.clone(),
        lyrics_delivery_directory:selected.request.lyrics_delivery_directory.clone(),
        configuration:selected.request.configuration.clone(),
    });
    result.project.watermark_owner_configuration_sha256=Some(canonical_sha256(p.request.creator_image.as_ref().unwrap()).unwrap());
    result.project.share=Some(variants::ShareSelection {owner_configuration_sha256:canonical_sha256(&p.request.configuration).unwrap(),
        exclusive_maximum_bytes:p.request.configuration.policy.exclusive_maximum_bytes});
    result.share=Some(p.request.configuration.clone());result.creator_image=p.request.creator_image.clone();
    result.provider_executable=p.request.provider_executable.clone();
    result.caption_review=Some(CaptionReviewSelection {preview_run_directory:selected.preview_run_directory.clone(),
        declaration:selected.declaration.clone()});
    result.validate().unwrap();(fonts,images,result)
}
#[test]
fn each_explicit_variant_reuses_its_existing_native_owner() {
    let (_fonts,_images,request)=request();
    for selection in &request.project.variants {
        let native=owner(&request,selection).unwrap();
        match (selection.role,native) {
            (VariantRole::WatermarkedCaptionedShare,OwnerRequest::Share {request})=>assert_eq!(request.schema,share::REQUEST_SCHEMA_V4),
            (VariantRole::WatermarkedShare,OwnerRequest::Share {request})=>assert_eq!(request.schema,share::REQUEST_SCHEMA_V3),
            (VariantRole::CleanShare,OwnerRequest::Share {request})=>assert_eq!(request.schema,share::REQUEST_SCHEMA),
            (VariantRole::WatermarkedCaptioned,OwnerRequest::Caption {request})=>assert_eq!(request.request.schema,crate::subtitle_delivery::PNG_REQUEST_SCHEMA),
            (VariantRole::Watermarked,OwnerRequest::CreatorImage {..})=>{},
            _=>panic!("unexpected compositor owner"),
        }
    }
}
#[test]
fn independent_clean_share_request_does_not_inherit_caption_style_or_preview() {
    let (_fonts,_images,request)=request();
    let selection=request.project.variants.iter().find(|v|v.role==VariantRole::CleanShare).unwrap();
    let before=canonical_json_bytes(&owner(&request,selection).unwrap()).unwrap();
    let mut changed=request.clone();changed.project.captions.as_mut().unwrap().configuration.style.font_size+=1;
    assert_eq!(before,canonical_json_bytes(&owner(&changed,selection).unwrap()).unwrap());
    // This compares owner request bytes only. The changed compositor still
    // needs its own actual preview/review before any native plan can run.
}
#[test]
fn legacy_versions_plain_caption_family_missing_review_and_oversize_caps_refuse() {
    let (_fonts,_images,request)=request();
    for case in 0..5 {
        let mut changed=request.clone();
        match case {
            0=>changed.schema=REQUEST_SCHEMA_V8.into(),
            1=>changed.project.variants[0].role=VariantRole::CaptionedShare,
            2=>changed.caption_review=None,
            3=>changed.caption_review.as_mut().unwrap().declaration.decision=crate::music_video_recipe::manual::ReviewDecision::Reject,
            _=>changed.share.as_mut().unwrap().policy.exclusive_maximum_bytes=105_000_001,
        }
        assert!(changed.validate().is_err(),"case {case}");
    }
}
#[test]
fn closed_v9_request_roundtrips_without_widening_v7_or_v8_shapes() {
    let (_fonts,_images,request)=request();
    let bytes=canonical_json_bytes(&request).unwrap();
    assert_eq!(Request::from_json_slice(&bytes).unwrap(),request);
    for schema in [REQUEST_SCHEMA_V7,REQUEST_SCHEMA_V8] {
        let mut changed=serde_json::to_value(&request).unwrap();changed["schema"]=schema.into();
        assert!(Request::from_json_slice(&canonical_json_bytes(&changed).unwrap()).is_err());
    }
}
