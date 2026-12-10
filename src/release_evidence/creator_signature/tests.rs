//! Authored source controls, NOT RUN. Placeholder certificate/tool bytes below
//! are deliberately not real credentials, a valid certificate, or crypto proof.
use super::*;
use chrono::TimeZone;
fn digest(c:char)->String{c.to_string().repeat(64)}
fn statement()->Statement{
    Statement{schema:STATEMENT_SCHEMA.into(),release_id:"pilot".into(),version:"1.0.0".into(),
        creator_id:format!("spki-sha256:{}",digest('a')),creator_label:"Example creator".into(),
        certificate_sha256:digest('b'),spki_sha256:digest('a'),algorithm:ALGORITHM.into(),
        subjects:vec![SignedSubject{id:"video".into(),role:super::super::SubjectRole::FinalDelivery,
            sha256:digest('c'),byte_count:1,parents:vec![]}],identity_scope:IDENTITY_SCOPE.into()}
}
fn fixture()->(tempfile::TempDir,Request){
    let temp=tempfile::tempdir().unwrap();let root=temp.path().canonicalize().unwrap();
    for dir in ["inputs","tools","work"]{std::fs::create_dir(root.join(dir)).unwrap();}
    let input=root.join("inputs");
    let tool=root.join("tools/openssl");let provider=root.join("tools/aniflow");
    std::fs::write(&tool,b"not-an-executable-crypto-fixture").unwrap();std::fs::write(&provider,b"not-a-provider-fixture").unwrap();
    let certificate=b"not-a-DER-certificate";std::fs::write(input.join("certificate.der"),certificate).unwrap();
    let sig=vec![0_u8;384];std::fs::write(input.join("signature.bin"),&sig).unwrap();std::fs::write(input.join("video.bin"),b"v").unwrap();
    let mut s=statement();s.certificate_sha256=local::hash(certificate);s.subjects[0].sha256=local::hash(b"v");
    let raw=canonical_json_bytes(&s).unwrap();std::fs::write(input.join("statement.json"),&raw).unwrap();
    let request=Request{schema:REQUEST_SCHEMA.into(),statement_file:input.join("statement.json"),statement_sha256:local::hash(&raw),
        certificate_file:input.join("certificate.der"),certificate_sha256:local::hash(certificate),signature_file:input.join("signature.bin"),
        signature_sha256:local::hash(&sig),spki_sha256:digest('a'),subjects:vec![SubjectFile{id:"video".into(),file:input.join("video.bin")}],
        openssl:crate::audio_inspection::AudioToolPin{executable:tool,version:"3.0.16".into(),sha256:local::hash(b"not-an-executable-crypto-fixture")},
        openssl_version_line:"OpenSSL 3.0.16 11 Feb 2025".into(),provider_executable:provider,verification_work_directory:root.join("work"),
        validity:ValidityPolicy::RequireCurrent,revocation:RevocationPolicy::NotChecked,
        limits:Limits{maximum_subject_bytes:1024,maximum_total_subject_bytes:2048,maximum_working_bytes:67_108_864,minimum_free_bytes:0,
            tool_timeout_milliseconds:1000,overall_timeout_milliseconds:10_000}};
    (temp,request)
}
#[test]
fn exact_canonical_statement_rejects_cosmetic_bytes_unknown_private_fields_and_duplicate_keys(){
    let s=statement();s.validate().unwrap();let raw=canonical_json_bytes(&s).unwrap();
    assert_eq!(Statement::from_json_slice(&raw).unwrap(),s);
    let mut newline=raw.clone();newline.push(b'\n');assert!(Statement::from_json_slice(&newline).is_err());
    let mut value=serde_json::to_value(&s).unwrap();value["private_key"]=serde_json::json!("/secret");
    assert!(Statement::from_json_slice(&canonical_json_bytes(&value).unwrap()).is_err());
    let duplicate=String::from_utf8(raw).unwrap().replacen("{","{\"schema\":\"wrong\",",1);
    assert!(Statement::from_json_slice(duplicate.as_bytes()).is_err());
}
#[test]
fn creator_labels_never_alias_authoritative_spki_identity_or_select_another_algorithm(){
    let mut s=statement();s.creator_id="Example creator".into();assert!(s.validate().is_err());
    s=statement();s.algorithm="rsa-pkcs1-sha256".into();assert!(s.validate().is_err());
    s=statement();s.spki_sha256=digest('d');assert!(s.validate().is_err());
    s=statement();s.creator_label="not\nbounded".into();assert!(s.validate().is_err());
}
#[test]
fn signed_membership_rejects_cycles_duplicates_zero_bytes_and_hidden_paths(){
    let mut s=statement();s.subjects[0].parents=vec!["video".into()];assert!(s.validate().is_err());
    s=statement();s.subjects.push(s.subjects[0].clone());assert!(s.validate().is_err());
    s=statement();s.subjects[0].byte_count=0;assert!(s.validate().is_err());
    let value=serde_json::to_value(statement()).unwrap();
    assert!(!value.to_string().contains("locator"));assert!(!value.to_string().contains("private_key"));
}
#[test]
fn request_has_no_private_signing_trust_c2pa_or_arbitrary_argv_environment(){
    let (_temp,r)=fixture();r.validate().unwrap();
    for field in ["private_key","passphrase","trust_anchor","c2pa","argv","environment"]{
        let mut value=serde_json::to_value(&r).unwrap();value[field]=serde_json::json!("not-supported");
        assert!(Request::from_json_slice(&canonical_json_bytes(&value).unwrap()).is_err());
    }
}
#[test]
fn portable_capture_detects_subject_signature_certificate_and_tool_mutations_without_crypto_claim(){
    let (_temp,r)=fixture();let token=CancellationToken::default();
    let op=binding::capture(&r,&token).unwrap();
    assert_eq!(op.inputs.len(),4);
    for file in [&r.subjects[0].file,&r.signature_file,&r.certificate_file,&r.openssl.executable]{
        let saved=std::fs::read(file).unwrap();std::fs::write(file,b"changed").unwrap();
        assert!(binding::recheck(&op,&token).is_err());std::fs::write(file,saved).unwrap();
    }
    // The fake certificate/tool above have not passed OpenSSL. Capturing bytes
    // intentionally produces no Verification, report or accepted checkpoint.
}
#[test]
fn wrong_key_cross_bound_subject_order_and_signature_length_fail_before_process(){
    let (_temp,mut r)=fixture();r.spki_sha256=digest('f');assert!(binding::capture(&r,&CancellationToken::default()).is_err());
    let (_temp,mut r)=fixture();r.subjects[0].id="other".into();assert!(binding::capture(&r,&CancellationToken::default()).is_err());
    let (_temp,mut r)=fixture();std::fs::write(&r.signature_file,b"short").unwrap();r.signature_sha256=local::hash(b"short");
    assert!(binding::capture(&r,&CancellationToken::default()).is_err());
}
#[test]
fn fixed_signature_program_pins_padding_hash_mgf_salt_and_exact_file_bytes(){
    let got=crypto::signature_arguments().iter().map(|s|s.to_str().unwrap().to_owned()).collect::<Vec<_>>();
    assert_eq!(got,vec!["dgst","-sha256","-verify","public.pem","-signature","signature.bin",
        "-sigopt","rsa_padding_mode:pss","-sigopt","rsa_mgf1_md:sha256","-sigopt","rsa_pss_saltlen:32","statement.json"]);
    for forbidden in ["-noverify","-nosigs","-engine","-provider","-passin","-sign","-hmac"]{assert!(!got.iter().any(|s|s==forbidden));}
}
#[test]
fn certificate_time_is_current_observation_not_signing_timestamp_and_boundaries_are_explicit(){
    let (a,b)=crypto::certificate_dates(b"notBefore=Jan  1 00:00:00 2026 GMT\nnotAfter=Jan  1 00:00:00 2027 GMT\n").unwrap();
    assert_eq!(crypto::certificate_time(a,b,a),CertificateTime::Current);
    assert_eq!(crypto::certificate_time(a,b,b+chrono::Duration::seconds(1)),CertificateTime::Expired);
    assert_eq!(crypto::certificate_time(a,b,a-chrono::Duration::seconds(1)),CertificateTime::NotYetValid);
    assert!(crypto::certificate_dates(b"notAfter=wrong\nnotBefore=wrong\n").is_err());
}
#[test]
fn revoked_wrong_freshness_and_missing_denylist_never_become_independent_revocation_proof(){
    let (_temp,r)=fixture();let mut op=binding::capture(&r,&CancellationToken::default()).unwrap();
    let at=chrono::Utc.with_ymd_and_hms(2026,12,8,12,0,0).unwrap();
    assert_eq!(crypto::check_policy(&op,None,at).unwrap(),("not_checked".into(),None));
    op.request.revocation=RevocationPolicy::PinnedLocalDenylist{file:PathBuf::from("/policy/denylist.json"),sha256:digest('d')};
    let mut d=Denylist{schema:"aniflow.creator-signature-denylist/v1".into(),policy_id:"local-operator".into(),
        issued_at:at-chrono::Duration::hours(1),expires_at:at+chrono::Duration::hours(1),revoked_spki_sha256:vec![],revoked_certificate_sha256:vec![]};
    assert!(crypto::check_policy(&op,None,at).is_err());
    assert!(crypto::check_policy(&op,Some(&d),at).unwrap().0.contains("independent_revocation_not_established"));
    d.revoked_spki_sha256.push(op.request.spki_sha256.clone());assert!(crypto::check_policy(&op,Some(&d),at).is_err());
    d.revoked_spki_sha256.clear();assert!(crypto::check_policy(&op,Some(&d),at+chrono::Duration::hours(2)).is_err());
}
#[test]
fn original_input_tool_roots_are_guarded_before_any_candidate_directory_creation(){
    let (temp,mut r)=fixture();
    let proposed=temp.path().canonicalize().unwrap().join("inputs/new-run");
    assert!(protect(&proposed,&protected_roots(&r).unwrap()).is_err());assert!(!proposed.exists());
    r.verification_work_directory=proposed.clone();assert!(r.validate().is_err());assert!(!proposed.exists());
    assert!(protect(&r.openssl.executable.parent().unwrap().join("new-run"),&protected_roots(&r).unwrap()).is_err());
}
#[test]
fn operation_declares_stable_output_ids_paths_without_invocation_candidate_locators(){
    let (_temp,r)=fixture();let op=binding::capture(&r,&CancellationToken::default()).unwrap();
    let out=binding::expected_outputs(&op).unwrap();assert_eq!(out.len(),3);
    for (a,(id,path)) in out.iter().zip(OUTPUTS){assert_eq!(a.id,id);assert_eq!(a.relative_path,path);assert!(!a.relative_path.contains("candidate"));}
}
#[test]
fn cancellation_missing_tools_and_resource_admission_do_not_create_a_success_report(){
    let (temp,mut r)=fixture();let token=CancellationToken::default();token.cancel();
    assert!(binding::capture(&r,&token).is_err());
    r.limits.maximum_working_bytes=1;assert!(r.validate().is_err());
    let (_temp,mut r)=fixture();r.openssl.executable=PathBuf::from("/missing-tools/openssl");assert!(binding::capture(&r,&CancellationToken::default()).is_err());
    assert!(!temp.path().join("work/private-verification.json").exists());
}
#[test]
fn provider_input_bindings_reject_cross_id_wrong_types_and_duplicate_ports(){
    let (_temp,r)=fixture();let op=binding::capture(&r,&CancellationToken::default()).unwrap();
    let mut p=crate::ProviderInvocationArtifactBinding::new("statement","statement","application/octet-stream",
        crate::ArtifactRole::Intermediate,Some(crate::StreamRole::Attachment),crate::ArtifactKind::File,r.statement_file).unwrap();
    assert!(native::input_port(&[p.clone()],"statement").is_ok());
    p.artifact_id="other".into();assert!(native::input_port(&[p.clone()],"statement").is_err());
    p.artifact_id="statement".into();p.artifact_type="video/mp4".into();assert!(native::input_port(&[p.clone()],"statement").is_err());
    p.artifact_type="application/octet-stream".into();assert!(native::input_port(&[p.clone(),p],"statement").is_err());
    assert!(op.input("missing").is_err());
}
#[test]
fn invalid_date_and_unpinned_legacy_tool_families_are_refused(){
    assert!(crypto::certificate_dates(b"notBefore=Jan  1 00:00:00 2027 GMT\nnotAfter=Jan  1 00:00:00 2026 GMT\n").is_err());
    let (_temp,mut r)=fixture();r.openssl.version="1.1.1".into();r.openssl_version_line="OpenSSL 1.1.1 example".into();assert!(r.validate().is_err());
    let (_temp,mut r)=fixture();r.openssl_version_line="LibreSSL 3.3.6".into();assert!(r.validate().is_err());
}

