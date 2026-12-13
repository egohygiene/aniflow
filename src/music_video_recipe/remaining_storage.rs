//! Resolve the same exact accepted source/preparation seam for finite spatial profiles.
use super::*;
pub(crate) struct Selection{pub request:UpscaylRecoveryRequest,pub run_directory:PathBuf,pub source_intent_sha256:String}
pub(crate) struct CpuSelection{pub request:crate::cpu_upscale::Request,pub run_directory:PathBuf,pub source_intent_sha256:String}
struct PreparedSeam{indexed:MusicVideoRequest,frames:FrameHandoff,run_directory:PathBuf,source_intent_sha256:String}
fn prepared(root:&Path,source:&Path,configuration:&SourceMusicVideoConfiguration,token:&CancellationToken)->Result<PreparedSeam>{
    cancelled(token)?;
    let root=workspace::root(root)?;
    match std::fs::symlink_metadata(root.join("writer.lock")){
        Ok(_)=>return Err(state("source recipe writer requires reconciliation before remaining-storage observation")),
        Err(error) if error.kind()==std::io::ErrorKind::NotFound=>{},
        Err(_)=>return Err(state("source recipe writer state is unavailable")),
    }
    let intent=workspace::read_source_intent(&root)?;
    if intent.payload.source_video.as_path()!=source||intent.payload.configuration!=*configuration{
        return Err(state("remaining-storage source recipe differs from the current frozen preparation"));
    }
    let (indexed,intent_sha)=resolved_request(&root)?;
    let initial=plan(&indexed,token)?;
    let status=observe_tail(&indexed,&root,&intent_sha,&initial,token)?;
    let prepared=status.phases.iter().find(|phase|phase.phase==MusicVideoPhase::PrepareFrames
        &&phase.state==MusicVideoPhaseState::Complete)
        .ok_or_else(||state("remaining-storage requires accepted prepared frames"))?;
    let child=workspace::child(&root,MusicVideoPhase::PrepareFrames);
    let manifest=prepared.manifest.as_ref().ok_or_else(||state("prepared-frame acceptance unavailable"))?;
    let frames=handoff(&indexed,MusicVideoPhase::PrepareFrames,&child,manifest,token)?;
    let run_directory=workspace::child(&root,MusicVideoPhase::Upscale);
    if !workspace::exists(&run_directory)?{
        return Err(state("remaining-storage requires an existing selected upscale child; a ready or bypassed operation has no checkpoint credit"));
    }
    cancelled(token)?;

    Ok(PreparedSeam{indexed,frames,run_directory,source_intent_sha256:intent.intent_sha256})
}
pub(crate) fn select(root:&Path,source:&Path,configuration:&SourceMusicVideoConfiguration,token:&CancellationToken)->Result<Selection>{
    if cpu::settings(&configuration.recipe).is_some(){return Err(state("NCNN remaining adapter cannot claim CPU checkpoint credit"));}
    let selected=prepared(root,source,configuration,token)?;
    Ok(Selection{request:upscale_request(&selected.indexed,&selected.frames)?,run_directory:selected.run_directory,
        source_intent_sha256:selected.source_intent_sha256})
}
pub(crate) fn select_cpu(root:&Path,source:&Path,configuration:&SourceMusicVideoConfiguration,token:&CancellationToken)->Result<CpuSelection>{
    if cpu::settings(&configuration.recipe).is_none(){
        return Err(state("CPU remaining seam requires explicit CPU; the selected report owner must represent temporal costs"));
    }
    let selected=prepared(root,source,configuration,token)?;
    Ok(CpuSelection{request:cpu::request(&selected.indexed,&selected.frames)?,run_directory:selected.run_directory,
        source_intent_sha256:selected.source_intent_sha256})
}

pub(crate) fn capacity_locations(root:&Path)->Result<(PathBuf,PathBuf)>{
    let root=workspace::root(root)?;
    Ok((workspace::child(&root,MusicVideoPhase::Interpolate),workspace::child(&root,MusicVideoPhase::Assembly)))
}
