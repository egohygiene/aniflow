//! Caption-specific use of the existing native observer, process and packet gates.
use super::*;
use crate::frame_io::{identity, inspect_png};
use crate::subtitle_delivery::{
    CaptionMediaEvidence, CaptionMode, CaptionOperation, CaptionPreviewFrame,
};
fn selection(operation: &CaptionOperation, output: bool) -> StreamSelection {
    let audio = operation.source.artifact.audio.is_some();
    StreamSelection {
        video_stream: Some(0),
        audio_stream: audio.then_some(1),
        no_audio: !audio,
        discard_streams: if output && operation.request.configuration.mode == CaptionMode::SoftMux {
            vec![if audio { 2 } else { 1 }]
        } else {
            vec![]
        },
        audio_extent: Some(crate::temporal::AudioExtentPolicy::PreserveExact),
    }
}
fn source_observation(
    operation: &CaptionOperation,
    settings: &AssemblyConfiguration,
    source: &Path,
    root: &Path,
    token: &CancellationToken,
) -> Result<Observation> {
    verify_versions(settings, root, token, &GroupPolicy::Inherit)?;
    let observed = observe(
        source,
        &selection(operation, false),
        settings,
        root,
        token,
        settings.maximum_source_bytes,
        &GroupPolicy::Inherit,
    )?;
    admitted_source_video(&observed)?;
    let expected = &operation.source.artifact;
    if operation.is_archival_master_profile() {
        super::destination::source_matches(&observed, expected)?;
    }
    let timeline = observed.temporal.video_timeline().map_err(media_error)?;
    let video = stream(&observed.inventory, 0)?;
    if positive(video, "width")? != u64::from(expected.width)
        || positive(video, "height")? != u64::from(expected.height)
        || text(video, "codec_name")? != expected.video_codec
        || text(video, "pix_fmt")? != expected.pixel_format
    {
        return Err(refused(
            "caption source picture properties differ from accepted evidence",
        ));
    }
    if observed.temporal.source_sha256 != expected.sha256
        || observed.temporal.source_size_bytes != expected.byte_count
        || timeline.frames.len() as u64 != expected.frame_count
        || timeline.source_time != Some(expected.video_interval)
        || timeline.frame_period
            != Some(
                RationalTime::new(
                    expected.frame_rate.denominator() as i64,
                    expected.frame_rate.numerator() as u64,
                )
                .map_err(media_error)?,
            )
        || observed.audio.as_ref().map(digest).transpose()?
            != expected
                .audio
                .as_ref()
                .map(|a| a.packet_configuration_timing_sha256.clone())
    {
        return Err(refused(
            "caption source differs from its exact accepted frame/audio subject",
        ));
    }
    Ok(observed)
}
fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    crate::destination::local::write(path, bytes)
}
pub(crate) fn filter(operation: &CaptionOperation) -> String {
    filter_parameters(&operation.cues, &operation.request.configuration.style)
}
pub(crate) fn filter_parameters(
    cues: &[crate::subtitle_delivery::CaptionCue],
    style: &crate::subtitle_delivery::CaptionStyle,
) -> String {
    let opacity = format!("{:.6}", f64::from(style.box_opacity) / 255.0);
    cues.iter().enumerate().map(|(index,cue)|format!("drawtext=fontfile=font.ttf:textfile=cue-{index:04}.txt:expansion=none:fontsize={}:fontcolor=0x{}:x=(w-tw)/2:y=h-th-{}:box=1:boxcolor=0x{}@{}:boxborderw=8:enable=gte(n\\,{})*lt(n\\,{})",
        style.font_size,style.foreground,style.bottom_margin,style.box_color,opacity,cue.first_frame,cue.end_frame)).collect::<Vec<_>>().join(",")
}
fn write_filter(operation: &CaptionOperation, root: &Path, suffix: &str) -> Result<PathBuf> {
    for (index, cue) in operation.cues.iter().enumerate() {
        let path = root.join(format!("cue-{index:04}.txt"));
        if !path.exists() {
            write_new(&path, cue.text.as_bytes())?;
        } else if identity(&path, 2048)?
            != (
                crate::destination::local::hash(cue.text.as_bytes()),
                cue.text.len() as u64,
            )
        {
            return Err(refused("caption text snapshot changed"));
        }
    }
    let base = selected_filter(operation)?;
    let script = if operation.creator_image.is_some() && !suffix.is_empty() {
        format!("{base};[caption_image]{}[caption_preview]", suffix.trim_start_matches(','))
    } else { format!("{base}{suffix}") };
    let path = root.join(format!(
        "filter-{}.txt",
        crate::destination::local::hash(script.as_bytes())
    ));
    if !path.exists() {
        write_new(&path, script.as_bytes())?;
    }
    Ok(path)
}
pub(crate) fn preview(
    operation: &CaptionOperation,
    settings: &AssemblyConfiguration,
    source: &Path,
    frames: &Path,
    root: &Path,
    token: &CancellationToken,
) -> Result<Vec<CaptionPreviewFrame>> {
    let _source = source_observation(operation, settings, source, root, token)?;
    crate::destination::local::directory(frames)?;
    let mut result = Vec::new();
    let rate = operation.source.artifact.frame_rate;
    let period = RationalTime::new(rate.denominator() as i64, rate.numerator() as u64)
        .map_err(media_error)?;
    for (index, ordinal) in operation.preview_ordinals.iter().enumerate() {
        let script = write_filter(operation, root, &format!(",select=eq(n\\,{ordinal})"))?;
        let filename = format!("preview-{index:04}.png");
        let output = frames.join(&filename);
        let mut args = strings(&[
            "-hide_banner",
            "-nostdin",
            "-v",
            "error",
            "-xerror",
            "-err_detect",
            "explode",
            "-threads",
            "1",
            "-protocol_whitelist",
            "file,pipe",
            "-noautorotate",
            "-i",
        ]);
        args.push(source.as_os_str().to_owned());
        if let Some(binding) = &operation.creator_image {
            // Keep input numbering equal to the delivery master/audio pair.
            args.extend(strings(&["-protocol_whitelist", "file,pipe", "-noautorotate", "-i"]));
            args.push(source.as_os_str().to_owned());
            let shape = &binding.logo.payload.settings;
            args.extend(strings(&["-filter_complex_threads", "1", "-protocol_whitelist", "file,pipe",
                "-f", "rawvideo", "-pixel_format", "rgba", "-video_size", &format!("{}x{}", shape.width, shape.height),
                "-framerate", "1", "-i", crate::creator_watermark::image::asset::RAW_FILENAME]));
        }
        args.extend(strings(&[
            "-map",
            "0:v:0",
            "-an",
            "-sn",
            "-dn",
            "-filter_script:v",
        ]));
        if operation.creator_image.is_some() {
            let map = args.windows(2).position(|v| v[0].as_os_str() == std::ffi::OsStr::new("-map") && v[1].as_os_str() == std::ffi::OsStr::new("0:v:0"))
                .ok_or_else(|| refused("PNG caption preview picture map missing"))?;
            args[map + 1] = "[caption_preview]".into();
            let slot = args.iter().position(|v| v.as_os_str() == std::ffi::OsStr::new("-filter_script:v"))
                .ok_or_else(|| refused("PNG caption preview filter slot missing"))?;
            args[slot] = "-filter_complex_script".into();
        }
        args.push(script.as_os_str().to_owned());
        args.extend(strings(&[
            "-frames:v",
            "1",
            "-fps_mode",
            "passthrough",
            "-map_metadata",
            "-1",
            "-codec:v",
            "png",
            "-pix_fmt",
            "rgb24",
            "-threads",
            "1",
            "-n",
        ]));
        args.push(output.as_os_str().to_owned());
        run(&settings.ffmpeg, "ffmpeg", &args, settings, root, token)?;
        let observed = inspect_png(
            &output,
            operation.source.artifact.width,
            operation.source.artifact.height,
            settings.maximum_frame_bytes,
        )?;
        result.push(CaptionPreviewFrame {
            ordinal: *ordinal,
            time: period.checked_mul(*ordinal).map_err(media_error)?,
            filename,
            sha256: observed.0,
            byte_count: observed.1,
        });
    }
    crate::destination::local::sync(frames)?;
    Ok(result)
}

