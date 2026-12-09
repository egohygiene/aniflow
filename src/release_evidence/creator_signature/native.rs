use super::*;
use crate::audio_inspection::process::GroupPolicy;
use crate::frame_io::{copy_pinned_with_reserve,ensure_parent,provider_work_parent,require_absent};
use crate::{ArtifactKind,ArtifactRole,ProviderInvocationArtifactBinding,ProviderInvocationRequest,StreamRole};

pub(crate) fn input_port<'a>(values:&'a [ProviderInvocationArtifactBinding],id:&str)->Result<&'a ProviderInvocationArtifactBinding>{
    let v=values.iter().filter(|v|v.port==id).collect::<Vec<_>>();
    if v.len()!=1||v[0].artifact_id!=id||v[0].kind!=ArtifactKind::File||v[0].artifact_type!="application/octet-stream"
        ||v[0].artifact_role!=ArtifactRole::Intermediate||v[0].stream_role!=Some(StreamRole::Attachment){
        return Err(invalid("signature provider input port/type/identity differs from exact finite profile"));
    }
    Ok(v[0])
}
pub fn execute_invocation(request:&ProviderInvocationRequest)->Result<()>{
    let started=std::time::Instant::now();request.validate()?;
    if !cfg!(unix){return Err(invalid("creator-signature provider requires Unix process-group runtime"));}
    let operation:Operation=serde_json::from_value(serde_json::to_value(&request.configuration.values)
        .map_err(|_|invalid("invalid signature provider configuration"))?)
        .map_err(|_|invalid("invalid closed signature verification operation"))?;
    operation.validate()?;
    if operation.configuration()?!=request.configuration||request.inputs.len()!=operation.inputs.len()
        ||request.outputs.len()!=OUTPUTS.len()||request.stage_id!="creator_signature_verify"{
        return Err(invalid("signature native operation/stage/input/output set differs from locked intent"));
    }
    let token=CancellationToken::default();let control=WorkControl::at(started,&operation.request,&token);control.check()?;
    let inputs=operation.inputs.iter().map(|input|{
        let bound=input_port(&request.inputs,&input.id)?;
        if binding::identity_controlled(&bound.path,input.byte_count,&control)?!=(input.sha256.clone(),input.byte_count){
            return Err(invalid("signature invocation actual input differs from pinned operation"));
        }
        Ok((input.id.clone(),bound.path.clone()))
    }).collect::<Result<Vec<_>>>()?;
    let mut protected=protected_roots(&operation.request)?;
    protected.push(operation.request.verification_work_directory.clone());
    protected.extend(inputs.iter().filter_map(|(_,p)|p.parent().map(Path::to_owned)));
    check_roots(&protected)?;
    let mut outputs:Vec<PathBuf>=Vec::new();
    for (index,(id,_)) in OUTPUTS.iter().enumerate(){
        let v=request.outputs.iter().filter(|v|v.port==*id).collect::<Vec<_>>();
        if v.len()!=1||v[0].artifact_id!=*id||v[0].kind!=ArtifactKind::File
            ||v[0].artifact_type!=runtime::output_type(index)
            ||v[0].artifact_role!=if index==3{ArtifactRole::ValidationEvidence}else{ArtifactRole::RunEvidence}
            ||v[0].stream_role!=Some(StreamRole::Attachment){
            return Err(invalid("signature provider output differs from exact stable artifact contract"));
        }
        let path=v[0].path.clone();
        protect(&path,&protected)?;
        protect(path.parent().ok_or_else(||invalid("signature output has no parent"))?,&protected)?;
        require_absent(&path)?;
        for (_,input) in &inputs{if path.starts_with(input)||input.starts_with(&path){return Err(invalid("signature outputs overlap an input"));}}
        for tool in [&operation.request.openssl.executable,&operation.request.provider_executable]{
            if path.starts_with(tool)||tool.starts_with(&path){return Err(invalid("signature output overlaps selected tool"));}
        }
        for previous in &outputs{if path.starts_with(previous)||previous.starts_with(&path){return Err(invalid("signature outputs overlap"));}}
        outputs.push(path);
    }
    // Validate the complete port set and all original roots before any mkdir.
    control.check()?;
    for path in &outputs{control.check()?;ensure_parent(path.parent().ok_or_else(||invalid("signature output has no parent"))?)?;control.check()?;}
    let parent=outputs[0].parent().ok_or_else(||invalid("signature output parent missing"))?;
    let work=provider_work_parent(parent)?;
    protect(&work,&protected)?;
    for (_,input) in &inputs{
        if work.starts_with(input)||input.starts_with(&work){return Err(invalid("signature retained work overlaps an input"));}
    }
    let verified=crypto::verify_bound(&operation,&inputs,&work,GroupPolicy::Inherit,&control)?;
    let expected=binding::expected_outputs(&operation)?;
    for (index,input) in ["statement","certificate","signature"].iter().enumerate(){
        let source=inputs.iter().find(|(id,_)|id==input).ok_or_else(||invalid("signature input disappeared"))?;
        control.check()?;
        copy_pinned_with_reserve(&source.1,&outputs[index],&(expected[index].sha256.clone(),expected[index].byte_count),
            DOCUMENT_BYTES,&token,operation.request.limits.minimum_free_bytes)?;control.check()?;
    }
    // Output paths in the report are logical final workspace paths. Invocation
    // candidate paths above are deliberately absent from serialized authority.
    let report=Report{schema:REPORT_SCHEMA.into(),operation:operation.clone(),
        provider_lock_sha256:request.provider_lock_sha256.clone(),verification:verified,outputs:expected};
    binding::verify_report(&report)?;
    let encoded=canonical_json_bytes(&report)?;
    if encoded.len() as u64>REPORT_BYTES{return Err(invalid("signature native report exceeds 2 MiB"));}
    control.check()?;local::write(&outputs[3],&encoded)?;control.check()?;
    for (index,out) in outputs[..3].iter().enumerate(){
        if binding::identity_controlled(out,DOCUMENT_BYTES,&control)?!=(report.outputs[index].sha256.clone(),report.outputs[index].byte_count){
            return Err(invalid("signature promoted candidate bytes changed before native completion"));
        }
    }
    control.check()?;Ok(())
}
