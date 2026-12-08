//! Synthetic contract/copy controls; none manufactures native media acceptance.
use super::*;
use serde_json::json;
fn request() -> Request {
    let selected=share::tests::operation().intent.payload;
    let mut tools=selected.request.configuration.tools.clone();
    tools.delivery_crf=18;
    let creator=creator_watermark::Configuration {
        schema:"aniflow.creator-text-configuration/v1".into(), tools:tools.clone(),
        text:creator_watermark::text::TextSettings::incompris(crate::subtitle_delivery::CaptionFont {
            file:"/synthetic/font.ttf".into(),sha256:"c".repeat(64),
        }),
    };
    let mut share=selected.request.configuration;
    share.tools=tools.clone();share.watermark=None;
    let variants=[VariantRole::Watermarked,VariantRole::CleanShare,VariantRole::WatermarkedShare].into_iter()
        .enumerate().map(|(i,role)|VariantSelection {
            id:format!("variant-{i}"),role,required:true,output_path:format!("variant-{i}.mp4").into(),
            destinations:Vec::new(),audio:variants::VariantAudioPolicy::PreserveExact,
        }).collect();
    Request {schema:REQUEST_SCHEMA.into(),provider_executable:"/synthetic/aniflow".into(),
        project:VariantProjectRequest {
            schema:variants::REQUEST_SCHEMA.into(),video_run_directory:"/synthetic/accepted".into(),
            original_source_id:"source_video".into(),master_artifact_id:selected.artifact.artifact_id,
            output_directory:"/synthetic/outputs".into(),delivery:tools,captions:None,
            watermark_owner_configuration_sha256:Some(canonical_sha256(&creator).unwrap()),
            share:Some(variants::ShareSelection {owner_configuration_sha256:canonical_sha256(&share).unwrap(),
                exclusive_maximum_bytes:share.policy.exclusive_maximum_bytes}),variants,
        },creator_text:Some(creator),share:Some(share),caption_review:None}
}
#[test]
fn only_explicit_native_roles_are_supported_and_no_clean_encode_is_invented() {
    let request=request();request.validate().unwrap();
    assert_eq!(request.project.variants.len(),3);
    for role in [VariantRole::Clean,VariantRole::Captioned,VariantRole::WatermarkedCaptioned,
        VariantRole::CaptionedShare,VariantRole::WatermarkedCaptionedShare] {
        let mut unsupported=request.clone();unsupported.project.variants[0].role=role;
        assert!(unsupported.validate().is_err());
    }
}
#[test]
fn marked_share_uses_same_original_master_and_exact_text_without_branded_intermediate() {
    let r=request();
    let text=owner(&r,&r.project.variants[0]).unwrap();
    let clean=owner(&r,&r.project.variants[1]).unwrap();
    let marked=owner(&r,&r.project.variants[2]).unwrap();
    let OwnerRequest::CreatorText{request:text}=text else {panic!()};
    let OwnerRequest::Share{request:clean}=clean else {panic!()};
    let OwnerRequest::Share{request:marked}=marked else {panic!()};
    assert_eq!(text.source_run_directory,marked.source_run_directory);
    assert_eq!(text.artifact_id,marked.artifact_id);
    assert_eq!(marked.configuration.watermark,Some(text.configuration.text));
    assert!(clean.configuration.watermark.is_none());
    assert_eq!(marked.source_run_directory,clean.source_run_directory);
}
#[test]
fn typed_configuration_hash_and_cap_cannot_be_stale_declarations() {
    let r=request();
    for case in 0..4 {
        let mut changed=r.clone();
        match case {
            0=>changed.creator_text.as_mut().unwrap().text.text.push('!'),
            1=>changed.share.as_mut().unwrap().policy.exclusive_maximum_bytes-=1,
            2=>changed.project.watermark_owner_configuration_sha256=Some("a".repeat(64)),
            _=>changed.share.as_mut().unwrap().watermark=Some(changed.creator_text.as_ref().unwrap().text.clone()),
        }
        assert!(changed.validate().is_err());
    }
}
#[test]
fn text_or_share_edits_leave_unaffected_native_requests_identical() {
    let original=request();
    let requests=original.project.variants.iter().map(|v|owner(&original,v).unwrap()).collect::<Vec<_>>();
    let mut changed=original.clone();changed.creator_text.as_mut().unwrap().text.text.push('!');
    changed.project.watermark_owner_configuration_sha256=Some(canonical_sha256(changed.creator_text.as_ref().unwrap()).unwrap());
    changed.validate().unwrap();
    for (i,v) in changed.project.variants.iter().enumerate() {
        assert_eq!(owner(&changed,v).unwrap()==requests[i],i==1);
    }
    let mut changed=original.clone();changed.share.as_mut().unwrap().policy.maximum_attempts=2;
    changed.project.share.as_mut().unwrap().owner_configuration_sha256=canonical_sha256(changed.share.as_ref().unwrap()).unwrap();
    changed.validate().unwrap();
    for (i,v) in changed.project.variants.iter().enumerate() {
        assert_eq!(owner(&changed,v).unwrap()==requests[i],i==0);
    }
}
#[test]
fn output_mapping_changes_do_not_change_native_processing_request() {
    let original=request();
    let mut mapped=original.clone();mapped.project.variants[0].id="fresh-brand".into();
    mapped.project.variants[0].output_path="fresh-brand.mp4".into();
    assert_eq!(owner(&original,&original.project.variants[0]).unwrap(),owner(&mapped,&mapped.project.variants[0]).unwrap());
}
#[test]
fn closed_wire_refuses_positional_records_object_enums_and_missing_nullable_settings() {
    let r=request();let shape=serde_json::to_value(&r).unwrap();
    Request::from_json_slice(&serde_json::to_vec(&shape).unwrap()).unwrap();
    for path in ["/project","/project/delivery","/creator_text","/creator_text/text/font","/share/policy"] {
        let mut bad=shape.clone();*bad.pointer_mut(path).unwrap()=json!([]);
        assert!(Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    for path in ["/project/variants/0/role","/project/variants/0/audio",
        "/creator_text/tools/delivery_metadata/mode","/project/delivery/delivery_metadata/mode"] {
        let mut bad=shape.clone();*bad.pointer_mut(path).unwrap()=json!({"preserve":null});
        assert!(Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    let mut bad=shape;bad.as_object_mut().unwrap().remove("share");
    assert!(Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
}
#[test]
fn cancellation_precedes_planning_filesystem_access() {
    let token=CancellationToken::default();token.cancel();
    assert_eq!(current_plan(&request(),&token).unwrap_err().category(),crate::ErrorCategory::Execution);
}
#[test]
fn authored_loose_media_and_saved_status_cannot_produce_an_accepted_handle_or_writes() {
    let temp=tempfile::tempdir().unwrap();let root=temp.path().canonicalize().unwrap();
    let source=root.join("source");let output=root.join("outputs");
    std::fs::create_dir(&source).unwrap();std::fs::create_dir(&output).unwrap();
    std::fs::write(source.join("loose.mp4"),b"synthetic unaccepted bytes").unwrap();
    let mut r=request();r.project.video_run_directory=source.clone();r.project.output_directory=output.clone();
    assert!(plan(&r,&CancellationToken::default()).is_err());
    assert!(accepted(&source,"variant-0",&CancellationToken::default()).is_err());
    assert_eq!(std::fs::read_dir(&output).unwrap().count(),0);
    assert_eq!(std::fs::read_dir(&source).unwrap().count(),1);
    assert_eq!(std::fs::read(source.join("loose.mp4")).unwrap(),b"synthetic unaccepted bytes");
}
#[test]
fn atomic_owned_metadata_replace_preserves_finite_exact_payload() {
    let temp=tempfile::tempdir().unwrap();let root=temp.path().canonicalize().unwrap();
    storage::replace(&root,"state.json",&json!({"phase":"pending"})).unwrap();
    storage::replace(&root,"state.json",&json!({"phase":"failed"})).unwrap();
    let value:serde_json::Value=crate::destination::local::read(&root.join("state.json")).unwrap();
    assert_eq!(value,json!({"phase":"failed"}));
    assert_eq!(std::fs::read_dir(root).unwrap().count(),1);
}
#[cfg(unix)]
#[test]
fn symlink_output_root_or_owned_state_is_refused_without_touching_target() {
    use std::os::unix::fs::symlink;
    let temp=tempfile::tempdir().unwrap();let root=temp.path().canonicalize().unwrap();
    let target=root.join("preserved.json");std::fs::write(&target,b"preserve").unwrap();
    symlink(&target,root.join("state.json")).unwrap();
    assert!(storage::replace(&root,"state.json",&json!({})).is_err());
    assert_eq!(std::fs::read(target).unwrap(),b"preserve");
}
