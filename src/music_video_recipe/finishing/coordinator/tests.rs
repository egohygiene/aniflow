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
        },creator_text:Some(creator),share:Some(share),caption_review:None,clean_delivery:None,creator_image:None}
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

fn clean_request(with_caption: bool) -> Request {
    let mut selected = if with_caption { caption_request() } else { request() };
    selected.schema = REQUEST_SCHEMA_V3.into();
    let mut config = crate::destination::video::tests::operation().intent.payload.request.configuration;
    config.tools = selected.project.delivery.clone();
    selected.clean_delivery = Some(config);
    selected.project.variants.push(VariantSelection {
        id: "clean".into(), role: VariantRole::Clean, required: true,
        output_path: "clean.mp4".into(), destinations: vec![],
        audio: variants::VariantAudioPolicy::PreserveExact,
    });
    selected
}
#[test]
fn legacy_v1_v2_wire_and_hash_inputs_exclude_clean_extension_even_when_null() {
    for legacy in [request(), caption_request()] {
        let wire = serde_json::to_value(&legacy).unwrap();
        assert!(wire.get("clean_delivery").is_none());
        let decoded = Request::from_json_slice(&serde_json::to_vec(&wire).unwrap()).unwrap();
        assert_eq!(canonical_json_bytes(&decoded).unwrap(), canonical_json_bytes(&legacy).unwrap());
        assert_eq!(captions::plan_schema(&legacy), if legacy.schema == REQUEST_SCHEMA { PLAN_SCHEMA } else { PLAN_SCHEMA_V2 });
        let mut extension = wire;
        extension["clean_delivery"] = json!(null);
        assert!(Request::from_json_slice(&serde_json::to_vec(&extension).unwrap()).is_err());
        let mut typed = legacy;
        typed.clean_delivery = clean_request(false).clean_delivery;
        assert!(typed.validate().is_err());
    }
}
#[test]
fn clean_delivery_selects_same_master_through_existing_native_export_owner() {
    let selected = clean_request(false); selected.validate().unwrap();
    let clean = selected.project.variants.last().unwrap();
    let OwnerRequest::CleanDelivery { request: child } = owner(&selected, clean).unwrap() else { panic!("clean export owner"); };
    assert_eq!(child.schema, "aniflow.destination-video-request/v1");
    assert_eq!(child.source_run_directory, selected.project.video_run_directory);
    assert_eq!(child.artifact_id, selected.project.master_artifact_id);
    assert_eq!(child.configuration, *selected.clean_delivery.as_ref().unwrap());
    assert_eq!(child.provider_executable, selected.provider_executable);
    assert_eq!(captions::plan_schema(&selected), PLAN_SCHEMA_V3);
    assert_eq!(captions::status_schema(&selected), STATUS_SCHEMA_V3);
}
#[test]
fn clean_profile_edits_leave_text_share_and_caption_native_requests_exact() {
    let selected = clean_request(true); selected.validate().unwrap();
    let before = selected.project.variants.iter().map(|v| owner(&selected, v).unwrap()).collect::<Vec<_>>();
    let mut changed = selected.clone();
    changed.clean_delivery.as_mut().unwrap().profile.revision = "2".into();
    changed.validate().unwrap();
    for (index, variant) in changed.project.variants.iter().enumerate() {
        assert_eq!(owner(&changed, variant).unwrap() == before[index], variant.role != VariantRole::Clean);
    }
    let mut changed = selected.clone();
    changed.project.captions.as_mut().unwrap().configuration.style.font_size += 1;
    changed.caption_review.as_mut().unwrap().declaration.subject_sha256 = "b".repeat(64);
    changed.validate().unwrap();
    assert_eq!(owner(&changed, changed.project.variants.last().unwrap()).unwrap(), *before.last().unwrap());
}
#[test]
fn clean_role_requires_v3_policy_exact_tools_and_nonresizing_geometry() {
    for case in 0..8 {
        let mut selected = clean_request(false);
        match case {
            0 => selected.schema = REQUEST_SCHEMA.into(),
            1 => selected.clean_delivery = None,
            2 => selected.project.variants.pop().map(|_| ()).unwrap(),
            3 => selected.clean_delivery.as_mut().unwrap().tools.delivery_crf += 1,
            4 => selected.clean_delivery.as_mut().unwrap().allow_upscale = true,
            5 => selected.clean_delivery.as_mut().unwrap().geometry =
                crate::destination::video::GeometryRule::FitWithin { maximum_width: 2, maximum_height: 2 },
            6 => selected.clean_delivery.as_mut().unwrap().profile.evidence.valid_through =
                chrono::NaiveDate::from_ymd_opt(2026, 11, 8).unwrap(),
            _ => selected.project.variants.last_mut().unwrap().destinations.push(crate::destination::Destination::Tiktok),
        }
        assert!(selected.validate().is_err(), "case {case}");
    }
}
#[test]
fn clean_geometry_and_lossless_master_gate_refuse_resize_or_lossy_parent() {
    let selected = clean_request(false);
    let mut master = crate::destination::video::tests::operation().intent.payload.artifact;
    master.variant = crate::final_video::FinalVideoVariant::CleanArchivalMaster;
    master.video_codec = "ffv1".into(); master.pixel_format = "bgr0".into();
    clean::master(&selected, &master).unwrap();
    for case in 0..4 {
        let mut changed = master.clone();
        match case {
            0 => changed.width = 4,
            1 => changed.height = 4,
            2 => changed.variant = crate::final_video::FinalVideoVariant::DestinationCopy,
            _ => changed.video_codec = "h264".into(),
        }
        assert!(clean::master(&selected, &changed).is_err());
    }
}
#[test]
fn clean_v3_closed_wire_refuses_positional_records_object_enums_and_null_policy() {
    for selected in [clean_request(false), clean_request(true)] {
        let wire = serde_json::to_value(&selected).unwrap();
        assert_eq!(Request::from_json_slice(&serde_json::to_vec(&wire).unwrap()).unwrap(), selected);
        for path in ["/clean_delivery", "/clean_delivery/tools", "/clean_delivery/geometry",
            "/clean_delivery/profile", "/clean_delivery/profile/evidence", "/clean_delivery/profile/requirements",
            "/clean_delivery/profile/maximum_duration", "/clean_delivery/profile/requirements/minimum_frame_rate"] {
            let mut changed = wire.clone(); *changed.pointer_mut(path).unwrap() = json!([]);
            assert!(Request::from_json_slice(&serde_json::to_vec(&changed).unwrap()).is_err(), "{path}");
        }
        for path in ["/clean_delivery/geometry/mode", "/clean_delivery/profile/destination",
            "/clean_delivery/profile/route", "/clean_delivery/profile/requirements/kind",
            "/clean_delivery/tools/delivery_metadata/mode"] {
            let mut changed = wire.clone(); *changed.pointer_mut(path).unwrap() = json!({"video": null});
            assert!(Request::from_json_slice(&serde_json::to_vec(&changed).unwrap()).is_err(), "{path}");
        }
        let mut changed = wire; changed["clean_delivery"] = json!(null);
        assert!(Request::from_json_slice(&serde_json::to_vec(&changed).unwrap()).is_err());
    }
}
#[test]
fn clean_output_mapping_is_independent_from_native_processing_and_old_children() {
    let selected = clean_request(false);
    let mut mapped = selected.clone();
    let clean = mapped.project.variants.last_mut().unwrap();
    clean.id = "alternate-clean".into(); clean.output_path = "alternate-clean.mp4".into();
    assert_eq!(owner(&selected, selected.project.variants.last().unwrap()).unwrap(),
        owner(&mapped, mapped.project.variants.last().unwrap()).unwrap());
    let legacy = request();
    for (index, variant) in legacy.project.variants.iter().enumerate() {
        assert_eq!(owner(&selected, &selected.project.variants[index]).unwrap(), owner(&legacy, variant).unwrap());
    }
}
#[test]
fn clean_declarations_loose_media_and_cancel_do_not_mint_acceptance_or_outputs() {
    let temporary = tempfile::tempdir().unwrap(); let root = temporary.path().canonicalize().unwrap();
    let source = root.join("source"); let outputs = root.join("outputs");
    std::fs::create_dir(&source).unwrap(); std::fs::create_dir(&outputs).unwrap();
    let loose = source.join("loose.mkv"); std::fs::write(&loose, b"synthetic unaccepted FFV1-looking bytes").unwrap();
    let mut selected = clean_request(false);
    selected.project.video_run_directory = source.clone(); selected.project.output_directory = outputs.clone();
    let token = CancellationToken::default(); token.cancel();
    assert_eq!(plan(&selected, &token).unwrap_err().category(), crate::ErrorCategory::Execution);
    assert!(plan(&selected, &CancellationToken::default()).is_err());
    assert!(accepted(&source, "clean", &CancellationToken::default()).is_err());
    assert_eq!(std::fs::read_dir(&outputs).unwrap().count(), 0);
    assert_eq!(std::fs::read(&loose).unwrap(), b"synthetic unaccepted FFV1-looking bytes");
}

