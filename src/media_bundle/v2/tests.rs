//! Synthetic private staging seam controls, authored and NOT RUN.
//! Prepared fixtures grant no public/native acceptance.
use super::*;
use crate::destination::local;
use crate::destination::posting::PublicReleaseMetadata;
use crate::final_video::{FinalVideoHandoff, FINAL_VIDEO_HANDOFF_V1};
use std::fs;
use std::path::{Path, PathBuf};
struct Fixture {
    _temp: tempfile::TempDir, root: PathBuf, request: Request, prepared: owner::Prepared,
}
fn fixture(master: bool, srt: bool) -> Fixture {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let source = root.join("private-canary-inputs"); fs::create_dir(&source).unwrap();
    let coordinator = root.join("private-canary-coordinator"); fs::create_dir(&coordinator).unwrap();
    let recipe = root.join("private-canary-recipe"); fs::create_dir(&recipe).unwrap();
    let metadata = PublicReleaseMetadata { title:"Synthetic".into(), creator:"Fixture".into(),
        release_id:"fixture".into(), version:"v2".into(), credits:String::new(), description:None,
        artwork_references:Vec::new(), provenance_reference:None };
    let request = Request { schema:REQUEST_SCHEMA.into(),coordinator_run_directory:coordinator.clone(),
        selected_variant_ids:Vec::new(),include_archival_master:master,
        reviewed_srt:srt.then(||ReviewedSrtSelection{recipe_run_directory:recipe.clone()}),
        public_metadata:metadata.clone(),final_audio_qc:Vec::new(),maximum_bundle_bytes:8_388_608,minimum_free_bytes:0 };
    let mut files = Vec::new();
    let artifact = crate::destination::video::share::tests::operation().intent.payload.artifact;
    let archival_master = if master {
        let data=b"synthetic retained lossless master";
        let path=source.join("clean-master.mkv");fs::write(&path,data).unwrap();
        let hash=local::hash(data);
        files.push((path,"archive/clean-master.mkv".into(),(hash.clone(),data.len() as u64)));
        let mut media=super::super::owner::media(&artifact);media.video_codec="ffv1".into();media.pixel_format="gbrp".into();
        Some(ArchivalMaster {relative_path:"archive/clean-master.mkv".into(),sha256:hash,byte_count:data.len() as u64,media,
            acceptance:ParentAcceptance {accepted_binding_sha256:"a".repeat(64),completion_id:"b".repeat(64),
                plan_sha256:"c".repeat(64),run_manifest_sha256:"d".repeat(64),delivery_acceptance_sha256:"e".repeat(64),
                artifact_id:"master".into(),producer_lock_sha256:"a".repeat(64),stage_invocation_sha256:"b".repeat(64),
                stage_checkpoint_sha256:"c".repeat(64),private_report_sha256:"d".repeat(64),observation_scope:"synthetic private seam; no native proof".into()},
            audio_qc:"pending".into(),creative_review:"pending".into(),proof_state:"not_selected".into()})
    }else{None};
    let reviewed_srt=if srt {
        let data=b"1\n00:00:00,000 --> 00:00:01,000\nSynthetic lyric\n";
        let path=source.join("lyrics.srt");fs::write(&path,data).unwrap();let hash=local::hash(data);
        files.push((path,"sidecars/lyrics.srt".into(),(hash.clone(),data.len() as u64)));
        Some(ReviewedSrt {relative_path:"sidecars/lyrics.srt".into(),sha256:hash,byte_count:data.len() as u64,
            attachment_sha256:"a".repeat(64),recipe_intent_sha256:"b".repeat(64),assembly_manifest_sha256:"c".repeat(64),
            audio_receipt_sha256:"d".repeat(64),delivery_receipt_sha256:"e".repeat(64),request_sha256:"a".repeat(64),
            input_sha256:"b".repeat(64),timeline_sha256:"c".repeat(64),words_review_sha256:"d".repeat(64),timing_review_sha256:"e".repeat(64),
            offset:crate::temporal::RationalTime::new(0,1).unwrap(),delivery_extent:artifact.video_interval,
            loss_count:0,loss_kinds:Vec::new(),carrier_omissions:Vec::new(),review_scope:"synthetic current private seam".into(),
            render_review:"not_performed".into()})
    }else{None};
    files.sort_by(|a,b|a.1.cmp(&b.1));
    let total=files.iter().map(|(_,_,(_,n))|*n).sum::<u64>()+local::bytes(&request).unwrap().len() as u64+local::DOCUMENT_BYTES;
    let plan=Plan {schema:PLAN_SCHEMA.into(),request_sha256:crate::provider::canonical_sha256(&request).unwrap(),
        parent_binding_sha256:"f".repeat(64),public_metadata:metadata,variants:Vec::new(),archival_master,reviewed_srt,
        projected_package_bytes:total,package_size_basis:"synthetic logical bytes".into(),publication_ready:false,
        publication_authority:"none".into(),native_qualified:false,publication_gates:"pending".into()};
    Fixture {_temp:temp,root,request,prepared:owner::Prepared{plan,files,protected:vec![source,coordinator,recipe]}}
}
fn create(f:&Fixture,root:&Path)->Manifest {
    storage::create_prepared(&f.request,root,f.prepared.clone(),&CancellationToken::default(),||Ok(f.prepared.clone())).unwrap()
}
#[test]
fn master_only_and_srt_only_are_explicit_distinct_exact_private_packets() {
    for (master,srt) in [(true,false),(false,true),(true,true)] {
        let f=fixture(master,srt);let root=f.root.join("packet");
        assert!(f.request.variants_request().is_none());f.request.validate().unwrap();
        let original:Vec<_>=f.prepared.files.iter().map(|(p,_,_)|fs::read(p).unwrap()).collect();
        let manifest=create(&f,&root);
        assert_eq!(storage::verify_prepared(&root,&f.request,&f.prepared,&CancellationToken::default()).unwrap(),manifest);
        for (i,(source,relative,pin)) in f.prepared.files.iter().enumerate() {
            assert_eq!(fs::read(source).unwrap(),original[i]);
            assert_eq!(crate::frame_io::identity(&root.join("public").join(relative),8_388_608).unwrap(),*pin);
        }
        let public=fs::read_to_string(root.join("public/bundle.json")).unwrap();
        assert!(!public.contains("private-canary"));assert!(!public.contains("locator"));
        assert!(!manifest.plan.publication_ready && !manifest.plan.native_qualified);
        assert_eq!(manifest.plan.archival_master.is_some(),master);assert_eq!(manifest.plan.reviewed_srt.is_some(),srt);
    }
}
#[test]
fn legacy_selection_is_valid_only_when_nonempty_and_has_no_archive_wire_fields() {
    let mut f=fixture(true,false);
    assert!(f.request.variants_request().is_none());
    f.request.selected_variant_ids.push("clean".into());
    let legacy=f.request.variants_request().unwrap();legacy.validate().unwrap();
    let wire=serde_json::to_value(&legacy).unwrap();
    assert_eq!(wire["schema"],super::super::REQUEST_SCHEMA);
    assert!(wire.get("include_archival_master").is_none()&&wire.get("reviewed_srt").is_none());
    assert_eq!(super::super::Request::from_json_slice(&serde_json::to_vec(&wire).unwrap()).unwrap(),legacy);
    assert!(super::super::Request::from_json_slice(&serde_json::to_vec(&f.request).unwrap()).is_err());
}
#[test]
fn changed_second_copy_retains_the_master_without_a_completion_marker() {
    let f=fixture(true,true);let root=f.root.join("partial");
    fs::write(&f.prepared.files[1].0,b"changed lyric export").unwrap();
    assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&CancellationToken::default(),||Ok(f.prepared.clone())).is_err());
    assert!(root.join("public/archive/clean-master.mkv").is_file());
    assert!(!root.join("public/bundle.json").exists());
    let status=storage::status(&root,&CancellationToken::default()).unwrap();
    assert_eq!(status.integrity,super::super::IntegrityState::Incomplete);assert!(status.manifest.is_none());
    assert!(!status.publication_ready);
}
#[test]
fn changed_word_timing_or_parent_authority_cannot_complete_staged_bytes() {
    for mutation in 0..3 {
        let f=fixture(true,true);let root=f.root.join("drift");let mut changed=f.prepared.clone();
        match mutation {
            0=>changed.plan.reviewed_srt.as_mut().unwrap().words_review_sha256="0".repeat(64),
            1=>changed.plan.reviewed_srt.as_mut().unwrap().timing_review_sha256="0".repeat(64),
            _=>changed.plan.archival_master.as_mut().unwrap().acceptance.completion_id="0".repeat(64),
        }
        assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&CancellationToken::default(),||Ok(changed.clone())).is_err());
        assert!(root.join("public/sidecars/lyrics.srt").exists());assert!(!root.join("public/bundle.json").exists());
    }
}
#[test]
fn cancellation_never_promotes_precommit_master_and_srt_presence() {
    let f=fixture(true,true);let root=f.root.join("cancel");let token=CancellationToken::default();token.cancel();
    assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&token,||Ok(f.prepared.clone())).is_err());
    assert!(!root.exists());
    let token=CancellationToken::default();
    assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&token,||{token.cancel();Ok(f.prepared.clone())}).is_err());
    assert!(root.join("public/archive/clean-master.mkv").exists());assert!(!root.join("public/bundle.json").exists());
}
#[test]
fn tampered_master_srt_extra_private_or_public_members_refuse_without_repair() {
    for mutation in 0..4 {
        let f=fixture(true,true);let root=f.root.join("packet");create(&f,&root);
        match mutation {
            0=>fs::write(root.join("public/archive/clean-master.mkv"),b"changed").unwrap(),
            1=>fs::write(root.join("public/sidecars/lyrics.srt"),b"unreviewed").unwrap(),
            2=>fs::write(root.join("public/sidecars/private-review.json"),b"private-canary").unwrap(),
            _=>fs::write(root.join("private/extra.json"),b"private-canary").unwrap(),
        }
        assert!(storage::verify_prepared(&root,&f.request,&f.prepared,&CancellationToken::default()).is_err());
        assert!(root.join("public/bundle.json").exists());
    }
}
#[test]
fn manifest_traversal_does_not_follow_or_rewrite_an_unselected_file() {
    let f=fixture(true,true);let root=f.root.join("packet");create(&f,&root);
    let sentinel=f.root.join("private-canary-sentinel");fs::write(&sentinel,b"retained").unwrap();
    let marker=root.join("public/bundle.json");let mut saved:Manifest=local::read(&marker).unwrap();
    saved.plan.reviewed_srt.as_mut().unwrap().relative_path="../../private-canary-sentinel".into();
    fs::write(&marker,local::bytes(&saved).unwrap()).unwrap();
    assert!(storage::verify_prepared(&root,&f.request,&f.prepared,&CancellationToken::default()).is_err());
    assert_eq!(fs::read(&sentinel).unwrap(),b"retained");
}
#[test]
fn input_overlap_existing_packets_and_symlink_aliases_never_authorize_replacement() {
    let f=fixture(true,true);
    for input in &f.prepared.protected {
        let root=input.join("new-bundle");
        assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&CancellationToken::default(),||Ok(f.prepared.clone())).is_err());
        assert!(!root.exists());
    }
    let root=f.root.join("packet");create(&f,&root);let saved=fs::read(root.join("public/bundle.json")).unwrap();
    assert!(storage::create_prepared(&f.request,&root,f.prepared.clone(),&CancellationToken::default(),||Ok(f.prepared.clone())).is_err());
    assert_eq!(fs::read(root.join("public/bundle.json")).unwrap(),saved);
    #[cfg(unix)] {
        let member=root.join("public/sidecars/lyrics.srt");fs::remove_file(&member).unwrap();
        std::os::unix::fs::symlink(&f.prepared.files[1].0,&member).unwrap();
        assert!(storage::verify_prepared(&root,&f.request,&f.prepared,&CancellationToken::default()).is_err());
        let alias=f.root.join("alias");std::os::unix::fs::symlink(&f.prepared.protected[0],&alias).unwrap();
        assert!(storage::create_prepared(&f.request,&alias.join("new"),f.prepared.clone(),&CancellationToken::default(),||Ok(f.prepared.clone())).is_err());
    }
}
#[test]
fn full_recipe_and_assembly_identity_must_match_even_when_master_bytes_match() {
    let artifact=crate::destination::video::share::tests::operation().intent.payload.artifact;
    let expected=FinalVideoHandoff {schema:FINAL_VIDEO_HANDOFF_V1.into(),completion_id:"a".repeat(64),plan_sha256:"b".repeat(64),
        run_manifest_sha256:"c".repeat(64),delivery_acceptance_sha256:"d".repeat(64),source_lineage:Vec::new(),artifacts:vec![artifact],
        creative_approval:"not_asserted".into(),publication_authority:"none".into(),proof_state:"not_asserted".into()};
    owner::exact_recipe_parent(&expected,&expected,&expected).unwrap();
    for mutation in 0..3 {
        let mut changed=expected.clone();
        match mutation {
            0=>changed.run_manifest_sha256="0".repeat(64),
            1=>changed.artifacts[0].video_interval.start=crate::temporal::RationalTime::new(1,30).unwrap(),
            _=>changed.delivery_acceptance_sha256="0".repeat(64),
        }
        assert!(owner::exact_recipe_parent(&expected,&changed,&expected).is_err());
        assert!(owner::exact_recipe_parent(&expected,&expected,&changed).is_err());
    }
}
#[test]
fn missing_native_authority_and_caller_flags_never_adopt_loose_master_or_srt() {
    let f=fixture(true,true);let root=f.root.join("unaccepted");
    assert!(super::plan(&f.request,&CancellationToken::default()).is_err());
    assert!(super::create(&f.request,&root,&CancellationToken::default()).is_err());assert!(!root.exists());
    let good=serde_json::to_value(&f.request).unwrap();
    for mutation in 0..6 {
        let mut bad=good.clone();
        match mutation {
            0=>bad["accepted"]=serde_json::json!(true),
            1=>bad["reviewed_srt"]["words_approved"]=serde_json::json!(true),
            2=>bad["include_archival_master"]=serde_json::json!("true"),
            3=>{bad["include_archival_master"]=serde_json::json!(false);bad["reviewed_srt"]=serde_json::Value::Null;},
            4=>bad["reviewed_srt"]["recipe_run_directory"]=serde_json::json!("/private-canary/../escape"),
            _=>bad["selected_variant_ids"]=serde_json::json!(["duplicate","duplicate"]),
        }
        let error=Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).unwrap_err();
        assert!(!error.message().contains("private-canary"));
    }
}
