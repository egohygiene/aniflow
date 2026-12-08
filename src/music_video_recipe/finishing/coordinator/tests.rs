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

fn caption_request() -> Request {
    let mut selected = request();
    selected.schema = REQUEST_SCHEMA_V2.into();
    selected.project.schema = variants::REQUEST_SCHEMA_V2.into();
    selected.project.captions = Some(super::super::FinishingCaptions {
        lyrics_run_directory: "/synthetic/lyrics".into(), lyrics_delivery_directory: "/synthetic/srt".into(),
        configuration: crate::subtitle_delivery::CaptionConfiguration {
            schema: crate::subtitle_delivery::MASTER_CONFIGURATION_SCHEMA.into(),
            mode: crate::subtitle_delivery::CaptionMode::BurnIn, settings: selected.project.delivery.clone(),
            font: crate::subtitle_delivery::CaptionFont { file: "/synthetic/caption-font.ttf".into(), sha256: "e".repeat(64) },
            style: crate::subtitle_delivery::CaptionStyle { font_size: 40, bottom_margin: 32,
                foreground: "ffffff".into(), box_color: "000000".into(), box_opacity: 180 },
            preview_cue_indices: vec![],
        },
    });
    selected.caption_review = Some(CaptionReviewSelection {
        preview_run_directory: "/synthetic/caption-preview".into(),
        declaration: crate::music_video_recipe::manual::ManualReview {
            schema: "aniflow.manual-review/v1".into(), context_sha256: "f".repeat(64),
            subject_sha256: "a".repeat(64), decision: crate::music_video_recipe::manual::ReviewDecision::Approve,
            reviewer: "synthetic".into(), notes: "declaration fixture only; no native preview is established".into(),
        },
    });
    selected.project.variants.push(VariantSelection {
        id: "captioned".into(), role: VariantRole::Captioned, required: true,
        output_path: "captioned.mp4".into(), destinations: vec![],
        audio: variants::VariantAudioPolicy::PreserveExact,
    });
    selected
}
#[test]
fn legacy_coordinator_wire_stays_unchanged_and_rejects_even_null_caption_extensions() {
    let legacy = request();
    let value = serde_json::to_value(&legacy).unwrap();
    assert!(value.get("caption_review").is_none());
    assert_eq!(value["schema"], REQUEST_SCHEMA);
    let decoded = Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(canonical_json_bytes(&decoded).unwrap(), canonical_json_bytes(&legacy).unwrap());
    let mut widened = value;
    widened["caption_review"] = serde_json::Value::Null;
    assert!(Request::from_json_slice(&serde_json::to_vec(&widened).unwrap()).is_err());
}
#[test]
fn captioned_child_uses_the_same_clean_master_and_exact_supplied_preview_declaration() {
    let selected = caption_request();
    selected.validate().unwrap();
    let child = owner(&selected, selected.project.variants.last().unwrap()).unwrap();
    let OwnerRequest::Caption { request: child } = child else { panic!("caption owner"); };
    assert_eq!(child.request.schema, crate::subtitle_delivery::MASTER_REQUEST_SCHEMA);
    assert_eq!(child.request.video_run_directory, selected.project.video_run_directory);
    assert_eq!(child.request.artifact_id, selected.project.master_artifact_id);
    assert_eq!(child.request.configuration, selected.project.captions.as_ref().unwrap().configuration);
    assert_eq!(child.preview_run_directory, selected.caption_review.as_ref().unwrap().preview_run_directory);
    assert_eq!(child.declaration, selected.caption_review.as_ref().unwrap().declaration);
    assert_eq!(child.native().run.request, child.request);
}
#[test]
fn caption_edits_change_only_caption_native_intent_and_never_rewrite_unrelated_siblings() {
    let selected = caption_request();
    let original = selected.project.variants.iter().map(|v| owner(&selected, v).unwrap()).collect::<Vec<_>>();
    let mut changed = selected.clone();
    changed.project.captions.as_mut().unwrap().configuration.style.font_size += 1;
    changed.caption_review.as_mut().unwrap().declaration.context_sha256 = "b".repeat(64);
    changed.validate().unwrap();
    for (index, variant) in changed.project.variants.iter().enumerate() {
        assert_eq!(owner(&changed, variant).unwrap() == original[index], variant.role != VariantRole::Captioned);
    }
}
#[test]
fn missing_or_rejected_preview_soft_mux_and_combined_caption_profiles_refuse() {
    for case in 0..6 {
        let mut selected = caption_request();
        match case {
            0 => selected.caption_review = None,
            1 => selected.caption_review.as_mut().unwrap().declaration.decision =
                crate::music_video_recipe::manual::ReviewDecision::Reject,
            2 => selected.project.captions.as_mut().unwrap().configuration.mode =
                crate::subtitle_delivery::CaptionMode::SoftMux,
            3 => selected.project.variants.last_mut().unwrap().role = VariantRole::CaptionedShare,
            4 => selected.project.schema = variants::REQUEST_SCHEMA.into(),
            _ => selected.schema = REQUEST_SCHEMA.into(),
        }
        assert!(selected.validate().is_err());
    }
}
#[test]
fn caption_v2_closed_wire_preserves_original_enum_and_object_refusal() {
    let selected = caption_request();
    let value = serde_json::to_value(&selected).unwrap();
    Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).unwrap();
    for path in [
        "/caption_review", "/caption_review/declaration", "/project/captions",
        "/project/captions/configuration/font", "/project/captions/configuration/style",
    ] {
        let mut bad = value.clone(); *bad.pointer_mut(path).unwrap() = json!([]);
        assert!(Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    for path in ["/caption_review/declaration/decision",
        "/project/captions/configuration/mode",
        "/project/captions/configuration/settings/delivery_metadata/mode"] {
        let mut bad = value.clone(); *bad.pointer_mut(path).unwrap() = json!({"approve":null});
        assert!(Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
}
#[test]
fn declared_caption_review_or_loose_media_never_grants_an_accepted_variant_handle() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path().canonicalize().unwrap();
    let source = root.join("source");
    std::fs::create_dir(&source).unwrap();
    std::fs::write(source.join("loose.mp4"), b"synthetic unaccepted media").unwrap();
    let mut selected = caption_request();
    selected.project.video_run_directory = source.clone();
    let outputs = temporary.path().join("outputs");
    std::fs::create_dir(&outputs).unwrap();
    selected.project.output_directory = outputs.clone();
    assert!(plan(&selected, &CancellationToken::default()).is_err());
    assert!(accepted(&source, "captioned", &CancellationToken::default()).is_err());
    assert_eq!(std::fs::read_dir(&outputs).unwrap().count(), 0);
    assert_eq!(std::fs::read(source.join("loose.mp4")).unwrap(), b"synthetic unaccepted media");
}
