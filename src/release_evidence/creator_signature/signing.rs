//! Explicit existing-key signing. Credentials never enter a serialized result,
//! native provider configuration, retained work copy or media bundle.
use super::*;
use crate::audio_inspection::{AudioInspectionConfiguration,process::{GroupPolicy,run_openssl_isolated_guarded}};
use crate::frame_io::{ensure_canonical_directory,require_absent,copy_pinned_with_reserve};
use std::ffi::OsString;
use std::io::Read;
use serde::{Deserialize,Serialize};

pub const SIGN_REQUEST_SCHEMA:&str="aniflow.creator-signing-request/v1";
/// Private caller input. Deliberately no Serialize or Debug implementation.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExistingKey {pub file:PathBuf,pub sha256:String}
/// Verification selects exact public subjects and policy. Its future signature
/// locator must be fresh and its placeholder pin must be64zeroes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SigningRequest {
    pub schema:String,
    pub verification:Request,
    pub key:ExistingKey,
    pub signing_work_directory:PathBuf,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SigningResult {
    pub schema:String,
    pub signature_sha256:String,
    pub signature_byte_count:u64,
    pub verification:Verification,
}
impl SigningRequest {
    pub fn from_json_slice(bytes:&[u8])->Result<Self> {
        if bytes.is_empty()||bytes.len() as u64>DOCUMENT_BYTES{return Err(invalid("private signing request exceeds64KiB"));}
        let request:Self=decode_json(bytes,"private existing-key signing request")?;
        request.validate()?;Ok(request)
    }
    pub fn validate(&self)->Result<()> {
        self.verification.validate()?;pin(&self.key.sha256)?;
        if self.schema!=SIGN_REQUEST_SCHEMA||!cfg!(unix)||!normalized(&self.key.file)
            ||!normalized(&self.signing_work_directory)
            ||self.verification.signature_sha256!="0".repeat(64)
            ||self.verification.validity!=ValidityPolicy::RequireCurrent
        {return Err(invalid("signing needs an explicit existing key, fresh-signature placeholder and current-certificate policy"));}
        let roots=unsigned_roots(self)?;
        protect(&self.signing_work_directory,&roots)?;
        protect(&self.verification.verification_work_directory,&roots)?;
        let output=self.verification.signature_file.parent().ok_or_else(||invalid("signature output parent missing"))?;
        protect(output,&roots)?;
        for target in [&self.signing_work_directory,&self.verification.verification_work_directory] {
            if target.starts_with(output)||output.starts_with(target){return Err(invalid("signature output and independent work trees overlap"));}
        }
        if self.signing_work_directory.starts_with(&self.verification.verification_work_directory)
            ||self.verification.verification_work_directory.starts_with(&self.signing_work_directory)
        {return Err(invalid("signing and independent verification need separate work trees"));}
        Ok(())
    }
}
fn unsigned_paths(request:&SigningRequest)->Vec<&Path> {
    let r=&request.verification;
    let mut files=vec![r.statement_file.as_path(),r.certificate_file.as_path(),r.openssl.executable.as_path(),
        r.provider_executable.as_path(),request.key.file.as_path()];
    files.extend(r.subjects.iter().map(|s|s.file.as_path()));
    if let RevocationPolicy::PinnedLocalDenylist{file,..}=&r.revocation{files.push(file.as_path());}
    files
}
fn unsigned_roots(request:&SigningRequest)->Result<Vec<PathBuf>> {
    unsigned_paths(request).into_iter().map(|file|file.parent().map(Path::to_owned)
        .ok_or_else(||invalid("signing input root missing"))).collect()
}
pub(super) fn private_file_pin(key:&ExistingKey,control:&WorkControl<'_>)->Result<()> {
    control.check()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let m=std::fs::symlink_metadata(&key.file).map_err(|_|invalid("selected private key unavailable"))?;
        let parent=key.file.parent().ok_or_else(||invalid("private key parent missing"))?;
        ensure_canonical_directory(parent)?;
        let directory=std::fs::symlink_metadata(parent).map_err(|_|invalid("private key directory unavailable"))?;
        let uid=nix::unistd::geteuid().as_raw();
        if !m.is_file()||m.file_type().is_symlink()||m.nlink()!=1||m.uid()!=uid||m.mode()&0o077!=0
            ||directory.uid()!=uid||directory.mode()&0o077!=0||m.len()==0||m.len()>16_384
        {return Err(invalid("private key requires a current-user-owned single regular file and private owner-only directory"));}
    }
    #[cfg(not(unix))]
    {return Err(invalid("existing-key signing is currently Unix-only"));}
    let observed=binding::identity_controlled(&key.file,16_384,control)?;
    if observed.0!=key.sha256{return Err(invalid("selected private key bytes changed"));}
    control.check()
}
pub(super) fn key_header(key:&ExistingKey,encrypted:bool,control:&WorkControl<'_>)->Result<()> {
    private_file_pin(key,control)?;
    let header=if encrypted {b"-----BEGIN ENCRYPTED PRIVATE KEY-----\n".as_slice()}
        else {b"-----BEGIN PRIVATE KEY-----\n".as_slice()};
    let mut actual=vec![0;header.len()];
    crate::audio_inspection::process::open_regular(&key.file).map_err(|_|invalid("cannot open selected private key"))?
        .read_exact(&mut actual).map_err(|_|invalid("unsupported private key encoding"))?;
    if actual.as_slice()!=header{return Err(invalid("selected key encoding differs from the explicit encrypted/unencrypted PKCS8 profile; no prompt or credential fallback"));}
    control.check()
}
pub(super) fn key_pin(key:&ExistingKey,control:&WorkControl<'_>)->Result<()> {
    key_header(key,false,control)
}
fn passphrase_pin(passphrase:&ExistingKey,control:&WorkControl<'_>)->Result<()> {
    private_file_pin(passphrase,control)?;
    let(_,count)=binding::identity_controlled(&passphrase.file,1024,control)?;
    if count==0||count>1024{return Err(invalid("private passphrase file exceeds its finite profile"));}
    Ok(())
}
fn args(values:&[&str])->Vec<OsString>{values.iter().map(OsString::from).collect()}
pub(super) fn signature_arguments(key:&Path)->Vec<OsString> {
    signature_arguments_private(key,OsString::from("pass:"))
}
fn signature_arguments_private(key:&Path,passphrase:OsString)->Vec<OsString> {
    let mut values=args(&["dgst","-sha256","-sign"]);
    values.push(key.as_os_str().into());
    values.push("-passin".into());values.push(passphrase);
    values.extend(args(&["-sigopt","rsa_padding_mode:pss","-sigopt",
        "rsa_mgf1_md:sha256","-sigopt","rsa_pss_saltlen:32","statement.json"]));values
}
/// No generation/import, passphrase handling, discovery, keychain, remote signer,
/// media mutation or credential copy. Output stays a candidate until verification.
pub fn sign(request:&SigningRequest,token:&CancellationToken)->Result<SigningResult> {
    sign_inner(request,None,token)
}
fn sign_inner(request:&SigningRequest,passphrase:Option<&ExistingKey>,token:&CancellationToken)->Result<SigningResult> {
    request.validate()?;
    let r=&request.verification;let control=WorkControl::new(r,token);control.check()?;
    require_absent(&r.signature_file)?;
    let mut protected=unsigned_roots(request)?;
    if let Some(secret)=passphrase{
        pin(&secret.sha256)?;
        if !normalized(&secret.file)||secret.file==request.key.file{return Err(invalid("distinct explicit private passphrase file required"));}
        let root=secret.file.parent().ok_or_else(||invalid("passphrase root missing"))?.to_path_buf();
        for output in [&request.signing_work_directory,&r.verification_work_directory,
            r.signature_file.parent().ok_or_else(||invalid("signature output parent missing"))?]{
            protect(output,std::slice::from_ref(&root))?;
        }
        protected.push(root);
    }
    check_roots(&protected)?;
    for directory in [&request.signing_work_directory,&r.verification_work_directory,
        r.signature_file.parent().ok_or_else(||invalid("signature output parent missing"))?] {
        ensure_canonical_directory(directory)?;
    }
    if passphrase.is_some(){key_header(&request.key,true,&control)?;}else{key_pin(&request.key,&control)?;}
    if let Some(secret)=passphrase{passphrase_pin(secret,&control)?;}
    let raw=binding::bytes_controlled(&r.statement_file,DOCUMENT_BYTES,&control)?;
    if local::hash(&raw)!=r.statement_sha256{return Err(invalid("exact signing statement pin differs"));}
    let statement=Statement::from_json_slice(&raw)?;binding::validate_selection(r,&statement)?;
    let mut original=vec![(r.statement_file.clone(),r.statement_sha256.clone(),raw.len() as u64)];
    let certificate=binding::identity_controlled(&r.certificate_file,DOCUMENT_BYTES,&control)?;
    if certificate.0!=r.certificate_sha256||certificate.1==0{return Err(invalid("selected signing certificate bytes changed"));}
    original.push((r.certificate_file.clone(),certificate.0,certificate.1));
    let tool=binding::identity_controlled(&r.openssl.executable,TOOL_BYTES,&control)?;
    if tool.0!=r.openssl.sha256{return Err(invalid("selected signing tool bytes changed"));}
    original.push((r.openssl.executable.clone(),tool.0,tool.1));
    for (subject,file) in statement.subjects.iter().zip(&r.subjects) {
        if binding::identity_controlled(&file.file,subject.byte_count,&control)!=(subject.sha256.clone(),subject.byte_count) {
            return Err(invalid("current subject differs before private key use"));
        }
        original.push((file.file.clone(),subject.sha256.clone(),subject.byte_count));
    }
    if let RevocationPolicy::PinnedLocalDenylist{file,sha256}=&r.revocation {
        let raw=binding::bytes_controlled(file,DOCUMENT_BYTES,&control)?;
        if local::hash(&raw)!=*sha256{return Err(invalid("selected signing denylist bytes changed"));}
        Denylist::from_json_slice(&raw)?;
        original.push((file.clone(),sha256.clone(),raw.len() as u64));
    }
    let total=statement.subjects.iter().try_fold(0_u64,|n,s|n.checked_add(s.byte_count)
        .ok_or_else(||invalid("signing subject allowance overflow")))?;
    let allowance=total.checked_mul(2).and_then(|n|n.checked_add(tool.1.checked_mul(2)?))
        .and_then(|n|n.checked_add(REPORT_BYTES*6+DOCUMENT_BYTES*12+16_777_216))
        .ok_or_else(||invalid("signing work allowance overflow"))?;
    if allowance>r.limits.maximum_working_bytes{return Err(invalid("signing and independent verification exceed selected work allowance"));}
    crate::video_assembly::require_storage(&request.signing_work_directory,allowance,r.limits.minimum_free_bytes)?;
    let scratch=tempfile::Builder::new().prefix(".creator-signing-").tempdir_in(&request.signing_work_directory)
        .map_err(|_|invalid("cannot reserve ephemeral signing work"))?;
    let root=scratch.path().canonicalize().map_err(|_|invalid("cannot resolve signing work"))?;
    local::directory(&root.join(".openssl-modules"))?;
    copy_pinned_with_reserve(&r.statement_file,&root.join("statement.json"),
        &(r.statement_sha256.clone(),raw.len() as u64),DOCUMENT_BYTES,token,r.limits.minimum_free_bytes)?;
    copy_pinned_with_reserve(&r.certificate_file,&root.join("certificate.der"),
        &(r.certificate_sha256.clone(),original[1].2),DOCUMENT_BYTES,token,r.limits.minimum_free_bytes)?;
    let members=std::cell::RefCell::new(vec![
        ("statement.json".to_owned(),r.statement_sha256.clone(),raw.len() as u64),
        ("certificate.der".to_owned(),r.certificate_sha256.clone(),original[1].2)]);
    let guard=||->Result<()> {
        control.check()?;
        if passphrase.is_some(){key_header(&request.key,true,&control)?;}else{key_pin(&request.key,&control)?;}
        if let Some(secret)=passphrase{passphrase_pin(secret,&control)?;}
        crate::video_assembly::require_storage(&root,0,r.limits.minimum_free_bytes)?;
        for (path,sha,count) in &original {
            if binding::identity_controlled(path,*count,&control)?!=(sha.clone(),*count){return Err(invalid("signing public inputs or tool changed"));}
        }
        let materialized=members.borrow();
        local::entries(&root,&materialized.iter().map(|(name,_,_)|name.as_str()).collect::<Vec<_>>(),&[".openssl-modules"],false)?;
        for (name,sha,count) in materialized.iter() {
            if binding::identity_controlled(&root.join(name),*count,&control)?!=(sha.clone(),*count){return Err(invalid("ephemeral signing public input changed"));}
        }
        Ok(())
    };
    let config=AudioInspectionConfiguration {schema:crate::audio_inspection::AUDIO_INSPECTION_CONFIGURATION_SCHEMA_V1.into(),
        ffmpeg:r.openssl.clone(),ffprobe:r.openssl.clone(),tool_timeout_milliseconds:r.limits.tool_timeout_milliseconds,
        maximum_tool_output_bytes:DOCUMENT_BYTES};
    let call=|values:Vec<OsString>|->Result<Vec<u8>> {
        let output=run_openssl_isolated_guarded(&r.openssl,"openssl-creator-signing",&values,&config,token,
            GroupPolicy::Own,&root,r.limits.tool_timeout_milliseconds.min(control.remaining_milliseconds()?),
            DOCUMENT_BYTES,&guard,&||control.check().is_err())
            .map_err(|e|e.map_tool(|_|invalid("fixed existing-key signing command failed; diagnostics withheld")))?;
        if !output.stderr.is_empty(){return Err(invalid("signing tool emitted diagnostics; candidate refused"));}
        Ok(output.stdout)
    };
    if call(args(&["version"]))?!=format!("{}\n",r.openssl_version_line).as_bytes() {
        return Err(invalid("actual signing tool version differs"));
    }
    let certificate_bytes=binding::bytes_controlled(&root.join("certificate.der"),DOCUMENT_BYTES,&control)?;
    if call(args(&["x509","-inform","DER","-in","certificate.der","-outform","DER"]))?!=certificate_bytes {
        return Err(invalid("signing certificate is not one canonical DER value"));
    }
    let public=call(args(&["x509","-inform","DER","-in","certificate.der","-pubkey","-noout"]))?;
    if public.is_empty()||public.len()>8192{return Err(invalid("signing certificate has unsupported public key"));}
    local::write(&root.join("public.pem"),&public)?;
    members.borrow_mut().push(("public.pem".into(),local::hash(&public),public.len() as u64));
    let cert_spki=call(args(&["pkey","-pubin","-in","public.pem","-pubout","-outform","DER"]))?;
    if cert_spki.is_empty()||cert_spki.len()>8192||local::hash(&cert_spki)!=r.spki_sha256 {
        return Err(invalid("certificate differs from externally selected signing key identity"));
    }
    let key_text=call(args(&["rsa","-pubin","-in","public.pem","-text","-noout"]))?;
    if !key_text.starts_with(b"Public-Key: (3072 bit)\n") {
        return Err(invalid("only RSA3072 is supported before private key use"));
    }
    let dates=call(args(&["x509","-inform","DER","-in","certificate.der","-noout","-startdate","-enddate"]))?;
    let (before,after)=crypto::certificate_dates(&dates)?;
    let at=chrono::Utc::now();
    if crypto::certificate_time(before,after,at)!=CertificateTime::Current{return Err(invalid("signing certificate is not current at the local clock"));}
    if let RevocationPolicy::PinnedLocalDenylist{file,..}=&r.revocation {
        let policy=Denylist::from_json_slice(&binding::bytes_controlled(file,DOCUMENT_BYTES,&control)?)?;
        if at<policy.issued_at||at>policy.expires_at||policy.revoked_spki_sha256.contains(&r.spki_sha256)
            ||policy.revoked_certificate_sha256.contains(&r.certificate_sha256)
        {return Err(invalid("selected signing denylist is stale or denies the key/certificate"));}
    }
    let mut key_args=args(&["pkey","-in"]);key_args.push(request.key.file.as_os_str().into());
    let password=passphrase_argument(passphrase);
    key_args.push("-passin".into());key_args.push(password.clone());
    key_args.extend(args(&["-pubout","-outform","DER"]));
    let key_spki=call(key_args)?;
    if key_spki!=cert_spki{return Err(invalid("selected private key does not match the selected public certificate"));}
    let signing_args=if passphrase.is_some(){signature_arguments_private(&request.key.file,password)}
        else{signature_arguments(&request.key.file)};
    let signature=call(signing_args)?;
    if signature.len()!=384{return Err(invalid("signature does not match the RSA3072 profile"));}
    let digest=local::hash(&signature);
    local::write(&root.join("signature.bin"),&signature)?;
    members.borrow_mut().push(("signature.bin".into(),digest.clone(),384));
    let mut candidate=r.clone();candidate.signature_file=root.join("signature.bin");candidate.signature_sha256=digest.clone();
    let verify_current=|candidate:&Request|->Result<Verification> {
        let operation=binding::capture_controlled(candidate,&control)?;
        let files=operation.source_paths().iter().map(|(id,file)|((*id).to_owned(),(*file).to_owned())).collect::<Vec<_>>();
        crypto::verify_bound(&operation,&files,&candidate.verification_work_directory,GroupPolicy::Own,&control)
    };
    verify_current(&candidate)?;guard()?;
    require_absent(&r.signature_file)?;local::write(&r.signature_file,&signature)?;
    candidate.signature_file=r.signature_file.clone();
    let verification=verify_current(&candidate)?;guard()?;control.check()?;
    Ok(SigningResult {schema:"aniflow.creator-signing-result/v1".into(),
        signature_sha256:digest,signature_byte_count:384,verification})
}

