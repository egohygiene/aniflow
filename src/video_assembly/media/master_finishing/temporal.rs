//! Fixed serial shot rendering, reusing existing media/process/validation owners.
use super::*;
use crate::master_finishing::temporal::{Evidence,SegmentEvidence};

fn frames(operation:&Operation,before:&Observation,count:u64)->Result<FrameSet>{
    let p=&operation.intent.payload;
    Ok(FrameSet{directory:None,width:p.geometry.width,height:p.geometry.height,
        period:before.temporal.video_timeline().map_err(media_error)?.frame_period
            .ok_or_else(||refused("temporal source period unavailable"))?,
        frame_count:usize::try_from(count).map_err(|_|refused("temporal count exceeds host"))?,
        source_inspection:before.temporal.clone(),derived_video_clock:None})
}
fn segment_filter(operation:&Operation,start:u64,end:u64)->String{
    format!("trim=start_frame={start}:end_frame={end},setpts=PTS-STARTPTS,{}",
        operation.intent.payload.filter)
}
#[allow(clippy::too_many_arguments)]
fn concat_arguments(operation:&Operation,settings:&AssemblyConfiguration,source:&Path,
    output:&Path,before:&Observation,list:&Path)->Result<Vec<OsString>>{
    let p=&operation.intent.payload;
    let filter=crate::master_finishing::temporal::join_filter(&p.artifact)?;
    let count=usize::try_from(p.artifact.frame_count).map_err(|_|refused("temporal count exceeds host"))?;
    let mut args=observed_arguments(&p.geometry,count,&filter,
        operation.output_limit(),settings,source,output,before)?;
    let inputs=args.iter().enumerate().filter(|(_,a)|a.as_os_str()==std::ffi::OsStr::new("-i"))
        .map(|(i,_)|i).collect::<Vec<_>>();
    if inputs.len()!=2||inputs.iter().any(|i|args.get(i+1).map(OsString::as_os_str)!=Some(source.as_os_str())){
        return Err(refused("temporal join requires fixed segment-video and original metadata/audio inputs"));
    }
    args[inputs[0]+1]=list.as_os_str().into();
    drop(args.splice(inputs[0]..inputs[0],strings(&["-f","concat","-safe","1"])));
    if p.request.configuration.profile.sixteen_bit(){args.insert(0,"-noauto_conversion_filters".into());}
    Ok(args)
}
pub(super) fn execute(
    operation:&Operation,settings:&AssemblyConfiguration,source:&Path,output:&Path,
    scratch:&Path,token:&CancellationToken,before:Observation,
)->Result<(VideoExportMedia,Option<Evidence>)>{
    let p=&operation.intent.payload;
    let profile=&p.request.configuration.profile;
    let temporal=profile.temporal.as_ref().ok_or_else(||refused("selected temporal profile missing"))?;
    let ranges=temporal.segments(p.artifact.frame_count)?;
    let declared=temporal.buffer_bytes(&p.artifact,profile.sixteen_bit())?;
    let silent=StreamSelection{video_stream:Some(0),no_audio:true,..StreamSelection::default()};
    let mut segments=Vec::new();let mut segment_bytes=0u64;
    for(i,(start,end))in ranges.into_iter().enumerate(){
        crate::destination::cancelled(token)?;
        let remaining=temporal.maximum_segment_bytes.checked_sub(segment_bytes)
            .filter(|n|*n>0).ok_or_else(||refused("temporal aggregate segment allowance exhausted"))?;
        let maximum=remaining.min(operation.output_limit());
        crate::video_assembly::require_storage(scratch,
            remaining.checked_add(operation.output_limit()).ok_or_else(||refused("temporal remaining space overflow"))?,
            settings.minimum_free_bytes)?;
        let name=format!("segment-{i:02}.mp4");let path=scratch.join(&name);
        crate::frame_io::require_absent(&path)?;
        let filter=segment_filter(operation,start,end);
        let expected=frames(operation,&before,end-start)?;
        let mut args=observed_arguments_with_audio(&p.geometry,expected.frame_count,&filter,
            maximum,settings,source,&path,&before,false)?;
        if profile.sixteen_bit(){args.insert(0,"-noauto_conversion_filters".into());}
        run(&settings.ffmpeg,"ffmpeg",&args,settings,scratch,token)?;
        let observed=observe(&path,&silent,settings,scratch,token,maximum,&GroupPolicy::Inherit)?;
        admitted_source_video(&observed)?;
        if observed.audio.is_some()||array(&observed.inventory,"streams")?.len()!=1{
            return Err(refused("temporal private shot must be video-only"));
        }
        validate_grid(&observed,&expected)?;
        validate_picture_profile(&observed,&expected,AssemblyStageKind::Master)?;
        full_decode(&path,false,settings,scratch,token)?;
        let pin=crate::frame_io::identity(&path,maximum)?;
        if pin.1==0||pin!=(observed.temporal.source_sha256.clone(),observed.temporal.source_size_bytes){
            return Err(refused("temporal shot changed after native observation"));
        }
        segment_bytes=segment_bytes.checked_add(pin.1).ok_or_else(||refused("temporal segment bytes overflow"))?;
        if segment_bytes>temporal.maximum_segment_bytes{return Err(refused("temporal aggregate segment byte admission exceeded"));}
        segments.push(SegmentEvidence{first_frame:start,frame_count:end-start,
            relative_path:name,sha256:pin.0,byte_count:pin.1,frame_period:expected.period});
    }
    // Only generated ASCII basenames are admitted by the concat demuxer.
    // The selected original supplies metadata and exact AAC packets separately.
    let mut list=b"ffconcat version 1.0\n".to_vec();
    for segment in &segments{
        if crate::frame_io::identity(&scratch.join(&segment.relative_path),operation.output_limit())?
            !=(segment.sha256.clone(),segment.byte_count){return Err(refused("temporal retained shot changed before join"));}
        list.extend_from_slice(format!("file '{}'\n",segment.relative_path).as_bytes());
    }
    let locator=scratch.join("temporal.ffconcat");
    crate::destination::local::write(&locator,&list)?;
    let args=concat_arguments(operation,settings,source,output,&before,&locator)?;
    run(&settings.ffmpeg,"ffmpeg",&args,settings,scratch,token)?;
    let media=postflight(before,&operation.selection(),&p.geometry,operation.output_limit(),
        settings,source,output,scratch,token)?;
    if crate::destination::local::read_bytes_bounded(&locator,4096)?!=list{
        return Err(refused("temporal join input changed"));
    }
    for segment in &segments{
        if crate::frame_io::identity(&scratch.join(&segment.relative_path),operation.output_limit())?
            !=(segment.sha256.clone(),segment.byte_count){return Err(refused("temporal retained shot changed after join"));}
    }
    let evidence=Evidence{schema:"aniflow.master-temporal-evidence/v1".into(),
        source_sha256:p.artifact.sha256.clone(),profile_sha256:p.profile_sha256.clone(),segments,
        segment_bytes,declared_filter_buffer_bytes:declared,
        exact_join_filter:crate::master_finishing::temporal::join_filter(&p.artifact)?,
        scope:"recorded isolated-shot native observations plus independently checked final media; no fresh segment execution or creative qualification".into(),
        native_qualified:false,creative_approval:false};
    evidence.validate(operation)?;
    Ok((media,Some(evidence)))
}
#[cfg(test)]
mod tests;
