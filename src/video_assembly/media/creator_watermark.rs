use super::*;
use crate::creator_watermark::{image, native::NativeOperation, text};
use crate::destination::video::VideoExportMedia;

fn arguments(
    operation: &NativeOperation,
    settings: &AssemblyConfiguration,
    source: &Path,
    output: &Path,
    before: &Observation,
) -> Result<Vec<OsString>> {
    let artifact=operation.artifact();
    let geometry=operation.geometry();
    let period = before
        .temporal
        .video_timeline()
        .map_err(media_error)?
        .frame_period
        .ok_or_else(|| refused("creator text source period unavailable"))?;
    let frames = FrameSet {
        directory: None,
        width: geometry.width,
        height: geometry.height,
        period,
        frame_count: artifact.frame_count as usize,
        source_inspection: before.temporal.clone(),
        derived_video_clock: None,
    };
    let audio = before.audio.as_ref().map(|_| 1);
    let scales = timescales(period, before.audio.as_ref())?;
    let mut args = encode_arguments(
        AssemblyStageKind::Delivery,
        source,
        &frames,
        Some(source),
        output,
        audio,
        scales,
        settings,
    )?;
    let filters = args
        .iter()
        .enumerate()
        .filter(|(_, v)| v.as_os_str() == std::ffi::OsStr::new("-vf"))
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    if filters.len() != 1 || filters[0] + 1 >= args.len() {
        return Err(refused(
            "native export requires one fixed video-filter slot",
        ));
    }
    match operation {
        NativeOperation::Text(op)=>{
            args[filters[0]+1]=format!("{},{}",geometry.filter(&artifact.color_range)?,text::filter(&op.intent.payload.text)?).into();
        }
        NativeOperation::Image(op)=>compose_image_arguments(&mut args,&op.intent.payload.image,filters[0])?,
    }
    args.pop()
        .ok_or_else(|| refused("creator text output argument missing"))?;
    crate::delivery_metadata::append_arguments(
        &mut args,
        settings
            .delivery_metadata
            .as_ref()
            .ok_or_else(|| refused("explicit export metadata policy missing"))?,
        &crate::delivery_metadata::inventory(&before.inventory)?,
        1,
        0,
        audio,
    )?;
    args.extend(["-fs".into(), operation.output_limit().to_string().into()]);
    args.push(output.as_os_str().into());
    Ok(args)
}

/// Select the finite logo graph without changing the two original master inputs.
fn compose_image_arguments(args:&mut Vec<OsString>,binding:&image::ImageBinding,filter_slot:usize)->Result<()> {
    compose_bound_image_arguments(args, binding, filter_slot, image::filter(binding)?, "[creator_image]")
}
/// Internal fixed-program composition; callers derive the graph from validated typed owners.
pub(crate) fn compose_bound_image_arguments(args:&mut Vec<OsString>,binding:&image::ImageBinding,filter_slot:usize,program:String,label:&str)->Result<()> {
    if args.iter().filter(|v|v.as_os_str()==std::ffi::OsStr::new("-i")).count()!=2
        || args.get(filter_slot).is_none_or(|v|v.as_os_str()!=std::ffi::OsStr::new("-vf"))
        || filter_slot+1>=args.len() {
        return Err(refused("PNG overlay requires the fixed master and metadata/audio source input pair"));
    }
    args[filter_slot]="-filter_complex".into();
    args[filter_slot+1]=program.into();
    let map=args.windows(2).position(|v|v[0].as_os_str()==std::ffi::OsStr::new("-map")
        && v[1].as_os_str()==std::ffi::OsStr::new("0:v:0"))
        .ok_or_else(||refused("PNG overlay requires the fixed original picture mapping"))?;
    args[map+1]=label.into();
    let shape=&binding.payload.settings;
    args.splice(map..map,strings(&["-filter_complex_threads","1","-protocol_whitelist","file,pipe",
        "-f","rawvideo","-pixel_format","rgba","-video_size",&format!("{}x{}",shape.width,shape.height),
        "-framerate","1","-i",image::asset::RAW_FILENAME]));
    Ok(())
}

