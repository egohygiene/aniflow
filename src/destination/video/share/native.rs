use super::*;
use crate::frame_io::{copy_pinned_with_reserve, identity, require_absent};
use crate::{
    ArtifactKind, ArtifactRole, ProviderInvocationArtifactBinding, ProviderInvocationRequest,
    StreamRole,
};
use std::path::{Path, PathBuf};
fn port<'a>(
    values: &'a [ProviderInvocationArtifactBinding],
    name: &str,
    kind: ArtifactKind,
    role: ArtifactRole,
    stream: StreamRole,
    media: &str,
) -> Result<&'a Path> {
    let selected = values.iter().filter(|v| v.port == name).collect::<Vec<_>>();
    if selected.len() != 1 {
        return Err(invalid("share native port missing or ambiguous"));
    }
    let v = selected[0];
    if v.kind != kind
        || v.artifact_role != role
        || v.stream_role != Some(stream)
        || v.artifact_type != media
    {
        return Err(invalid(
            "share native port differs from its fixed profile",
        ));
    }
    Ok(&v.path)
}
fn private_tool(
    source: &Path,
    target: &Path,
    pin: &(String, u64),
    token: &CancellationToken,
    minimum_free_bytes:u64,
) -> Result<()> {
    copy_pinned_with_reserve(source, target, pin, 134_217_728, token,minimum_free_bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o700))
            .map_err(|_| invalid("cannot prepare private share tool"))?;
    }
    Ok(())
}
pub fn execute_invocation(request: &ProviderInvocationRequest) -> Result<()> {
    request.validate()?;
    if !cfg!(unix) {
        return Err(invalid(
            "share native export requires Unix process-group runtime",
        ));
    }
    let raw=serde_json::to_value(&request.configuration.values).map_err(|_|invalid("invalid share values"))?;
    captioned::operation_shape(&raw)?;
    let operation: ShareOperation = serde_json::from_value(
        serde_json::to_value(&request.configuration.values)
            .map_err(|_| invalid("invalid share native values"))?,
    )
    .map_err(|_| invalid("invalid closed share native operation"))?;
    operation.validate()?;
    if operation.configuration()? != request.configuration
        || request.inputs.len() != 1 + captioned::inputs(&operation).len()
        || request.outputs.len() != 2
    {
        return Err(invalid(
            "share native operation/port set differs from the lock",
        ));
    }
    let source = port(
        &request.inputs,
        "source",
        ArtifactKind::File,
        ArtifactRole::TemporalSource,
        StreamRole::Video,
        "video/mp4",
    )?;
    let output = port(
        &request.outputs,
        "media",
        ArtifactKind::File,
        ArtifactRole::CandidateMaster,
        StreamRole::Video,
        "video/mp4",
    )?;
    let evidence = port(
        &request.outputs,
        "evidence",
        ArtifactKind::File,
        ArtifactRole::ValidationEvidence,
        StreamRole::TimedMetadata,
        "application/vnd.aniflow.share-video-report+json",
    )?;
    let parent = output
        .parent()
        .ok_or_else(|| invalid("share output needs a parent"))?;
    if evidence.parent() != Some(parent) || output == evidence {
        return Err(invalid(
            "share outputs must be distinct fixed siblings",
        ));
    }
    let settings = &operation.intent.payload.request.configuration.tools;
    let source_pin = (
        operation.intent.payload.artifact.sha256.clone(),
        operation.intent.payload.artifact.byte_count,
    );
    if identity(source, settings.maximum_source_bytes)? != source_pin {
        return Err(invalid(
            "share source differs from the exact accepted input",
        ));
    }
    let selected_inputs=captioned::inputs(&operation);
    for pin in &selected_inputs {
        let actual=port(&request.inputs,pin.port,ArtifactKind::File,pin.role,pin.stream,pin.media)?;
        if !request.inputs.iter().any(|value|value.port==pin.port&&value.artifact_id==pin.id)
            ||identity(actual,pin.maximum)?!=(pin.sha.to_owned(),pin.bytes)
        {return Err(invalid("share native caption SRT/font input differs from exact selected bytes"));}
    }
    for out in [output, evidence] {
        require_absent(out)?;
        for input in [
            source,
            settings.ffmpeg.executable.as_path(),
            settings.ffprobe.executable.as_path(),
        ] {
            if out.starts_with(input) || input.starts_with(out) {
                return Err(invalid("share candidate overlaps source or tools"));
            }
        }
    }
    for out in [output,evidence] {
        for input in selected_inputs.iter().map(|v|v.path).chain(captioned::protected(&operation.intent.payload.request)) {
            if out.starts_with(input)||input.starts_with(out){return Err(invalid("share output overlaps selected caption evidence"));}
        }
    }
    crate::frame_io::ensure_parent(parent)?;
    crate::video_assembly::require_storage(
        parent,
        operation.working_bytes()?,
        settings.minimum_free_bytes,
    )?;
    let observed = crate::video_assembly::observe_components(settings)?;
    let token = CancellationToken::default();
    let work_parent=crate::frame_io::provider_work_parent(parent)?;
    for input in [source,settings.ffmpeg.executable.as_path(),settings.ffprobe.executable.as_path()] {
        if work_parent.starts_with(input)||input.starts_with(&work_parent) {
            return Err(invalid("share retained work overlaps source or tools"));
        }
    }
    for input in selected_inputs.iter().map(|v|v.path).chain(captioned::protected(&operation.intent.payload.request)) {
        if work_parent.starts_with(input)||input.starts_with(&work_parent){return Err(invalid("share retained work overlaps selected caption evidence"));}
    }
    captioned::recheck(&operation,&token)?;
    if let Some(cap)=&operation.intent.payload.captions {
        let implementation=std::env::current_exe().map_err(|_|invalid("share renderer identity unavailable"))?;
        if identity(&implementation,crate::video_assembly::MAXIMUM_TOOL_BYTES)?.0!=cap.renderer_sha256 {
            return Err(invalid("caption-share renderer differs from the genuine preview implementation"));
        }
    }
    crate::video_assembly::require_storage(&work_parent,operation.working_bytes()?,settings.minimum_free_bytes)?;
    let scratch = tempfile::Builder::new()
        .prefix(".share-video-")
        .tempdir_in(&work_parent)
        .map_err(|_| invalid("cannot reserve share scratch"))?;
    let root = scratch
        .path()
        .canonicalize()
        .map_err(|_| invalid("cannot resolve share scratch"))?;
    let result = (|| -> Result<()> {
        let private_source = root.join("source.mp4");
        copy_pinned_with_reserve(
            source,
            &private_source,
            &source_pin,
            settings.maximum_source_bytes,
            &token,
            settings.minimum_free_bytes,
        )?;
        if let Some(cap)=&operation.intent.payload.captions {
            copy_pinned_with_reserve(&cap.lyrics.srt_file,&root.join("captions.srt"),
                &(cap.lyrics.srt_sha256.clone(),cap.lyrics.srt_byte_count),local::DOCUMENT_BYTES,&token,settings.minimum_free_bytes)?;
        }
        let mut private_settings = settings.clone();
        private_settings.ffmpeg.executable = root.join("ffmpeg");
        private_settings.ffprobe.executable = root.join("ffprobe");
        private_tool(
            &settings.ffmpeg.executable,
            &private_settings.ffmpeg.executable,
            &observed[0],
            &token,
            settings.minimum_free_bytes,
        )?;
        private_tool(
            &settings.ffprobe.executable,
            &private_settings.ffprobe.executable,
            &observed[1],
            &token,
            settings.minimum_free_bytes,
        )?;
        if let Some(w)=&operation.intent.payload.watermark {crate::creator_watermark::text::recheck(w,&token)?;}
        let encoded=crate::video_assembly::media::share::execute(&operation,&private_settings,&private_source,&root,&token)?;
        let candidate=encoded.candidate;
        let media=encoded.media;
        let pin = identity(&candidate, operation.output_limit())?;
        if pin.1 == 0
            || pin
                != (
                    media.candidate.source_sha256.clone(),
                    media.candidate.source_size_bytes,
                )
        {
            return Err(invalid(
                "share candidate differs from complete native observations",
            ));
        }
        if !is_under_cap(&operation.intent.payload.request.configuration.policy,pin.1) {
            return Err(invalid("complete share candidate is not below its exclusive cap"));
        }
        copy_pinned_with_reserve(&candidate, output, &pin, operation.output_limit(), &token,settings.minimum_free_bytes)?;
        if let Some(w)=&operation.intent.payload.watermark {crate::creator_watermark::text::recheck(w,&token)?;}
        if identity(source, settings.maximum_source_bytes)? != source_pin
            || crate::video_assembly::observe_components(settings)? != observed
            || identity(&private_source, settings.maximum_source_bytes)? != source_pin
        {
            return Err(invalid(
                "share source or tools changed before native report",
            ));
        }
        captioned::recheck(&operation,&token)?;
        for pin in &selected_inputs {
            if identity(pin.path,pin.maximum)?!=(pin.sha.to_owned(),pin.bytes){return Err(invalid("share selected SRT/font changed during encode"));}
        }
        if let Some(cap)=&operation.intent.payload.captions {
            if identity(&root.join("captions.srt"),local::DOCUMENT_BYTES)?!=(cap.lyrics.srt_sha256.clone(),cap.lyrics.srt_byte_count) {
                return Err(invalid("share private SRT snapshot changed"));
            }
        }
        let report = ShareReport {
            schema: captioned::report_schema(&operation.intent.payload.request).into(),
            operation: operation.clone(),
            provider_lock_sha256: request.provider_lock_sha256.clone(),
            output_sha256: pin.0,
            output_bytes: pin.1,
            media,
            attempts:encoded.attempts,
            observed_copied_audio_payload_bytes:encoded.copied_audio_payload_bytes,
            creator_image_decode:encoded.image_decode,
            quality_approval: "not_performed; sharing quality requires final creative review"
                .into(),
            publication_authority: "none".into(),
        };
        report.validate_attempts()?;
        let bytes = canonical_json_bytes(&report)?;
        if bytes.len() as u64 > REPORT_BYTES {
            return Err(invalid("share native report exceeds 64 MiB"));
        }
        use std::io::Write;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(evidence)
            .map_err(|_| invalid("cannot reserve share report"))?;
        file.write_all(&bytes)
            .and_then(|_| file.sync_all())
            .map_err(|_| invalid("cannot sync share report"))?;
        Ok(())
    })();
    // Retain successful and failed statistics/candidates as private evidence.
    // An explicit later resume starts a fresh pair; failed statistics grant no reuse.
    let retained:PathBuf=scratch.keep();
    if result.is_err() {
        let _=local::write(&retained.join("failure.json"),b"{\"accepted\":false,\"cause\":\"unproven\",\"schema\":\"aniflow.share-video-failure/v1\"}");
    }
    result
}
