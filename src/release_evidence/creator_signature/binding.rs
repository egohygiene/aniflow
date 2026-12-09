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
pub(crate) fn identity_controlled(path:&Path,maximum:u64,control:&WorkControl<'_>)->Result<(String,u64)>{
    control.check()?;
    let value=crate::audio_inspection::process::hash_regular_controlled(path,maximum,&||control.check().is_err());
    control.check()?;
    value.map_err(|_|invalid("bounded current signature input cannot be read or changed"))
}
pub(crate) fn bytes_controlled(path:&Path,maximum:u64,control:&WorkControl<'_>)->Result<Vec<u8>>{
    let before=identity_controlled(path,maximum,control)?;
    let mut file=crate::audio_inspection::process::open_regular(path).map_err(|_|invalid("cannot open controlled public signature input"))?;
    let mut value=Vec::new();let mut buffer=[0_u8;65_536];
    loop{
        control.check()?;
        let count=file.read(&mut buffer).map_err(|_|invalid("cannot read controlled public signature input"))?;
        control.check()?;
        if count==0{break;}
        if (value.len() as u64).checked_add(count as u64).is_none_or(|n|n>maximum){return Err(invalid("controlled signature input exceeded byte limit"));}
        value.extend_from_slice(&buffer[..count]);
    }
    if (local::hash(&value),value.len() as u64)!=before||identity_controlled(path,maximum,control)?!=before{return Err(invalid("controlled signature input changed"));}
    control.check()?;Ok(value)
}
#[cfg(all(test,unix))]
pub(crate) fn capture(request:&Request,token:&CancellationToken)->Result<Operation>{
    let control=WorkControl::new(request,token);capture_controlled(request,&control)
}
/// Pure selection/resource admission before observing later certificate/media
/// files. Operation readback uses exactly the same identity/limit rules.
pub(crate) fn validate_selection(request:&Request,statement:&Statement)->Result<()>{
    if statement.certificate_sha256!=request.certificate_sha256||statement.spki_sha256!=request.spki_sha256
        ||statement.subjects.len()!=request.subjects.len()
        ||local::hash(&canonical_json_bytes(statement)?)!=request.statement_sha256{
        return Err(invalid("signed statement differs from selected key/certificate/exact statement/member count"));
    }
    let mut total=0u64;
    for (s,f) in statement.subjects.iter().zip(&request.subjects){
        if s.id!=f.id||s.byte_count>request.limits.maximum_subject_bytes{
            return Err(invalid("signed selection order/ID or declared per-subject size exceeds selected limits"));
        }
        total=total.checked_add(s.byte_count).ok_or_else(||invalid("signed selection declared byte sum overflow"))?;
        if total>request.limits.maximum_total_subject_bytes{
            return Err(invalid("signed selection declared total exceeds selected byte limit before media observation"));
        }
    }
    Ok(())
}
pub(crate) fn capture_controlled(request:&Request,control:&WorkControl<'_>)->Result<Operation>{
    let token=control.token;control.check()?;request.validate()?;check_roots(&protected_roots(request)?)?;ensure_canonical_directory(&request.verification_work_directory)?;control.check()?;
    let raw=bytes_controlled(&request.statement_file,DOCUMENT_BYTES,control)?;
    if local::hash(&raw)!=request.statement_sha256{return Err(invalid("statement differs from external exact-byte pin"));}
    let statement=Statement::from_json_slice(&raw)?;
    validate_selection(request,&statement)?;control.check()?;
    let mut inputs=vec![InputIdentity{id:"statement".into(),sha256:request.statement_sha256.clone(),byte_count:raw.len() as u64}];
    for (id,path,pin,maximum) in [
        ("certificate",&request.certificate_file,&request.certificate_sha256,DOCUMENT_BYTES),
        ("signature",&request.signature_file,&request.signature_sha256,384),
    ]{
        cancelled(token)?;
        let observed=identity_controlled(path,maximum,control)?;
        if &observed.0!=pin{return Err(invalid("certificate/signature differs from externally selected pin"));}
        inputs.push(InputIdentity{id:id.into(),sha256:observed.0,byte_count:observed.1});
    }
    for (i,(s,f)) in statement.subjects.iter().zip(&request.subjects).enumerate(){
        cancelled(token)?;
        let observed=identity_controlled(&f.file,s.byte_count,control)?;
        if observed!=(s.sha256.clone(),s.byte_count){return Err(invalid("current public media/sidecar bytes differ from signed statement"));}
        inputs.push(InputIdentity{id:format!("subject_{i:04}"),sha256:observed.0,byte_count:observed.1});
    }
    if let RevocationPolicy::PinnedLocalDenylist{file,sha256}=&request.revocation{
        let raw=bytes_controlled(file,DOCUMENT_BYTES,control)?;
        if local::hash(&raw)!=*sha256{return Err(invalid("operator local denylist differs from external pin"));}
        Denylist::from_json_slice(&raw)?;
        inputs.push(InputIdentity{id:"denylist".into(),sha256:sha256.clone(),byte_count:raw.len() as u64});
    }
    let tool=identity_controlled(&request.openssl.executable,TOOL_BYTES,control)?;
    if tool.0!=request.openssl.sha256{return Err(invalid("configured OpenSSL executable differs from its pin"));}
    let operation=Operation{schema:OPERATION_SCHEMA.into(),request:request.clone(),statement,inputs,tool_byte_count:tool.1};
    operation.validate()?;control.check()?;Ok(operation)
}
#[cfg(all(test,unix))]
pub(crate) fn recheck(operation:&Operation,token:&CancellationToken)->Result<()>{
    let control=WorkControl::new(&operation.request,token);recheck_controlled(operation,&control)
}
pub(crate) fn recheck_controlled(operation:&Operation,control:&WorkControl<'_>)->Result<()>{
    control.check()?;operation.validate()?;
    if capture_controlled(&operation.request,control)?!=*operation{return Err(invalid("signature statement/key/tool/policy/public subject bytes changed; no stale reuse"));}
    control.check()?;Ok(())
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
        ||v.byte_scope!=BYTE_SCOPE||v.tool!=(crate::ComponentIdentity{id:"openssl".into(),version:r.openssl.version.clone(),sha256:Some(r.openssl.sha256.clone())})||v.tool_version_line!=r.openssl_version_line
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