fn branded_caption_request(with_clean: bool) -> Request {
    let mut selected=if with_clean { clean_request(true) } else { caption_request() };
    selected.schema=REQUEST_SCHEMA_V4.into();
    selected.project.schema=variants::REQUEST_SCHEMA_V3.into();
    selected.project.variants.iter_mut().find(|variant|variant.role==VariantRole::Captioned).unwrap().role=VariantRole::WatermarkedCaptioned;
    let creator=selected.creator_text.as_mut().unwrap();
    creator.text.style.position=creator_watermark::text::Position::TopRight;
    selected.project.watermark_owner_configuration_sha256=Some(canonical_sha256(creator).unwrap());
    selected
}
#[test]
fn combined_child_reuses_one_clean_master_exact_creator_settings_and_genuine_combined_review() {
    for with_clean in [false,true] {
        let selected=branded_caption_request(with_clean);selected.validate().unwrap();
        let variant=selected.project.variants.iter().find(|variant|variant.role==VariantRole::WatermarkedCaptioned).unwrap();
        let OwnerRequest::Caption {request:child}=owner(&selected,variant).unwrap() else {panic!("combined caption owner");};
        assert_eq!(child.request.schema,crate::subtitle_delivery::BRANDED_REQUEST_SCHEMA);
        assert_eq!(child.request.creator_text,selected.creator_text);
        assert_eq!(child.request.video_run_directory,selected.project.video_run_directory);
        assert_eq!(child.request.artifact_id,selected.project.master_artifact_id);
        assert_eq!(child.declaration,selected.caption_review.as_ref().unwrap().declaration);
        assert_eq!(child.preview_run_directory,selected.caption_review.as_ref().unwrap().preview_run_directory);
        assert_eq!(captions::plan_schema(&selected),PLAN_SCHEMA_V4);
        assert_eq!(captions::status_schema(&selected),STATUS_SCHEMA_V4);
    }
}
#[test]
fn combined_caption_edits_leave_clean_text_and_share_native_children_exact() {
    let selected=branded_caption_request(true);
    let before=selected.project.variants.iter().map(|variant|owner(&selected,variant).unwrap()).collect::<Vec<_>>();
    let mut changed=selected.clone();
    changed.project.captions.as_mut().unwrap().configuration.style.font_size+=1;
    changed.caption_review.as_mut().unwrap().declaration.context_sha256="b".repeat(64);
    changed.validate().unwrap();
    for (index,variant) in changed.project.variants.iter().enumerate() {
        assert_eq!(owner(&changed,variant).unwrap()==before[index],variant.role!=VariantRole::WatermarkedCaptioned);
    }
    let legacy=clean_request(true);
    let old_plain=legacy.project.variants.iter().find(|variant|variant.role==VariantRole::Captioned).unwrap();
    let OwnerRequest::Caption {request:plain}=owner(&legacy,old_plain).unwrap() else {panic!("plain caption owner");};
    assert_eq!(plain.request.schema,crate::subtitle_delivery::MASTER_REQUEST_SCHEMA);
    assert!(plain.request.creator_text.is_none());
    assert!(serde_json::to_value(&plain.request).unwrap().get("creator_text").is_none());
}
#[test]
fn combined_coordination_refuses_mixed_families_unsupported_versions_and_unreviewed_or_repositioned_programs() {
    for case in 0..8 {
        let mut selected=branded_caption_request(false);
        match case {
            0=>selected.schema=REQUEST_SCHEMA_V2.into(),
            1=>selected.project.schema=variants::REQUEST_SCHEMA_V2.into(),
            2=>{
                let mut plain=selected.project.variants.last().unwrap().clone();plain.id="plain".into();
                plain.output_path="plain.mp4".into();plain.role=VariantRole::Captioned;selected.project.variants.push(plain);
            },
            3=>selected.creator_text=None,
            4=>selected.caption_review=None,
            5=>selected.caption_review.as_mut().unwrap().declaration.decision=crate::music_video_recipe::manual::ReviewDecision::Reject,
            6=>selected.creator_text.as_mut().unwrap().text.style.position=creator_watermark::text::Position::BottomRight,
            _=>selected.project.variants.last_mut().unwrap().role=VariantRole::WatermarkedCaptionedShare,
        }
        assert!(selected.validate().is_err(),"case {case}");
    }
}
#[test]
fn combined_wire_refuses_unselected_clean_null_and_positional_creator_or_review_records() {
    for with_clean in [false,true] {
        let selected=branded_caption_request(with_clean);
        let wire=serde_json::to_value(&selected).unwrap();
        assert_eq!(Request::from_json_slice(&canonical_json_bytes(&wire).unwrap()).unwrap(),selected);
        for path in ["/creator_text","/creator_text/text/font","/creator_text/text/style","/caption_review/declaration"] {
            let mut bad=wire.clone();*bad.pointer_mut(path).unwrap()=json!([]);
            assert!(Request::from_json_slice(&canonical_json_bytes(&bad).unwrap()).is_err(),"{path}");
        }
        let mut bad=wire;bad["clean_delivery"]=json!(null);
        assert!(Request::from_json_slice(&canonical_json_bytes(&bad).unwrap()).is_err());
    }
}

