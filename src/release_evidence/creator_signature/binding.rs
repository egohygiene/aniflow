use super::*;
use crate::destination::posting::MemberVisibility;
use crate::frame_io::{ensure_canonical_directory,require_absent};
use std::io::Read;

pub(crate) fn bytes(path:&Path,maximum:u64)->Result<Vec<u8>>{
    let before=identity(path,maximum)?;
    let mut value=Vec::new();
    crate::audio_inspection::process::open_regular(path).map_err(|_|invalid("cannot open bounded public signature input"))?
        .take(maximum+1).read_to_end(&mut value).map_err(|_|invalid("cannot read bounded public signature input"))?;
    if (local::hash(&value),value.len() as u64)!=before||identity(path,maximum)?!=before{return Err(invalid("public signature input changed during read"));}
    Ok(value)
}
pub fn prepare(request:&PrepareRequest,token:&CancellationToken)->Result<PreparePlan>{
    request.validate()?;cancelled(token)?;
    // This is the existing archival byte authority, not current producer approval.
    super::super::verify(&request.bundle_directory,&request.manifest_sha256,token)?;
    let file=request.bundle_directory.join("subjects.json");
    let raw=bytes(&file,local::DOCUMENT_BYTES)?;
    if local::hash(&raw)!=request.manifest_sha256{return Err(invalid("signature preparation archive manifest changed"));}
    let manifest:super::super::SubjectManifest=decode_json(&raw,"retained release subjects")?;
    if canonical_json_bytes(&manifest)?!=raw{return Err(invalid("archive manifest canonical bytes changed"));}
    let selected=request.subject_ids.iter().collect::<BTreeSet<_>>();
    let mut subjects=Vec::new();
    for s in &manifest.subjects{
        if !selected.contains(&s.id){continue;}
        if s.visibility!=MemberVisibility::Public{return Err(invalid("signature preparation may disclose only explicitly public archive subjects"));}
        subjects.push(SignedSubject{id:s.id.clone(),role:s.role,sha256:s.sha256.clone(),byte_count:s.byte_count,
            parents:s.parents.iter().filter(|p|selected.contains(p)).cloned().collect()});
    }
    if subjects.len()!=request.subject_ids.len(){return Err(invalid("selected public signing subject missing from pinned archive"));}
    let statement=Statement{schema:STATEMENT_SCHEMA.into(),release_id:manifest.release_id,version:manifest.version,
        creator_id:format!("spki-sha256:{}",request.spki_sha256),creator_label:request.creator_label.clone(),
        certificate_sha256:request.certificate_sha256.clone(),spki_sha256:request.spki_sha256.clone(),algorithm:ALGORITHM.into(),
        subjects,identity_scope:IDENTITY_SCOPE.into()};
    statement.validate()?;
    let encoded=canonical_json_bytes(&statement)?;
    super::super::verify(&request.bundle_directory,&request.manifest_sha256,token)?;
    cancelled(token)?;
    Ok(PreparePlan{schema:"aniflow.creator-signature-prepare-plan/v1".into(),statement,
        statement_sha256:local::hash(&encoded),statement_byte_count:encoded.len() as u64})
}
/// Write only the canonical public statement, never the private preparation request.
pub fn write_statement(request:&PrepareRequest,file:&Path,token:&CancellationToken)->Result<PreparePlan>{
    if !normalized(file){return Err(invalid("public statement output needs a normalized absolute path"));}
    if file.starts_with(&request.bundle_directory)||request.bundle_directory.starts_with(file){return Err(invalid("public statement must not modify its private source archive"));}
    require_absent(file)?;
    let parent=file.parent().ok_or_else(||invalid("public statement output needs a parent"))?;
    ensure_canonical_directory(parent)?;
    let planned=prepare(request,token)?;
    local::write(file,&canonical_json_bytes(&planned.statement)?)?;
    if prepare(request,token)?!=planned||identity(file,DOCUMENT_BYTES)?!=(planned.statement_sha256.clone(),planned.statement_byte_count){
        return Err(invalid("public statement/source changed while preparing; partial file is not adopted"));
    }
    Ok(planned)
}
pub(crate) fn capture(request:&Request,token:&CancellationToken)->Result<Operation>{
    request.validate()?;cancelled(token)?;check_roots(&protected_roots(request)?)?;
    let raw=bytes(&request.statement_file,DOCUMENT_BYTES)?;
    if local::hash(&raw)!=request.statement_sha256{return Err(invalid("statement differs from external exact-byte pin"));}
    let statement=Statement::from_json_slice(&raw)?;
    let mut inputs=vec![InputIdentity{id:"statement".into(),sha256:request.statement_sha256.clone(),byte_count:raw.len() as u64}];
    for (id,path,pin,maximum) in [
        ("certificate",&request.certificate_file,&request.certificate_sha256,DOCUMENT_BYTES),
        ("signature",&request.signature_file,&request.signature_sha256,384),
    ]{
        cancelled(token)?;
        let observed=identity(path,maximum)?;
        if &observed.0!=pin{return Err(invalid("certificate/signature differs from externally selected pin"));}
        inputs.push(InputIdentity{id:id.into(),sha256:observed.0,byte_count:observed.1});
    }
    for (i,(s,f)) in statement.subjects.iter().zip(&request.subjects).enumerate(){
        cancelled(token)?;
        let observed=identity(&f.file,request.limits.maximum_subject_bytes)?;
        if observed!=(s.sha256.clone(),s.byte_count){return Err(invalid("current public media/sidecar bytes differ from signed statement"));}
        inputs.push(InputIdentity{id:format!("subject_{i:04}"),sha256:observed.0,byte_count:observed.1});
    }
    if let RevocationPolicy::PinnedLocalDenylist{file,sha256}=&request.revocation{
        let raw=bytes(file,DOCUMENT_BYTES)?;
        if local::hash(&raw)!=*sha256{return Err(invalid("operator local denylist differs from external pin"));}
        Denylist::from_json_slice(&raw)?;
        inputs.push(InputIdentity{id:"denylist".into(),sha256:sha256.clone(),byte_count:raw.len() as u64});
    }
    let tool=identity(&request.openssl.executable,TOOL_BYTES)?;
    if tool.0!=request.openssl.sha256{return Err(invalid("configured OpenSSL executable differs from its pin"));}
    let operation=Operation{schema:OPERATION_SCHEMA.into(),request:request.clone(),statement,inputs,tool_byte_count:tool.1};
    operation.validate()?;cancelled(token)?;Ok(operation)
}
pub(crate) fn recheck(operation:&Operation,token:&CancellationToken)->Result<()>{
    operation.validate()?;
    if capture(&operation.request,token)?!=*operation{return Err(invalid("signature statement/key/tool/policy/public subject bytes changed; no stale reuse"));}
    Ok(())
}
pub(crate) fn expected_outputs(operation:&Operation)->Result<Vec<OutputIdentity>>{
    Ok(OUTPUTS[..3].iter().zip(["statement","certificate","signature"]).map(|((id,path),input)|{
        let p=operation.input(input)?;
        Ok(OutputIdentity{id:(*id).into(),relative_path:(*path).into(),sha256:p.sha256.clone(),byte_count:p.byte_count})
    }).collect::<Result<Vec<_>>>()?)
}
pub(crate) fn verify_report(report:&Report)->Result<()>{
    report.operation.validate()?;
    require_sha256(&report.provider_lock_sha256,"signature report provider lock")?;
    if report.schema!=REPORT_SCHEMA||report.outputs!=expected_outputs(&report.operation)?{
        return Err(invalid("signature report output IDs/relative paths differ from fixed promoted workspace profile"));
    }
    let v=&report.verification;
    let r=&report.operation.request;
    if v.schema!="aniflow.creator-signature-verification/v1"||v.statement_sha256!=r.statement_sha256
        ||v.certificate_sha256!=r.certificate_sha256||v.signature_sha256!=r.signature_sha256||v.spki_sha256!=r.spki_sha256
        ||v.creator_id!=report.operation.statement.creator_id||v.subjects!=report.operation.statement.subjects
        ||v.algorithm!=ALGORITHM||v.signature_state!="valid_for_exact_statement_bytes"
        ||v.identity_scope!=IDENTITY_SCOPE||v.certificate_chain!="not_validated; certificate_is_only_the_selected_public_key_carrier"
        ||v.clock_authority!="local_wall_clock; not_trusted_timestamp"
        ||v.signing_time!="not_established; certificate_validity_is_checked_at_observation_only"
        ||v.byte_scope!=BYTE_SCOPE||v.tool!=(crate::ComponentIdentity{id:"openssl".into(),version:r.openssl.version.clone(),sha256:r.openssl.sha256.clone()})||v.tool_version_line!=r.openssl_version_line
        ||v.validity_policy!=r.validity||v.runtime_trust!=RUNTIME_TRUST||v.native_qualified||v.publication_authority!="none"
        ||v.not_before>=v.not_after
        ||v.certificate_time!=crypto::certificate_time(v.not_before,v.not_after,v.observed_at)
        ||(r.validity==ValidityPolicy::RequireCurrent&&v.certificate_time!=CertificateTime::Current)
        ||v.revocation_policy_sha256!=match &r.revocation{RevocationPolicy::NotChecked=>None,RevocationPolicy::PinnedLocalDenylist{sha256,..}=>Some(sha256.clone())}
        ||v.revocation_state!=match &r.revocation{RevocationPolicy::NotChecked=>"not_checked",RevocationPolicy::PinnedLocalDenylist{..}=>"not_listed_in_current_operator_selected_denylist; independent_revocation_not_established"} {
        return Err(invalid("signature verification report differs from exact selected profile/key/byte/time/policy facts"));
    }
    Ok(())
}