pub(crate) struct NativeMediaObservation {pub media:VideoExportMedia,pub image_decode:Option<image::DecodedImage>}
pub(crate) fn execute(
    operation: &NativeOperation,
    settings: &AssemblyConfiguration,
    source: &Path,
    output: &Path,
    scratch: &Path,
    token: &CancellationToken,
) -> Result<NativeMediaObservation> {
    operation.validate()?;
    operation.verify_asset(scratch,token)?;
    verify_versions(settings, scratch, token, &GroupPolicy::Inherit)?;
    if operation.is_image() {require_image_filters(settings,scratch,token)?;} else {require_drawtext(settings,scratch,token)?;}
    let selection = operation.selection();
    let before = observe(
        source,
        &selection,
        settings,
        scratch,
        token,
        settings.maximum_source_bytes,
        &GroupPolicy::Inherit,
    )?;
    admitted_source_video(&before)?;
    super::destination::source_matches(&before, operation.artifact())?;
    let before_tags = crate::delivery_metadata::inventory(&before.inventory)?;
    if array(&before.inventory, "streams")?.len() != 1 + usize::from(before.audio.is_some())
        || !before_tags.chapters.is_empty()
        || !before_tags.programs.is_empty()
    {
        return Err(refused(
            "creator text refuses unselected tracks/chapters/programs",
        ));
    }
    let image_decode=match operation {
        NativeOperation::Image(op)=>Some(decode_image(op,settings,scratch,token)?),NativeOperation::Text(_)=>None,
    };
    let args = arguments(operation, settings, source, output, &before)?;
    run(&settings.ffmpeg, "ffmpeg", &args, settings, scratch, token)?;
    let after = observe(
        output,
        &selection,
        settings,
        scratch,
        token,
        operation.output_limit(),
        &GroupPolicy::Inherit,
    )?;
    admitted_source_video(&after)?;
    crate::temporal::validate_reconstruction(&before.temporal, &after.temporal, false)
        .map_err(media_error)?;
    let g = operation.geometry();
    let timeline = before.temporal.video_timeline().map_err(media_error)?;
    let frames = FrameSet {
        directory: None,
        width: g.width,
        height: g.height,
        period: timeline
            .frame_period
            .ok_or_else(|| refused("export source period missing"))?,
        frame_count: timeline.frames.len(),
        source_inspection: before.temporal.clone(),
        derived_video_clock: None,
    };
    validate_output(&after, &before, &frames, AssemblyStageKind::Delivery)?;
    if before.audio != after.audio {
        return Err(refused(
            "creator text export changed AAC packet payload/configuration/timing",
        ));
    }
    let after_tags = crate::delivery_metadata::inventory(&after.inventory)?;
    let mut metadata = crate::delivery_metadata::verify(
        settings
            .delivery_metadata
            .as_ref()
            .ok_or_else(|| refused("export metadata policy missing"))?,
        before_tags,
        after_tags,
        &before.temporal.source_sha256,
        &after.temporal.source_sha256,
        0,
        before.audio.as_ref().map(|_| 1),
    )?;
    let container =
        crate::delivery_metadata::mp4::inspect(output, operation.output_limit(), token)?;
    crate::delivery_metadata::mp4::agrees(&container, &metadata.after)?;
    if metadata.public_summary.status
        != crate::delivery_metadata::MetadataInspectionStatus::Unsupported
    {
        return Err(refused(
            "creator text export metadata dictionary policy has residual or failed fields",
        ));
    }
    metadata.public_summary.status =
        crate::delivery_metadata::MetadataInspectionStatus::CleanWithinScope;
    metadata.public_summary.inspected_scope="ffprobe dictionaries plus bounded MP4 global mdta; structural properties independently checked".into();
    metadata.public_summary.unsupported_scope =
        "signal marks, credential authenticity, native/platform/quality qualification".into();
    full_decode(output, after.audio.is_some(), settings, scratch, token)?;
    if !faststart(output, operation.output_limit())? {
        return Err(refused("creator text MP4 lacks faststart layout"));
    }
    verify_versions(settings, scratch, token, &GroupPolicy::Inherit)?;
    if crate::frame_io::identity(source, settings.maximum_source_bytes)?
        != (
            before.temporal.source_sha256.clone(),
            before.temporal.source_size_bytes,
        )
        || crate::frame_io::identity(output, operation.output_limit())?
            != (
                after.temporal.source_sha256.clone(),
                after.temporal.source_size_bytes,
            )
    {
        return Err(refused(
            "creator text source/output changed after validation",
        ));
    }
    let audio = if let Some(a) = &after.audio {
        Some(crate::final_video::FinalAudioProperties {
            codec: a.codec.clone(),
            profile: a.profile.clone(),
            sample_rate_hz: a.sample_rate,
            channels: a.channels,
            channel_layout: a.channel_layout.clone(),
            interval: after
                .temporal
                .timeline(1)
                .and_then(|t| t.source_time)
                .ok_or_else(|| refused("creator text audio interval missing"))?,
            packet_configuration_timing_sha256: digest(a)?,
        })
    } else {
        None
    };
    let playback = MetadataRemuxPlayback {
        video_codec: "h264".into(),
        pixel_format: "yuv420p".into(),
        color_primaries: "bt709".into(),
        color_transfer: "bt709".into(),
        color_matrix: "bt709".into(),
        color_range: "tv".into(),
        sample_aspect_ratio: "1/1".into(),
        orientation_degrees: 0,
        faststart: true,
        audio,
    };
    operation.verify_asset(scratch,token)?;
    if let Some(decoded)=&image_decode {
        if crate::frame_io::identity(&scratch.join(image::asset::RAW_FILENAME),image::MAXIMUM_IMAGE_BYTES)?
            !=(decoded.rgba_sha256.clone(),decoded.rgba_byte_count) {return Err(refused("decoded logo RGBA changed during final encoding"));}
    }
    Ok(NativeMediaObservation {image_decode,media:VideoExportMedia {
        source: before.temporal,
        candidate: after.temporal,
        geometry: g.clone(),
        playback,
        metadata,
        container,
        audio_packets_preserved: true,
        complete_clock_preserved: true,
        full_decode_observed: true,
        native_qualified: false,
    }})
}