fn caption_share_request(combined:bool,with_clean:bool)->Request {
    let mut selected=if combined {branded_caption_request(with_clean)}else if with_clean {clean_request(true)}else{caption_request()};
    selected.schema=REQUEST_SCHEMA_V5.into();selected.project.schema=variants::REQUEST_SCHEMA_V4.into();
    let role=if combined {VariantRole::WatermarkedCaptioned}else{VariantRole::Captioned};
    let mut share=selected.project.variants.iter().find(|v|v.role==role).unwrap().clone();
    share.id="caption-share".into();share.output_path="caption-share.mp4".into();
    share.role=if combined {VariantRole::WatermarkedCaptionedShare}else{VariantRole::CaptionedShare};
    selected.project.variants.push(share);selected
}
#[test]
fn reviewed_caption_share_uses_current_same_master_and_exact_family_review() {
    for combined in [false,true] {
        for with_clean in [false,true] {
            let selected=caption_share_request(combined,with_clean);selected.validate().unwrap();
            let share=selected.project.variants.last().unwrap();
            let OwnerRequest::Share {request:native}=owner(&selected,share).unwrap()else{panic!("share owner")};
            assert_eq!(native.schema,share::REQUEST_SCHEMA_V2);
            assert_eq!(native.source_run_directory,selected.project.video_run_directory);
            assert_eq!(native.artifact_id,selected.project.master_artifact_id);
            assert!(native.configuration.watermark.is_none());
            let captions=native.captions.unwrap();
            assert_eq!(captions.request.schema,if combined {crate::subtitle_delivery::BRANDED_REQUEST_SCHEMA}else{crate::subtitle_delivery::MASTER_REQUEST_SCHEMA});
            assert_eq!(captions.request.creator_text.is_some(),combined);
            assert_eq!(captions.declaration,selected.caption_review.as_ref().unwrap().declaration);
            assert_eq!(captions.preview_run_directory,selected.caption_review.as_ref().unwrap().preview_run_directory);
            assert_eq!(captions::plan_schema(&selected),PLAN_SCHEMA_V5);
            assert_eq!(captions::status_schema(&selected),STATUS_SCHEMA_V5);
        }
    }
}
#[test]
fn caption_share_edits_leave_existing_clean_and_independent_share_children_unchanged() {
    let selected=caption_share_request(true,true);
    let before=selected.project.variants.iter().map(|v|owner(&selected,v).unwrap()).collect::<Vec<_>>();
    let mut changed=selected.clone();changed.project.captions.as_mut().unwrap().configuration.style.font_size+=1;
    changed.caption_review.as_mut().unwrap().declaration.context_sha256="b".repeat(64);
    changed.validate().unwrap();
    for (index,variant)in changed.project.variants.iter().enumerate() {
        let captions=matches!(variant.role,VariantRole::Captioned|VariantRole::CaptionedShare|VariantRole::WatermarkedCaptioned|VariantRole::WatermarkedCaptionedShare);
        assert_eq!(owner(&changed,variant).unwrap()==before[index],!captions);
    }
}
#[test]
fn caption_share_requires_new_version_one_family_current_review_and_strict_cap() {
    for case in 0..7 {
        let mut selected=caption_share_request(true,false);
        match case {
            0=>selected.schema=REQUEST_SCHEMA_V4.into(),
            1=>selected.project.schema=variants::REQUEST_SCHEMA_V3.into(),
            2=>selected.caption_review=None,
            3=>selected.caption_review.as_mut().unwrap().declaration.decision=crate::music_video_recipe::manual::ReviewDecision::Reject,
            4=>selected.project.variants.last_mut().unwrap().role=VariantRole::CaptionedShare,
            5=>{
                selected.share.as_mut().unwrap().policy.exclusive_maximum_bytes=105_000_001;
                selected.project.share.as_mut().unwrap().exclusive_maximum_bytes=105_000_001;
                selected.project.share.as_mut().unwrap().owner_configuration_sha256=canonical_sha256(selected.share.as_ref().unwrap()).unwrap();
            },
            _=>selected.creator_text.as_mut().unwrap().text.style.position=creator_watermark::text::Position::BottomRight,
        }
        assert!(selected.validate().is_err(),"case {case}");
    }
}
#[test]
fn caption_share_wire_is_closed_and_old_native_share_request_bytes_stay_v1() {
    let selected=caption_share_request(false,true);
    let wire=canonical_json_bytes(&selected).unwrap();
    assert_eq!(Request::from_json_slice(&wire).unwrap(),selected);
    let legacy=request();
    for variant in &legacy.project.variants {
        if let OwnerRequest::Share {request:native}=owner(&legacy,variant).unwrap() {
            assert_eq!(native.schema,share::REQUEST_SCHEMA);
            assert!(native.captions.is_none());
            assert!(serde_json::to_value(&native).unwrap().get("captions").is_none());
        }
    }
    let mut malformed=serde_json::to_value(&selected).unwrap();malformed["caption_review"]=json!([]);
    assert!(Request::from_json_slice(&canonical_json_bytes(&malformed).unwrap()).is_err());
    malformed=serde_json::to_value(&selected).unwrap();malformed["clean_delivery"]=json!(null);
    assert!(Request::from_json_slice(&canonical_json_bytes(&malformed).unwrap()).is_err());
}

