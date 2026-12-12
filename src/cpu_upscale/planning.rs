use super::*;
use crate::provider::{canonical_sha256, canonical_json_bytes};
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};

fn port(name:&str,kind:&str,role:&str,stream:&str,cardinality:&str)->Value {
    json!({"name":name,"artifact_type":kind,"artifact_role":role,"stream_role":stream,
        "cardinality":cardinality,"immutable":true})
}
fn schema()->crate::ConfigurationSchemaReference {
    crate::ConfigurationSchemaReference{id:OPERATION.into(),version:"1.0.0".into(),
        sha256:format!("{:x}",Sha256::digest(include_bytes!("../../providers/cpu-realesrgan/operation.schema.json")))}
}
impl Operation {
    pub(super) fn configuration(&self)->Result<crate::ProviderConfiguration> {
        self.validate()?;
        let value=serde_json::to_value(self).map_err(|e|invalid(e.to_string()))?;
        crate::ProviderConfiguration::new(crate::ProviderReference{id:PROVIDER.into(),version:"1.0.0".into()},
            crate::CapabilityReference{id:self.capability().into(),version:"1.0.0".into()},
            schema(),value.as_object().ok_or_else(||invalid("CPU operation needs object values"))?
                .iter().map(|(k,v)|(k.clone(),v.clone())).collect())
    }
    pub(super) fn manifest(&self)->Result<crate::ProviderManifest> {
        let collect=matches!(&self.work,Work::Collect);
        let mut inputs=vec![port("index","application/vnd.aniflow.rife-frame-index+json","validation_evidence","timed_metadata","one")];
        if collect {
            inputs.push(port("source","video/*","temporal_source","video","one"));
            inputs.push(port("frames",FRAMES_TYPE,"intermediate","video","one_or_more"));
            inputs.push(port("evidence",REPORT_TYPE,"validation_evidence","timed_metadata","one_or_more"));
        } else {inputs.push(port("frames","image/png","intermediate","video","one_or_more"));}
        let mut outputs=vec![port("frames",FRAMES_TYPE,"intermediate","video","one"),
            port("evidence",REPORT_TYPE,"validation_evidence","timed_metadata","one")];
        if collect {outputs.push(port("index",INDEX_TYPE,"validation_evidence","timed_metadata","one"));}
        let settings=&self.settings;
        let tools=vec![
            json!({"id":"python","version_requirement":format!("={}",settings.python.version),"sha256":settings.python.sha256}),
            json!({"id":"ffmpeg","version_requirement":format!("={}",settings.import.ffmpeg.version),"sha256":settings.import.ffmpeg.sha256}),
            json!({"id":"cpu-python-prefix","version_requirement":"=1.0.0","sha256":settings.runtime.sha256})];
        let doc=json!({"schema":"aniflow.provider-manifest/v1",
            "provider":{"id":PROVIDER,"version":"1.0.0","display_name":"aniflow explicit CPU Real-ESRGAN"},
            "configuration_schemas":[schema()],"capabilities":[{
                "id":self.capability(),"version":"1.0.0","kind":"frame_processor","configuration_schema":schema(),
                "inputs":inputs,"outputs":outputs,"batching":"whole_artifact","max_concurrency":1,
                "requirements":{"tools":tools,"codecs":[],"models":[{"id":"cpu-pytorch-checkpoint","version_requirement":"=1.0.0","sha256":settings.weights_sha256}],
                    "compute":{"minimum_cpu_threads":1,"minimum_memory_mib":0,"minimum_storage_mib":0,"gpu":"forbidden","network":"forbidden"}},
                "behavior":{"determinism":"environment_dependent","fidelity":"lossy","cacheable":false,"content_changes":true,
                    "side_effects":["filesystem_read","filesystem_write","environment_read","subprocess"]},
                "lifecycle":{"progress":"none","cancellation":"process_signal"}}],
            "provenance":{"required":["input_digests","output_digests","pipeline_configuration","effective_configuration",
                "provider_identity","capability_identity","tool_versions","model_identities","validation_evidence"]}});
        crate::ProviderManifest::from_json_slice(&canonical_json_bytes(&doc)?)
    }
}
fn inventory(c:&Configuration)->crate::ComponentInventory {
    crate::ComponentInventory{
        tools:vec![
            crate::ComponentIdentity{id:"python".into(),version:c.python.version.clone(),sha256:Some(c.python.sha256.clone())},
            crate::ComponentIdentity{id:"ffmpeg".into(),version:c.import.ffmpeg.version.clone(),sha256:Some(c.import.ffmpeg.sha256.clone())},
            crate::ComponentIdentity{id:"cpu-python-prefix".into(),version:"1.0.0".into(),sha256:Some(c.runtime.sha256.clone())}],
        codecs:vec![],models:vec![crate::ComponentIdentity{id:"cpu-pytorch-checkpoint".into(),version:"1.0.0".into(),sha256:Some(c.weights_sha256.clone())}]}
}
fn register(op:&Operation,registry:&mut crate::ProviderRegistry,executable:&Path)->Result<()> {
    registry.register(crate::ProviderRegistration::new(op.stage_id(),op.manifest()?,op.configuration()?,
        executable.to_path_buf(),"aniflow-explicit-cpu-realesrgan-v1",inventory(&op.settings))?)
}
pub(super) fn frame_id(ordinal:u64)->String {format!("cpu_input_{ordinal:06}")}
pub(super) fn chunk_artifact(kind:&str,ordinal:u64)->String {format!("cpu_chunk_{kind}_{ordinal:06}")}
fn validation(id:&str)->Value {json!({"id":format!("{id}_integrity"),"artifact":id,"contract":"aniflow.validation/artifact-integrity/v1"})}
pub(super) type Prepared=(crate::PipelineV3Plan,crate::ProviderRegistry,Vec<crate::PipelineInputBinding>,u64);
pub(super) fn prepare(r:&Request,token:&CancellationToken)->Result<Prepared> {
    r.validate()?; let admitted=crate::frame_import::prepare_inputs(&r.import_request(),token)?;
    let c=&r.settings; let index=&admitted.index;
    c.dimensions(index.width,index.height)?;
    let size=usize::from(c.frames_per_chunk); let count=index.frames.len().div_ceil(size);
    if index.frames.is_empty() || index.frames.len()>100_000 || count>1024 {
        return Err(invalid("CPU selection requires 1..100000 frames in at most 1024 chunks"));
    }
    let component_bytes=components(c,token)?;
    let budget=crate::upscayl_recovery::declared_disk_budget(&crate::upscayl_recovery::DiskPolicy{
        execution:crate::upscayl_recovery::UpscaylExecutionPolicy::BoundedChunk{
            frames_per_chunk:u32::from(c.frames_per_chunk),timeout_milliseconds:c.chunk_timeout_milliseconds,
            maximum_tool_output_bytes:c.maximum_capture_bytes},
        maximum_input_frame_bytes:c.import.maximum_frame_bytes,
        maximum_output_frame_bytes:c.maximum_output_frame_bytes,
        maximum_working_bytes:c.maximum_working_bytes,minimum_free_bytes:c.minimum_free_bytes,
    },index.frames.len() as u64,admitted.source.1,admitted.raw_index.1,admitted.frame_bytes,component_bytes)?;
    if !budget.fits_working_policy {return Err(invalid("CPU declared complete-run disk allowance exceeds maximum_working_bytes"));}
    let source=Source{source_sha256:admitted.source.0.clone(),source_bytes:admitted.source.1,
        index_sha256:admitted.raw_index.0.clone(),index_bytes:admitted.raw_index.1,
        width:index.width,height:index.height,frame_count:index.frames.len() as u64};
    let mut registry=crate::ProviderRegistry::new();
    let mut bindings=vec![crate::PipelineInputBinding::new("source_video",&r.source_video),
        crate::PipelineInputBinding::new("source_index",&r.frame_index)];
    let mut inputs=vec![json!({"id":"source_video","artifact_type":"video/*","artifact_role":"temporal_source","stream_role":"video"}),
        json!({"id":"source_index","artifact_type":"application/vnd.aniflow.rife-frame-index+json","artifact_role":"validation_evidence","stream_role":"timed_metadata"})];
    let mut stages=Vec::with_capacity(count+1);
    let mut dependencies=Vec::new();let mut frames=Vec::new();let mut reports=Vec::new();
    for (ordinal,chunk) in index.frames.chunks(size).enumerate() {
        check(token)?;
        let ordinal=ordinal as u64;
        let operation=Operation{schema:OPERATION.into(),settings:c.clone(),source:source.clone(),
            work:Work::Chunk{ordinal,frames:chunk.to_vec()}};
        register(&operation,&mut registry,&r.provider_executable)?;
        let mut ids=Vec::new();
        for f in chunk {
            let id=frame_id(f.ordinal);
            inputs.push(json!({"id":id,"artifact_type":"image/png","artifact_role":"intermediate","stream_role":"video"}));
            bindings.push(crate::PipelineInputBinding::new(&id,r.frames_directory.join(&f.filename)));
            ids.push(id);
        }
        let id=operation.stage_id();let output=chunk_artifact("frames",ordinal);let report=chunk_artifact("evidence",ordinal);
        stages.push(json!({"id":id,"depends_on":[],"capability":{"id":CHUNK,"version_requirement":"=1.0.0"},
            "provider":{"primary":{"registration_id":id},"fallbacks":[]},
            "inputs":[{"port":"index","artifacts":["source_index"]},{"port":"frames","artifacts":ids}],
            "outputs":[{"port":"frames","artifacts":[{"id":output,"relative_path":format!("artifacts/cpu-chunks/{ordinal:06}/frames"),"kind":"directory"}]},
                {"port":"evidence","artifacts":[{"id":report,"relative_path":format!("artifacts/cpu-chunks/{ordinal:06}/report.json"),"kind":"file"}]}],
            "validations":[validation(&output),validation(&report)]}));
        dependencies.push(id);frames.push(output);reports.push(report);
    }
    let operation=Operation{schema:OPERATION.into(),settings:c.clone(),source,work:Work::Collect};
    register(&operation,&mut registry,&r.provider_executable)?;
    let output=|port:&str,id:&str,path:&str,kind:&str|json!({"port":port,"artifacts":[{"id":id,"relative_path":path,"kind":kind}]});
    stages.push(json!({"id":"collect_cpu_chunks","depends_on":dependencies,
        "capability":{"id":COLLECT,"version_requirement":"=1.0.0"},"provider":{"primary":{"registration_id":"collect_cpu_chunks"},"fallbacks":[]},
        "inputs":[{"port":"source","artifacts":["source_video"]},{"port":"index","artifacts":["source_index"]},{"port":"frames","artifacts":frames},{"port":"evidence","artifacts":reports}],
        "outputs":[output("frames","cpu_frames","artifacts/cpu-spatial/frames","directory"),
            output("index","cpu_index","artifacts/cpu-spatial/index.json","file"),
            output("evidence","cpu_evidence","artifacts/cpu-spatial/report.json","file")],
        "validations":[validation("cpu_frames"),validation("cpu_index"),validation("cpu_evidence")]}));
    let authored=json!({"schema":"aniflow.pipeline/v3","name":"explicit-cpu-realesrgan",
        "inputs":inputs,"stages":stages,"outputs":["cpu_frames","cpu_index","cpu_evidence"].map(|id|
            json!({"id":id,"artifact":id,"required_validations":[format!("{id}_integrity")]}))});
    let pipeline=crate::PipelineV3Configuration::from_yaml_slice(&canonical_json_bytes(&authored)?)
        .map_err(|e|Error::new(e.category(),e.message))?;
    let plan=crate::resolve_pipeline_v3(&pipeline,&bindings,&registry,&crate::audio_inspection::context())
        .map_err(|e|Error::new(e.category(),e.message))?;
    crate::frame_import::bind_prepared_plan(&plan,&admitted)?;
    for f in &index.frames {
        if plan.payload.inputs.iter().find(|i|i.id==frame_id(f.ordinal)).is_none_or(|i|i.content_sha256!=f.sha256) {
            return Err(invalid("CPU PNG identity changed during plan resolution"));
        }
    }
    if canonical_json_bytes(&plan)?.len() as u64>MAX_DOCUMENT {return Err(invalid("CPU fixed plan exceeds 64 MiB"));}
    preflight_plan(&plan,&registry,token)?;
    Ok((plan,registry,bindings,budget.additional_disk_bound_bytes))
}
/// Reject loose report adoption at the generic run and resume boundaries too.
/// CPU collection requires every exact same-run chunk with the same source and
/// settings; a hand-authored integrity-only pipeline cannot substitute reports.
pub(crate) fn preflight_plan(plan:&crate::PipelineV3Plan,registry:&crate::ProviderRegistry,token:&CancellationToken)->Result<()> {
    let mut chunks=BTreeMap::new();let mut collectors=Vec::new();let mut checked=BTreeSet::new();
    for stage in &plan.payload.stages {
        if !matches!(stage.capability.id.as_str(),CHUNK|COLLECT) {continue;}
        check(token)?;
        let registration=registry.registration(&stage.provider_lock.payload.registration_id)
            .ok_or_else(||invalid("CPU stage registration missing"))?;
        let config=registration.configuration();
        let op:Operation=serde_json::from_value(serde_json::to_value(&config.values)
            .map_err(|e|invalid(e.to_string()))?).map_err(|_|invalid("invalid CPU native operation"))?;
        op.validate()?;
        if stage.capability.version!="1.0.0" || config!=&op.configuration()?
            || stage.provider_lock.payload.effective_configuration_sha256!=config.effective_configuration_sha256
            || stage.id!=op.stage_id() || stage.capability.id!=op.capability() {
            return Err(invalid("CPU native stage differs from exact locked operation"));
        }
        let has=|port:&str,ids:&[String]|stage.inputs.iter().filter(|i|i.port==port&&i.artifacts==ids).count()==1;
        let output=|port:&str,id:&str|stage.outputs.iter().filter(|o|o.port==port&&o.artifacts.len()==1&&o.artifacts[0].id==id).count()==1;
        if !has("index",&["source_index".into()])
            || plan.payload.inputs.iter().find(|i|i.id=="source_index")
                .is_none_or(|i|i.content_sha256!=op.source.index_sha256||i.byte_count!=op.source.index_bytes)
            || plan.payload.inputs.iter().find(|i|i.id=="source_video")
                .is_none_or(|i|i.content_sha256!=op.source.source_sha256||i.byte_count!=op.source.source_bytes) {
            return Err(invalid("CPU source and index differ from exact plan inputs"));
        }
        match &op.work {
            Work::Chunk{ordinal,frames}=>{
                let ids:Vec<_>=frames.iter().map(|f|frame_id(f.ordinal)).collect();
                if !stage.depends_on.is_empty() || stage.inputs.len()!=2 || !has("frames",&ids)
                    || stage.outputs.len()!=2 || !output("frames",&chunk_artifact("frames",*ordinal))
                    || !output("evidence",&chunk_artifact("evidence",*ordinal)) {
                    return Err(invalid("CPU chunk requires its fixed independent PNG topology"));
                }
                for f in frames {
                    if plan.payload.inputs.iter().find(|i|i.id==frame_id(f.ordinal)).is_none_or(|i|i.content_sha256!=f.sha256) {
                        return Err(invalid("CPU chunk PNG digest differs from exact source input"));
                    }
                }
                if chunks.insert(*ordinal,op.clone()).is_some() {return Err(invalid("duplicate CPU chunk ordinal"));}
            }
            Work::Collect=>{
                if stage.inputs.len()!=4 || !has("source",&["source_video".into()])
                    || stage.outputs.len()!=3 || !output("frames","cpu_frames") || !output("index","cpu_index")
                    || !output("evidence","cpu_evidence") {return Err(invalid("CPU collection topology differs"));}
                collectors.push((stage,op.clone()));
            }
        }
        if checked.insert(canonical_sha256(&op.settings)?) {components(&op.settings,token)?;}
    }
    if chunks.is_empty()&&collectors.is_empty(){return Ok(());}
    if collectors.len()!=1 {return Err(invalid("CPU run requires one complete same-run collector"));}
    let (stage,op)=&collectors[0];
    let count=op.source.frame_count.div_ceil(u64::from(op.settings.frames_per_chunk));
    let dependencies:Vec<_>=(0..count).map(|i|format!("cpu_chunk_{i:06}")).collect();
    let has=|port:&str,ids:Vec<String>|stage.inputs.iter().filter(|i|i.port==port&&i.artifacts==ids).count()==1;
    if chunks.len()!=count as usize || stage.depends_on!=dependencies
        || !has("frames",(0..count).map(|i|chunk_artifact("frames",i)).collect())
        || !has("evidence",(0..count).map(|i|chunk_artifact("evidence",i)).collect()) {
        return Err(invalid("CPU collector cannot adopt loose, partial or foreign chunks"));
    }
    let total=plan.payload.inputs.iter().filter(|i|i.id.starts_with("cpu_input_"))
        .try_fold(0_u64,|total,i|total.checked_add(i.byte_count))
        .ok_or_else(||invalid("CPU original PNG byte total overflow"))?;
    if total>op.settings.import.maximum_total_frame_bytes {
        return Err(invalid("CPU original PNGs exceed selected aggregate input bound"));
    }
    for i in 0..count {
        let chunk=chunks.get(&i).ok_or_else(||invalid("CPU expected same-run chunk missing"))?;
        if chunk.source!=op.source || chunk.settings!=op.settings {
            return Err(invalid("CPU chunks cannot mix source, runtime, model or resource policy"));
        }
    }
    Ok(())
}
