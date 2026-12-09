//! Synthetic projection/private staging controls, authored and NOT RUN.
//! These fixtures cannot mint public native acceptance, QC or human review.
use super::*;
use crate::destination::{self,posting::PublicReleaseMetadata,MediaInput,MediaFacts,MediaObservation,MediaFile};
use crate::delivery_audio::{policy::Policy,policy_check};
use crate::audio_signal::{AudioSignalMeasurement,AudioSignalUnit,AudioSignalValue,AudioSignalUnavailableReason};
use crate::final_video::{FinalVideoArtifact,FinalVideoHandoff,FinalVideoVariant,FINAL_VIDEO_HANDOFF_V1};
use crate::provider::canonical_sha256;
use std::fs;
use std::path::PathBuf;
fn policy()->Policy {Policy {schema:"aniflow.audio-delivery-policy/v1".into(),id:"synthetic".into(),revision:"1".into(),
    purpose:"private-canary-musical-intent".into(),target_milli_lufs:-14_000,tolerance_milli_lu:500,maximum_true_peak_milli_dbtp:-1000}}
fn metric(unit:AudioSignalUnit,value:AudioSignalValue)->AudioSignalMeasurement {
    AudioSignalMeasurement {unit,scope:crate::audio_analysis::AudioScope{channels:vec![0,1],stem_id:None},value}
}
fn artifact()->FinalVideoArtifact {
    let mut a=crate::destination::video::share::tests::operation().intent.payload.artifact;
    a.artifact_id="delivery".into();a.variant=FinalVideoVariant::DestinationCopy;a.video_codec="h264".into();a
}
fn completion(a:FinalVideoArtifact)->FinalVideoHandoff {
    FinalVideoHandoff {schema:FINAL_VIDEO_HANDOFF_V1.into(),completion_id:"a".repeat(64),plan_sha256:"b".repeat(64),
        run_manifest_sha256:"c".repeat(64),delivery_acceptance_sha256:"d".repeat(64),source_lineage:Vec::new(),artifacts:vec![a],
        creative_approval:"not_performed".into(),publication_authority:"none".into(),proof_state:"not_asserted".into()}
}
#[test]
fn whole_presented_audio_is_selected_explicitly_and_decoded_tail_is_never_a_goal_meter() {
    use crate::delivery_audio::presented_window::PresentedWindowSelection::ExactPresentedAudio;
    let full=crate::temporal::TimeRange::new(crate::temporal::RationalTime::ZERO,crate::temporal::RationalTime::new(2,1).unwrap()).unwrap();
    assert_eq!(goals::exact_scope(None,false,false,full,full,None).unwrap(),Some(MetricScope::CompleteDecodedAudioWithoutTail));
    assert_eq!(goals::exact_scope(None,false,true,full,full,None).unwrap(),None);
    assert_eq!(goals::exact_scope(Some(ExactPresentedAudio),true,true,full,full,Some(full)).unwrap(),Some(MetricScope::ExactCompletePresentedAudio));
    let shortened=crate::temporal::TimeRange::new(full.start,crate::temporal::RationalTime::new(1,1).unwrap()).unwrap();
    assert!(goals::exact_scope(Some(ExactPresentedAudio),true,true,full,full,Some(shortened)).is_err());
    assert!(goals::exact_scope(None,false,false,full,shortened,None).is_err());
    assert!(goals::exact_scope(Some(ExactPresentedAudio),false,false,full,full,None).is_err());
}
#[test]
fn current_policy_results_preserve_outside_and_unavailable_values_without_exposing_private_purpose() {
    let loud=metric(AudioSignalUnit::LoudnessUnitsFullScale,AudioSignalValue::Unavailable{reason:AudioSignalUnavailableReason::SilentInput});
    let peak=metric(AudioSignalUnit::DecibelsTruePeak,AudioSignalValue::Measured{value:-0.5});
    let evaluated=policy_check::compare(&policy(),2,&loud,&peak).unwrap();
    let public=goals::projected_audio(&evaluated,"a".repeat(64),MetricScope::ExactCompletePresentedAudio);
    assert_eq!(public.state,GoalState::OutsideTarget);
    assert_eq!(public.integrated_loudness.as_ref().unwrap().state,policy_check::State::MissingEvidence);
    assert!(matches!(public.integrated_loudness.as_ref().unwrap().value,AudioSignalValue::Unavailable{..}));
    assert_eq!(public.true_peak.as_ref().unwrap().state,policy_check::State::OutsideTarget);
    assert!(!serde_json::to_string(&public).unwrap().contains("private-canary"));
    let unavailable=policy_check::compare(&policy(),2,&loud,
        &metric(AudioSignalUnit::DecibelsTruePeak,AudioSignalValue::Measured{value:-2.0})).unwrap();
    assert_eq!(goals::projected_audio(&unavailable,"a".repeat(64),MetricScope::ExactCompletePresentedAudio).state,GoalState::Unavailable);
}
#[test]
fn exact_native_subject_joins_allow_only_mapped_locator_projection() {
    let native=artifact();let expected=completion(native.clone());let mut mapped=native.clone();mapped.locator="/synthetic/mapped.mp4".into();
    let observation=MediaObservation {input:MediaInput::AcceptedVideo{run_directory:"/synthetic/native".into(),artifact_id:native.artifact_id.clone()},
        file:MediaFile{locator:native.locator.clone(),sha256:native.sha256.clone(),byte_count:native.byte_count},
        facts:MediaFacts::Video{completion:expected.clone(),artifact_id:native.artifact_id.clone()}};
    goals::subject_matches(&observation,&expected,&mapped,None).unwrap();
    for mutation in 0..4 {
        let mut changed=observation.clone();
        match mutation {
            0=>changed.file.locator="/synthetic/same-bytes-unselected.mp4".into(),
            1=>changed.file.byte_count+=1,
            _=>{let MediaFacts::Video{completion,..}=&mut changed.facts else{unreachable!()};
                if mutation==2 {completion.run_manifest_sha256="0".repeat(64);}
                else {completion.artifacts[0].pixel_format="yuv444p".into();}}
        }
        assert!(goals::subject_matches(&changed,&expected,&mapped,None).is_err());
    }
}
fn destination_selection()->DestinationSelection {
    DestinationSelection {evaluated_on:"2026-12-08".parse().unwrap(),profile:destination::DestinationProfile {
        schema:"aniflow.destination-profile/v1".into(),id:"synthetic".into(),revision:"1".into(),destination:destination::Destination::Tiktok,
        route:destination::DeliveryRoute::Manual,evidence:destination::RequirementEvidence {
            source_urls:vec!["https://developers.tiktok.com/doc/content-posting-api-media-transfer-guide".into()],
            checked_on:"2026-12-01".parse().unwrap(),valid_through:"2026-12-02".parse().unwrap(),checked_by:"private-canary-checker".into()},
        maximum_file_bytes:1_000_000,maximum_duration:crate::temporal::RationalTime::new(600,1).unwrap(),require_loudness_evidence:true,
        requirements:destination::MediaRequirements::Video {minimum_axis:2,maximum_axis:16384,required_width:None,required_height:None,
            minimum_frame_rate:crate::temporal::RationalTime::new(1,1).unwrap(),maximum_frame_rate:crate::temporal::RationalTime::new(240,1).unwrap(),
            audio_required:true,maximum_audio_channels:2,require_zero_origin:true,require_matching_audio_extent:false}}}
}
#[test]
fn supplied_destination_missing_evidence_stays_unavailable_and_checker_identity_stays_private() {
    let selected=destination_selection();let a=artifact();
    let request=destination::PreflightRequest{schema:"aniflow.destination-preflight-request/v1".into(),
        input:MediaInput::AcceptedVideo{run_directory:"/private-canary/native".into(),artifact_id:a.artifact_id.clone()},
        profile:selected.profile.clone(),evaluated_on:selected.evaluated_on};
    let report=destination::PreflightReport {schema:"aniflow.destination-preflight/v1".into(),preflight_sha256:"a".repeat(64),
        payload:destination::PreflightPayload {request:request.clone(),profile_sha256:canonical_sha256(&selected.profile).unwrap(),
            media:MediaObservation {input:request.input,file:MediaFile{locator:a.locator.clone(),sha256:a.sha256.clone(),byte_count:a.byte_count},
                facts:MediaFacts::Video{completion:completion(a.clone()),artifact_id:a.artifact_id}},
            checks:vec![destination::RequirementCheck{id:"requirement_dates".into(),state:destination::CheckState::MissingEvidence,
                reason:"private-canary-unselected-native-detail".into()}],disposition:destination::PreflightDisposition::MissingEvidence,
            requirement_authority:"operator_supplied".into(),creative_approval:"not_performed".into(),publication_authority:"none".into()}};
    let projected=goals::projected_destination(&report,&selected);
    assert_eq!(projected.state,GoalState::Unavailable);assert_eq!(projected.disposition,Some(destination::PreflightDisposition::MissingEvidence));
    assert!(!serde_json::to_string(&projected).unwrap().contains("private-canary"));
}
struct Fixture{_temp:tempfile::TempDir,root:PathBuf,request:Request,prepared:owner::Prepared}
fn fixture(state:GoalState)->Fixture {
    use crate::destination::local;
    use crate::music_video_recipe::finishing::variants::VariantRole;
    let temp=tempfile::tempdir().unwrap();let root=temp.path().canonicalize().unwrap();
    let source=root.join("private-canary-inputs");fs::create_dir(&source).unwrap();
    let coordinator=root.join("private-canary-coordinator");fs::create_dir(&coordinator).unwrap();
    let path=source.join("clean.mp4");let bytes=b"synthetic accepted-member staging seam";fs::write(&path,bytes).unwrap();let sha=local::hash(bytes);
    let metadata=PublicReleaseMetadata{title:"Synthetic".into(),creator:"Fixture".into(),release_id:"demo".into(),version:"1".into(),
        credits:String::new(),description:None,artwork_references:Vec::new(),provenance_reference:None};
    let legacy=super::super::Request{schema:super::super::REQUEST_SCHEMA.into(),coordinator_run_directory:coordinator.clone(),
        selected_variant_ids:vec!["clean".into()],public_metadata:metadata.clone(),final_audio_qc:Vec::new(),maximum_bundle_bytes:8_388_608,minimum_free_bytes:0};
    let qc_root=root.join("private-canary-goal-qc");fs::create_dir(&qc_root).unwrap();
    let goal_qc=if state==GoalState::Pending{None}else{Some(QcSelection{directory:qc_root.clone(),receipt_sha256:"a".repeat(64)})};
    let request=Request{schema:REQUEST_SCHEMA.into(),bundle:BundleRequest::Variants{request:legacy},
        goals:vec![GoalSelection{variant_id:"clean".into(),final_audio_qc:goal_qc.clone(),audio_policy:Some(policy()),destination:None}]};
    let member=super::super::Member{variant_id:"clean".into(),role:VariantRole::Clean,relative_path:"variants/clean.mp4".into(),sha256:sha.clone(),byte_count:bytes.len()as u64,
        media:super::super::owner::media(&artifact()),acceptance:super::super::Acceptance{accepted_binding_sha256:"a".repeat(64),child_plan_sha256:"b".repeat(64),
            completion_id:"c".repeat(64),run_manifest_sha256:"d".repeat(64),delivery_acceptance_sha256:"e".repeat(64),producer_lock_sha256:"a".repeat(64),
            stage_invocation_sha256:"b".repeat(64),stage_checkpoint_sha256:"c".repeat(64),private_report_sha256:"d".repeat(64),
            configuration_binding_scope:"private synthetic seam".into(),native_media_scope:"not native proof".into()},
        audio_qc:super::super::AudioQc{state:super::super::AudioQcState::Pending,receipt_sha256:None,measurement_intent_sha256:None,
            measurement_configuration_sha256:None,native_signal_report_sha256:None,integrated_loudness:None,true_peak:None,
            observation_scope:"not selected by source owner".into(),goal_evaluation:"not evaluated by source owner".into()},
        creative_review:"pending".into(),proof_state:"not_selected".into()};
    let base=super::super::Plan{schema:super::super::PLAN_SCHEMA.into(),request_sha256:"a".repeat(64),parent_binding_sha256:"b".repeat(64),
        public_metadata:metadata,members:vec![member],projected_package_bytes:2_098_000,package_size_basis:"synthetic seam".into(),
        publication_ready:false,publication_authority:"none".into(),native_qualified:false,publication_gates:"pending".into()};
    let goal=VariantGoals{variant_id:"clean".into(),variant_binding_sha256:"a".repeat(64),parent_binding_sha256:"b".repeat(64),subject_sha256:sha.clone(),
        subject_bytes:bytes.len()as u64,native_completion_id:"c".repeat(64),native_plan_sha256:"d".repeat(64),goal_selection_sha256:"e".repeat(64),
        qc_receipt_sha256:goal_qc.as_ref().map(|q|q.receipt_sha256.clone()),qc_configuration_sha256:goal_qc.as_ref().map(|_|"a".repeat(64)),
        audio:if state==GoalState::Pending {AudioGoal{state,reason:AudioReason::MissingGoalQc,policy_sha256:Some(policy().identity_sha256().unwrap()),
            assessment_sha256:None,metric_scope:None,integrated_loudness:None,true_peak:None}}else{
            let loud=metric(AudioSignalUnit::LoudnessUnitsFullScale,if state==GoalState::Unavailable{
                AudioSignalValue::Unavailable{reason:AudioSignalUnavailableReason::SilentInput}}else{AudioSignalValue::Measured{value:-14.0}});
            let peak=metric(AudioSignalUnit::DecibelsTruePeak,AudioSignalValue::Measured{value:if state==GoalState::OutsideTarget{-0.5}else{-2.0}});
            goals::projected_audio(&policy_check::compare(&policy(),2,&loud,&peak).unwrap(),"a".repeat(64),MetricScope::ExactCompletePresentedAudio)
        },
        destination:DestinationGoal{state:GoalState::Pending,destination:None,profile_sha256:None,preflight_sha256:None,evaluated_on:None,disposition:None,checks:Vec::new()},
        authority:"private synthetic seam; no native proof".into()};
    let plan=Plan{schema:PLAN_SCHEMA.into(),request_sha256:canonical_sha256(&request).unwrap(),source_bundle_plan:BundlePlan::Variants{plan:base},
        goals:vec![goal],projected_package_bytes:bytes.len()as u64+local::bytes(&request).unwrap().len()as u64+local::DOCUMENT_BYTES,
        package_size_basis:"synthetic seam".into(),native_qualified:false,creative_approval:"not_performed".into(),publication_authority:"none".into(),publication_ready:false};
    Fixture{_temp:temp,root,request,prepared:owner::Prepared{plan,files:vec![(path,"variants/clean.mp4".into(),(sha,bytes.len()as u64))],protected:vec![source,coordinator,qc_root]}}
}
#[test]
fn goal_request_keeps_both_old_profiles_valid_and_rejects_unselected_ids_and_approval_flags() {
    let f=fixture(GoalState::Pending);f.request.validate().unwrap();
    let BundleRequest::Variants{request:legacy}=&f.request.bundle else{unreachable!()};
    let old=serde_json::to_vec(legacy).unwrap();assert_eq!(super::super::Request::from_json_slice(&old).unwrap(),*legacy);
    let mut archive=f.request.clone();archive.bundle=BundleRequest::Archive{request:super::super::v2::Request {
        schema:super::super::v2::REQUEST_SCHEMA.into(),coordinator_run_directory:legacy.coordinator_run_directory.clone(),
        selected_variant_ids:legacy.selected_variant_ids.clone(),include_archival_master:true,reviewed_srt:None,
        public_metadata:legacy.public_metadata.clone(),final_audio_qc:Vec::new(),maximum_bundle_bytes:legacy.maximum_bundle_bytes,minimum_free_bytes:0}};
    assert!(Request::from_json_slice(&serde_json::to_vec(&archive).unwrap()).is_ok());
    let good=serde_json::to_value(&f.request).unwrap();
    for mutation in 0..5 {
        let mut bad=good.clone();
        match mutation {0=>bad["approved"]=serde_json::json!(true),1=>bad["goals"][0]["variant_id"]=serde_json::json!("unselected"),
            2=>bad["goals"][0]["audio_policy"]=serde_json::Value::Null,3=>bad["bundle"]["request"]["selected_variant_ids"]=serde_json::json!([]),
            _=>bad["goals"][0]["final_audio_qc"]=serde_json::json!({"directory":"/private-canary/../escape","receipt_sha256":"a".repeat(64)})}
        let error=Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).unwrap_err();assert!(!error.message().contains("private-canary"));
    }
    assert!(super::plan(&f.request,&CancellationToken::default()).is_err());
}
#[test]
fn pending_and_outside_goals_are_inspectable_integrity_records_without_becoming_publishing_approval() {
    use crate::destination::local;
    for state in [GoalState::Pending,GoalState::OutsideTarget,GoalState::Unavailable] {
        let f=fixture(state);let root=f.root.join("packet");
        let saved=storage::create_prepared(&f.request,&root,f.prepared.clone(),&CancellationToken::default(),||Ok(f.prepared.clone())).unwrap();
        assert_eq!(saved.plan.goals[0].audio.state,state);assert!(!saved.plan.publication_ready&&!saved.plan.native_qualified);
        assert_eq!(storage::verify_prepared(&root,&f.request,&f.prepared,&CancellationToken::default()).unwrap(),saved);
        assert_eq!(fs::read(&f.prepared.files[0].0).unwrap(),fs::read(root.join("public/variants/clean.mp4")).unwrap());
        assert!(!fs::read_to_string(root.join("public/bundle.json")).unwrap().contains("private-canary"));
        assert!(fs::read_to_string(root.join("private/request.json")).unwrap().contains("private-canary-musical-intent"));
        assert_eq!(local::read::<Manifest>(&root.join("public/bundle.json")).unwrap(),saved);
    }
}
#[test]
fn current_goal_configuration_or_receipt_drift_prevents_marker_and_retains_media() {
    let f=fixture(GoalState::Pending);
    for mutation in 0..2 {
        let root=f.root.join(format!("drift-{mutation}"));let mut changed=f.prepared.clone();
        if mutation==0{changed.plan.goals[0].goal_selection_sha256="0".repeat(64)}
        else{changed.plan.goals[0].qc_receipt_sha256=Some("0".repeat(64));}
        assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&CancellationToken::default(),||Ok(changed.clone())).is_err());
        assert!(root.join("public/variants/clean.mp4").exists());assert!(!root.join("public/bundle.json").exists());
        assert_eq!(storage::status(&root,&CancellationToken::default()).unwrap().integrity,super::super::IntegrityState::Incomplete);
    }
}
#[test]
fn cancellation_or_member_tampering_cannot_promote_a_goal_packet() {
    let f=fixture(GoalState::Pending);let root=f.root.join("cancel");let token=CancellationToken::default();
    assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&token,||{token.cancel();Ok(f.prepared.clone())}).is_err());
    assert!(!root.join("public/bundle.json").exists());assert!(root.join("public/variants/clean.mp4").exists());
    let root=f.root.join("packet");
    storage::create_prepared(&f.request,&root,f.prepared.clone(),&CancellationToken::default(),||Ok(f.prepared.clone())).unwrap();
    fs::write(root.join("public/variants/clean.mp4"),b"changed final bytes").unwrap();
    assert!(storage::verify_prepared(&root,&f.request,&f.prepared,&CancellationToken::default()).is_err());
}
#[test]
fn raw_destination_enum_and_record_forms_match_the_closed_goal_contract() {
    let mut f=fixture(GoalState::Pending);
    f.request.goals[0].destination=Some(destination_selection());f.request.goals[0].audio_policy=None;
    let good=serde_json::to_value(&f.request).unwrap();
    assert!(Request::from_json_slice(&serde_json::to_vec(&good).unwrap()).is_ok());
    for mutation in 0..7 {
        let mut bad=good.clone();let p=&mut bad["goals"][0]["destination"]["profile"];
        match mutation {
            0=>p["destination"]=serde_json::json!({"tiktok":null}),
            1=>p["route"]=serde_json::json!({"manual":null}),
            2=>p["requirements"]["kind"]=serde_json::json!({"video":null}),
            3=>p["maximum_duration"]=serde_json::json!([600,1]),
            4=>p["requirements"]["minimum_frame_rate"]=serde_json::json!([1,1]),
            5=>p["evidence"]=serde_json::json!([]),
            _=>{p["destination"]=serde_json::json!("soundcloud");
                p["requirements"]=serde_json::json!({"kind":"pcm","sample_rates_hz":[48000],"channels":[2],"encodings":[{"pcm16":null}]});}
        }
        assert!(Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
}