fn image_request(with_clean:bool,with_share:bool)->Request {
    let mut selected=if with_clean {clean_request(false)}else{request()};
    selected.schema=REQUEST_SCHEMA_V6.into();selected.project.schema=variants::REQUEST_SCHEMA_V5.into();
    selected.project.variants.retain(|v|v.role==VariantRole::Watermarked||v.role==VariantRole::Clean
        ||(with_share&&v.role==VariantRole::CleanShare));
    if !with_share {selected.share=None;selected.project.share=None;}
    let mut config:creator_watermark::image::Configuration=serde_json::from_value(json!({
        "schema":"aniflow.creator-image-configuration/v1","tools":selected.project.delivery,
        "image":{"file":"/synthetic/creator-logo.png","sha256":"9".repeat(64),"width":512,"height":256,
        "color_intent":"srgb","alpha_mode":"straight","style":{"position":"bottom_right","width_basis_points":2000,
        "margin_x_width_basis_points":200,"margin_y_width_basis_points":200,"opacity_basis_points":10000}}
    })).unwrap();
    config.tools=selected.project.delivery.clone();
    selected.project.watermark_owner_configuration_sha256=Some(canonical_sha256(&config).unwrap());
    selected.creator_image=Some(config);selected.creator_text=None;selected
}
#[test]
fn image_profile_selects_exact_native_owner_and_existing_generic_bundle_role() {
    for clean in [false,true] {for share in [false,true] {
        let selected=image_request(clean,share);selected.validate().unwrap();
        let variant=selected.project.variants.iter().find(|v|v.role==VariantRole::Watermarked).unwrap();
        let owner=owner(&selected,variant).unwrap();
        let OwnerRequest::CreatorImage {request:native}=&owner else{panic!("explicit image owner")};
        assert_eq!(native.configuration,selected.creator_image.clone().unwrap());
        assert_eq!(native.source_run_directory,selected.project.video_run_directory);
        assert_eq!(native.artifact_id,selected.project.master_artifact_id);assert_eq!(native.provider_executable,selected.provider_executable);
        assert_eq!(native.schema,creator_watermark::image::REQUEST_SCHEMA);
        assert_eq!(serde_json::to_value(&owner).unwrap()["kind"],"creator_image");
        assert_eq!(serde_json::to_value(variant.role).unwrap(),"watermarked");
        assert_eq!(captions::plan_schema(&selected),PLAN_SCHEMA_V6);assert_eq!(captions::status_schema(&selected),STATUS_SCHEMA_V6);
        assert_eq!(Request::from_json_slice(&canonical_json_bytes(&selected).unwrap()).unwrap(),selected);
    }}
}
#[test]
fn every_legacy_coordinator_version_omits_and_refuses_image_extension_even_null() {
    for legacy in [request(),caption_request(),clean_request(false),branded_caption_request(false),caption_share_request(false,false)] {
        legacy.validate().unwrap();let mut wire=serde_json::to_value(&legacy).unwrap();
        assert!(wire.get("creator_image").is_none());
        assert_eq!(Request::from_json_slice(&canonical_json_bytes(&wire).unwrap()).unwrap(),legacy);
        wire["creator_image"]=json!(null);assert!(Request::from_json_slice(&canonical_json_bytes(&wire).unwrap()).is_err());
        let mut typed=legacy;typed.creator_image=image_request(false,false).creator_image;
        assert!(typed.validate().is_err());
    }
}
#[test]
fn image_profile_rejects_stale_or_mixed_owner_identity_without_compositor_fallback() {
    for case in 0..9 {
        let mut selected=image_request(false,false);match case {
            0=>selected.schema=REQUEST_SCHEMA_V5.into(),
            1=>selected.project.schema=variants::REQUEST_SCHEMA.into(),
            2=>selected.creator_image=None,
            3=>selected.creator_text=request().creator_text,
            4=>selected.project.watermark_owner_configuration_sha256=Some("d".repeat(64)),
            5=>selected.creator_image.as_mut().unwrap().tools.maximum_output_bytes-=1,
            6=>selected.project.variants[0].role=VariantRole::WatermarkedShare,
            7=>selected.project.captions=caption_request().project.captions,
            _=>selected.caption_review=caption_request().caption_review,
        }
        assert!(selected.validate().is_err(),"case {case}");
    }
}
#[test]
fn image_raw_shape_refuses_missing_null_positional_and_freeform_settings() {
    let selected=image_request(false,false);let wire=serde_json::to_value(selected).unwrap();
    for path in ["/creator_image","/creator_image/image","/creator_image/image/style","/creator_image/tools"] {
        let mut changed=wire.clone();*changed.pointer_mut(path).unwrap()=json!([]);
        assert!(Request::from_json_slice(&canonical_json_bytes(&changed).unwrap()).is_err(),"{path}");
    }
    for case in 0..5 {
        let mut changed=wire.clone();match case {
            0=>changed["creator_image"]=json!(null),
            1=>changed["creator_image"]["image"]["alpha_mode"]=json!("premultiplied"),
            2=>changed["creator_image"]["image"]["style"]["position"]=json!({"bottom_right":null}),
            3=>changed["creator_image"]["filter"]=json!("private-filter-expression"),
            _=>changed["caption_review"]=json!(null),
        }
        let err=Request::from_json_slice(&canonical_json_bytes(&changed).unwrap()).unwrap_err();
        assert!(!err.to_string().contains("private-filter-expression"));
    }
}
#[test]
fn changing_only_image_settings_preserves_independent_clean_and_clean_share_owner_bytes() {
    let original=image_request(true,true);
    let owners=original.project.variants.iter().map(|v|owner(&original,v).unwrap()).collect::<Vec<_>>();
    let mut changed=original.clone();changed.creator_image.as_mut().unwrap().image.style.opacity_basis_points=4500;
    changed.project.watermark_owner_configuration_sha256=Some(canonical_sha256(changed.creator_image.as_ref().unwrap()).unwrap());
    changed.validate().unwrap();
    for (i,v)in changed.project.variants.iter().enumerate() {
        let now=owner(&changed,v).unwrap();
        assert_eq!(canonical_json_bytes(&now).unwrap()==canonical_json_bytes(&owners[i]).unwrap(),v.role!=VariantRole::Watermarked);
    }
    assert_eq!(original.project.video_run_directory,changed.project.video_run_directory);
    assert_eq!(original.project.master_artifact_id,changed.project.master_artifact_id);
}
#[test]
fn coordinator_and_output_protection_include_the_original_pinned_png() {
    let request=image_request(false,false);
    assert!(image::protected(&request).contains(&Path::new("/synthetic/creator-logo.png")));
    assert!(storage::disjoint(Path::new("/synthetic/creator-logo.png"),&request).is_err());
    assert!(storage::disjoint(Path::new("/synthetic/coordinator"),&request).is_ok());
}
#[test]
fn image_project_requires_explicit_new_version_and_independent_supported_selection() {
    let request=image_request(false,false);let project=request.project.clone();
    assert_eq!(VariantProjectRequest::from_json_slice(&canonical_json_bytes(&project).unwrap()).unwrap(),project);
    for case in 0..6 {
        let mut changed=project.clone();match case {
            0=>changed.schema="aniflow.finishing-variants-request/v6".into(),
            1=>changed.variants[0].role=VariantRole::WatermarkedCaptioned,
            2=>changed.variants[0].role=VariantRole::CaptionedShare,
            3=>changed.delivery.delivery_crf=22,
            4=>changed.watermark_owner_configuration_sha256=None,
            _=>changed.captions=caption_request().project.captions,
        }
        assert!(changed.validate().is_err(),"case {case}");
    }
    let mut malformed=serde_json::to_value(&project).unwrap();malformed["delivery"]["delivery_metadata"]["mode"]=json!({"preserve":null});
    assert!(VariantProjectRequest::from_json_slice(&canonical_json_bytes(&malformed).unwrap()).is_err());
}
#[test]
fn cancelled_image_planning_does_not_create_or_replace_native_work() {
    let temporary=tempfile::tempdir().unwrap();let root=temporary.path().canonicalize().unwrap();
    let selected=image_request(false,false);
    let token=CancellationToken::default();token.cancel();
    assert!(plan(&selected,&token).is_err());
    assert_eq!(std::fs::read_dir(&root).unwrap().count(),0);
    assert!(creator_watermark::image::plan(&image::owner(&selected).unwrap(),&token).is_err());
    assert_eq!(std::fs::read_dir(root).unwrap().count(),0);
}