#[test]
fn public_request_raw_shapes_reject_positional_structs_and_map_unit_enums(){
    let (_temp,r)=fixture();let raw=serde_json::to_value(&r).unwrap();
    assert!(Request::from_json_slice(&canonical_json_bytes(&raw).unwrap()).is_ok());
    let positional=serde_json::Value::Array(raw.as_object().unwrap().values().cloned().collect());
    assert!(Request::from_json_slice(&canonical_json_bytes(&positional).unwrap()).is_err());
    for key in ["openssl","limits"]{
        let mut v=raw.clone();v[key]=serde_json::Value::Array(v[key].as_object().unwrap().values().cloned().collect());
        assert!(Request::from_json_slice(&canonical_json_bytes(&v).unwrap()).is_err());
    }
    let mut v=raw.clone();v["validity"]=serde_json::json!({"require_current":null});
    assert!(Request::from_json_slice(&canonical_json_bytes(&v).unwrap()).is_err());
    let mut v=raw.clone();v["subjects"][0]=serde_json::json!(["video",r.subjects[0].file]);
    assert!(Request::from_json_slice(&canonical_json_bytes(&v).unwrap()).is_err());
    let prepare=PrepareRequest{schema:"aniflow.creator-signature-prepare-request/v1".into(),bundle_directory:PathBuf::from("/archive"),
        manifest_sha256:digest('a'),subject_ids:vec!["video".into()],certificate_sha256:digest('b'),spki_sha256:digest('c'),creator_label:"Example".into()};
    let v=serde_json::to_value(&prepare).unwrap();let positional=serde_json::Value::Array(v.as_object().unwrap().values().cloned().collect());
    assert!(PrepareRequest::from_json_slice(&canonical_json_bytes(&positional).unwrap()).is_err());
}
#[test]
fn one_expired_budget_refuses_initial_and_final_hashing_without_new_phase_allowance(){
    let (_temp,r)=fixture();
    let start=std::time::Instant::now().checked_sub(std::time::Duration::from_secs(20)).unwrap();
    let token=CancellationToken::default();let expired=WorkControl::at(start,&r,&token);
    assert!(expired.check().is_err());assert!(binding::capture_controlled(&r,&expired).is_err());
    let op=binding::capture(&r,&token).unwrap();
    assert!(binding::recheck_controlled(&op,&expired).is_err());
    assert!(binding::identity_controlled(&r.subjects[0].file,1024,&expired).is_err());
    assert_eq!(std::fs::read_dir(&r.verification_work_directory).unwrap().count(),0);
}
#[test]
fn native_output_parent_cannot_enter_independent_work_tree_and_missing_work_refuses_capture(){
    let (_temp,r)=fixture();let op=binding::capture(&r,&CancellationToken::default()).unwrap();
    assert!(runtime::disjoint(&r.verification_work_directory,&op).is_err());
    let child=r.verification_work_directory.join("new-run");assert!(runtime::disjoint(&child,&op).is_err());assert!(!child.exists());
    let mut r=r;r.verification_work_directory=r.verification_work_directory.join("missing");
    assert!(binding::capture(&r,&CancellationToken::default()).is_err());assert!(!r.verification_work_directory.exists());
}

