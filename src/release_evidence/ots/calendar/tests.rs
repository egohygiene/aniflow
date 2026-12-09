//! Authored isolated synthetic controls; no native/network tests have been run.
use super::*;
use crate::release_evidence::{self as evidence, detached};
use std::fs;
fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()
}
fn proof(subject: &str, suffix: &str, bitcoin: bool) -> Vec<u8> {
    let mut b = super::super::MAGIC.to_vec(); b.extend([1,8]); b.extend(unhex(subject));
    if bitcoin { b.push(0); b.extend(super::super::BITCOIN); b.extend([1,42]); }
    else { let uri=format!("https://{suffix}.example"); b.push(0); b.extend(super::super::PENDING);
        b.push((uri.len()+1) as u8); b.push(uri.len() as u8); b.extend(uri.as_bytes()); }
    b
}
struct Fixture { _temp: tempfile::TempDir, root: PathBuf, request: Request, original: PathBuf, bundle: PathBuf, candidate: PathBuf }
#[cfg(unix)]
fn fixture(upgrade: bool, exit_code: i32) -> Fixture {
    use std::os::unix::fs::PermissionsExt;
    let temp=tempfile::tempdir().unwrap(); let root=temp.path().canonicalize().unwrap();
    let original=root.join("private-subject"); fs::write(&original,b"synthetic archival subject; not media acceptance").unwrap();
    let hash=local::hash(&fs::read(&original).unwrap()); let bundle=root.join("bundle");
    let seal=evidence::seal(&evidence::EvidenceRequest { schema:"aniflow.release-evidence-request/v1".into(),
        release_id:"fixture".into(),version:"v1".into(),subjects:vec![evidence::SubjectSelection {
            id:"subject".into(),role:evidence::SubjectRole::FinalDelivery,
            visibility:crate::destination::posting::MemberVisibility::Private,parents:vec![],
            input:evidence::SubjectInput::DeclaredFile {file:original.clone(),expected_sha256:hash.clone(),
                maximum_bytes:4096,declared_origin:"synthetic".into()} }],
        maximum_bundle_bytes:16_777_216,minimum_free_bytes:0 },&bundle,&CancellationToken::default()).unwrap();
    let candidate=root.join("candidate-source.ots");
    let mut current=proof(&hash,"new-calendar",false);
    if upgrade {
        let old=proof(&hash,"old-calendar",false); let header=super::super::MAGIC.len()+2+32;
        let mut merged=current[..header].to_vec(); merged.push(0xff); merged.extend(&old[header..]); merged.extend(&current[header..]); current=merged;
    }
    fs::write(&candidate,current).unwrap();
    let client=root.join("ots");
    let body=format!("#!/bin/sh\n/bin/echo synthetic-diagnostic\ncase \"$*\" in\n *stamp*) /bin/cp '{}' subject.bin.ots ;;\n *upgrade*) /bin/mv candidate.ots candidate.ots.bak; /bin/cp '{}' candidate.ots ;;\nesac\nexit {}\n",candidate.display(),candidate.display(),exit_code);
    fs::write(&client,body).unwrap(); fs::set_permissions(&client,fs::Permissions::from_mode(0o700)).unwrap();
    let source=if upgrade {
        let supplied=root.join("original-proof.ots"); let old=proof(&hash,"old-calendar",false); fs::write(&supplied,&old).unwrap();
        let pair=root.join("pair"); let receipt=detached::retain(&detached::ProofRetentionRequest {
            schema:"aniflow.detached-proof-retention-request/v1".into(),bundle_directory:bundle.clone(),
            manifest_sha256:seal.subject_manifest_sha256,subject:ProofSubject::Subject{id:"subject".into()},
            proof_file:supplied,expected_proof_sha256:local::hash(&old),previous:None,maximum_subject_bytes:4096,minimum_free_bytes:0
        },&pair,&CancellationToken::default()).unwrap();
        Source::Upgrade {retained_directory:pair,receipt_sha256:local::hash(&local::bytes(&receipt).unwrap())}
    } else { Source::Stamp {bundle_directory:bundle.clone(),manifest_sha256:seal.subject_manifest_sha256,
        subject:ProofSubject::Subject{id:"subject".into()},minimum_calendar_replies:1} };
    let request=Request {schema:REQUEST_SCHEMA.into(),source,client:AudioToolPin {executable:client.clone(),version:"0.8.0".into(),
        sha256:local::hash(&fs::read(&client).unwrap())},client_source_revision:CLIENT_SOURCE.into(),provider_executable:client,
        calendars:vec!["https://selected.example".into()],network_authorization:"selected_calendars_only".into(),
        calendar_timeout_seconds:1,timeout_milliseconds:10_000,maximum_working_bytes:33_554_432,minimum_free_bytes:0};
    Fixture {_temp:temp,root,request,original,bundle,candidate}
}
#[cfg(unix)]
fn invocation(f: &Fixture) -> crate::ProviderInvocationRequest {
    use crate::{ArtifactKind,ArtifactRole,ProviderInvocationArtifactBinding as P,StreamRole};
    let token=CancellationToken::default(); let (value,subject,proof)=intent::selected(&f.request,&token).unwrap();
    let port=|name:&str,id:&str,media:&str,role,stream,path| P::new(name,id,media,role,Some(stream),ArtifactKind::File,path).unwrap();
    let mut inputs=vec![port("subject","input_subject","application/octet-stream",ArtifactRole::Intermediate,StreamRole::Attachment,subject)];
    if let Some(path)=proof {inputs.push(port("previous","input_previous","application/vnd.opentimestamps.ots",ArtifactRole::Intermediate,StreamRole::Attachment,path));}
    let output=f.root.join("outputs"); fs::create_dir(&output).unwrap();
    crate::ProviderInvocationRequest::new("ots_calendar","a".repeat(64),value.configuration().unwrap(),inputs,vec![
        port("subject","calendar_subject","application/octet-stream",ArtifactRole::Intermediate,StreamRole::Attachment,output.join("subject.bin")),
        port("proof","calendar_proof","application/vnd.opentimestamps.ots",ArtifactRole::ValidationEvidence,StreamRole::TimedMetadata,output.join("proof.ots")),
        port("evidence","calendar_report","application/vnd.aniflow.ots-calendar-report+json",ArtifactRole::RunEvidence,StreamRole::TimedMetadata,output.join("report.json"))
    ]).unwrap()
}
#[cfg(unix)]
#[test]
fn explicit_network_profile_rejects_ambient_endpoints_trust_fields_and_positional_records() {
    let f=fixture(false,0); let original=serde_json::to_value(&f.request).unwrap();
    for mode in 0..10 {let mut v=original.clone();match mode {
        0=>v["calendars"]=serde_json::json!([]),
        1=>v["calendars"]=serde_json::json!(["http://selected.example"]),
        2=>v["calendars"]=serde_json::json!(["https://secret@selected.example"]),
        3=>v["calendars"]=serde_json::json!(["https://selected.example?secret=value"]),
        4=>v["network_authorization"]=serde_json::json!("offline"),
        5=>v["verified_chain"]=serde_json::json!(true),
        6=>v["source"]=serde_json::json!([]),
        7=>v["client"]=serde_json::json!([]),
        8=>v["source"]["minimum_calendar_replies"]=serde_json::json!(2),
        _=>v["client_source_revision"]=serde_json::json!("unqualified-revision") }
        assert!(Request::from_json_slice(&serde_json::to_vec(&v).unwrap()).is_err());}
    assert!(!f.root.join("subject.bin.ots").exists());
}
#[cfg(unix)]
#[test]
fn read_only_intent_and_plan_pin_actual_subject_and_tool_without_launch() {
    let mut f=fixture(false,0); let token=CancellationToken::default();
    let selected=intent(&f.request,&token).unwrap(); assert_eq!(selected.subject_sha256,local::hash(&fs::read(&f.original).unwrap()));
    let planned=plan(&f.request,&token).unwrap();assert_eq!(planned.payload.inputs.len(),1);
    assert!(!f.root.join("subject.bin.ots").exists());
    fs::write(&f.request.client.executable,b"changed client").unwrap();assert!(recheck(&selected,&token).is_err());
    f.request.calendars.push("https://selected.example".into());assert!(f.request.validate().is_err());
}
#[cfg(unix)]
#[test]
fn upgrade_selection_survives_original_removal_but_refuses_changed_retained_bytes() {
    let f=fixture(true,1); let token=CancellationToken::default();
    fs::remove_file(&f.original).unwrap();fs::remove_dir_all(&f.bundle).unwrap();
    let selected=intent(&f.request,&token).unwrap();assert!(selected.previous_receipt.is_some());
    if let Source::Upgrade {retained_directory,..}=&f.request.source {
        fs::write(retained_directory.join("proof.ots"),b"changed").unwrap(); assert!(recheck(&selected,&token).is_err());
    } else {panic!("fixture upgrade source");}
}
#[cfg(unix)]
#[test]
fn real_isolated_stamp_adapter_emits_bound_pending_candidate_and_safe_summary() {
    let f=fixture(false,0); let request=invocation(&f); execute_invocation(&request).unwrap();
    let report:Report=local::read(&f.root.join("outputs/report.json")).unwrap();
    assert_eq!(report.candidate_state,CandidateState::PendingCalendar);assert_eq!(report.client_exit_code,0);
    assert_eq!(report.timestamp_state,"not_verified");assert_eq!(report.ownership,"not_established");
    assert_eq!(fs::read(f.root.join("outputs/subject.bin")).unwrap(),fs::read(&f.original).unwrap());
    let public=serde_json::to_string(&report.public_summary()).unwrap();
    for secret in ["private-subject","selected.example","candidate-source","synthetic-diagnostic","/tmp/"] {assert!(!public.contains(secret));}
    assert!(execute_invocation(&request).is_err()); // exact no-replace outputs
}
#[cfg(unix)]
#[test]
fn normal_exit_one_upgrade_retains_old_pair_and_backup_without_time_promotion() {
    let f=fixture(true,1);let request=invocation(&f);
    let (pair,receipt)=if let Source::Upgrade {retained_directory,..}=&f.request.source {
        (retained_directory.clone(),fs::read(retained_directory.join("receipt.json")).unwrap())
    } else {panic!("upgrade fixture");};
    let before=fs::read(pair.join("proof.ots")).unwrap();
    let mut unsafe_request=request.clone();
    for output in &mut unsafe_request.outputs {
        output.path=pair.join("new-dir").join(output.path.file_name().unwrap());
    }
    assert!(execute_invocation(&unsafe_request).is_err());assert!(!pair.join("new-dir").exists());
    if let Source::Upgrade {receipt_sha256,..}=&f.request.source {
        detached::inspect(&pair,receipt_sha256,&CancellationToken::default()).unwrap();
    }
    execute_invocation(&request).unwrap();
    let report:Report=local::read(&f.root.join("outputs/report.json")).unwrap();
    assert_eq!(report.client_exit_code,1);assert_eq!(report.candidate_state,CandidateState::PendingCalendar);
    assert_ne!(report.proof_sha256,local::hash(&before));assert_eq!(report.timestamp_state,"not_verified");
    assert_eq!(fs::read(pair.join("proof.ots")).unwrap(),before);assert_eq!(fs::read(pair.join("receipt.json")).unwrap(),receipt);
    let retained=fs::read_dir(f.root.join("outputs")).unwrap().filter_map(|e|e.ok()).find(|e|e.file_name().to_string_lossy().starts_with(".ots-calendar-")).unwrap();
    assert_eq!(fs::read(retained.path().join("candidate.ots.bak")).unwrap(),before);
}
#[cfg(unix)]
#[test]
fn unchanged_unsupported_mismatched_or_failed_candidates_never_publish_report() {
    for mode in 0..7 {let f=fixture(true,if mode==4 {2}else{1});let request=invocation(&f);
        let value=intent(&f.request,&CancellationToken::default()).unwrap();let bytes=match mode {
            0=>{if let Source::Upgrade{retained_directory,..}=&f.request.source {fs::read(retained_directory.join("proof.ots")).unwrap()}else{unreachable!()}},
            1=>{let mut b=proof(&value.subject_sha256,"new",false);b[super::super::MAGIC.len()]=2;b},
            2=>proof(&"a".repeat(64),"new",false),
            3=>proof(&value.subject_sha256,"new",true),
            6=>{let old=proof(&value.subject_sha256,"old-calendar",false);let header=super::super::MAGIC.len()+2+32;
                let mut duplicate=old[..header].to_vec();duplicate.push(0xff);duplicate.extend(&old[header..]);duplicate.extend(&old[header..]);duplicate},
            _=>proof(&value.subject_sha256,"new",false)};
        fs::write(&f.candidate,bytes).unwrap();assert!(execute_invocation(&request).is_err());
        assert!(!f.root.join("outputs/report.json").exists());}
}
#[cfg(unix)]
#[test]
fn finite_argv_never_enables_wait_verify_defaults_or_embedded_uri_lookup() {
    let mut f=fixture(false,0);
    for upgrade in [false,true] {
        if upgrade {f.request.source=Source::Upgrade{retained_directory:PathBuf::from("/synthetic/pair"),receipt_sha256:"a".repeat(64)};}
        let args=intent::arguments(&f.request).into_iter().map(|v|v.into_string().unwrap()).collect::<Vec<_>>();
        for required in ["--no-cache","--no-default-whitelist","--no-bitcoin","--whitelist","--calendar","--timeout"] {assert!(args.iter().any(|a|a==required));}
        for refused in ["--wait","verify","--bitcoin-node","--digest"] {assert!(!args.iter().any(|a|a==refused));}
        assert_eq!(args.iter().filter(|a|a.as_str()=="https://selected.example").count(),2);
        assert_eq!(args.last().unwrap(),if upgrade {"candidate.ots"}else{"subject.bin"});
    }
}
#[cfg(unix)]
#[test]
fn additive_exit_seam_preserves_legacy_failure_and_cancel_guard_capture_limits() {
    use crate::audio_inspection::process::{self,GroupPolicy,NormalExitPolicy};
    let f=fixture(false,1);let work=f.root.join("seam");fs::create_dir(&work).unwrap();
    let config=crate::audio_inspection::AudioInspectionConfiguration {schema:crate::audio_inspection::AUDIO_INSPECTION_CONFIGURATION_SCHEMA_V1.into(),
        ffmpeg:f.request.client.clone(),ffprobe:f.request.client.clone(),tool_timeout_milliseconds:1000,maximum_tool_output_bytes:1024};
    // No stamp/upgrade argument: synthetic script only writes diagnostics and exits one.
    assert!(process::run_tool_isolated(&f.request.client,"ots-client",&[],&config,&CancellationToken::default(),GroupPolicy::Inherit,Some(&work)).is_err());
    let observed=process::run_tool_isolated_observing_normal_exit(&f.request.client,"ots-client",&[],&config,&CancellationToken::default(),&work,1000,1024,
        NormalExitPolicy::SuccessOrOne,&||Ok(())).unwrap();
    assert_eq!(observed.exit_code,1);assert!(!observed.capture.stdout.is_empty());
    let cancelled=CancellationToken::default();cancelled.cancel();
    assert!(process::run_tool_isolated_observing_normal_exit(&f.request.client,"ots-client",&[],&config,&cancelled,&work,1000,1024,NormalExitPolicy::SuccessOrOne,&||Ok(())).is_err());
    let denied=process::run_tool_isolated_observing_normal_exit(&f.request.client,"ots-client",&[],&config,&CancellationToken::default(),&work,1000,1024,
        NormalExitPolicy::SuccessOrOne,&||Err(invalid("selected storage guard refusal"))).err().unwrap();
    assert!(matches!(denied,process::GuardedToolFailure::Guard(_)));
    use std::os::unix::fs::PermissionsExt;
    let tool=work.join("bounded-helper");
    let pin_for=|body:&str| {
        fs::write(&tool,body).unwrap();fs::set_permissions(&tool,fs::Permissions::from_mode(0o700)).unwrap();
        AudioToolPin{executable:tool.clone(),version:"0.8.0".into(),sha256:local::hash(body.as_bytes())}
    };
    let env_pin=pin_for("#!/bin/sh\nprintf '%s' \"$HOME|$XDG_CACHE_HOME|$XDG_CONFIG_HOME|$XDG_DATA_HOME\"\n");
    let observed=process::run_tool_isolated_observing_normal_exit(&env_pin,"ots-client",&[],&config,&CancellationToken::default(),&work,
        1000,1024,NormalExitPolicy::SuccessOnly,&||Ok(())).unwrap();
    assert_eq!(String::from_utf8(observed.capture.stdout).unwrap(),vec![work.display().to_string();4].join("|"));
    let capture_pin=pin_for(&format!("#!/bin/sh\nprintf '%s' '{}'\n","x".repeat(2048)));
    assert!(process::run_tool_isolated_observing_normal_exit(&capture_pin,"ots-client",&[],&config,&CancellationToken::default(),&work,
        1000,1024,NormalExitPolicy::SuccessOrOne,&||Ok(())).is_err());
    let timeout_pin=pin_for("#!/bin/sh\nwhile :; do :; done\n");
    assert!(process::run_tool_isolated_observing_normal_exit(&timeout_pin,"ots-client",&[],&config,&CancellationToken::default(),&work,
        10,1024,NormalExitPolicy::SuccessOrOne,&||Ok(())).is_err());
}