#[test]
fn image_project_nullable_fields_require_explicit_object_or_null_wire_records() {
    let project=image_request(false,true).project;
    let wire=serde_json::to_value(project).unwrap();
    for case in 0..5 {
        let mut changed=wire.clone();match case {
            0=>{changed.as_object_mut().unwrap().remove("captions");},
            1=>{changed.as_object_mut().unwrap().remove("share");},
            2=>{changed.as_object_mut().unwrap().remove("watermark_owner_configuration_sha256");},
            3=>{let original=changed["share"].clone();changed["share"]=json!([original["owner_configuration_sha256"],original["exclusive_maximum_bytes"]]);},
            _=>changed["captions"]=json!([]),
        }
        assert!(VariantProjectRequest::from_json_slice(&canonical_json_bytes(&changed).unwrap()).is_err(),"case {case}");
    }
}

#[test]
fn synthetic_image_example_binds_complete_typed_configuration_without_native_claims() {
    let selected=Request::from_json_slice(include_bytes!("../../../../docs/contracts/examples/finishing-coordinator-request-v6.example.json")).unwrap();
    assert_eq!(selected.schema,REQUEST_SCHEMA_V6);
    assert_eq!(selected.project.watermark_owner_configuration_sha256,
        Some(canonical_sha256(selected.creator_image.as_ref().unwrap()).unwrap()));
    assert!(selected.creator_text.is_none()&&selected.caption_review.is_none());
    assert_eq!(selected.project.variants[0].role,VariantRole::Watermarked);
}

