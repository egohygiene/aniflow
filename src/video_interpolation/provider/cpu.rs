//! Typed CPU-spatial adapter; rendering, held-frame checks and pair execution stay shared.
use super::*;
use crate::video_interpolation::cpu::{self,Wrapper};
pub(crate) fn execute_cpu_invocation(request:&ProviderInvocationRequest)->Result<()>{
    request.validate()?;
    let wrapper:Wrapper=serde_json::from_value(serde_json::to_value(&request.configuration.values)
        .map_err(|_|fail("CPU RIFE configuration invalid"))?).map_err(|_|fail("closed CPU RIFE configuration invalid"))?;
    wrapper.validate()?;
    let cfg=&wrapper.configuration;
    if !cfg!(unix)||cfg.host.operating_system!=std::env::consts::OS||cfg.host.architecture!=std::env::consts::ARCH
        ||request.configuration!=wrapper.provider_configuration()?||request.inputs.len()!=2||request.outputs.len()!=2{
        return Err(fail("CPU RIFE invocation differs from its exact fixed host/profile"));
    }
    for(bindings,index_type)in[(&request.inputs,crate::cpu_upscale::INDEX_TYPE),(&request.outputs,cpu::OUTPUT_TYPE)]{
        let frames=selected(bindings,"frames")?;let index=selected(bindings,"index")?;
        if frames.artifact_type!="application/vnd.aniflow.rife-frames"||frames.kind!=ArtifactKind::Directory
            ||frames.artifact_role!=ArtifactRole::Intermediate||frames.stream_role!=Some(StreamRole::Video)
            ||index.artifact_type!=index_type||index.kind!=ArtifactKind::File
            ||index.artifact_role!=ArtifactRole::ValidationEvidence||index.stream_role!=Some(StreamRole::TimedMetadata){
            return Err(fail("CPU RIFE port contract differs"));
        }
    }
    let path=&selected(&request.inputs,"index")?.path;
    let before=cpu::observe_cpu(&wrapper.spatial.run_directory)?;
    let raw:crate::cpu_upscale::SpatialIndex=crate::destination::local::read_bounded(path,67_108_864)?;
    if before.input.binding!=wrapper.spatial||raw!=before.input.index
        ||identity(path,67_108_864)?.0!=wrapper.spatial.index_sha256{
        return Err(fail("CPU RIFE snapshot differs from current accepted CPU collector/index"));
    }
    let interpolation=cpu::plan(cfg,&raw)?;
    super::spatial::render_bound(request,cfg,super::spatial::BoundRender{
        width:raw.output_width,height:raw.output_height,source_frames_spec:&raw.frames,interpolation,
        output_schema:cpu::OUTPUT_SCHEMA,index_sha256:&wrapper.spatial.index_sha256,upstream:&wrapper.spatial.run_directory,
    },|output|cpu::validate_output(output,cfg,&raw),||{
        if cpu::observe_cpu(&wrapper.spatial.run_directory)?.input!=before.input{
            return Err(fail("CPU RIFE predecessor changed during native execution"));
        }Ok(())
    })
}
