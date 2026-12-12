//! The existing media owner performs both passes and every final acceptance gate.
use super::*;
use crate::destination::video::share::{self,ShareAttempt,ShareOperation,PassLogIdentity};
use crate::destination::video::VideoExportMedia;
use std::time::Instant;
pub(crate) struct Encoded {
    pub media:VideoExportMedia,
    pub attempts:Vec<ShareAttempt>,
    pub candidate:PathBuf,
    pub copied_audio_payload_bytes:u64,
    pub image_decode:Option<crate::creator_watermark::image::DecodedImage>,
}
fn elapsed_guard(start:Instant,op:&ShareOperation,token:&CancellationToken)->Result<()> {
    if token.is_cancelled() || start.elapsed().as_millis()>=u128::from(op.intent.payload.request.configuration.policy.overall_timeout_milliseconds) {
        return Err(crate::Error::new(crate::ErrorCategory::Execution,"share encoding cancelled or exceeded its finite invocation deadline"));
    }
    Ok(())
}
fn pass_arguments(op:&ShareOperation,settings:&AssemblyConfiguration,source:&Path,
    output:&Path,before:&Observation,rate:u64,pass:u8)->Result<Vec<OsString>> {
    if !matches!(pass,1|2) || rate<op.intent.payload.request.configuration.policy.minimum_video_bits_per_second
        || rate>op.intent.payload.request.configuration.policy.maximum_video_bits_per_second {
        return Err(refused("invalid share pass or video rate"));
    }
    let period=before.temporal.video_timeline().map_err(media_error)?.frame_period
        .ok_or_else(||refused("share source period missing"))?;
    let mut args=strings(&["-hide_banner","-nostdin","-v","error","-xerror","-n","-copyts","-copytb","1",
        "-filter_threads","1","-threads","1","-err_detect","explode","-protocol_whitelist","file,pipe","-noautorotate","-i"]);
    args.push(source.as_os_str().to_owned());
    args.extend(strings(&["-map","0:v:0"]));
    if pass==2 && before.audio.is_some() {
        args.extend(strings(&["-map","0:1","-c:a","copy","-copypriorss:a","1"]));
    }else{args.push("-an".into());}
    args.extend(strings(&["-sn","-dn","-map_metadata","-1","-map_chapters","-1","-fps_mode:v","passthrough","-enc_time_base:v"]));
    args.push(period.to_string().into());
    if let Some(binding)=&op.intent.payload.creator_image {
        // The source picture/audio remains input0. One bounded raw RGBA PNG
        // snapshot is input1 in both passes; no extra media stream is mapped.
        let map=args.windows(2).position(|v|v[0].as_os_str()==std::ffi::OsStr::new("-map")
            &&v[1].as_os_str()==std::ffi::OsStr::new("0:v:0"))
            .ok_or_else(||refused("PNG share source picture map unavailable"))?;
        args[map+1]=if op.intent.payload.request.schema==share::REQUEST_SCHEMA_V4 {
            "[caption_image]".into()
        } else { "[creator_image]".into() };
        let shape=&binding.payload.settings;
        args.splice(map..map,strings(&["-filter_complex_threads","1","-protocol_whitelist","file,pipe",
            "-f","rawvideo","-pixel_format","rgba","-video_size",&format!("{}x{}",shape.width,shape.height),
            "-framerate","1","-i",crate::creator_watermark::image::asset::RAW_FILENAME]));
        args.extend(["-filter_complex".into(),share::intent::filter(&op.intent.payload)?.into()]);
    }else{args.extend(["-vf".into(),share::intent::filter(&op.intent.payload)?.into()]);}
    args.extend(strings(&["-c:v","libx264","-pix_fmt","+yuv420p","-colorspace","bt709","-color_range","tv","-b:v"]));
    args.push(rate.to_string().into());
    args.extend(["-preset".into(),settings.preset.clone().into()]);
    args.extend(strings(&["-bf","0","-threads:v","1","-color_primaries","bt709","-color_trc","bt709","-avoid_negative_ts","disabled","-pass"]));
    args.extend([pass.to_string().into(),"-passlogfile".into(),"x264".into()]);
    if pass==1 {
        // Null muxer over the existing owned stdout pipe: portable, no /dev/null.
        args.extend(strings(&["-f","null","-"]));
    }else{
        let scales=timescales(period,before.audio.as_ref())?;
        args.extend(strings(&["-use_editlist","1","-video_track_timescale"]));
        args.extend([scales.0.to_string().into(),"-movie_timescale".into(),scales.1.to_string().into()]);
        args.extend(strings(&["-movflags","+faststart"]));
        crate::delivery_metadata::append_arguments(&mut args,
            settings.delivery_metadata.as_ref().ok_or_else(||refused("share metadata policy missing"))?,
            &crate::delivery_metadata::inventory(&before.inventory)?,0,0,before.audio.as_ref().map(|_|1))?;
        args.extend(strings(&["-f","mp4"]));
        args.push(output.as_os_str().to_owned());
    }
    Ok(args)
}
fn inspect_attempt(root:&Path,op:&ShareOperation,complete_logs:bool,token:&CancellationToken)->Result<Vec<PassLogIdentity>> {
    let policy=&op.intent.payload.request.configuration.policy;
    let entries=std::fs::read_dir(root).map_err(|_|refused("cannot inspect private share attempt"))?;
    let mut logs=Vec::new();
    let mut total=0u64;
    let mut count=0usize;
    for entry in entries {
        if token.is_cancelled(){return Err(crate::Error::new(crate::ErrorCategory::Execution,"share cancelled"));}
        count+=1;
        if count>8+share::captioned::assets(op).len(){return Err(refused("share attempt exceeded its fixed file count"));}
        let entry=entry.map_err(|_|refused("cannot inspect share attempt entry"))?;
        let name=entry.file_name().into_string().map_err(|_|refused("invalid private share filename"))?;
        let metadata=std::fs::symlink_metadata(entry.path()).map_err(|_|refused("cannot inspect share file"))?;
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            return Err(refused("share scratch contains a nonregular or linked file"));
        }
        match name.as_str() {
            "candidate.mp4" if metadata.len()<=policy.maximum_candidate_bytes=>{},
            _ if share::captioned::assets(op).iter().any(|(asset,_)|asset==&name)=>{
                let expected=share::captioned::assets(op).into_iter().find(|(asset,_)|asset==&name).ok_or_else(||refused("caption asset missing"))?.1;
                if metadata.len()!=expected{return Err(refused("share caption font/cue length changed"));}
            },
            "watermark-font.ttf"|"watermark.txt"=>{
                let binding=op.intent.payload.watermark.as_ref().ok_or_else(||refused("unexpected share text asset"))?;
                let expected=if name=="watermark-font.ttf" {binding.font_byte_count()}else{binding.text_byte_count()};
                if metadata.len()!=expected {return Err(refused("share private text asset length changed"));}
            },
            "x264-0.log"|"x264-0.log.mbtree"|"x264-0.log.temp"|"x264-0.log.mbtree.temp"=>{
                total=total.checked_add(metadata.len()).ok_or_else(||refused("share log size overflow"))?;
                if total>policy.maximum_pass_log_bytes{return Err(refused("share pass logs exceeded their declared allowance"));}
                if complete_logs {
                    if name.ends_with(".temp"){return Err(refused("share pass did not finalize its statistics"));}
                    let pin=crate::frame_io::identity(&entry.path(),policy.maximum_pass_log_bytes)?;
                    logs.push(PassLogIdentity{name,sha256:pin.0,byte_count:pin.1});
                }
            },
            _=>return Err(refused("share attempt exceeded its fixed candidate/log/asset bounds")),
        }
    }
    logs.sort_by(|a,b|a.name.cmp(&b.name));
    if complete_logs && !logs.iter().any(|l|l.name=="x264-0.log" && l.byte_count>0) {
        return Err(refused("share pass statistics missing or empty"));
    }
    Ok(logs)
}
fn encode_pass(op:&ShareOperation,settings:&AssemblyConfiguration,source:&Path,candidate:&Path,
    before:&Observation,rate:u64,pass:u8,root:&Path,start:Instant,token:&CancellationToken)->Result<()> {
    let guard=crate::cache_v3::storage_guard::StorageGuard::new(root,settings.minimum_free_bytes)?;
    let check=||->Result<()> {
        guard.poll()?;
        elapsed_guard(start,op,token)?;
        inspect_attempt(root,op,false,token)?;
        Ok(())
    };
    guard.check()?;
    check()?;
    let remaining=op.intent.payload.request.configuration.policy.overall_timeout_milliseconds
        .saturating_sub(u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX));
    let capture=crate::audio_inspection::process::run_tool_isolated_with_limits_guarded(
        &settings.ffmpeg,"ffmpeg",&pass_arguments(op,settings,source,candidate,before,rate,pass)?,
        &settings.tool_limits(),token,GroupPolicy::Inherit,Some(root),
        settings.timeout_milliseconds.min(remaining),settings.maximum_capture_bytes as u64,&check)
        .map_err(|e|e.map_tool(|d|refused(format!("share FFmpeg failed ({:?}): {}",d.code,d.message))))?;
    guard.check()?;
    check()?;
    if !capture.stderr.is_empty() || !capture.stdout.is_empty() {
        return Err(refused("share pass emitted an unexpected diagnostic or null-muxer payload"));
    }
    Ok(())
}
pub(crate) fn execute(op:&ShareOperation,settings:&AssemblyConfiguration,source:&Path,
    scratch:&Path,token:&CancellationToken)->Result<Encoded> {
    op.validate()?;
    share::captioned::recheck(op,token)?;
    let start=Instant::now();
    verify_versions(settings,scratch,token,&GroupPolicy::Inherit)?;
    let before=observe(source,&op.selection(),settings,scratch,token,settings.maximum_source_bytes,&GroupPolicy::Inherit)?;
    admitted_source_video(&before)?;
    super::destination::source_matches(&before,&op.intent.payload.artifact)?;
    let tags=crate::delivery_metadata::inventory(&before.inventory)?;
    if array(&before.inventory,"streams")?.len()!=1+usize::from(before.audio.is_some())
        || !tags.chapters.is_empty() || !tags.programs.is_empty() {
        return Err(refused("share refuses unselected tracks, chapters or programs"));
    }
    let copied=before.audio.as_ref().map(|a|a.packets.iter().try_fold(0u64,|n,p|n.checked_add(p.size)
        .ok_or_else(||refused("share AAC packet size overflow")))).transpose()?.unwrap_or(0);
    if copied>op.intent.payload.budget.audio_reserve_bytes {
        return Err(refused("accepted AAC payload exceeds its explicit reserve; increase the copied-audio reserve, never drop or reencode audio implicitly"));
    }
    elapsed_guard(start,op,token)?;
    let policy=&op.intent.payload.request.configuration.policy;
    let mut rate=op.intent.payload.budget.initial_video_bits_per_second;
    let mut attempts=Vec::new();
    for ordinal in 1..=policy.maximum_attempts {
        elapsed_guard(start,op,token)?;
        let root=scratch.join(format!("attempt-{ordinal:02}"));
        std::fs::create_dir(&root).map_err(|_|refused("cannot reserve new isolated share attempt"))?;
        #[cfg(unix)]{
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&root,std::fs::Permissions::from_mode(0o700)).map_err(|_|refused("cannot protect share attempt"))?;
        }
        if let Some(w)=&op.intent.payload.watermark {
            crate::creator_watermark::text::materialize(w,&root,token,settings.minimum_free_bytes)?;
        }
        share::captioned::materialize(op,&root,token,settings.minimum_free_bytes)?;
        let image_decode=share::image::materialize(op,settings,&root,token)?;
        elapsed_guard(start,op,token)?;
        let candidate=root.join("candidate.mp4");
        crate::frame_io::require_absent(&candidate)?;
        share::captioned::verify_materialized(op,&root,token)?;
        share::image::verify_materialized(op,&root,image_decode.as_ref(),token)?;
        encode_pass(op,settings,source,&candidate,&before,rate,1,&root,start,token)?;
        share::captioned::verify_materialized(op,&root,token)?;
        share::image::verify_materialized(op,&root,image_decode.as_ref(),token)?;
        let logs=inspect_attempt(&root,op,true,token)?;
        if let Some(w)=&op.intent.payload.watermark {crate::creator_watermark::text::verify_materialized(w,&root,token)?;}
        encode_pass(op,settings,source,&candidate,&before,rate,2,&root,start,token)?;
        share::captioned::verify_materialized(op,&root,token)?;
        share::image::verify_materialized(op,&root,image_decode.as_ref(),token)?;
        if inspect_attempt(&root,op,true,token)?!=logs{return Err(refused("share pass statistics changed during the second pass"));}
        if let Some(w)=&op.intent.payload.watermark {crate::creator_watermark::text::verify_materialized(w,&root,token)?;}
        elapsed_guard(start,op,token)?;
        let mut limited=settings.clone();
        limited.timeout_milliseconds=limited.timeout_milliseconds.min(policy.overall_timeout_milliseconds
            .saturating_sub(u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX))).max(1);
        let media=validate_candidate(op,&limited,source,&candidate,&root,token,&before)?;
        elapsed_guard(start,op,token)?;
        let pin=crate::frame_io::identity(&candidate,policy.maximum_candidate_bytes)?;
        let under=share::is_under_cap(policy,pin.1);
        attempts.push(ShareAttempt{ordinal,video_bits_per_second:rate,
            pass_filter_identity_sha256:vec![op.intent.payload.filter_identity_sha256.clone();2],
            final_candidate_bytes:pin.1,final_candidate_sha256:pin.0,pass_logs:logs,under_exclusive_cap:under});
        crate::destination::local::write(&root.join("attempt.json"),&crate::provider::canonical_json_bytes(attempts.last().unwrap())?)?;
        if under {
            share::image::verify_materialized(op,&root,image_decode.as_ref(),token)?;
            share::captioned::recheck(op,token)?;
            return Ok(Encoded{media,attempts,candidate,copied_audio_payload_bytes:copied,image_decode});
        }
        if ordinal==policy.maximum_attempts {break;}
        rate=share::retry_rate(policy,rate,pin.1)?;
    }
    Err(refused("share retries exhausted without a complete candidate below the exclusive cap; retained attempts remain unaccepted"))
}
fn validate_candidate(operation:&ShareOperation,settings:&AssemblyConfiguration,source:&Path,
    output:&Path,scratch:&Path,token:&CancellationToken,before:&Observation)->Result<VideoExportMedia> {
    let selection=operation.selection();
    let after = observe(
        output,
        &selection,
        settings,
        scratch,
        token,
        operation.intent.payload.request.configuration.policy.maximum_candidate_bytes,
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
            "destination export changed AAC packet payload/configuration/timing",
        ));
    }
    let after_tags = crate::delivery_metadata::inventory(&after.inventory)?;
    let mut metadata = crate::delivery_metadata::verify(
        settings
            .delivery_metadata
            .as_ref()
            .ok_or_else(|| refused("export metadata policy missing"))?,
        crate::delivery_metadata::inventory(&before.inventory)?,
        after_tags,
        &before.temporal.source_sha256,
        &after.temporal.source_sha256,
        0,
        before.audio.as_ref().map(|_| 1),
    )?;
    let container =
        crate::delivery_metadata::mp4::inspect(output, operation.intent.payload.request.configuration.policy.maximum_candidate_bytes, token)?;
    crate::delivery_metadata::mp4::agrees(&container, &metadata.after)?;
    if metadata.public_summary.status
        != crate::delivery_metadata::MetadataInspectionStatus::Unsupported
    {
        return Err(refused(
            "destination export metadata dictionary policy has residual or failed fields",
        ));
    }
    metadata.public_summary.status =
        crate::delivery_metadata::MetadataInspectionStatus::CleanWithinScope;
    metadata.public_summary.inspected_scope="ffprobe dictionaries plus bounded MP4 global mdta; structural properties independently checked".into();
    metadata.public_summary.unsupported_scope =
        "signal marks, credential authenticity, native/platform/quality qualification".into();
    full_decode(output, after.audio.is_some(), settings, scratch, token)?;
    if !faststart(output, operation.intent.payload.request.configuration.policy.maximum_candidate_bytes)? {
        return Err(refused("destination MP4 lacks faststart layout"));
    }
    verify_versions(settings, scratch, token, &GroupPolicy::Inherit)?;
    if crate::frame_io::identity(source, settings.maximum_source_bytes)?
        != (
            before.temporal.source_sha256.clone(),
            before.temporal.source_size_bytes,
        )
        || crate::frame_io::identity(output, operation.intent.payload.request.configuration.policy.maximum_candidate_bytes)?
            != (
                after.temporal.source_sha256.clone(),
                after.temporal.source_size_bytes,
            )
    {
        return Err(refused(
            "destination source/output changed after validation",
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
                .ok_or_else(|| refused("destination audio interval missing"))?,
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
    Ok(VideoExportMedia {
        source: before.temporal.clone(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::destination::video::share::tests::operation;
    fn before() -> Observation {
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

    fn pair(args:&[OsString],key:&str)->String {
        let i=args.iter().position(|a|a==std::ffi::OsStr::new(key)).unwrap();
        args[i+1].to_str().unwrap().to_owned()
    }
    #[test]
    fn both_passes_freeze_filter_clock_encoder_and_rate_without_truncation() {
        let op=operation();let settings=&op.intent.payload.request.configuration.tools;
        let source=Path::new("/synthetic/-source 音.mp4");let output=Path::new("/synthetic/-share clip.mp4");
        let first=pass_arguments(&op,settings,source,output,&before(),1_000_000,1).unwrap();
        let second=pass_arguments(&op,settings,source,output,&before(),1_000_000,2).unwrap();
        for key in ["-vf","-enc_time_base:v","-fps_mode:v","-c:v","-b:v","-preset","-pix_fmt","-passlogfile"] {
            assert_eq!(pair(&first,key),pair(&second,key),"{key}");
        }
        assert_eq!(pair(&first,"-f"),"null");assert_eq!(first.last().unwrap(),"-");
        assert_eq!(pair(&second,"-f"),"mp4");assert_eq!(second.last().unwrap().as_os_str(),output.as_os_str());
        assert_eq!(pair(&first,"-i"),source.to_str().unwrap());
        assert_eq!(pair(&first,"-preset"),"medium");
        for args in [&first,&second] {for denied in ["-fs","-shortest","-t","-ss","-r","-ar","-ac","-af","-crf","-start_at_zero"] {
            assert!(!args.iter().any(|a|a==std::ffi::OsStr::new(denied)),"{denied}");
        }}
        assert!(pass_arguments(&op,settings,source,output,&before(),1_000_000,3).is_err());
    }
    #[test]
    fn only_finalized_owned_statistics_can_be_consumed_by_pass_two() {
        let dir=tempfile::tempdir().unwrap();let op=operation();let token=CancellationToken::default();
        assert!(inspect_attempt(dir.path(),&op,true,&token).is_err());
        std::fs::write(dir.path().join("x264-0.log"),b"typed synthetic stats").unwrap();
        let pinned=inspect_attempt(dir.path(),&op,true,&token).unwrap();
        assert_eq!(pinned.len(),1);
        std::fs::write(dir.path().join("x264-0.log"),b"changed").unwrap();
        assert_ne!(inspect_attempt(dir.path(),&op,true,&token).unwrap(),pinned);
        std::fs::write(dir.path().join("x264-0.log.temp"),b"incomplete").unwrap();
        assert!(inspect_attempt(dir.path(),&op,true,&token).is_err());
        assert!(inspect_attempt(dir.path(),&op,false,&token).is_ok());
    }
    #[test]
    fn private_candidate_and_log_growth_stop_without_truncating_files() {
        let dir=tempfile::tempdir().unwrap();let mut op=operation();
        op.intent.payload.request.configuration.policy.maximum_pass_log_bytes=65_536;
        let path=dir.path().join("x264-0.log");
        let file=std::fs::File::create(&path).unwrap();file.set_len(65_537).unwrap();
        assert!(inspect_attempt(dir.path(),&op,false,&CancellationToken::default()).is_err());
        assert_eq!(std::fs::metadata(path).unwrap().len(),65_537);
    }
    #[cfg(unix)]
    #[test]
    fn linked_pass_statistics_are_not_read_or_reused() {
        let dir=tempfile::tempdir().unwrap();let outside=tempfile::NamedTempFile::new().unwrap();
        std::os::unix::fs::symlink(outside.path(),dir.path().join("x264-0.log")).unwrap();
        assert!(inspect_attempt(dir.path(),&operation(),true,&CancellationToken::default()).is_err());
    }
    #[test]
    fn pass_two_explicitly_copies_accepted_aac_without_encoder_or_channel_changes() {
        let op=operation();let mut b=before();
        b.audio=Some(AudioFacts{codec:"aac".into(),profile:"LC".into(),sample_rate:48_000,
            channels:2,channel_layout:"stereo".into(),extradata_size:2,extradata_sha256:"a".repeat(64),packets:Vec::new()});
        b.inventory["streams"].as_array_mut().unwrap().push(serde_json::json!({"index":1,"codec_type":"audio","tags":{}}));
        let settings=&op.intent.payload.request.configuration.tools;
        let a=pass_arguments(&op,settings,Path::new("/synthetic/source.mp4"),Path::new("/synthetic/share.mp4"),&b,1_000_000,2).unwrap();
        assert_eq!(pair(&a,"-c:a"),"copy");
        assert!(!a.iter().any(|a|a==std::ffi::OsStr::new("-an")));
        assert_eq!(a.iter().filter(|a|*a==std::ffi::OsStr::new("-i")).count(),1);
        for denied in ["-b:a","-ar","-ac","-af","-shortest"]{assert!(!a.iter().any(|a|a==std::ffi::OsStr::new(denied)));}
    }


    #[test]
    fn reviewed_caption_program_is_identical_in_both_passes_and_every_retry_rate() {
        for combined in [false,true] {
            let (_fixture,op)=crate::destination::video::share::captioned::tests::operation(combined);
            let expected=share::intent::filter(&op.intent.payload).unwrap();
            let settings=&op.intent.payload.request.configuration.tools;
            for rate in [1_000_000,600_000] {
                for pass in [1,2] {
                    let args=pass_arguments(&op,settings,Path::new("/synthetic/master.mkv"),Path::new("/synthetic/share.mp4"),&before(),rate,pass).unwrap();
                    assert_eq!(pair(&args,"-vf"),expected);
                    assert_eq!(args.iter().filter(|a|a.as_os_str()==std::ffi::OsStr::new("-i")).count(),1);
                    assert!(expected.contains("textfile=cue-0000.txt:expansion=none"));
                    assert_eq!(expected.contains("textfile=watermark.txt:expansion=none"),combined);
                    for denied in ["-fs","-t","-ss","-shortest","-r","-ar","-ac","-af","-crf"] {
                        assert!(!args.iter().any(|a|a.as_os_str()==std::ffi::OsStr::new(denied)));
                    }
                }
            }
        }
    }
    #[test]
    fn caption_share_attempt_membership_is_finite_and_unselected_files_refuse() {
        let (_fixture,op)=crate::destination::video::share::captioned::tests::operation(true);
        let dir=tempfile::tempdir().unwrap();let root=dir.path().canonicalize().unwrap();
        share::captioned::materialize(&op,&root,&CancellationToken::default(),0).unwrap();
        assert!(inspect_attempt(&root,&op,false,&CancellationToken::default()).is_ok());
        std::fs::write(root.join("unselected-font.ttf"),b"unexpected").unwrap();
        assert!(inspect_attempt(&root,&op,false,&CancellationToken::default()).is_err());
        assert!(root.join("font.ttf").is_file());
    }

    #[test]
    fn png_program_and_two_native_inputs_are_identical_across_passes_and_retry_rates() {
        let (_fixture,op)=share::image::tests::operation();
        let settings=&op.intent.payload.request.configuration.tools;
        let expected=share::intent::filter(&op.intent.payload).unwrap();
        for rate in [1_000_000,900_000] {
            for pass in [1,2] {
                let args=pass_arguments(&op,settings,Path::new("/synthetic/master.mkv"),
                    Path::new("/synthetic/share.mp4"),&before(),rate,pass).unwrap();
                assert_eq!(pair(&args,"-filter_complex"),expected);
                assert_eq!(pair(&args,"-map"),"[creator_image]");
                assert_eq!(args.iter().filter(|v|v.as_os_str()==std::ffi::OsStr::new("-i")).count(),2);
                assert_eq!(pair(&args,"-enc_time_base:v"),pair(&pass_arguments(&op,settings,
                    Path::new("/synthetic/master.mkv"),Path::new("/synthetic/share.mp4"),&before(),rate,1).unwrap(),"-enc_time_base:v"));
                for denied in ["-vf","-t","-shortest","-fs","-frames:v"] {
                    assert!(!args.iter().any(|v|v.as_os_str()==std::ffi::OsStr::new(denied)));
                }
            }
        }
    }
    #[test]
    fn png_pass_two_keeps_the_original_audio_stream_and_copy_policy() {
        let (_fixture,op)=share::image::tests::operation();let mut source=before();
        source.audio=Some(AudioFacts {codec:"aac".into(),profile:"LC".into(),sample_rate:48_000,
            channels:2,channel_layout:"stereo".into(),extradata_size:2,extradata_sha256:"a".repeat(64),packets:Vec::new()});
        source.inventory["streams"].as_array_mut().unwrap().push(serde_json::json!({"index":1,"codec_type":"audio","tags":{}}));
        let args=pass_arguments(&op,&op.intent.payload.request.configuration.tools,Path::new("/synthetic/master.mkv"),
            Path::new("/synthetic/share.mp4"),&source,1_000_000,2).unwrap();
        assert_eq!(pair(&args,"-c:a"),"copy");
        assert!(args.windows(2).any(|v|v[0].as_os_str()==std::ffi::OsStr::new("-map")&&v[1].as_os_str()==std::ffi::OsStr::new("0:1")));
        for denied in ["-b:a","-ar","-ac","-af","-shortest"] {
            assert!(!args.iter().any(|v|v.as_os_str()==std::ffi::OsStr::new(denied)));
        }
    }
    #[test]
    fn png_attempt_membership_bounds_reject_extra_and_growing_raw_assets() {
        let (_fixture,op)=share::image::tests::operation();let directory=tempfile::tempdir().unwrap();
        let root=directory.path().canonicalize().unwrap();
        let binding=op.intent.payload.creator_image.as_ref().unwrap();
        std::fs::write(root.join("creator-logo.png"),std::fs::read(&binding.payload.settings.file).unwrap()).unwrap();
        std::fs::write(root.join("creator-logo.rgba"),[0_u8;32]).unwrap();
        inspect_attempt(&root,&op,false,&CancellationToken::default()).unwrap();
        std::fs::write(root.join("creator-logo.rgba"),[0_u8;33]).unwrap();
        assert!(inspect_attempt(&root,&op,false,&CancellationToken::default()).is_err());
        std::fs::write(root.join("creator-logo.rgba"),[0_u8;32]).unwrap();
        std::fs::write(root.join("unselected.png"),b"extra").unwrap();
        assert!(inspect_attempt(&root,&op,false,&CancellationToken::default()).is_err());
    }

    #[test]
    fn reviewed_png_caption_graph_and_audio_policy_are_identical_in_both_passes() {
        let (_fonts, _images, op) = share::image_captioned::tests::operation();
        let settings = &op.intent.payload.request.configuration.tools;
        let expected = share::intent::filter(&op.intent.payload).unwrap();
        for rate in [1_000_000, 600_000] {
            for pass in [1, 2] {
                let args = pass_arguments(&op, settings, Path::new("/synthetic/master.mkv"),
                    Path::new("/synthetic/share.mp4"), &before(), rate, pass).unwrap();
                assert_eq!(pair(&args, "-filter_complex"), expected);
                assert_eq!(pair(&args, "-map"), "[caption_image]");
                assert_eq!(args.iter().filter(|a| a.as_os_str()==std::ffi::OsStr::new("-i")).count(), 2);
                for flag in ["-vf", "-fs", "-t", "-ss", "-shortest", "-r", "-ar", "-ac", "-af", "-crf"] {
                    assert!(!args.iter().any(|a| a.as_os_str()==std::ffi::OsStr::new(flag)));
                }
            }
        }
    }

}