#[test]
fn png_caption_family_selects_the_v4_owner_and_its_exact_supplied_preview() {
    let mut selected=image_request(false,false);
    let captioned=caption_request();
    selected.schema=REQUEST_SCHEMA_V7.into();selected.project.schema=variants::REQUEST_SCHEMA_V6.into();
    selected.project.captions=captioned.project.captions;selected.caption_review=captioned.caption_review;
    selected.project.variants[0].role=VariantRole::WatermarkedCaptioned;
    let image=selected.creator_image.as_mut().unwrap();image.image.style.position=creator_watermark::text::Position::TopRight;
    selected.project.watermark_owner_configuration_sha256=Some(canonical_sha256(image).unwrap());
    selected.validate().unwrap();
    let OwnerRequest::Caption {request:native}=owner(&selected,&selected.project.variants[0]).unwrap() else{panic!()};
    assert_eq!(native.request.schema,crate::subtitle_delivery::PNG_REQUEST_SCHEMA);
    assert_eq!(native.request.creator_image,selected.creator_image);
    assert!(native.request.creator_text.is_none());
    assert_eq!(native.declaration,selected.caption_review.as_ref().unwrap().declaration);
    assert_eq!(Request::from_json_slice(&canonical_json_bytes(&selected).unwrap()).unwrap(),selected);
    assert_eq!(captions::plan_schema(&selected),PLAN_SCHEMA_V7);
}
#[test]
fn png_caption_family_never_infers_an_approval_or_accepts_a_bottom_logo() {
    let mut selected=image_request(false,false);
    let captioned=caption_request();
    selected.schema=REQUEST_SCHEMA_V7.into();selected.project.schema=variants::REQUEST_SCHEMA_V6.into();
    selected.project.captions=captioned.project.captions;
    selected.project.variants[0].role=VariantRole::WatermarkedCaptioned;
    assert!(selected.validate().is_err());
    selected.caption_review=captioned.caption_review;
    assert!(selected.validate().is_err());
}

