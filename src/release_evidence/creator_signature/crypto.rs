use super::*;
use crate::audio_inspection::AudioInspectionConfiguration;
use crate::audio_inspection::process::{GroupPolicy,run_openssl_isolated_guarded};
use crate::frame_io::{copy_pinned_with_reserve,ensure_canonical_directory};
use chrono::{DateTime,NaiveDateTime,Utc};
use std::ffi::OsString;

fn args(values:&[&str])->Vec<OsString>{values.iter().map(OsString::from).collect()}
/// A fixed profile, not caller-provided OpenSSL argv or a crypto implementation.
pub(crate) fn signature_arguments()->Vec<OsString>{
    args(&["dgst","-sha256","-verify","public.pem","-signature","signature.bin",
        "-sigopt","rsa_padding_mode:pss","-sigopt","rsa_mgf1_md:sha256",
        "-sigopt","rsa_pss_saltlen:32","statement.json"])
}
fn output_text(bytes:&[u8])->Result<&str>{
    let s=std::str::from_utf8(bytes).map_err(|_|invalid("OpenSSL profile output must be bounded UTF8"))?;
    if !s.is_ascii()||s.contains('\r')||s.contains('\0'){return Err(invalid("unsupported OpenSSL profile output encoding"));}
    Ok(s)
}
pub(crate) fn certificate_dates(raw:&[u8])->Result<(DateTime<Utc>,DateTime<Utc>)>{
    let text=output_text(raw)?;
    let lines=text.lines().collect::<Vec<_>>();
    if lines.len()!=2{return Err(invalid("OpenSSL certificate dates profile changed"));}
    let parse=|s:&str,prefix:&str|->Result<DateTime<Utc>>{
        let value=s.strip_prefix(prefix).ok_or_else(||invalid("OpenSSL certificate dates field differs"))?;
        NaiveDateTime::parse_from_str(value,"%b %e %H:%M:%S %Y GMT")
            .map(|v|v.and_utc()).map_err(|_|invalid("OpenSSL certificate dates require exact UTC second values"))
    };
    let before=parse(lines[0],"notBefore=")?;let after=parse(lines[1],"notAfter=")?;
    if before>=after{return Err(invalid("certificate validity interval is empty or reversed"));}
    Ok((before,after))
}
pub(crate) fn certificate_time(before:DateTime<Utc>,after:DateTime<Utc>,at:DateTime<Utc>)->CertificateTime{
    if at<before{CertificateTime::NotYetValid}else if at>after{CertificateTime::Expired}else{CertificateTime::Current}
}
pub(crate) fn check_policy(operation:&Operation,denylist:Option<&Denylist>,at:DateTime<Utc>)->Result<(String,Option<String>)>{
    match (&operation.request.revocation,denylist){
        (RevocationPolicy::NotChecked,None)=>Ok(("not_checked".into(),None)),
        (RevocationPolicy::PinnedLocalDenylist{sha256,..},Some(p))=>{
            p.validate()?;
            if at<p.issued_at||at>p.expires_at||p.revoked_spki_sha256.contains(&operation.request.spki_sha256)
                ||p.revoked_certificate_sha256.contains(&operation.request.certificate_sha256){
                return Err(invalid("operator-selected denylist is not current or explicitly denies this exact certificate/key"));
            }
            Ok(("not_listed_in_current_operator_selected_denylist; independent_revocation_not_established".into(),Some(sha256.clone())))
        }
        _=>Err(invalid("signature revocation policy input membership differs")),
    }
}
fn pin_inputs(operation:&Operation,inputs:&[(String,PathBuf)],control:&WorkControl<'_>)->Result<()>{
    control.check()?;operation.validate()?;
    if inputs.len()!=operation.inputs.len(){return Err(invalid("signature verifier input count differs"));}
    for (expected,(id,path)) in operation.inputs.iter().zip(inputs){
        control.check()?;
        if id!=&expected.id||binding::identity_controlled(path,expected.byte_count,control)?!=(expected.sha256.clone(),expected.byte_count){
            return Err(invalid("signature verifier actual input bytes differ from closed input identity"));
        }
    }
    Ok(())
}
fn find<'a>(inputs:&'a [(String,PathBuf)],id:&str)->Result<&'a Path>{
    let values=inputs.iter().filter(|(i,_)|i==id).collect::<Vec<_>>();
    if values.len()!=1{return Err(invalid("signature verifier selected input missing or duplicated"));}
    Ok(values[0].1.as_path())
}
/// This same fixed compositor-free verification program is used by public API,
/// native v3 provider, and current status re-verification over promoted outputs.
pub(crate) fn verify_bound(
    operation:&Operation,inputs:&[(String,PathBuf)],parent:&Path,policy:GroupPolicy,control:&WorkControl<'_>,
)->Result<Verification>{
    let token=control.token;control.check()?;pin_inputs(operation,inputs,control)?;
    let mut protected=protected_roots(&operation.request)?;
    protected.extend(inputs.iter().filter_map(|(_,p)|p.parent().map(Path::to_owned)));
    check_roots(&protected)?;protect(parent,&protected)?;ensure_canonical_directory(parent)?;control.check()?;
    let r=&operation.request;
    crate::video_assembly::require_storage(parent,operation.working_bytes()?,r.limits.minimum_free_bytes)?;
    control.check()?;
    let scratch=tempfile::Builder::new().prefix(".creator-signature-").tempdir_in(parent)
        .map_err(|_|invalid("cannot reserve private public-verification scratch"))?;
    let root=scratch.path().canonicalize().map_err(|_|invalid("cannot resolve signature verification scratch"))?;
    control.check()?;local::directory(&root.join(".openssl-modules"))?;control.check()?;
    let names=[("statement","statement.json"),("certificate","certificate.der"),("signature","signature.bin")];
    let mut copied=Vec::new();
    for (id,name) in names{
        let pin=operation.input(id)?;
        copy_pinned_with_reserve(find(inputs,id)?,&root.join(name),&(pin.sha256.clone(),pin.byte_count),
            DOCUMENT_BYTES,token,r.limits.minimum_free_bytes)?;
        control.check()?;copied.push((name.to_owned(),pin.sha256.clone(),pin.byte_count));
    }
    let denylist=match &r.revocation{
        RevocationPolicy::NotChecked=>None,
        RevocationPolicy::PinnedLocalDenylist{sha256,..}=>{
            let raw=binding::bytes_controlled(find(inputs,"denylist")?,DOCUMENT_BYTES,control)?;
            if local::hash(&raw)!=*sha256{return Err(invalid("actual local denylist pin differs"));}
            Some(Denylist::from_json_slice(&raw)?)
        }
    };
    let observed_at=Utc::now();
    let config=AudioInspectionConfiguration{schema:crate::audio_inspection::AUDIO_INSPECTION_CONFIGURATION_SCHEMA_V1.into(),
        ffmpeg:r.openssl.clone(),ffprobe:r.openssl.clone(),tool_timeout_milliseconds:r.limits.tool_timeout_milliseconds,
        maximum_tool_output_bytes:DOCUMENT_BYTES};
    config.validate()?;
    let materialized=std::cell::RefCell::new(copied);
    let guard=||->Result<()>{
        control.check()?;
        ensure_canonical_directory(&root)?;
        let pinned=materialized.borrow();
        let files=pinned.iter().map(|(n,_,_)|n.as_str()).collect::<Vec<_>>();
        local::entries(&root,&files,&[".openssl-modules"],false)?;
        for (name,sha,count) in pinned.iter(){
            if binding::identity_controlled(&root.join(name),DOCUMENT_BYTES,control)?!=(sha.clone(),*count){return Err(invalid("private verification input/public key changed"));}
        }
        Ok(())
    };
    let call=|arguments:Vec<OsString>|->Result<Vec<u8>>{
        let grouping=match policy{GroupPolicy::Own=>GroupPolicy::Own,GroupPolicy::Inherit=>GroupPolicy::Inherit};
        let value=run_openssl_isolated_guarded(&r.openssl,"openssl-creator-signature",&arguments,&config,token,
            grouping,&root,r.limits.tool_timeout_milliseconds.min(control.remaining_milliseconds()?),DOCUMENT_BYTES,&guard,&||control.check().is_err())
            .map_err(|error|error.map_tool(|_|invalid("fixed OpenSSL public verification command failed; no signature acceptance")))?;
        if !value.stderr.is_empty(){return Err(invalid("OpenSSL profile emitted unsupported diagnostics; no signature acceptance"));}
        Ok(value.stdout)
    };
    let version=call(args(&["version"]))?;
    if output_text(&version)?.strip_suffix('\n')!=Some(r.openssl_version_line.as_str()){
        return Err(invalid("actual OpenSSL version line differs from exact selected supported version"));
    }
    // DER round-trip rejects PEM, trailing certificates/data and noncanonical input.
    if call(args(&["x509","-inform","DER","-in","certificate.der","-outform","DER"]))?!=binding::bytes_controlled(&root.join("certificate.der"),DOCUMENT_BYTES,control)?{
        return Err(invalid("selected certificate is not one exact canonical DER X509 value"));
    }
    let public=call(args(&["x509","-inform","DER","-in","certificate.der","-pubkey","-noout"]))?;
    let public_text=output_text(&public)?;
    if !public_text.starts_with("-----BEGIN PUBLIC KEY-----\n")||!public_text.ends_with("-----END PUBLIC KEY-----\n")||public.len()>8192 {
        return Err(invalid("certificate did not produce one bounded public SPKI PEM"));
    }
    control.check()?;local::write(&root.join("public.pem"),&public)?;control.check()?;
    materialized.borrow_mut().push(("public.pem".into(),local::hash(&public),public.len() as u64));
    let spki=call(args(&["pkey","-pubin","-in","public.pem","-pubout","-outform","DER"]))?;
    if spki.is_empty()||spki.len()>8192||local::hash(&spki)!=r.spki_sha256{
        return Err(invalid("certificate public key differs from externally pinned SPKI DER identity"));
    }
    let key=call(args(&["rsa","-pubin","-in","public.pem","-text","-noout"]))?;
    if !output_text(&key)?.starts_with("Public-Key: (3072 bit)\n"){
        return Err(invalid("only the explicit RSA3072 public-key profile is supported"));
    }
    let checked=call(args(&["pkey","-pubin","-in","public.pem","-pubcheck","-noout"]))?;
    if output_text(&checked)!="Key is valid\n"{return Err(invalid("OpenSSL public key validation profile did not establish key validity"));}
    let dates=call(args(&["x509","-inform","DER","-in","certificate.der","-noout","-startdate","-enddate"]))?;
    let (not_before,not_after)=certificate_dates(&dates)?;
    let time=certificate_time(not_before,not_after,observed_at);
    if r.validity==ValidityPolicy::RequireCurrent&&time!=CertificateTime::Current{
        return Err(invalid("selected certificate is not currently valid at the local observation clock"));
    }
    let (revocation_state,revocation_policy_sha256)=check_policy(operation,denylist.as_ref(),observed_at)?;
    if output_text(&call(signature_arguments())?)? != "Verified OK\n"{
        return Err(invalid("exact statement RSA-PSS signature verification did not return fixed success"));
    }
    guard()?;pin_inputs(operation,inputs,control)?;
    let finish=Utc::now();
    if r.validity==ValidityPolicy::RequireCurrent&&certificate_time(not_before,not_after,finish)!=CertificateTime::Current{
        return Err(invalid("certificate ceased being current during verification"));
    }
    check_policy(operation,denylist.as_ref(),finish)?;
    // Native owner retains its own failed work; this public-only scratch has no
    // credentials. No retained success declaration can bypass another invocation.
    let result=Verification{schema:"aniflow.creator-signature-verification/v1".into(),
        statement_sha256:r.statement_sha256.clone(),certificate_sha256:r.certificate_sha256.clone(),signature_sha256:r.signature_sha256.clone(),
        spki_sha256:r.spki_sha256.clone(),creator_id:operation.statement.creator_id.clone(),subjects:operation.statement.subjects.clone(),
        algorithm:ALGORITHM.into(),signature_state:"valid_for_exact_statement_bytes".into(),observed_at,clock_authority:"local_wall_clock; not_trusted_timestamp".into(),
        not_before,not_after,certificate_time:time,validity_policy:r.validity,revocation_state,revocation_policy_sha256,
        identity_scope:IDENTITY_SCOPE.into(),certificate_chain:"not_validated; certificate_is_only_the_selected_public_key_carrier".into(),
        signing_time:"not_established; certificate_validity_is_checked_at_observation_only".into(),byte_scope:BYTE_SCOPE.into(),
        tool:crate::ComponentIdentity{id:"openssl".into(),version:r.openssl.version.clone(),sha256:Some(r.openssl.sha256.clone())},
        tool_version_line:r.openssl_version_line.clone(),runtime_trust:RUNTIME_TRUST.into(),native_qualified:false,publication_authority:"none".into()};
    control.check()?;Ok(result)
}
/// Independently reexecute cryptographic verification over actual selected
/// bytes. A prior report/run/receipt is neither required nor accepted as proof.
pub fn verify(request:&Request,token:&CancellationToken)->Result<Verification>{
    let control=WorkControl::new(request,token);control.check()?;
    let operation=binding::capture_controlled(request,&control)?;
    let inputs=operation.source_paths().iter().map(|(id,path)|((*id).to_owned(),(*path).to_owned())).collect::<Vec<_>>();
    let parent=&request.verification_work_directory;
    protect(parent,&protected_roots(request)?)?;ensure_canonical_directory(parent)?;
    let result=verify_bound(&operation,&inputs,parent,GroupPolicy::Own,&control)?;
    binding::recheck_controlled(&operation,&control)?;control.check()?;
    Ok(result)
}
