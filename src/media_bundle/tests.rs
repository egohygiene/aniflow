//! Authored synthetic staging-seam controls, NOT RUN. Fake Prepared values are
//! private test inputs, never a public accepted-handle constructor or native proof.
use super::*;
use crate::destination::local;
use crate::destination::posting::PublicReleaseMetadata;
use crate::music_video_recipe::finishing::variants::VariantRole;
use std::path::{Path,PathBuf};
use std::fs;
struct Fixture { _temp:tempfile::TempDir,root:PathBuf,request:Request,prepared:owner::Prepared }
fn fixture(count:usize)->Fixture {
    let temp=tempfile::tempdir().unwrap();let root=temp.path().canonicalize().unwrap();
    let source=root.join("private-canary-inputs");fs::create_dir(&source).unwrap();
    let coordinator=root.join("private-canary-coordinator");fs::create_dir(&coordinator).unwrap();
    let child=root.join("private-canary-child");fs::create_dir(&child).unwrap();
    let parent=root.join("private-canary-clean");fs::create_dir(&parent).unwrap();
    let ids:Vec<_>=(0..count).map(|i|format!("variant-{i}")).collect();
    let request=Request {schema:REQUEST_SCHEMA.into(),coordinator_run_directory:coordinator.clone(),
        selected_variant_ids:ids.clone(),public_metadata:PublicReleaseMetadata {title:"Synthetic".into(),creator:"Fixture".into(),
            release_id:"demo".into(),version:"v1".into(),credits:"".into(),description:None,artwork_references:Vec::new(),provenance_reference:None},
        final_audio_qc:Vec::new(),maximum_bundle_bytes:8_388_608,minimum_free_bytes:0};
    let mut files=Vec::new();let mut members=Vec::new();let mut media_bytes=0;
    for (i,id) in ids.iter().enumerate() {
        let path=source.join(format!("{id}.mp4"));let data=format!("synthetic accepted member {i}");
        fs::write(&path,data.as_bytes()).unwrap();
        let sha=local::hash(data.as_bytes());let size=data.len() as u64;media_bytes+=size;
        let mut a=crate::destination::video::share::tests::operation().intent.payload.artifact;
        a.locator=path.clone();a.sha256=sha.clone();a.byte_count=size;a.video_codec="h264".into();
        let media=Media {width:a.width,height:a.height,frame_count:a.frame_count,frame_rate:a.frame_rate,
            video_interval:a.video_interval,video_duration:a.video_duration,video_codec:a.video_codec,pixel_format:a.pixel_format,
            color_primaries:a.color_primaries,color_transfer:a.color_transfer,color_matrix:a.color_matrix,color_range:a.color_range,
            sample_aspect_ratio:a.sample_aspect_ratio,orientation_degrees:a.orientation_degrees,audio:a.audio,metadata:a.metadata};
        let relative=format!("variants/{id}.mp4");
        members.push(Member {variant_id:id.clone(),role:VariantRole::CleanShare,relative_path:relative.clone(),sha256:sha.clone(),byte_count:size,media,
            acceptance:Acceptance {accepted_binding_sha256:"a".repeat(64),child_plan_sha256:"b".repeat(64),completion_id:"c".repeat(64),
                run_manifest_sha256:"d".repeat(64),delivery_acceptance_sha256:"e".repeat(64),producer_lock_sha256:"a".repeat(64),
                stage_invocation_sha256:"b".repeat(64),stage_checkpoint_sha256:"c".repeat(64),private_report_sha256:"d".repeat(64),
                configuration_binding_scope:"synthetic private seam fixture".into(),native_media_scope:"not native evidence".into()},
            audio_qc:AudioQc {state:AudioQcState::Pending,receipt_sha256:None,measurement_intent_sha256:None,
                measurement_configuration_sha256:None,native_signal_report_sha256:None,integrated_loudness:None,true_peak:None,
                observation_scope:"not measured".into(),goal_evaluation:"pending".into()},
            creative_review:"pending".into(),proof_state:"not_selected".into()});
        files.push((path,relative,(sha,size)));
    }
    let plan=Plan {schema:PLAN_SCHEMA.into(),request_sha256:crate::provider::canonical_sha256(&request).unwrap(),
        parent_binding_sha256:"f".repeat(64),public_metadata:request.public_metadata.clone(),members,
        projected_package_bytes:media_bytes+local::bytes(&request).unwrap().len() as u64+local::DOCUMENT_BYTES,
        package_size_basis:"synthetic logical allowance".into(),publication_ready:false,publication_authority:"none".into(),
        native_qualified:false,publication_gates:"pending".into()};
    Fixture {_temp:temp,root,request,prepared:owner::Prepared {plan,files,protected:vec![source,coordinator,child,parent]}}
}
fn create(f:&Fixture,root:&Path)->Manifest {
    storage::create_prepared(&f.request,root,f.prepared.clone(),&CancellationToken::default(),||Ok(f.prepared.clone())).unwrap()
}
#[test]
fn copied_members_are_exact_private_and_public_projection_excludes_input_paths() {
    let f=fixture(2);let root=f.root.join("bundle");
    let originals:Vec<_>=f.prepared.files.iter().map(|(p,_,_)|fs::read(p).unwrap()).collect();
    let manifest=create(&f,&root);
    assert_eq!(storage::verify_prepared(&root,&f.request,&f.prepared,&CancellationToken::default()).unwrap(),manifest);
    for (i,(source,relative,pin)) in f.prepared.files.iter().enumerate() {
        assert_eq!(fs::read(source).unwrap(),originals[i]);
        assert_eq!(crate::frame_io::identity(&root.join("public").join(relative),8_388_608).unwrap(),*pin);
    }
    let public=fs::read_to_string(root.join("public/bundle.json")).unwrap();
    assert!(!public.contains("private-canary"));assert!(!public.contains("locator"));
    assert!(!manifest.plan.publication_ready && !manifest.plan.native_qualified);
    assert!(!root.join("writer.lock").exists());
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(&root).unwrap().permissions().mode()&0o777,0o700);
        assert_eq!(fs::metadata(root.join("public/variants/variant-0.mp4")).unwrap().permissions().mode()&0o777,0o600);
    }
}
#[test]
fn failed_second_copy_retains_first_and_has_no_completion_marker() {
    let f=fixture(2);let root=f.root.join("partial");
    fs::write(&f.prepared.files[1].0,b"changed accepted source").unwrap();
    assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&CancellationToken::default(),||Ok(f.prepared.clone())).is_err());
    assert!(root.join("public/variants/variant-0.mp4").is_file());
    assert!(!root.join("public/bundle.json").exists());
    assert!(root.join("private/request.json").is_file());
    let partial=status(&root,&CancellationToken::default()).unwrap();
    assert_eq!(partial.integrity,IntegrityState::Incomplete);assert!(partial.manifest.is_none());
}
#[test]
fn cancellation_before_create_or_before_final_commit_never_completes_partial_work() {
    let f=fixture(1);let root=f.root.join("cancel");
    let token=CancellationToken::default();token.cancel();
    assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&token,||Ok(f.prepared.clone())).is_err());
    assert!(!root.exists());
    let token=CancellationToken::default();
    assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&token,||{token.cancel();Ok(f.prepared.clone())}).is_err());
    assert!(root.join("public/variants/variant-0.mp4").exists());
    assert!(!root.join("public/bundle.json").exists());
    assert_eq!(status(&root,&CancellationToken::default()).unwrap().integrity,IntegrityState::Incomplete);
}
#[test]
fn current_owner_or_required_qc_drift_leaves_copies_uncompleted() {
    let f=fixture(1);let root=f.root.join("drift");
    assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&CancellationToken::default(),
        ||Err(invalid("synthetic current owner or pinned QC refusal"))).is_err());
    assert!(!root.join("public/bundle.json").exists());
    assert!(root.join("public/variants/variant-0.mp4").is_file());
}
#[test]
fn completed_member_tamper_and_extra_members_refuse_without_repair() {
    for mutation in 0..3 {
        let f=fixture(1);let root=f.root.join("packet");create(&f,&root);
        let path=root.join("public/variants/variant-0.mp4");
        match mutation {
            0=>fs::write(&path,b"tampered").unwrap(),
            1=>fs::write(root.join("public/secret.pem"),b"private-canary").unwrap(),
            _=>fs::write(root.join("private/unselected.log"),b"private-canary").unwrap(),
        }
        assert!(storage::verify_prepared(&root,&f.request,&f.prepared,&CancellationToken::default()).is_err());
        assert!(root.join("public/bundle.json").is_file());
    }
}
#[test]
fn manifest_membership_traversal_and_noncanonical_mutations_do_not_follow_private_paths() {
    let f=fixture(1);let root=f.root.join("packet");create(&f,&root);
    let sentinel=f.root.join("private-canary-sentinel");fs::write(&sentinel,b"retained").unwrap();
    let marker=root.join("public/bundle.json");
    let mut value:Manifest=local::read(&marker).unwrap();
    value.plan.members[0].relative_path="../../private-canary-sentinel".into();
    fs::write(&marker,local::bytes(&value).unwrap()).unwrap();
    assert!(storage::verify_prepared(&root,&f.request,&f.prepared,&CancellationToken::default()).is_err());
    assert_eq!(fs::read(&sentinel).unwrap(),b"retained");
}
#[test]
fn new_root_must_be_disjoint_and_existing_packets_are_not_overwritten() {
    let f=fixture(1);
    for input in &f.prepared.protected {
        let root=input.join("nested-bundle");
        assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&CancellationToken::default(),||Ok(f.prepared.clone())).is_err());
        assert!(!root.exists());
    }
    let root=f.root.join("packet");create(&f,&root);
    let before=fs::read(root.join("public/bundle.json")).unwrap();
    assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&CancellationToken::default(),||Ok(f.prepared.clone())).is_err());
    assert_eq!(fs::read(root.join("public/bundle.json")).unwrap(),before);
}
#[cfg(unix)]
#[test]
fn symlink_members_and_output_parent_aliases_are_refused() {
    let f=fixture(1);let root=f.root.join("packet");create(&f,&root);
    let member=root.join("public/variants/variant-0.mp4");fs::remove_file(&member).unwrap();
    std::os::unix::fs::symlink(&f.prepared.files[0].0,&member).unwrap();
    assert!(storage::verify_prepared(&root,&f.request,&f.prepared,&CancellationToken::default()).is_err());
    let alias=f.root.join("alias");std::os::unix::fs::symlink(&f.prepared.protected[0],&alias).unwrap();
    assert!(storage::create_prepared(&f.request,&alias.join("packet"),f.prepared.clone(),&CancellationToken::default(),||Ok(f.prepared.clone())).is_err());
}
#[test]
fn complete_audio_subject_join_allows_only_locator_copy_not_clock_profile_or_acceptance_changes() {
    let original=crate::destination::video::share::tests::operation().intent.payload.artifact;
    let mut mapped=original.clone();mapped.locator="/synthetic/mapped.mp4".into();
    assert!(owner::same_subject(&original,&mapped));
    for mutation in 0..5 {
        let mut changed=original.clone();
        match mutation {
            0=>changed.sha256="0".repeat(64),
            1=>changed.byte_count+=1,
            2=>changed.video_interval.start=crate::temporal::RationalTime::new(1,30).unwrap(),
            3=>changed.pixel_format="yuv444p".into(),
            _=>changed.stage_checkpoint_sha256="0".repeat(64),
        }
        assert!(!owner::same_subject(&changed,&mapped));
    }
}
#[test]
fn requests_cannot_supply_acceptance_flags_paths_or_duplicate_selections() {
    let f=fixture(1);let good=serde_json::to_value(&f.request).unwrap();
    assert!(Request::from_json_slice(&serde_json::to_vec(&good).unwrap()).is_ok());
    for mutation in 0..7 {
        let mut bad=good.clone();
        match mutation {
            0=>bad["accepted"]=serde_json::json!(true),
            1=>bad["selected_variant_ids"]=serde_json::json!(["variant-0","variant-0"]),
            2=>bad["coordinator_run_directory"]=serde_json::json!("/private-canary/../bad"),
            3=>bad["public_metadata"]=serde_json::json!(["private-canary"]),
            4=>bad["final_audio_qc"]=serde_json::json!([["private-canary"]]),
            5=>bad["final_audio_qc"]=serde_json::json!([{"variant_id":"unselected","directory":"/private-canary","receipt_sha256":"a".repeat(64)}]),
            _=>bad["maximum_bundle_bytes"]=serde_json::json!("/private-canary"),
        }
        let error=Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).unwrap_err();
        assert!(!error.message().contains("private-canary"));
    }
}
