mod temporal;
use super::*;
use crate::master_finishing::Operation;
use crate::destination::video::VideoExportMedia;

fn arguments(
    operation: &Operation,
    settings: &AssemblyConfiguration,
    source: &Path,
    output: &Path,
    before: &Observation,
) -> Result<Vec<OsString>> {
    let p = &operation.intent.payload;
    let count = usize::try_from(p.artifact.frame_count)
        .map_err(|_| refused("master finishing frame count exceeds this host"))?;
    observed_arguments(&p.geometry, count, &p.filter, operation.output_limit(),
        settings, source, output, before)
}
pub(super) fn observed_arguments(
    geometry: &crate::destination::video::ResolvedGeometry,
    frame_count: usize,
    filter: &str,
    output_limit: u64,
    settings: &AssemblyConfiguration,
    source: &Path,
    output: &Path,
    before: &Observation,
) -> Result<Vec<OsString>> {
    observed_arguments_with_audio(geometry,frame_count,filter,output_limit,settings,source,output,before,true)
}
#[allow(clippy::too_many_arguments)]
fn observed_arguments_with_audio(
    geometry:&crate::destination::video::ResolvedGeometry,frame_count:usize,
    filter:&str,output_limit:u64,settings:&AssemblyConfiguration,source:&Path,
    output:&Path,before:&Observation,allow_audio:bool,
)->Result<Vec<OsString>>{
    let period = before
        .temporal
        .video_timeline()
        .map_err(media_error)?
        .frame_period
        .ok_or_else(|| refused("master finishing source period unavailable"))?;
    let frames = FrameSet {
        directory: None,
        width: geometry.width,
        height: geometry.height,
        period,
        frame_count: frame_count,
        source_inspection: before.temporal.clone(),
        derived_video_clock: None,
    };
    let selected_audio=if allow_audio{before.audio.as_ref()}else{None};
    let audio=selected_audio.map(|_|1);
    let scales = timescales(period, selected_audio)?;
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
    args[filters[0] + 1] = filter.into();
    // Reuse the existing complete-video input, AAC and exact MP4 clock builder;
    // replace only its fixed delivery encoder slots with the existing RGB8
    // archival codec profile. No caller-supplied argv/filter program is accepted.
    for (flag, value) in [("-c:v","ffv1"),("-pix_fmt","+bgr0"),("-colorspace","rgb"),("-color_range","pc")] {
        replace_slot(&mut args, flag, value)?;
    }
    for flag in ["-crf", "-preset", "-bf"] { remove_slot(&mut args, flag)?; }
    let last = args.len().checked_sub(1).ok_or_else(|| refused("master candidate output missing"))?;
    for (offset, argument) in strings(&["-level:v","3","-slicecrc","1"]).into_iter().enumerate() {
        args.insert(last + offset, argument);
    }
    args.pop()
        .ok_or_else(|| refused("master finishing output argument missing"))?;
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
    args.extend(["-fs".into(), output_limit.to_string().into()]);
    args.push(output.as_os_str().into());
    Ok(args)
}
pub(crate) fn execute(
    operation: &Operation,
    settings: &AssemblyConfiguration,
    source: &Path,
    output: &Path,
    scratch: &Path,
    token: &CancellationToken,
) -> Result<(VideoExportMedia,Option<crate::master_finishing::temporal::Evidence>)> {
    operation.validate()?;
    if let Some(lut)=&operation.intent.payload.request.configuration.profile.lut3d {
        lut.observe_at(&scratch.join(crate::master_finishing::lut::PRIVATE_NAME),token)?;
    }
    verify_versions(settings, scratch, token, &GroupPolicy::Inherit)?;
    require_filters(operation, settings, scratch, token)?;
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
    super::destination::source_matches(&before, &operation.intent.payload.artifact)?;
    let before_tags = crate::delivery_metadata::inventory(&before.inventory)?;
    if array(&before.inventory, "streams")?.len() != 1 + usize::from(before.audio.is_some())
        || !before_tags.chapters.is_empty()
        || !before_tags.programs.is_empty()
    {
        return Err(refused(
            "master finishing refuses unselected tracks/chapters/programs",
        ));
    }
    if operation.intent.payload.request.configuration.profile.temporal.is_some(){
        return temporal::execute(operation,settings,source,output,scratch,token,before);
    }
    let args = arguments(operation, settings, source, output, &before)?;
    run(&settings.ffmpeg, "ffmpeg", &args, settings, scratch, token)?;
    let media=postflight(before, &selection, &operation.intent.payload.geometry,
        operation.output_limit(), settings, source, output, scratch, token)?;
    Ok((media,None))
}