#[test]
fn existing_tool_hasher_checks_the_same_stop_callback_before_and_between_chunks(){
    let (_temp,r)=fixture();
    assert!(crate::audio_inspection::process::hash_regular_controlled(&r.openssl.executable,TOOL_BYTES,&||true).is_err());
    let calls=std::cell::Cell::new(0usize);
    let result=crate::audio_inspection::process::hash_regular_controlled(&r.openssl.executable,TOOL_BYTES,&||{
        let count=calls.get()+1;calls.set(count);count>=3
    });
    assert!(result.is_err());assert!(calls.get()>=3);
    assert_eq!(std::fs::read_dir(&r.verification_work_directory).unwrap().count(),0);
}

#[test]
fn known_declared_selection_limits_and_membership_refuse_before_any_later_media_or_certificate_read(){
    let (_temp,mut r)=fixture();let mut s=Statement::from_json_slice(&std::fs::read(&r.statement_file).unwrap()).unwrap();
    s.subjects[0].byte_count=750;
    let mut second=s.subjects[0].clone();second.id="second".into();s.subjects.push(second);
    r.subjects.push(SubjectFile{id:"second".into(),file:r.subjects[0].file.parent().unwrap().join("missing-media")});
    r.limits.maximum_total_subject_bytes=1024;
    let raw=canonical_json_bytes(&s).unwrap();r.statement_sha256=local::hash(&raw);std::fs::write(&r.statement_file,&raw).unwrap();
    std::fs::remove_file(&r.certificate_file).unwrap();
    let error=binding::capture(&r,&CancellationToken::default()).unwrap_err();
    assert!(error.message().contains("declared total"));assert!(!r.subjects[1].file.exists());
    r.limits.maximum_total_subject_bytes=2048;s.subjects[0].byte_count=1025;
    r.statement_sha256=local::hash(&canonical_json_bytes(&s).unwrap());
    assert!(binding::validate_selection(&r,&s).unwrap_err().message().contains("per-subject"));
    s.subjects[0].byte_count=750;r.statement_sha256=local::hash(&canonical_json_bytes(&s).unwrap());r.subjects[0].id="wrong-order".into();
    assert!(binding::validate_selection(&r,&s).unwrap_err().message().contains("order/ID"));
}