fn png_share_request()->Request {
    let mut selected=image_request(false,true);
    selected.schema=REQUEST_SCHEMA_V8.into();selected.project.schema=variants::REQUEST_SCHEMA_V7.into();
    let mut marked=selected.project.variants[0].clone();marked.id="png-share".into();
    marked.role=VariantRole::WatermarkedShare;marked.output_path="png-share.mp4".into();
    selected.project.variants.push(marked);selected
}
#[test]
fn png_share_family_selects_native_v3_and_keeps_clean_share_independent() {
    let selected=png_share_request();selected.validate().unwrap();
    let role=selected.project.variants.iter().find(|v|v.role==VariantRole::WatermarkedShare).unwrap();
    let OwnerRequest::Share {request:native}=owner(&selected,role).unwrap() else{panic!()};
    assert_eq!(native.schema,share::REQUEST_SCHEMA_V3);
    assert_eq!(native.creator_image,selected.creator_image);
    assert!(native.configuration.watermark.is_none()&&native.captions.is_none());
    assert_eq!(native.source_run_directory,selected.project.video_run_directory);
    assert_eq!(native.artifact_id,selected.project.master_artifact_id);
    let clean=selected.project.variants.iter().find(|v|v.role==VariantRole::CleanShare).unwrap();
    let before=owner(&selected,clean).unwrap();
    let mut changed=selected.clone();changed.creator_image.as_mut().unwrap().image.style.opacity_basis_points=4500;
    changed.project.watermark_owner_configuration_sha256=Some(canonical_sha256(changed.creator_image.as_ref().unwrap()).unwrap());
    changed.validate().unwrap();assert_eq!(owner(&changed,clean).unwrap(),before);
    assert_eq!(Request::from_json_slice(&canonical_json_bytes(&selected).unwrap()).unwrap(),selected);
    assert_eq!(captions::plan_schema(&selected),PLAN_SCHEMA_V8);
    assert_eq!(captions::status_schema(&selected),STATUS_SCHEMA_V8);
}
#[test]
fn png_share_family_cannot_adopt_a_caption_review_or_unbounded_cap() {
    let selected=png_share_request();
    let mut changed=selected.clone();changed.caption_review=caption_request().caption_review;
    assert!(changed.validate().is_err());
    let mut changed=selected.clone();changed.share.as_mut().unwrap().policy.exclusive_maximum_bytes=105_000_001;
    assert!(changed.validate().is_err());
    let mut changed=serde_json::to_value(selected).unwrap();changed["schema"]=REQUEST_SCHEMA_V6.into();
    assert!(Request::from_json_slice(&canonical_json_bytes(&changed).unwrap()).is_err());
}