pub(super) fn postflight(
    before: Observation,
    selection: &StreamSelection,
    g: &crate::destination::video::ResolvedGeometry,
    output_limit: u64,
    settings: &AssemblyConfiguration,
    source: &Path,
    output: &Path,
    scratch: &Path,
    token: &CancellationToken,
) -> Result<VideoExportMedia> {
    let after = observe(
        output,
        selection,
        settings,
        scratch,
        token,
        output_limit,
        &GroupPolicy::Inherit,
    )?;
    admitted_source_video(&after)?;
    crate::temporal::validate_reconstruction(&before.temporal, &after.temporal, false)
        .map_err(media_error)?;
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
    validate_output(&after, &before, &frames, AssemblyStageKind::Master)?;
    if before.audio != after.audio {
        return Err(refused(
            "master finishing export changed AAC packet payload/configuration/timing",
        ));
    }
    let before_tags = crate::delivery_metadata::inventory(&before.inventory)?;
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
        crate::delivery_metadata::mp4::inspect(output, output_limit, token)?;
    crate::delivery_metadata::mp4::agrees(&container, &metadata.after)?;
    if metadata.public_summary.status
        != crate::delivery_metadata::MetadataInspectionStatus::Unsupported
    {
        return Err(refused(
            "master finishing export metadata dictionary policy has residual or failed fields",
        ));
    }
    metadata.public_summary.status =
        crate::delivery_metadata::MetadataInspectionStatus::CleanWithinScope;
    metadata.public_summary.inspected_scope="ffprobe dictionaries plus bounded MP4 global mdta; structural properties independently checked".into();
    metadata.public_summary.unsupported_scope =
        "signal marks, credential authenticity, native/platform/quality qualification".into();
    full_decode(output, after.audio.is_some(), settings, scratch, token)?;
    if !faststart(output, output_limit)? {
        return Err(refused("master finishing MP4 lacks faststart layout"));
    }
    verify_versions(settings, scratch, token, &GroupPolicy::Inherit)?;
    if crate::frame_io::identity(source, settings.maximum_source_bytes)?
        != (
            before.temporal.source_sha256.clone(),
            before.temporal.source_size_bytes,
        )
        || crate::frame_io::identity(output, output_limit)?
            != (
                after.temporal.source_sha256.clone(),
                after.temporal.source_size_bytes,
            )
    {
        return Err(refused(
            "master finishing source/output changed after validation",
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
                .ok_or_else(|| refused("master finishing audio interval missing"))?,
            packet_configuration_timing_sha256: digest(a)?,
        })
    } else {
        None
    };
    let playback = MetadataRemuxPlayback {
        video_codec: "ffv1".into(),
        pixel_format: "bgr0".into(),
        color_primaries: "bt709".into(),
        color_transfer: "bt709".into(),
        color_matrix: "gbr".into(),
        color_range: "pc".into(),
        sample_aspect_ratio: "1/1".into(),
        orientation_degrees: 0,
        faststart: true,
        audio,
    };
    Ok(VideoExportMedia {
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
    })
}