/// The existing geometry/delivery owner supplies RGB→BT709 conversion. The
/// exact same selected program is used for preview and the one final encode.
pub(crate) fn selected_filter(operation: &CaptionOperation) -> Result<String> {
    if operation.creator_image.is_some() { return crate::subtitle_delivery::image::filter(operation); }
    let captions = filter(operation);
    if !operation.is_archival_master_profile() { return Ok(captions); }
    if let Some(binding) = &operation.creator_text {
        crate::subtitle_delivery::branded::validate_operation(operation)?;
        return branded_master_filter_parameters(&operation.source.artifact, &operation.cues,
            &operation.request.configuration.style, binding);
    }
    master_filter_parameters(&operation.source.artifact, &operation.cues, &operation.request.configuration.style)
}
pub(crate) fn branded_master_filter_parameters(
    source: &crate::final_video::FinalVideoArtifact,
    cues: &[crate::subtitle_delivery::CaptionCue],
    style: &crate::subtitle_delivery::CaptionStyle,
    binding: &crate::subtitle_delivery::BrandedCaptionBinding,
) -> Result<String> {
    let base = master_filter_parameters(source, cues, style)?;
    let captions = filter_parameters(cues, style);
    let prefix = base.strip_suffix(&captions).ok_or_else(|| refused("combined filter lost its fixed caption suffix"))?;
    Ok(format!("{}{},{}", prefix, crate::creator_watermark::text::filter(&binding.creator)?, captions))
}
pub(crate) fn master_filter_parameters(
    source: &crate::final_video::FinalVideoArtifact,
    cues: &[crate::subtitle_delivery::CaptionCue],
    style: &crate::subtitle_delivery::CaptionStyle,
) -> Result<String> {
    let geometry = crate::destination::video::resolve_geometry(source.width, source.height,
        &crate::destination::video::GeometryRule::ExactAspect { width: source.width, height: source.height }, false)?;
    Ok(format!("{},{}", geometry.filter(&source.color_range)?, filter_parameters(cues, style)))
}
fn master_frames(operation: &CaptionOperation, before: &Observation) -> Result<FrameSet> {
    let timeline = before.temporal.video_timeline().map_err(media_error)?;
    Ok(FrameSet {
        directory: None, width: operation.source.artifact.width, height: operation.source.artifact.height,
        period: timeline.frame_period.ok_or_else(|| refused("caption master period unavailable"))?,
        frame_count: timeline.frames.len(), source_inspection: before.temporal.clone(), derived_video_clock: None,
    })
}
fn master_arguments(operation: &CaptionOperation, settings: &AssemblyConfiguration,
    source: &Path, output: &Path, before: &Observation) -> Result<Vec<OsString>>
{
    let frames = master_frames(operation, before)?;
    let audio = before.audio.as_ref().map(|_| 1);
    let mut args = encode_arguments(AssemblyStageKind::Delivery, source, &frames,
        Some(source), output, audio, timescales(frames.period, before.audio.as_ref())?, settings)?;
    let filters = args.iter().enumerate().filter(|(_, value)| value.as_os_str() == std::ffi::OsStr::new("-vf"))
        .map(|(index, _)| index).collect::<Vec<_>>();
    if filters.len() != 1 || filters[0] + 1 >= args.len() {
        return Err(refused("caption master requires one fixed delivery filter slot"));
    }
    if let Some(binding) = &operation.creator_image {
        super::creator_watermark::compose_bound_image_arguments(&mut args, &binding.logo, filters[0],
            selected_filter(operation)?, "[caption_image]")?;
    } else { args[filters[0] + 1] = selected_filter(operation)?.into(); }
    args.pop().ok_or_else(|| refused("caption master output slot unavailable"))?;
    crate::delivery_metadata::append_arguments(&mut args,
        settings.delivery_metadata.as_ref().ok_or_else(|| refused("caption master metadata policy unavailable"))?,
        &crate::delivery_metadata::inventory(&before.inventory)?, 1, 0, audio)?;
    args.extend(["-fs".into(), settings.maximum_output_bytes.to_string().into()]);
    args.push(output.as_os_str().into());
    Ok(args)
}

