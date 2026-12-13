//! Explicit CPU branch within the existing fixed recipe coordinator.
use super::*;
pub(super) fn settings(config:&MusicVideoConfiguration)->Option<&crate::cpu_upscale::Configuration> {
    match &config.upscale {MusicVideoUpscale::CpuRealesrgan{configuration}|MusicVideoUpscale::CpuTargetResolution{configuration,..}=>Some(configuration),_=>None}
}
pub(super) fn policy(config:&MusicVideoConfiguration)->Option<&crate::upscale_target::UpscaleTargetPolicy>{
    match &config.upscale{MusicVideoUpscale::CpuTargetResolution{policy,..}=>Some(policy),_=>None}
}
pub(super) fn validate(config:&MusicVideoConfiguration,selected:&crate::cpu_upscale::Configuration)->Result<()> {
    selected.validate()?;
    if &selected.import!=config.import()||config.interpolation.is_some() {
        return Err(invalid("CPU recipe requires matching importer bounds/pins and fresh-only RIFE selection; no implicit backend/clock fallback"));
    }
    Ok(())
}
pub(super) fn geometry(request:&MusicVideoRequest,index:&crate::video_assembly::AssemblyFrameIndex)->Result<Option<(u32,u32)>> {
    let Some(config)=settings(&request.configuration)else{return Ok(None);};
    let crate::video_assembly::AssemblyFrameIndex::Original(original)=index else{
        return Err(invalid("CPU recipe requires original-clock imported frames, not loose or prior spatial output"));
    };
    let count=original.frames.len();
    if request.prior_upscale_run.is_some()||count==0||count>100_000
        ||count.div_ceil(usize::from(config.frames_per_chunk))>1024 {
        return Err(invalid("CPU source partition exceeds its native complete-frame/chunk bound"));
    }
    crate::frame_import::admit_geometry(&config.import,original)?;
    if let Some(rife)=&request.configuration.interpolation_run{
        let temporal=crate::video_interpolation::plan(rife,original)?;
        if temporal.output_frame_count>100_000{return Err(invalid("CPU-to-RIFE exceeds its complete serial output-frame bound"));}
    }
    let dimensions=if let Some(policy)=policy(&request.configuration){
        let decision=crate::cpu_upscale::target::geometry(config,original.width,original.height,policy)?;
        (decision.effective_width,decision.effective_height)
    }else{config.dimensions(original.width,original.height)?};
    Ok(Some(dimensions))
}
pub(super) fn request(request:&MusicVideoRequest,frames:&FrameHandoff)->Result<crate::cpu_upscale::Request> {
    let settings=settings(&request.configuration).ok_or_else(||invalid("CPU backend is not selected"))?;
    if let Some(policy)=policy(&request.configuration){
        let resolution=frames.target_resolution.as_ref().ok_or_else(||state("CPU target has no current accepted-frame decision"))?;
        if resolution.decision.policy.as_ref()!=Some(policy)||resolution.decision.output_scale.is_none(){
            return Err(state("CPU bypass cannot execute a neural child or change target policy"));
        }
        crate::cpu_upscale::target::resources(&resolution.decision,settings)?;
    }
    let selected=crate::cpu_upscale::Request{schema:crate::cpu_upscale::REQUEST.into(),
        source_video:request.source_video.clone(),frames_directory:frames.frames.clone(),frame_index:frames.index.clone(),
        settings:settings.clone(),provider_executable:request.provider_executable.clone()};
    selected.validate()?;Ok(selected)
}
pub(super) fn components(config:&MusicVideoConfiguration,token:&CancellationToken)->Result<Vec<MusicVideoComponent>> {
    if policy(config).is_some(){return Ok(vec![]);}
    execution_components(config,token)
}
pub(super) fn execution_components(config:&MusicVideoConfiguration,token:&CancellationToken)->Result<Vec<MusicVideoComponent>> {
    let Some(config)=settings(config)else{return Ok(vec![]);};
    crate::cpu_upscale::components(config,token)?;
    let mut values=Vec::new();
    for (id,path,maximum) in [
        ("cpu-python",&config.python.executable,134_217_728),
        ("cpu-decoder",&config.import.ffmpeg.executable,134_217_728),
        ("cpu-checkpoint",&config.weights,1_073_741_824),
    ] {
        let (sha256,byte_count)=identity(path,maximum)?;
        values.push(MusicVideoComponent{id:id.into(),path:path.clone(),sha256,byte_count});
    }
    // Prefix identity remains in the frozen typed CPU configuration and is
    // fully reobserved above and by every expected native child plan.
    Ok(values)
}
#[cfg(test)]mod tests;
