use super::*;
use crate::creator_watermark::{Operation, text};
use crate::destination::video::VideoExportMedia;

fn arguments(
    operation: &Operation,
    settings: &AssemblyConfiguration,
    source: &Path,
    output: &Path,
    before: &Observation,
) -> Result<Vec<OsString>> {
    let p = &operation.intent.payload;
    let period = before
        .temporal
        .video_timeline()
        .map_err(media_error)?
        .frame_period
        .ok_or_else(|| refused("creator text source period unavailable"))?;
    let frames = FrameSet {
        directory: None,
        width: p.geometry.width,
        height: p.geometry.height,
        period,
        frame_count: p.artifact.frame_count as usize,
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
    args[filters[0] + 1] = format!("{},{}", p.geometry.filter(&p.artifact.color_range)?, text::filter(&p.text)?).into();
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
pub(crate) fn execute(
    operation: &Operation,
    settings: &AssemblyConfiguration,
    source: &Path,
    output: &Path,
    scratch: &Path,
    token: &CancellationToken,
) -> Result<VideoExportMedia> {
    operation.validate()?;
    text::verify_materialized(&operation.intent.payload.text, scratch, token)?;
    verify_versions(settings, scratch, token, &GroupPolicy::Inherit)?;
    require_drawtext(settings, scratch, token)?;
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
            "creator text refuses unselected tracks/chapters/programs",
        ));
    }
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
    let g = &operation.intent.payload.geometry;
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
    text::verify_materialized(&operation.intent.payload.text, scratch, token)?;
    text::recheck(&operation.intent.payload.text, token)?;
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