fn replace_slot(args: &mut [OsString], flag: &str, value: &str) -> Result<()> {
    let positions: Vec<_> = args.iter().enumerate()
        .filter(|(_, arg)| arg.as_os_str() == std::ffi::OsStr::new(flag)).map(|(i,_)|i).collect();
    if positions.len() != 1 || positions[0]+1 >= args.len() {
        return Err(refused("master candidate fixed encoder slot missing or ambiguous"));
    }
    args[positions[0]+1] = value.into(); Ok(())
}
fn remove_slot(args: &mut Vec<OsString>, flag: &str) -> Result<()> {
    let positions: Vec<_> = args.iter().enumerate()
        .filter(|(_, arg)| arg.as_os_str() == std::ffi::OsStr::new(flag)).map(|(i,_)|i).collect();
    if positions.len()!=1 || positions[0]+1 >= args.len() {
        return Err(refused("master candidate fixed delivery slot missing or ambiguous"));
    }
    args.drain(positions[0]..positions[0]+2); Ok(())
}
fn require_filters(operation: &Operation, settings: &AssemblyConfiguration,
    scratch: &Path, token: &CancellationToken) -> Result<()>
{
    let bytes = run(&settings.ffmpeg, "ffmpeg", &strings(&[
        "-hide_banner", "-loglevel", "error", "-filters",
    ]), settings, scratch, token)?;
    let listing = std::str::from_utf8(&bytes).map_err(|_| refused("FFmpeg filter listing is not UTF-8"))?;
    let profile = &operation.intent.payload.request.configuration.profile;
    let mut required = vec!["scale","format","setsar"];
    if let Some(spatial) = &profile.spatial {
        if spatial.denoise.is_some() { required.push("nlmeans"); }
        if spatial.deband.is_some() { required.push("deband"); }
        if spatial.sharpen.is_some() { required.push("unsharp"); }
    }
    if profile.color.is_some() { required.push("eq"); }
    if profile.lut3d.is_some() {required.push("lut3d");}
    if let Some(temporal)=&profile.temporal{
        required.extend(["trim","settb","setpts"]);
        if temporal.deflicker.is_some(){required.push("deflicker");}
        if temporal.denoise.is_some(){required.push("atadenoise");}
    }
    for name in required {
        let available = listing.lines().any(|line| {
            let fields: Vec<_> = line.split_whitespace().collect();
            fields.len()>=3 && fields[0].len()==3
                && fields[0].bytes().all(|byte| b".TSC".contains(&byte))
                && fields[1]==name && fields[2]=="V->V"
        });
        if !available { return Err(refused("selected FFmpeg build lacks a required master finishing filter")); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    pub(super) fn before() -> Observation {
        let selection = StreamSelection {
            video_stream: Some(0),
            no_audio: true,
            ..StreamSelection::default()
        };
        let inventory = json!({"streams":[{"index":0,"codec_type":"video","codec_name":"h264","time_base":"1/30","start_pts":0,"duration_ts":2,"r_frame_rate":"30/1","avg_frame_rate":"30/1","width":2,"height":2,"pix_fmt":"yuv420p"}],"format":{"tags":{}},"chapters":[],"programs":[]});
        let decoded = json!({"frames":[{"stream_index":0,"pts":0,"pkt_dts":0,"duration":1,"key_frame":1},{"stream_index":0,"pts":1,"pkt_dts":1,"duration":1,"key_frame":0}]});
        let packets = json!({"packets":[{"stream_index":0,"pts":0,"dts":0,"duration":1},{"stream_index":0,"pts":1,"dts":1,"duration":1}]});
        let temporal = crate::temporal::from_probe_documents(
            &"c".repeat(64),
            1000,
            &selection,
            &inventory,
            &[(0, decoded, packets)],
        )
        .unwrap();
        Observation {
            temporal,
            inventory,
            audio: None,
            audio_frames: None,
            video_geometry: super::super::geometry::SourceVideoGeometry {
                coded_width: 2,
                coded_height: 2,
                display_width: 2,
                display_height: 2,
                crop_left: 0,
                crop_right: 0,
                crop_top: 0,
                crop_bottom: 0,
            },
        }
    }

    #[test]
    fn full_master_argv_encodes_ffv1_and_preserves_untrimmed_literal_source_clock() {
        let op = crate::master_finishing::tests::fixture();
        let source = Path::new("/synthetic/source $ literal/video.mp4");
        let output = Path::new("/synthetic/candidate 音.mp4");
        let args = arguments(&op, &op.intent.payload.request.configuration.tools,
            source, output, &before()).unwrap();
        let text: Vec<_> = args.iter().map(|arg| arg.to_str().unwrap()).collect();
        assert_eq!(args.last().unwrap().as_os_str(), output.as_os_str());
        assert_eq!(text.iter().filter(|arg| **arg == source.to_str().unwrap()).count(), 2);
        for denied in ["-shortest","-t","-ss","-r","-start_at_zero","-af","-ar","-ac",
            "-crf","-preset","-bf","libx264","yuv420p"] {
            assert!(!text.contains(&denied));
        }
        for pair in [["-fps_mode:v","passthrough"],["-c:v","ffv1"],["-pix_fmt","+bgr0"],
            ["-level:v","3"],["-slicecrc","1"],["-colorspace","rgb"],
            ["-color_range","pc"],["-video_track_timescale","30"],["-an","-sn"]] {
            assert!(text.windows(2).any(|window| window == pair));
        }
        assert!(text.windows(2).any(|window| window == ["-vf",op.intent.payload.filter.as_str()]));
        assert_eq!(text.iter().filter(|arg| **arg == "-vf").count(),1);
        assert!(text.windows(2).any(|window| window == ["-fs",op.output_limit().to_string().as_str()]));
    }
    #[test]
    fn copied_aac_profile_keeps_packet_copy_and_exact_audio_movie_timescale() {
        let op = crate::master_finishing::tests::fixture();
        let mut observation = before();
        observation.audio = Some(AudioFacts {
            codec:"aac".into(),profile:"LC".into(),sample_rate:48000,channels:2,
            channel_layout:"stereo".into(),extradata_size:2,extradata_sha256:"a".repeat(64),
            packets:Vec::new(),
        });
        // Typed synthetic facts exercise argv composition only, not native/media acceptance.
        let args = arguments(&op,&op.intent.payload.request.configuration.tools,
            Path::new("/synthetic/source.mp4"),Path::new("/synthetic/output.mp4"),&observation).unwrap();
        let text: Vec<_> = args.iter().map(|arg| arg.to_str().unwrap()).collect();
        for pair in [["-c:a","copy"],["-map","1:1"],["-copypriorss:a","1"],["-movie_timescale","48000"]] {
            assert!(text.windows(2).any(|window| window == pair));
        }
        assert!(!text.contains(&"-an") && !text.contains(&"-af"));
    }
    #[test]
    fn fixed_encoder_slots_refuse_absent_or_ambiguous_programs() {
        let mut missing = strings(&["-vf","selected","/synthetic/output.mp4"]);
        assert!(replace_slot(&mut missing,"-c:v","ffv1").is_err());
        assert!(remove_slot(&mut missing,"-crf").is_err());
        let mut duplicate = strings(&["-c:v","a","-c:v","b","-crf","1","-crf","2"]);
        assert!(replace_slot(&mut duplicate,"-c:v","ffv1").is_err());
        assert!(remove_slot(&mut duplicate,"-crf").is_err());
    }
    #[test]
    fn source_clock_and_playback_facts_cannot_be_substituted_by_a_candidate_label() {
        let observation = before();
        let artifact = crate::master_finishing::tests::fixture().intent.payload.artifact;
        assert!(super::super::destination::source_matches(&observation,&artifact).is_err());
    }
}