fn require_drawtext(settings: &AssemblyConfiguration, scratch: &Path, token: &CancellationToken) -> Result<()> {
    let bytes = run(&settings.ffmpeg, "ffmpeg", &strings(&[
        "-hide_banner", "-loglevel", "error", "-filters",
    ]), settings, scratch, token)?;
    let listing = std::str::from_utf8(&bytes).map_err(|_| refused("FFmpeg filter listing is not UTF-8"))?;
    let available = listing.lines().any(|line| {
        let fields: Vec<_> = line.split_whitespace().collect();
        fields.len() >= 3 && fields[0].len() == 3
            && fields[0].bytes().all(|b| b".TSC".contains(&b))
            && fields[1] == "drawtext" && fields[2] == "V->V"
    });
    if !available {
        return Err(refused("selected FFmpeg 8.0.1 lacks drawtext; select a compatible build and pinned static font"));
    }
    Ok(())
}

pub(crate) fn require_image_filters(settings:&AssemblyConfiguration,scratch:&Path,token:&CancellationToken)->Result<()> {
    let bytes=run(&settings.ffmpeg,"ffmpeg",&strings(&["-hide_banner","-loglevel","error","-filters"]),settings,scratch,token)?;
    let listing=std::str::from_utf8(&bytes).map_err(|_|refused("FFmpeg filter listing is not UTF-8"))?;
    for (name,ports) in [("format","V->V"),("zscale","V->V"),("scale","V->V"),("colorchannelmixer","V->V"),("overlay","VV->V")] {
        if !listing.lines().any(|line|{let fields:Vec<_>=line.split_whitespace().collect();
            fields.len()>=3 && fields[0].len()==3 && fields[0].bytes().all(|b|b".TSC".contains(&b))
                && fields[1]==name && fields[2]==ports}) {
            return Err(refused("selected FFmpeg lacks required PNG overlay/sRGB color filters; select a compatible pinned build"));
        }
    }
    Ok(())
}
fn decode_image(op:&image::Operation,settings:&AssemblyConfiguration,scratch:&Path,token:&CancellationToken)->Result<image::DecodedImage> {
    decode_image_binding(&op.intent.payload.image, settings, scratch, token)
}
pub(crate) fn decode_image_binding(binding:&image::ImageBinding,settings:&AssemblyConfiguration,scratch:&Path,token:&CancellationToken)->Result<image::DecodedImage> {
    binding.validate()?;
    let logo=&binding.payload;
    let output=scratch.join(image::asset::RAW_FILENAME);
    crate::frame_io::require_absent(&output)?;
    let expected=u64::from(logo.settings.width)*u64::from(logo.settings.height)*4;
    crate::video_assembly::require_storage(scratch,expected,settings.minimum_free_bytes)?;
    let guard=crate::cache_v3::storage_guard::StorageGuard::new(scratch,settings.minimum_free_bytes)?;
    guard.check()?;
    let mut args=strings(&["-hide_banner","-nostdin","-v","error","-xerror","-n","-threads","1",
        "-err_detect","explode","-protocol_whitelist","file,pipe","-f","image2","-pattern_type","none",
        "-c:v","png","-i",image::asset::IMAGE_FILENAME,"-map","0:v:0","-an","-sn","-dn",
        "-frames:v","1","-threads:v","1","-f","rawvideo","-pix_fmt","rgba","-fs"]);
    args.push((expected+1).to_string().into());args.push(output.as_os_str().into());
    run(&settings.ffmpeg,"ffmpeg",&args,settings,scratch,token)?;
    guard.check()?;
    let pin=crate::frame_io::identity(&output,expected)?;
    if pin.1!=expected {return Err(refused("PNG did not decode one complete declared RGBA8 picture"));}
    image::asset::verify_materialized(binding,scratch,token)?;
    Ok(image::DecodedImage {source_sha256:logo.settings.sha256.clone(),rgba_sha256:pin.0,rgba_byte_count:pin.1,
        width:logo.settings.width,height:logo.settings.height,pixel_format:"rgba".into(),
        alpha_mode:"straight".into(),color_intent:"explicit_srgb_declaration".into()})
}

