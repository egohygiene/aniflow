//! Authored full v3 controls with a synthetic local client; never real calendars.
//! Compiler/runtime execution is deferred by the user.
#![cfg(unix)]
use aniflow::{CancellationToken, release_evidence::{self as evidence, ots::calendar}};
use std::{fs, path::PathBuf};
use std::os::unix::fs::PermissionsExt;
fn unhex(s:&str)->Vec<u8>{(0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()}
#[test]
fn completed_v3_candidate_uses_final_published_paths_rejects_stale_resume_and_rechecks_bytes() {
    let temp=tempfile::tempdir().unwrap();let root=temp.path().canonicalize().unwrap();
    let source=root.join("source.bin");let bytes=b"synthetic exact archival bytes";
    fs::write(&source,bytes).unwrap();use sha2::{Digest,Sha256};let hash=format!("{:x}",Sha256::digest(bytes));
    let bundle=root.join("bundle");let seal=evidence::seal(&evidence::EvidenceRequest {
        schema:"aniflow.release-evidence-request/v1".into(),release_id:"fixture".into(),version:"v1".into(),
        subjects:vec![evidence::SubjectSelection{id:"subject".into(),role:evidence::SubjectRole::FinalDelivery,
            visibility:aniflow::destination::posting::MemberVisibility::Private,parents:vec![],
            input:evidence::SubjectInput::DeclaredFile{file:source.clone(),expected_sha256:hash.clone(),maximum_bytes:4096,declared_origin:"synthetic".into()}}],
        maximum_bundle_bytes:16_777_216,minimum_free_bytes:0
    },&bundle,&CancellationToken::default()).unwrap();
    let mut proof=b"\x00OpenTimestamps\x00\x00Proof\x00\xbf\x89\xe2\xe8\x84\xe8\x92\x94".to_vec();
    proof.extend([1,8]);proof.extend(unhex(&hash));let uri=b"https://unfollowed.example";
    proof.push(0);proof.extend([0x83,0xdf,0xe3,0x0d,0x2e,0xf9,0x0c,0x8e]);proof.push((uri.len()+1) as u8);proof.push(uri.len() as u8);proof.extend(uri);
    let supplied=root.join("fixture.ots");fs::write(&supplied,&proof).unwrap();
    let client=root.join("ots");let script=format!("#!/bin/sh\n/bin/cp '{}' subject.bin.ots\nexit 0\n",supplied.display());
    fs::write(&client,script.as_bytes()).unwrap();fs::set_permissions(&client,fs::Permissions::from_mode(0o700)).unwrap();
    let request=calendar::Request::from_json_slice(&serde_json::to_vec(&serde_json::json!({
        "schema":"aniflow.ots-calendar-request/v1","source":{"kind":"stamp","bundle_directory":bundle,
            "manifest_sha256":seal.subject_manifest_sha256,"subject":{"kind":"subject","id":"subject"},"minimum_calendar_replies":1},
        "client":{"executable":client,"version":"0.8.0","sha256":format!("{:x}",Sha256::digest(script.as_bytes()))},
        "client_source_revision":"f3a9e92e4dcb89ed93396d71ec808b3290a438c4",
        "provider_executable":PathBuf::from(env!("CARGO_BIN_EXE_aniflow")),"calendars":["https://selected.example"],
        "network_authorization":"selected_calendars_only","calendar_timeout_seconds":1,"timeout_milliseconds":10000,
        "maximum_working_bytes":33554432,"minimum_free_bytes":0
    })).unwrap()).unwrap();
    let parent=root.join("runs");fs::create_dir(&parent).unwrap();let token=CancellationToken::default();
    let outcome=calendar::run(request.clone(),&parent,&token,|_|{}).unwrap();
    let report=calendar::observe(&outcome.run_directory,&token).unwrap();
    assert_eq!(report.proof_sha256,format!("{:x}",Sha256::digest(&proof)));assert_eq!(report.timestamp_state,"not_verified");
    assert_eq!(report.candidate_state,calendar::CandidateState::PendingCalendar);
    assert_eq!(outcome.executed_stages,vec!["ots_calendar"]);
    let mut stale=request.clone();stale.calendars=vec!["https://different.example".into()];
    assert!(calendar::resume(stale,&outcome.run_directory,&token,|_|{}).is_err());
    let current=aniflow::status_v3(&outcome.run_directory).unwrap();let proof=current.payload.outputs.iter().find(|a|a.id=="calendar_proof").unwrap();
    let published=outcome.run_directory.join(proof.relative_path.as_ref().unwrap());fs::write(&published,b"changed current proof").unwrap();
    assert!(calendar::observe(&outcome.run_directory,&token).is_err());
}