pub(crate) fn deliver(
    operation: &CaptionOperation, settings: &AssemblyConfiguration, source: &Path,
    srt: &Path, output: &Path, root: &Path, token: &CancellationToken,
) -> Result<CaptionMediaEvidence> {
    if operation.is_archival_master_profile() {
        return Err(refused("caption master requires its explicit metadata-bearing delivery API"));
    }
    Ok(deliver_observed(operation, settings, source, srt, output, root, token)?.0)
}
pub(crate) fn deliver_master(
    operation: &CaptionOperation, settings: &AssemblyConfiguration, source: &Path,
    srt: &Path, output: &Path, root: &Path, token: &CancellationToken,
) -> Result<(CaptionMediaEvidence, crate::subtitle_delivery::MasterCaptionMetadata)> {
    if !operation.is_archival_master_profile() {
        return Err(refused("caption master delivery requires the explicit v2 profile"));
    }
    let (media, metadata) = deliver_observed(operation, settings, source, srt, output, root, token)?;
    Ok((media, metadata.ok_or_else(|| refused("caption master metadata acceptance unavailable"))?))
}

fn deliver_observed(
    operation: &CaptionOperation,
    settings: &AssemblyConfiguration,
    source: &Path,
    srt: &Path,
    output: &Path,
    root: &Path,
    token: &CancellationToken,
) -> Result<(CaptionMediaEvidence, Option<crate::subtitle_delivery::MasterCaptionMetadata>)> {
    let before = source_observation(operation, settings, source, root, token)?;
    let copied = operation.request.configuration.mode == CaptionMode::SoftMux;
    let packets = if copied {
        Some(video_packets(source, 0, &before, settings, root, token)?)
    } else {
        None
    };
    let mut args = strings(&[
        "-hide_banner",
        "-nostdin",
        "-v",
        "error",
        "-xerror",
        "-err_detect",
        "explode",
        "-threads",
        "1",
        "-protocol_whitelist",
        "file,pipe",
        "-noautorotate",
        "-copyts",
        "-i",
    ]);
    args.push(source.as_os_str().to_owned());
    if copied {
        args.extend(strings(&["-f", "srt", "-i"]));
        args.push(srt.as_os_str().to_owned());
    }
    args.extend(strings(&["-map", "0:v:0"]));
    if operation.source.artifact.audio.is_some() {
        args.extend(strings(&["-map", "0:a:0", "-codec:a", "copy"]));
    }
    if copied {
        args.extend(strings(&[
            "-map", "1:0", "-codec:v", "copy", "-codec:s", "mov_text",
        ]));
    } else {
        let script = write_filter(operation, root, "")?;
        args.extend(strings(&["-sn", "-filter_script:v"]));
        args.push(script.as_os_str().to_owned());
        args.extend(strings(&[
            "-codec:v", "libx264", "-pix_fmt", "yuv420p", "-preset",
        ]));
        args.push(settings.preset.clone().into());
        args.push("-crf".into());
        args.push(settings.delivery_crf.to_string().into());
        args.extend(strings(&[
            "-threads",
            "1",
            "-fps_mode",
            "passthrough",
            "-color_primaries",
            "bt709",
            "-color_trc",
            "bt709",
            "-colorspace",
            "bt709",
            "-color_range",
            "tv",
        ]));
    }
    args.extend(strings(&[
        "-dn",
        "-map_metadata",
        "-1",
        "-map_chapters",
        "-1",
        "-avoid_negative_ts",
        "disabled",
        "-use_editlist",
        "1",
        "-movflags",
        "+faststart",
        "-f",
        "mp4",
        "-n",
    ]));
    args.push(output.as_os_str().to_owned());
    if operation.is_archival_master_profile() {
        args = master_arguments(operation, settings, source, output, &before)?;
    }
    run(&settings.ffmpeg, "ffmpeg", &args, settings, root, token)?;
    let after = observe(
        output,
        &selection(operation, true),
        settings,
        root,
        token,
        settings.maximum_output_bytes,
        &GroupPolicy::Inherit,
    )?;
    admitted_source_video(&after)?;
    crate::temporal::validate_reconstruction(&before.temporal, &after.temporal, copied)
        .map_err(media_error)?;
    let expected_streams =
        1 + usize::from(operation.source.artifact.audio.is_some()) + usize::from(copied);
    if array(&after.inventory, "streams")?.len() != expected_streams || before.audio != after.audio
    {
        return Err(refused(
            "caption candidate changed stream membership or original AAC packets/configuration/timing",
        ));
    }
    if copied && packets != Some(video_packets(output, 0, &after, settings, root, token)?) {
        return Err(refused("soft caption mux changed original video packets"));
    }
    if copied {
        verify_text(
            settings,
            output,
            if operation.source.artifact.audio.is_some() {
                2
            } else {
                1
            },
            &operation.lyrics.document,
            root,
            token,
        )?;
    }
    let metadata = if operation.is_archival_master_profile() {
        validate_output(&after, &before, &master_frames(operation, &before)?, AssemblyStageKind::Delivery)?;
        let mut receipt = crate::delivery_metadata::verify(
            settings.delivery_metadata.as_ref().ok_or_else(|| refused("caption master metadata policy unavailable"))?,
            crate::delivery_metadata::inventory(&before.inventory)?,
            crate::delivery_metadata::inventory(&after.inventory)?,
            &before.temporal.source_sha256, &after.temporal.source_sha256,
            0, before.audio.as_ref().map(|_| 1),
        )?;
        let container = crate::delivery_metadata::mp4::inspect(output, settings.maximum_output_bytes, token)?;
        crate::delivery_metadata::mp4::agrees(&container, &receipt.after)?;
        if receipt.public_summary.status != crate::delivery_metadata::MetadataInspectionStatus::Unsupported {
            return Err(refused("caption master metadata dictionary policy has residual or failed fields"));
        }
        receipt.public_summary.status = crate::delivery_metadata::MetadataInspectionStatus::CleanWithinScope;
        receipt.public_summary.inspected_scope = "ffprobe dictionaries plus bounded MP4 global mdta; structural properties independently checked".into();
        receipt.public_summary.unsupported_scope = "signal marks, credential authenticity, native/platform/quality qualification".into();
        Some(crate::subtitle_delivery::MasterCaptionMetadata { receipt, container })
    } else {
        for field in [
            "width",
            "height",
            "pix_fmt",
            "sample_aspect_ratio",
            "color_range",
            "color_space",
            "color_primaries",
            "color_transfer",
            "field_order",
        ] {
            if stream(&before.inventory, 0)?.get(field) != stream(&after.inventory, 0)?.get(field) {
                return Err(refused(
                    "caption candidate changed a required picture property",
                ));
            }
        }
        None
    };
    full_decode(
        output,
        operation.source.artifact.audio.is_some(),
        settings,
        root,
        token,
    )?;
    let audio = if let Some(facts) = &after.audio {
        let interval = after
            .temporal
            .selected
            .as_ref()
            .and_then(|s| s.audio)
            .and_then(|i| after.temporal.timeline(i))
            .and_then(|t| t.source_time)
            .ok_or_else(|| refused("caption audio interval unavailable"))?;
        Some(crate::final_video::FinalAudioProperties {
            codec: facts.codec.clone(),
            profile: facts.profile.clone(),
            sample_rate_hz: facts.sample_rate,
            channels: facts.channels,
            channel_layout: facts.channel_layout.clone(),
            interval,
            packet_configuration_timing_sha256: digest(facts)?,
        })
    } else {
        None
    };
    let video = stream(&after.inventory, 0)?;
    let fast = faststart(output, settings.maximum_output_bytes)?;
    if !fast {
        return Err(refused("caption MP4 is not faststart"));
    }
    let playback = super::MetadataRemuxPlayback {
        video_codec: text(video, "codec_name")?.into(),
        pixel_format: text(video, "pix_fmt")?.into(),
        color_primaries: text(video, "color_primaries")?.into(),
        color_transfer: text(video, "color_transfer")?.into(),
        color_matrix: text(video, "color_space")?.into(),
        color_range: text(video, "color_range")?.into(),
        sample_aspect_ratio: text(video, "sample_aspect_ratio")?.into(),
        orientation_degrees: 0,
        faststart: fast,
        audio,
    };
    let temporal = after.temporal.video_timeline().map_err(media_error)?;
    let interval = temporal
        .source_time
        .ok_or_else(|| refused("caption picture interval missing"))?;
    Ok((CaptionMediaEvidence {
        source_sha256: before.temporal.source_sha256,
        output_sha256: after.temporal.source_sha256.clone(),
        output_byte_count: after.temporal.source_size_bytes,
        width: operation.source.artifact.width,
        height: operation.source.artifact.height,
        frame_count: temporal.frames.len() as u64,
        frame_rate: operation.source.artifact.frame_rate,
        video_interval: interval,
        playback,
        video_packets_preserved: copied,
        pixel_policy: if operation.creator_image.is_some() {
            crate::subtitle_delivery::image::PIXEL_POLICY
        } else if operation.creator_text.is_some() {
            crate::subtitle_delivery::branded::PIXEL_POLICY
        } else if operation.is_archival_master_profile() {
            crate::subtitle_delivery::master::MASTER_PIXEL_POLICY
        } else if copied {
            "encoded_video_packets_verified; no_video_reencode"
        } else {
            "explicit_drawtext_burn_in_and_H264_reencode; original_frame_identity_not_asserted"
        }
        .into(),
        authored_subtitle_track: copied,
        full_decode_observed: true,
    }, metadata))
}

