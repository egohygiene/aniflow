//! Authored synthetic controls; no media binaries, native release proof or private inputs.
use super::*;
use crate::temporal::RationalTime as R;
pub(crate) fn operation()->ShareOperation {
    let old=crate::destination::video::tests::operation().intent.payload;
    let mut artifact=old.artifact;
    artifact.variant=crate::final_video::FinalVideoVariant::CleanArchivalMaster;
    artifact.video_codec="ffv1".into();artifact.pixel_format="bgr0".into();
    artifact.color_matrix="gbr".into();artifact.color_range="pc".into();
    let mut source=old.source;source.artifacts=vec![artifact.clone()];
    let mut tools=old.request.configuration.tools;tools.preset="medium".into();
    let configuration=ShareConfiguration{schema:"aniflow.share-video-configuration/v1".into(),
        tools,policy:SharePolicy::default(),watermark:None};
    let request=ShareRequest{creator_image:None,captions:None,schema:REQUEST_SCHEMA.into(),source_run_directory:"/synthetic/master".into(),
        artifact_id:artifact.artifact_id.clone(),output_name:"-share 音.mp4".into(),configuration,
        provider_executable:"/synthetic/aniflow".into()};
    let budget=allocate(&request.configuration.policy,artifact.video_duration,None).unwrap();
    let mut payload=SharePayload{creator_image:None,request,source,artifact,geometry:old.geometry,budget,
        watermark:None,filter_identity_sha256:String::new(),captions:None};
    payload.filter_identity_sha256=intent::filter_identity(&payload).unwrap();
    ShareOperation{schema:OPERATION_SCHEMA.into(),intent:ShareIntent{schema:"aniflow.share-video-intent/v1".into(),
        intent_sha256:canonical_sha256(&payload).unwrap(),payload}}
}
#[test]
fn decimal_megabytes_are_exact_exclusive_decimal_bytes() {
    for (input,bytes) in [("105",105_000_000),("104.999999",104_999_999),("1.5",1_500_000),("0.000001",1)] {
        assert_eq!(decimal_megabytes(input).unwrap(),bytes);
    }
    for bad in ["0","-105","+105","1e2","1.",".5","1.0000001","NaN","18446744073709551615"] {
        assert!(decimal_megabytes(bad).is_err(),"{bad}");
    }
    let p=SharePolicy::default();
    assert!(is_under_cap(&p,104_999_999));
    assert!(!is_under_cap(&p,105_000_000));assert!(!is_under_cap(&p,0));
}
#[test]
fn fractional_clock_and_audio_reserve_use_integer_floor_and_ceil() {
    let p=SharePolicy::default();
    let v=R::new(1001,3).unwrap();
    let a=R::new(1001,3).unwrap();
    let b=allocate(&p,v,Some(a)).unwrap();
    let payload=104_999_999u64*950_000/1_000_000;
    let audio=(192_000u64*1001).div_ceil(8*3)+65_536;
    assert_eq!(b.payload_allowance_bytes,payload);assert_eq!(b.audio_reserve_bytes,audio);
    assert_eq!(b.initial_video_bits_per_second,(payload-audio)*8*3/1001);
    assert!(!b.estimate_is_size_guarantee);
}
#[test]
fn actual_audio_duration_is_not_replaced_by_video_duration() {
    let p=SharePolicy::default();
    let short=allocate(&p,R::new(120,1).unwrap(),Some(R::new(119,1).unwrap())).unwrap();
    let long=allocate(&p,R::new(120,1).unwrap(),Some(R::new(121,1).unwrap())).unwrap();
    assert!(long.audio_reserve_bytes>short.audio_reserve_bytes);
    assert!(long.initial_video_bits_per_second<short.initial_video_bits_per_second);
}
#[test]
fn impossible_budget_and_silent_policy_refuse_without_audio_or_geometry_fallback() {
    let mut p=SharePolicy::default();p.exclusive_maximum_bytes=1_000_000;
    assert!(allocate(&p,R::new(600,1).unwrap(),Some(R::new(600,1).unwrap())).is_err());
    p.audio=ShareAudio::RequireSilent;
    assert!(allocate(&p,R::new(1,1).unwrap(),Some(R::new(1,1).unwrap())).is_err());
    assert!(allocate(&p,R::new(1,1).unwrap(),None).is_ok());
    assert!(allocate(&p,R::ZERO,None).is_err());
}
#[test]
fn retry_feedback_is_monotonic_finite_and_never_crosses_quality_floor() {
    let p=SharePolicy::default();
    let next=retry_rate(&p,2_000_000,110_000_000).unwrap();
    assert!(next<2_000_000 && next>=100_000);
    assert!(retry_rate(&p,2_000_000,104_999_999).is_err());
    assert!(retry_rate(&p,100_000,105_000_000).is_err());
    assert!(retry_rate(&p,100_001,u64::MAX).is_err());
}
#[test]
fn operation_binds_clean_master_complete_clock_cap_and_filter() {
    let op=operation();op.validate().unwrap();
    let mut changed=op.clone();changed.intent.payload.request.configuration.policy.exclusive_maximum_bytes-=1;
    assert!(changed.validate().is_err());
    let mut changed=op.clone();changed.intent.payload.filter_identity_sha256="a".repeat(64);
    changed.intent.intent_sha256=canonical_sha256(&changed.intent.payload).unwrap();
    assert!(changed.validate().is_err());
    let mut changed=op;changed.intent.payload.artifact.video_duration=R::new(1,1).unwrap();
    changed.intent.payload.source.artifacts=vec![changed.intent.payload.artifact.clone()];
    changed.intent.intent_sha256=canonical_sha256(&changed.intent.payload).unwrap();
    assert!(changed.validate().is_err());
}
#[test]
fn no_recursive_lossy_or_subtitle_master_admission() {
    for variant in [crate::final_video::FinalVideoVariant::DestinationCopy,crate::final_video::FinalVideoVariant::SubtitleMuxedCandidate] {
        let mut op=operation();op.intent.payload.artifact.variant=variant;
        op.intent.payload.source.artifacts=vec![op.intent.payload.artifact.clone()];
        op.intent.intent_sha256=canonical_sha256(&op.intent.payload).unwrap();
        assert!(op.validate().is_err());
    }
}
#[test]
fn request_wire_objects_and_nullable_watermark_are_explicit() {
    let request=operation().intent.payload.request;
    let value=serde_json::to_value(&request).unwrap();
    assert!(ShareRequest::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_ok());
    for pointer in ["/configuration","/configuration/tools","/configuration/tools/ffmpeg",
        "/configuration/policy","/configuration/policy/audio","/configuration/tools/delivery_metadata/approved"] {
        let mut bad=value.clone();*bad.pointer_mut(pointer).unwrap()=serde_json::json!([]);
        assert!(ShareRequest::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err(),"{pointer}");
    }
    let mut bad=value.clone();bad["configuration"].as_object_mut().unwrap().remove("watermark");
    assert!(ShareRequest::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    let mut bad=value;bad["configuration"]["tools"]["delivery_metadata"]["mode"]=serde_json::json!({"minimal":null});
    assert!(ShareRequest::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
}
#[test]
fn duplicate_fields_and_portable_output_traversal_are_refused() {
    let r=operation().intent.payload.request;
    let bytes=String::from_utf8(serde_json::to_vec(&r).unwrap()).unwrap();
    let duplicate=bytes.replacen("{","{\"schema\":\"aniflow.share-video-request/v1\",",1);
    assert!(ShareRequest::from_json_slice(duplicate.as_bytes()).is_err());
    for name in ["../share.mp4","share/clip.mp4","share\\clip.mp4","CON.mp4",".share.mp4","share.mp4\n"] {
        let mut bad=r.clone();bad.output_name=name.into();assert!(bad.validate().is_err());
    }
}
#[test]
fn retained_attempts_faststart_copies_and_logs_are_all_budgeted() {
    let mut op=operation();let a=op.working_bytes().unwrap();
    op.intent.payload.request.configuration.policy.maximum_attempts+=1;
    op.intent.intent_sha256=canonical_sha256(&op.intent.payload).unwrap();
    let b=op.working_bytes().unwrap();
    let p=&op.intent.payload.request.configuration.policy;
    assert_eq!(b-a,p.maximum_candidate_bytes*2+p.maximum_pass_log_bytes);
    op.intent.payload.request.configuration.tools.maximum_working_bytes=1_048_576;
    assert!(op.working_bytes().is_err());
}
#[test]
fn provider_profile_has_no_model_network_or_audio_reencode_capability() {
    let text=String::from_utf8(canonical_json_bytes(&operation().manifest().unwrap()).unwrap()).unwrap();
    assert!(text.contains("\"fidelity\":\"lossy\""));
    assert!(text.contains("\"models\":[]"));assert!(text.contains("\"network\":\"forbidden\""));
    assert!(!text.contains("normalize"));assert!(!text.contains("audio_encoder"));
}

#[test]
fn new_contracts_have_absolute_ids_and_closed_local_references() {
    let docs=[
        include_str!("../../../../docs/contracts/share-video-request-v1.schema.json"),
        include_str!("../../../../docs/contracts/share-video-operation-v1.schema.json"),
        include_str!("../../../../docs/contracts/share-video-report-v1.schema.json"),
    ];
    fn check(root:&serde_json::Value,node:&serde_json::Value) {
        match node {
            serde_json::Value::Object(values)=>{
                if let Some(reference)=values.get("$ref") {
                    let s=reference.as_str().unwrap();
                    assert!(s.starts_with("#/"));
                    assert!(root.pointer(&s[1..]).is_some(),"unresolved {s}");
                }
                for child in values.values(){check(root,child);}
            },
            serde_json::Value::Array(values)=>for child in values{check(root,child);},
            _=>{},
        }
    }
    for document in docs {
        let root:serde_json::Value=serde_json::from_str(document).unwrap();
        assert!(root["$id"].as_str().unwrap().starts_with("https://github.com/egohygiene/aniflow/docs/contracts/"));
        check(&root,&root);
    }
}

#[test]
fn optional_watermark_records_are_closed_and_single_line_without_font_io() {
    let mut request=operation().intent.payload.request;
    request.configuration.watermark=Some(crate::creator_watermark::text::TextSettings::incompris(
        crate::subtitle_delivery::CaptionFont{file:"/synthetic/font.ttf".into(),sha256:"a".repeat(64)}));
    let value=serde_json::to_value(&request).unwrap();
    assert!(ShareRequest::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_ok());
    for pointer in ["/configuration/watermark","/configuration/watermark/font","/configuration/watermark/style"] {
        let mut bad=value.clone();*bad.pointer_mut(pointer).unwrap()=serde_json::json!([]);
        assert!(ShareRequest::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err(),"{pointer}");
    }
    let mut bad=value.clone();bad["configuration"]["watermark"]["style"]["position"]=serde_json::json!({"bottom_right":null});
    assert!(ShareRequest::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    for separator in ['\n','\u{2028}','\u{2029}'] {
        let mut bad=value.clone();bad["configuration"]["watermark"]["text"]=serde_json::json!(format!("Creator{separator}Text"));
        assert!(ShareRequest::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
}

#[test]
fn three_source_clean_parent_projects_one_direct_share_input_without_flattening() {
    let mut payload=operation().intent.payload;
    payload.source.source_lineage=(0..3).map(|index|crate::final_video::FinalSourceIdentity{
        id:format!("parent_{index}"),artifact_type:"application/octet-stream".into(),
        sha256:"f".repeat(64),byte_count:10,file_count:1}).collect();
    let direct=crate::final_video::FinalSourceIdentity{id:"source_video".into(),artifact_type:"video/mp4".into(),
        sha256:payload.artifact.sha256.clone(),byte_count:payload.artifact.byte_count,file_count:1};
    assert_eq!(completion_lineage(vec![direct.clone()],&payload).unwrap(),vec![direct.clone()]);
    assert_eq!(payload.source.source_lineage.len(),3);
    assert!(completion_lineage(vec![direct.clone(),direct.clone()],&payload).is_err());
    let mut wrong=direct;wrong.sha256="0".repeat(64);
    assert!(completion_lineage(vec![wrong],&payload).is_err());
}

#[test]
fn canonical_completion_contracts_admit_share_and_retained_watermark_identity() {
    let docs=[
        (include_str!("../../../../docs/contracts/final-video-handoff-v1.schema.json"),"/$defs/artifact/properties/artifact_id/enum"),
        (include_str!("../../../../docs/contracts/final-video-public-summary-v1.schema.json"),"/properties/artifacts/items/properties/artifact_id/enum"),
    ];
    for (bytes,pointer) in docs {
        let contract:serde_json::Value=serde_json::from_str(bytes).unwrap();
        let ids=contract.pointer(pointer).unwrap().as_array().unwrap();
        for id in ["lossless_master","watermarked_delivery","share_video"] {assert!(ids.contains(&serde_json::json!(id)));}
        assert_eq!(contract["properties"]["creative_approval"]["const"],serde_json::json!(COMPLETION_CREATIVE_APPROVAL));
    }
}