#[test]
fn private_signing_is_separate_and_requires_a_fresh_current_policy_template() {
    let (_temp,mut r)=fixture();
    r.signature_sha256="0".repeat(64);
    let root=r.verification_work_directory.parent().unwrap().to_path_buf();
    r.signature_file=root.join("signed-output/signature.bin");
    let request=serde_json::json!({"schema":signing::SIGN_REQUEST_SCHEMA,
        "verification":r,"key":{"file":root.join("keys/private.pem"),"sha256":"d".repeat(64)},
        "signing_work_directory":root.join("sign-work")});
    assert!(signing::SigningRequest::from_json_slice(&canonical_json_bytes(&request).unwrap()).is_ok());
    for (pointer,value) in [("/verification/validity",serde_json::json!("archival_math_only")),
        ("/verification/signature_sha256",serde_json::json!("a".repeat(64))),
        ("/key/passphrase",serde_json::json!("never accepted")),
        ("/key/generate",serde_json::json!(true))] {
        let mut bad=request.clone();
        if let Some(v)=bad.pointer_mut(pointer){*v=value;}else{bad["key"][pointer.rsplit('/').next().unwrap()]=value;}
        assert!(signing::SigningRequest::from_json_slice(&canonical_json_bytes(&bad).unwrap()).is_err());
    }
}
#[test]
fn key_admission_refuses_public_permissions_links_and_changed_bytes_without_crypto() {
    use std::os::unix::fs::PermissionsExt;
    let (temp,r)=fixture();let root=temp.path().canonicalize().unwrap();
    let directory=root.join("keys");std::fs::create_dir(&directory).unwrap();
    std::fs::set_permissions(&directory,std::fs::Permissions::from_mode(0o700)).unwrap();
    let file=directory.join("private.pem");let bytes=b"-----BEGIN PRIVATE KEY-----\nnot-a-real-key\n-----END PRIVATE KEY-----\n";
    std::fs::write(&file,bytes).unwrap();std::fs::set_permissions(&file,std::fs::Permissions::from_mode(0o600)).unwrap();
    let key=signing::ExistingKey{file:file.clone(),sha256:local::hash(bytes)};
    let token=CancellationToken::default();let control=WorkControl::new(&r,&token);
    signing::key_pin(&key,&control).unwrap();
    std::fs::set_permissions(&file,std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(signing::key_pin(&key,&control).is_err());
    std::fs::set_permissions(&file,std::fs::Permissions::from_mode(0o600)).unwrap();
    std::fs::hard_link(&file,directory.join("alias.pem")).unwrap();
    assert!(signing::key_pin(&key,&control).is_err());
    std::fs::remove_file(directory.join("alias.pem")).unwrap();
    std::fs::write(&file,b"changed inert input").unwrap();
    assert!(signing::key_pin(&key,&control).is_err());
}
#[test]
fn signing_argv_contains_only_the_selected_path_and_fixed_pss_profile() {
    let key=Path::new("/private/key name;literal.pem");
    let values=signing::signature_arguments(key);
    assert_eq!(values[3].as_os_str(),key.as_os_str());
    assert_eq!(values.iter().filter(|v|v.as_os_str()==std::ffi::OsStr::new("-sign")).count(),1);
    assert_eq!(values.last().unwrap().as_os_str(),std::ffi::OsStr::new("statement.json"));
    assert!(!values.iter().any(|v|v.as_os_str()==std::ffi::OsStr::new("-out")));
}