/// Private input only. No Serialize/Debug implementation and no raw credential values.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EncryptedSigningRequest{
    pub schema:String,pub verification:Request,pub key:ExistingKey,
    pub passphrase:ExistingKey,pub signing_work_directory:PathBuf,
}
impl EncryptedSigningRequest{
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()as u64>DOCUMENT_BYTES{return Err(invalid("private encrypted signing request exceeds64KiB"));}
        let wire:serde_json::Value=decode_json(bytes,"private encrypted signing request")?;
        for p in ["","/verification","/verification/openssl","/verification/limits","/verification/revocation","/key","/passphrase"]{
            if !wire.pointer(p).is_some_and(serde_json::Value::is_object){return Err(invalid("encrypted signing requires closed objects"));}
        }
        let value:Self=decode_json(bytes,"private encrypted signing request")?;
        if value.schema!="aniflow.creator-encrypted-signing-request/v1"
            ||!normalized(&value.passphrase.file)||value.passphrase.file==value.key.file{
            return Err(invalid("explicit distinct encrypted-key/passphrase inputs required"));
        }
        pin(&value.passphrase.sha256)?;
        value.as_legacy().validate()?;Ok(value)
    }
    fn as_legacy(&self)->SigningRequest{
        SigningRequest{schema:SIGN_REQUEST_SCHEMA.into(),verification:self.verification.clone(),
            key:ExistingKey{file:self.key.file.clone(),sha256:self.key.sha256.clone()},
            signing_work_directory:self.signing_work_directory.clone()}
    }
}
fn passphrase_argument(passphrase:Option<&ExistingKey>)->OsString{
    match passphrase{None=>"pass:".into(),Some(secret)=>{
        let mut value=OsString::from("file:");value.push(secret.file.as_os_str());value
    }}
}
/// Explicit encrypted use only. Missing/wrong credentials never prompt, retry,
/// decrypt into a retained file, select a different key or invoke a keystore.
pub fn sign_encrypted(request:&EncryptedSigningRequest,token:&CancellationToken)->Result<SigningResult>{
    if request.schema!="aniflow.creator-encrypted-signing-request/v1"{return Err(invalid("unsupported encrypted signing schema"));}
    sign_inner(&request.as_legacy(),Some(&request.passphrase),token)
}
#[cfg(test)]
mod encrypted_tests{
    use super::*;
    #[test]
    fn password_values_never_become_signing_arguments(){
        let pass=ExistingKey{file:"/private credentials/passphrase 曲.txt".into(),sha256:"a".repeat(64)};
        let arguments=signature_arguments_private(Path::new("/private key.pem"),passphrase_argument(Some(&pass)));
        assert!(arguments.windows(2).any(|pair|pair==[OsString::from("-passin"),OsString::from("file:/private credentials/passphrase 曲.txt")]));
        assert!(!arguments.iter().any(|v|v==&OsString::from(pass.sha256.clone())));
        assert!(!arguments.iter().any(|v|v==&OsString::from("pass:")));
        assert!(arguments.ends_with(&args(&["rsa_pss_saltlen:32","statement.json"])));
    }
    #[test]
    fn legacy_empty_password_policy_stays_explicit(){
        let arguments=signature_arguments(Path::new("/private/key.pem"));
        assert!(arguments.windows(2).any(|pair|pair==[OsString::from("-passin"),OsString::from("pass:")]));
        assert!(EncryptedSigningRequest::from_json_slice(br#"[]"#).is_err());
    }
}