/// Shared full authored text/millisecond round trip for soft mux and later
/// metadata-only preservation. This is an observation, never lyric detection.
pub(super) fn verify_text(
    settings: &AssemblyConfiguration,
    source: &Path,
    index: u32,
    document: &crate::timed_text::TimedTextDocument,
    root: &Path,
    token: &CancellationToken,
) -> Result<()> {
    let mut extract = strings(&[
        "-hide_banner",
        "-nostdin",
        "-v",
        "error",
        "-xerror",
        "-protocol_whitelist",
        "file,pipe",
        "-i",
    ]);
    extract.push(source.as_os_str().to_owned());
    extract.extend(strings(&["-map"]));
    extract.push(format!("0:{index}").into());
    extract.extend(strings(&["-f", "srt", "pipe:1"]));
    let bytes = run(&settings.ffmpeg, "ffmpeg", &extract, settings, root, token)?;
    let parsed = crate::timed_text::decode(
        &bytes,
        crate::timed_text::TimedTextFormat::Srt,
        &crate::timed_text::ImportContext::default(),
    )?
    .document;
    if super::subtitle_text_identity(&parsed)? != super::subtitle_text_identity(document)? {
        return Err(refused(
            "muxed captions did not round-trip exact selected words and millisecond intervals",
        ));
    }
    Ok(())
}
