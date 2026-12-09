use super::*;
use crate::audio_inspection::process::GroupPolicy;
use crate::frame_io::ensure_canonical_directory;
use crate::{PipelineV3Plan,PipelineV3RunOutcome,PipelineV3RunProgress};
use serde_json::json;
pub(crate) fn output_type(index:usize)->&'static str{
    match index{0=>"application/vnd.aniflow.creator-signature-statement+json",1=>"application/pkix-cert",
        2=>"application/octet-stream",_=>"application/vnd.aniflow.creator-signature-report+json"}
}
impl Operation {
    fn reference()->crate::ConfigurationSchemaReference{
        crate::ConfigurationSchemaReference{id:OPERATION_SCHEMA.into(),version:"1.0.0".into(),
            sha256:local::hash(include_bytes!("../../../docs/contracts/creator-signature-operation-v1.schema.json"))}
    }
    pub(crate) fn configuration(&self)->Result<crate::ProviderConfiguration>{
        self.validate()?;
        let value=serde_json::to_value(self).map_err(|_|invalid("cannot serialize signature operation"))?;
        crate::ProviderConfiguration::new(
            crate::ProviderReference{id:PROVIDER_ID.into(),version:"1.0.0".into()},
            crate::CapabilityReference{id:CAPABILITY_ID.into(),version:"1.0.0".into()},Self::reference(),
            value.as_object().ok_or_else(||invalid("signature operation must be object"))?.iter().map(|(k,v)|(k.clone(),v.clone())).collect())
    }
    fn inventory(&self)->crate::ComponentInventory{
        crate::ComponentInventory{tools:vec![crate::ComponentIdentity{id:"openssl".into(),
            version:self.request.openssl.version.clone(),sha256:Some(self.request.openssl.sha256.clone())}],codecs:vec![],models:vec![]}
    }
    fn manifest(&self)->Result<crate::ProviderManifest>{
        let port=|name:&str,kind:&str,role:&str|json!({"name":name,"artifact_type":kind,"artifact_role":role,"stream_role":"attachment","cardinality":"one","immutable":true});
        let inputs=self.inputs.iter().map(|v|port(&v.id,"application/octet-stream","intermediate")).collect::<Vec<_>>();
        let outputs=OUTPUTS.iter().enumerate().map(|(i,(id,_))|port(id,output_type(i),if i==3{"validation_evidence"}else{"run_evidence"})).collect::<Vec<_>>();
        let doc=json!({"schema":"aniflow.provider-manifest/v1","provider":{"id":PROVIDER_ID,"version":"1.0.0","display_name":"aniflow exact public creator signature verifier"},
            "configuration_schemas":[Self::reference()],"capabilities":[{"id":CAPABILITY_ID,"version":"1.0.0","kind":"artifact_validator",
            "configuration_schema":Self::reference(),"inputs":inputs,"outputs":outputs,"batching":"whole_artifact","max_concurrency":1,
            "requirements":{"tools":[{"id":"openssl","version_requirement":format!("={}",self.request.openssl.version),"sha256":self.request.openssl.sha256}],
                "codecs":[],"models":[],"compute":{"minimum_cpu_threads":1,"minimum_memory_mib":0,"minimum_storage_mib":0,"gpu":"forbidden","network":"forbidden"}},
            "behavior":{"determinism":"environment_dependent","fidelity":"observational","cacheable":false,"content_changes":false,
                "side_effects":["filesystem_read","filesystem_write","environment_read","subprocess"]},
            "lifecycle":{"progress":"none","cancellation":"process_signal"}}],
            "provenance":{"required":["input_digests","output_digests","pipeline_configuration","effective_configuration","provider_identity","capability_identity","tool_versions","codec_versions","model_identities","validation_evidence"]}});
        crate::ProviderManifest::from_json_slice(&canonical_json_bytes(&doc)?)
    }
}
struct Prepared{operation:Operation,plan:PipelineV3Plan,registry:crate::ProviderRegistry,bindings:Vec<crate::PipelineInputBinding>}
fn prepare_native(request:&Request,control:&WorkControl<'_>)->Result<Prepared>{
    let operation=binding::capture_controlled(request,control)?;
    let inputs=operation.inputs.iter().map(|v|json!({"id":v.id,"artifact_type":"application/octet-stream","artifact_role":"intermediate","stream_role":"attachment"})).collect::<Vec<_>>();
    let stage_inputs=operation.inputs.iter().map(|v|json!({"port":v.id,"artifacts":[v.id]})).collect::<Vec<_>>();
    let stage_outputs=OUTPUTS.iter().map(|(id,path)|json!({"port":id,"artifacts":[{"id":id,"relative_path":path,"kind":"file"}]})).collect::<Vec<_>>();
    let validations=OUTPUTS.iter().map(|(id,_)|json!({"id":format!("{id}_integrity"),"artifact":id,"contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1})).collect::<Vec<_>>();
    let outputs=OUTPUTS.iter().map(|(id,_)|json!({"id":id,"artifact":id,"required_validations":[format!("{id}_integrity")]})).collect::<Vec<_>>();
    let doc=json!({"schema":"aniflow.pipeline/v3","name":"exact-public-creator-signature-verification","inputs":inputs,
        "stages":[{"id":"creator_signature_verify","depends_on":[],"capability":{"id":CAPABILITY_ID,"version_requirement":"=1.0.0"},
            "provider":{"primary":{"registration_id":"creator_signature_verify"},"fallbacks":[]},"inputs":stage_inputs,"outputs":stage_outputs,"validations":validations}],"outputs":outputs});
    let pipeline=crate::PipelineV3Configuration::from_yaml_slice(&canonical_json_bytes(&doc)?).map_err(|e|invalid(&e.message))?;
    let mut registry=crate::ProviderRegistry::new();
    registry.register(crate::ProviderRegistration::new("creator_signature_verify",operation.manifest()?,operation.configuration()?,
        request.provider_executable.clone(),"aniflow-creator-signature-verification-v1",operation.inventory())?)?;
    let bindings=operation.source_paths().iter().map(|(id,path)|crate::PipelineInputBinding::new(*id,*path)).collect::<Vec<_>>();
    control.check()?;
    let planned=crate::pipeline_v3::resolve_pipeline_v3_controlled_files(&pipeline,&bindings,&registry,&crate::audio_inspection::context(),&||control.check().is_err());
    control.check()?;
    let plan=planned.map_err(|e|invalid(&e.message))?;
    if plan.payload.inputs.len()!=operation.inputs.len(){return Err(invalid("signature native plan input membership differs"));}
    for expected in &operation.inputs{
        let values=plan.payload.inputs.iter().filter(|p|p.id==expected.id).collect::<Vec<_>>();
        if values.len()!=1||values[0].content_sha256!=expected.sha256||values[0].byte_count!=expected.byte_count{
            return Err(invalid("signature native plan does not bind actual exact public input bytes"));
        }
    }
    binding::recheck_controlled(&operation,control)?;
    Ok(Prepared{operation,plan,registry,bindings})
}
fn bounds(operation:&Operation)->crate::ProviderExecutionLimits{
    crate::ProviderExecutionLimits{timeout:std::time::Duration::from_millis(operation.request.limits.overall_timeout_milliseconds),
        termination_grace_period:std::time::Duration::from_millis(2_000),maximum_stdout_bytes:65_536,maximum_stderr_bytes:65_536,
        maximum_artifact_files:4,maximum_artifact_bytes:REPORT_BYTES+DOCUMENT_BYTES*3}
}
pub(super) fn disjoint(root:&Path,operation:&Operation)->Result<()>{
    protect(root,&protected_roots(&operation.request)?)?;
    if root.starts_with(&operation.request.verification_work_directory){return Err(invalid("native signature output/run root must not be inside the independent verification work directory"));}
    for (_,input) in operation.source_paths(){
        if root.starts_with(input)||input.starts_with(root){return Err(invalid("signature run root overlaps selected public inputs"));}
    }
    for tool in [&operation.request.openssl.executable,&operation.request.provider_executable]{
        if root.starts_with(tool)||tool.starts_with(root){return Err(invalid("signature run root overlaps selected tools"));}
    }
    Ok(())
}
pub fn plan(request:&Request,token:&CancellationToken)->Result<PipelineV3Plan>{let control=WorkControl::new(request,token);Ok(prepare_native(request,&control)?.plan)}
pub fn run<F:FnMut(&PipelineV3RunProgress)>(request:Request,parent:&Path,token:&CancellationToken,progress:F)->Result<PipelineV3RunOutcome>{
    let control=WorkControl::new(&request,token);control.check()?;ensure_canonical_directory(parent)?;
    let p=prepare_native(&request,&control)?;disjoint(parent,&p.operation)?;
    crate::video_assembly::require_storage(parent,p.operation.working_bytes()?,request.limits.minimum_free_bytes)?;
    control.check()?;let limits=bounds(&p.operation);
    let result=crate::run_v3_with_progress_and_cancellation(crate::PipelineV3RunRequest::new(p.plan,p.bindings,p.registry)
        .with_output_directory(parent).with_execution_limits(limits),token,progress)?;
    binding::recheck_controlled(&p.operation,&control)?;control.check()?;Ok(result)
}
pub fn resume<F:FnMut(&PipelineV3RunProgress)>(request:Request,root:&Path,token:&CancellationToken,progress:F)->Result<PipelineV3RunOutcome>{
    let control=WorkControl::new(&request,token);control.check()?;ensure_canonical_directory(root)?;
    let p=prepare_native(&request,&control)?;disjoint(root,&p.operation)?;
    protect(root,&[request.verification_work_directory.clone()])?;
    let workspace=crate::PipelineV3Workspace::open_read_only(root)?;
    let saved:serde_json::Value=local::read_bounded(&workspace.plan(),67_108_864)?;
    if PipelineV3Plan::from_json_slice(&canonical_json_bytes(&saved)?).map_err(|e|invalid(&e.message))?!=p.plan{
        return Err(invalid("signature source/tool/algorithm/key/subject/policy changed; no stale resume"));
    }
    crate::video_assembly::require_storage(root,p.operation.working_bytes()?,request.limits.minimum_free_bytes)?;
    let limits=bounds(&p.operation);
    let result=crate::resume_v3_with_progress_and_cancellation(crate::PipelineV3ResumeRequest::new(root,p.bindings,p.registry)
        .with_execution_limits(limits),token,progress)?;
    binding::recheck_controlled(&p.operation,&control)?;control.check()?;Ok(result)
}
/// Current observation rehashes promoted workspace outputs and independently
/// reexecutes OpenSSL; an integrity checkpoint or old report alone never verifies.
pub fn status(root:&Path,token:&CancellationToken)->Result<Status>{
    let started=std::time::Instant::now();cancelled(token)?;ensure_canonical_directory(root)?;
    let workspace=crate::PipelineV3Workspace::open_read_only(root)?;
    let saved:serde_json::Value=local::read_bounded(&workspace.plan(),67_108_864)?;
    let plan=PipelineV3Plan::from_json_slice(&canonical_json_bytes(&saved)?).map_err(|e|invalid(&e.message))?;
    let before=crate::status_v3(root)?;
    if plan.payload.pipeline_name!="exact-public-creator-signature-verification"||plan.payload.stages.len()!=1
        ||plan.payload.outputs.len()!=4||plan.payload.stages[0].id!="creator_signature_verify"
        ||plan.payload.stages[0].provider_lock.payload.provider.id!=PROVIDER_ID||before.payload.plan_sha256!=plan.plan_sha256{
        return Err(invalid("signature status needs one current exact native verifier plan"));
    }
    let mut outputs=Vec::new();let mut current=None;let mut final_budget=None;
    if before.payload.state==crate::PipelineV3RunState::Complete{
        if before.payload.delivery.is_none(){return Err(invalid("signature completion lacks current delivery marker"));}
        for (id,path) in OUTPUTS{
            let matches=before.payload.outputs.iter().filter(|a|a.id==id).collect::<Vec<_>>();
            if matches.len()!=1{return Err(invalid("signature published artifact missing or duplicated"));}
            let a=matches[0];
            if a.relative_path.as_deref()!=Some(path){return Err(invalid("signature output logical workspace path differs"));}
            let file=root.join(path);
            if identity(&file,REPORT_BYTES)?!=(a.sha256.clone(),a.byte_count){return Err(invalid("signature published exact bytes changed"));}
            outputs.push(OutputLocator{id:id.into(),file,sha256:a.sha256.clone(),byte_count:a.byte_count});
        }
        let report:Report=local::read_bounded(&outputs[3].file,REPORT_BYTES)?;
        binding::verify_report(&report)?;
        let control=WorkControl::at(started,&report.operation.request,token);control.check()?;
        let prepared=prepare_native(&report.operation.request,&control)?;
        let stage=&plan.payload.stages[0];
        if prepared.plan!=plan||prepared.operation!=report.operation||report.provider_lock_sha256!=stage.provider_lock.lock_sha256
            ||report.operation.configuration()?.effective_configuration_sha256!=stage.provider_lock.payload.effective_configuration_sha256{
            return Err(invalid("signature report/plan/provider/tool/input/policy differs from current selected owner"));
        }
        for (a,b) in report.outputs.iter().zip(&outputs[..3]){
            if a.id!=b.id||a.sha256!=b.sha256||a.byte_count!=b.byte_count{return Err(invalid("signature report does not match promoted exact bytes"));}
        }
        let checkpoint_ref=before.payload.stages.iter().find(|s|s.stage_id=="creator_signature_verify").and_then(|s|s.checkpoint.as_ref())
            .ok_or_else(||invalid("signature accepted native checkpoint missing"))?;
        let checkpoint=crate::load_stage_checkpoint(&workspace,checkpoint_ref)?;
        if checkpoint.payload.plan_sha256!=plan.plan_sha256||checkpoint.payload.provider_lock_sha256!=stage.provider_lock.lock_sha256
            ||outputs.iter().any(|a|!checkpoint.payload.validations.iter().any(|v|v.artifact_id==a.id&&v.artifact_sha256==a.sha256&&v.accepted&&v.contract==crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1)){
            return Err(invalid("signature accepted native checkpoint lacks exact artifact integrity validations"));
        }
        let mut actual=report.operation.source_paths().iter().map(|(id,file)|((*id).to_owned(),(*file).to_owned())).collect::<Vec<_>>();
        for (input,out) in ["statement","certificate","signature"].iter().zip(&outputs[..3]){
            actual.iter_mut().find(|(id,_)|id==input).ok_or_else(||invalid("signature current input missing"))?.1=out.file.clone();
        }
        let parent=&report.operation.request.verification_work_directory;
        protect(parent,&protected_roots(&report.operation.request)?)?;ensure_canonical_directory(parent)?;
        current=Some(crypto::verify_bound(&report.operation,&actual,parent,GroupPolicy::Own,&control)?);
        binding::recheck_controlled(&report.operation,&control)?;control.check()?;final_budget=Some(control);
    }
    if crate::status_v3(root)?!=before{return Err(invalid("signature native authority changed during current verification"));}
    for a in &outputs{
        let observed=if let Some(control)=&final_budget{binding::identity_controlled(&a.file,REPORT_BYTES,control)?}else{identity(&a.file,REPORT_BYTES)?};
        if observed!=(a.sha256.clone(),a.byte_count){return Err(invalid("signature current output changed"));}
    }
    if let Some(control)=&final_budget{control.check()?;}
    Ok(Status{schema:"aniflow.creator-signature-status/v1".into(),plan_sha256:plan.plan_sha256,run_sha256:before.manifest_sha256,
        state:if before.payload.state==crate::PipelineV3RunState::Complete{"complete"}else{"incomplete"}.into(),current,outputs,
        private_signing:"unavailable; public verification only".into(),publication_authority:"none".into()})
}