#[cfg(test)]
mod image_controls {
    use super::*;
    #[test]
    fn png_input_is_third_and_original_audio_metadata_maps_are_preserved() {
        let (_temporary,settings)=image::tests::selected();
        let binding=image::bind(&settings,1920,1080,&CancellationToken::default()).unwrap();
        let mut args=strings(&["-hide_banner","-nostdin","-n","-i","clean-source.mp4","-i","clean-source.mp4",
            "-map","0:v:0","-map","1:1","-vf","original-fixed-filter","-c:v","libx264","-crf","18",
            "-preset","medium","-c:a","copy","-map_metadata","1","-movflags","+faststart","candidate.mp4"]);
        let original=args.clone();let slot=args.iter().position(|s|s=="-vf").unwrap();
        compose_image_arguments(&mut args,&binding,slot).unwrap();
        let inputs=args.windows(2).filter(|v|v[0]=="-i").map(|v|v[1].clone()).collect::<Vec<_>>();
        assert_eq!(inputs,strings(&["clean-source.mp4","clean-source.mp4","creator-logo.rgba"]));
        for pair in [["-map","1:1"],["-c:a","copy"],["-map_metadata","1"],["-crf","18"],["-preset","medium"]] {
            assert!(args.windows(2).any(|v|v==strings(&pair)));
        }
        assert!(args.windows(2).any(|v|v==strings(&["-map","[creator_image]"])));
        assert!(args.windows(2).any(|v|v==strings(&["-filter_complex",&image::filter(&binding).unwrap()])));
        for forbidden in ["-shortest","-frames:v","-r","-t","-ss"] {assert!(!args.iter().any(|v|v==forbidden));}
        assert_eq!(args.last(),original.last());
        let mut unsupported=strings(&["-i","one-source.mp4","-map","0:v:0","-vf","filter","output.mp4"]);
        assert!(compose_image_arguments(&mut unsupported,&binding,6).is_err());
    }
}
