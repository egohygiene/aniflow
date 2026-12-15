//! Bounded clip composition through the existing native media owner.
use super::*;
use crate::destination::local;
use crate::destination::video::VideoExportMedia;
use crate::final_video::FinalVideoArtifact;
use crate::invisible_watermark_lab::Frame;
const PNG_BYTES:u64=16_777_216;
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Frames{
    pub frames:Vec<Frame>,pub decoded_rgb24_sha256:Vec<String>,pub temporal:TemporalInspection,
}
pub(crate) fn selection(a:&FinalVideoArtifact)->StreamSelection{
    StreamSelection{video_stream:Some(0),audio_stream:a.audio.as_ref().map(|_|1),
        no_audio:a.audio.is_none(),..StreamSelection::default()}
}
fn observe_source(settings:&AssemblyConfiguration,a:&FinalVideoArtifact,source:&Path,scratch:&Path,token:&CancellationToken)->Result<Observation>{
    verify_versions(settings,scratch,token,&GroupPolicy::Own)?;
    let before=observe(source,&selection(a),settings,scratch,token,settings.maximum_source_bytes,&GroupPolicy::Own)?;
    admitted_source_video(&before)?;super::destination::source_matches(&before,a)?;
    let tags=crate::delivery_metadata::inventory(&before.inventory)?;
    if array(&before.inventory,"streams")?.len()!=1+usize::from(before.audio.is_some())
        ||!tags.chapters.is_empty()||!tags.programs.is_empty(){
        return Err(refused("watermark clip refuses extra tracks, chapters or programs"));
    }Ok(before)
}
fn frame_set(a:&FinalVideoArtifact,temporal:&TemporalInspection,directory:Option<PathBuf>)->Result<FrameSet>{
    Ok(FrameSet{directory,width:a.width,height:a.height,period:a.frame_rate.reciprocal().map_err(media_error)?,
        frame_count:usize::try_from(a.frame_count).map_err(|_|refused("clip frame count exceeds host"))?,
        source_inspection:temporal.clone(),derived_video_clock:None})
}
/// Actual retained PNG pixels are independently matched by the decode-only
/// algorithm owner to these complete-video native RGB24 frame hashes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn extract(
    settings:&AssemblyConfiguration,a:&FinalVideoArtifact,source:&Path,expected:Option<&TemporalInspection>,
    delivery:bool,directory:&Path,scratch:&Path,token:&CancellationToken,
)->Result<Frames>{
    verify_versions(settings,scratch,token,&GroupPolicy::Own)?;
    let observed=if let Some(expected)=expected{
        let v=observe(source,&selection(a),settings,scratch,token,settings.maximum_output_bytes,&GroupPolicy::Own)?;
        if &v.temporal!=expected{return Err(refused("encoded clip changed before frame extraction"));}v
    }else{observe_source(settings,a,source,scratch,token)?};
    let frames=frame_set(a,&observed.temporal,None)?;validate_grid(&observed,&frames)?;
    validate_picture_profile(&observed,&frames,if delivery{AssemblyStageKind::Delivery}else{AssemblyStageKind::Master})?;
    local::directory(directory)?;
    let filter=if delivery{
        "scale=in_range=limited:out_range=full:in_color_matrix=bt709:out_color_matrix=bt709,format=pix_fmts=rgb24"
    }else{"scale=in_range=full:out_range=full,format=pix_fmts=rgb24"};
    let pattern=directory.to_str().ok_or_else(||refused("clip PNG path is not UTF8"))?.replace('%',"%%");
    let mut args=strings(&["-hide_banner","-nostdin","-v","error","-xerror","-n","-copyts","-threads","1",
        "-err_detect","explode","-protocol_whitelist","file,pipe","-noautorotate","-i"]);
    args.push(source.as_os_str().into());
    args.extend(strings(&["-map","0:v:0","-an","-sn","-dn","-vf",filter,"-c:v","png","-pix_fmt","+rgb24",
        "-threads","1","-fps_mode:v","passthrough","-enc_time_base:v"]));
    args.push(frames.period.to_string().into());
    args.extend(["-frames:v".into(),(a.frame_count+1).to_string().into(),"-start_number".into(),"0".into(),
        "-f".into(),"image2".into(),format!("{pattern}/frame-%08d.png").into()]);
    run_with_group(&settings.ffmpeg,"ffmpeg",&args,settings,scratch,token,&GroupPolicy::Own)?;
    let mut values=Vec::new();let mut names=Vec::new();let mut total=0_u64;
    for i in 0..a.frame_count{
        let name=format!("frame-{i:08}.png");let file=directory.join(&name);
        let(sha256,byte_count)=crate::frame_io::inspect_png(&file,a.width,a.height,settings.maximum_frame_bytes.min(PNG_BYTES))?;
        total=total.checked_add(byte_count).filter(|n|*n<=settings.maximum_total_frame_bytes)
            .ok_or_else(||refused("clip extracted sequence exceeds selected total-frame bound"))?;
        values.push(Frame{id:format!("f{i:08}"),file,sha256,byte_count,width:a.width,height:a.height});names.push(name);
    }
    let refs=names.iter().map(String::as_str).collect::<Vec<_>>();local::entries(directory,&refs,&[],false)?;
    let decoded_rgb24_sha256=decoded_hashes(source,&frames,settings,scratch,token,filter)?;
    if crate::frame_io::identity(source,if expected.is_some(){settings.maximum_output_bytes}else{settings.maximum_source_bytes})?
        !=(observed.temporal.source_sha256.clone(),observed.temporal.source_size_bytes){
        return Err(refused("clip source changed during extraction"));
    }
    Ok(Frames{frames:values,decoded_rgb24_sha256,temporal:observed.temporal})
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn encode(
    settings:&AssemblyConfiguration,a:&FinalVideoArtifact,source:&Path,marked:&Path,
    master:&Path,delivery:&Path,scratch:&Path,token:&CancellationToken,
)->Result<(VideoExportMedia,VideoExportMedia)>{
    let before=observe_source(settings,a,source,scratch,token)?;
    let mut total=0_u64;
    for i in 0..a.frame_count{
        let(_,bytes)=crate::frame_io::inspect_png(&marked.join(format!("frame-{i:08}.png")),a.width,a.height,
            settings.maximum_frame_bytes.min(PNG_BYTES))?;
        total=total.checked_add(bytes).filter(|n|*n<=settings.maximum_total_frame_bytes)
            .ok_or_else(||refused("clip marked sequence exceeds selected total-frame bound"))?;
    }
    let frames=frame_set(a,&before.temporal,Some(marked.into()))?;
    let geometry=crate::destination::video::resolve_geometry(a.width,a.height,
        &crate::destination::video::GeometryRule::ExactAspect{width:a.width,height:a.height},false)?;
    let scales=timescales(frames.period,before.audio.as_ref())?;let audio=before.audio.as_ref().map(|_|1);
    let policy=settings.delivery_metadata.as_ref().ok_or_else(||refused("explicit clip metadata policy required"))?;
    let mut args=encode_arguments(AssemblyStageKind::Master,source,&frames,None,master,audio,scales,settings)?;
    if audio.is_none(){
        let at=args.iter().position(|v|v.as_os_str()==std::ffi::OsStr::new("-map"))
            .ok_or_else(||refused("clip fixed video map missing"))?;
        for(offset,value)in [OsString::from("-protocol_whitelist"),OsString::from("file,pipe"),
            OsString::from("-i"),source.as_os_str().to_owned()].into_iter().enumerate(){args.insert(at+offset,value);}
    }
    args.pop().ok_or_else(||refused("clip output missing"))?;
    crate::delivery_metadata::append_arguments(&mut args,policy,&crate::delivery_metadata::inventory(&before.inventory)?,1,0,audio)?;
    args.extend(["-fs".into(),settings.maximum_output_bytes.to_string().into(),master.as_os_str().into()]);
    run_with_group(&settings.ffmpeg,"ffmpeg",&args,settings,scratch,token,&GroupPolicy::Own)?;
    let master_media=super::master_finishing::postflight(before,&selection(a),&geometry,settings.maximum_output_bytes,
        settings,source,master,scratch,token)?;
    let before=observe_source(settings,a,source,scratch,token)?;
    let mut args=encode_arguments(AssemblyStageKind::Delivery,source,&frames,Some(master),delivery,audio,scales,settings)?;
    args.pop().ok_or_else(||refused("clip delivery output missing"))?;
    crate::delivery_metadata::append_arguments(&mut args,policy,&crate::delivery_metadata::inventory(&before.inventory)?,1,0,audio)?;
    args.extend(["-fs".into(),settings.maximum_output_bytes.to_string().into(),delivery.as_os_str().into()]);
    run_with_group(&settings.ffmpeg,"ffmpeg",&args,settings,scratch,token,&GroupPolicy::Own)?;
    let delivery_media=super::destination::postflight(&before,&selection(a),&geometry,settings.maximum_output_bytes,
        settings,source,delivery,scratch,token)?;
    Ok((master_media,delivery_media))
}
