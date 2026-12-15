use super::*;
use crate::CancellationToken;
use crate::frame_io::{copy_pinned_with_reserve, identity, require_absent};
use crate::{
    ArtifactKind, ArtifactRole, ProviderInvocationArtifactBinding, ProviderInvocationRequest,
    StreamRole,
};
use std::path::Path;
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
        return Err(invalid("master finishing native port missing or ambiguous"));
    }
    let v = selected[0];
    if v.kind != kind
        || v.artifact_role != role
        || v.stream_role != Some(stream)
        || v.artifact_type != media
    {
        return Err(invalid(
            "master finishing native port differs from its fixed profile",
        ));
    }
    Ok(&v.path)
}
fn private_tool(
    source: &Path,
    target: &Path,
    pin: &(String, u64),
    token: &CancellationToken,
    minimum_free_bytes: u64,
) -> Result<()> {
    copy_pinned_with_reserve(source, target, pin, 134_217_728, token, minimum_free_bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o700))
            .map_err(|_| invalid("cannot prepare private master finishing tool"))?;
    }
    Ok(())
}
pub fn execute_invocation(request: &ProviderInvocationRequest) -> Result<()> {
    request.validate()?;
    if !cfg!(unix) {
        return Err(crate::Error::new(crate::ErrorCategory::Dependency,
            "master finishing native execution requires the existing Unix provider runtime"));
    }
    let operation: Operation = serde_json::from_value(
        serde_json::to_value(&request.configuration.values)
            .map_err(|_| invalid("invalid master finishing native values"))?,
    )
    .map_err(|_| invalid("invalid closed master finishing native operation"))?;
    let canonical = serde_json::to_value(&operation).map_err(|_| invalid("master finishing operation cannot be encoded"))?;
    let supplied = serde_json::to_value(&request.configuration.values).map_err(|_| invalid("master finishing values cannot be encoded"))?;
    if canonical != supplied { return Err(invalid("master finishing operation must use its exact object/string wire form")); }
    operation.validate()?;
    if operation.configuration()? != request.configuration
        || request.stage_id != "master_finishing"
        || request.inputs.len() != 1
        || request.outputs.len() != 2
    {
        return Err(invalid(
            "master finishing native operation/port set differs from the lock",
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
        "application/vnd.aniflow.master-finishing-report+json",
    )?;
    let parent = output
        .parent()
        .ok_or_else(|| invalid("master finishing output needs a parent"))?;
    if evidence.parent() != Some(parent) || output == evidence {
        return Err(invalid(
            "master finishing outputs must be distinct fixed siblings",
        ));
    }
    let settings = &operation.intent.payload.request.configuration.tools;
    let lut=&operation.intent.payload.request.configuration.profile.lut3d;
    if let Some(lut)=lut {
        lut.observe(&CancellationToken::default())?;
        for target in [output,evidence] {
            if target.starts_with(&lut.file)||lut.file.starts_with(target) {
                return Err(invalid("master finishing outputs overlap the selected LUT"));
            }
        }
    }
    let source_pin = (
        operation.intent.payload.artifact.sha256.clone(),
        operation.intent.payload.artifact.byte_count,
    );
    if identity(source, settings.maximum_source_bytes)? != source_pin {
        return Err(invalid(
            "master finishing source differs from the exact accepted input",
        ));
    }
    for out in [output, evidence] {
        require_absent(out)?;
        for input in [
            source,
            operation.intent.payload.artifact.locator.as_path(),
            operation.intent.payload.request.source_run_directory.as_path(),
            operation.intent.payload.request.provider_executable.as_path(),
            settings.ffmpeg.executable.as_path(),
            settings.ffprobe.executable.as_path(),
        ] {
            if out.starts_with(input) || input.starts_with(out) {
                return Err(invalid("master finishing candidate overlaps source or tools"));
            }
        }
    }
    crate::frame_io::ensure_parent(parent)?;
    crate::video_assembly::require_storage(
        parent,
        operation.working_bytes()?,
        settings.minimum_free_bytes,
    )?;
    let private_parent = crate::frame_io::provider_work_parent(parent)?;
    for input in [source, operation.intent.payload.artifact.locator.as_path(),
        operation.intent.payload.request.source_run_directory.as_path(),
        operation.intent.payload.request.provider_executable.as_path(),
        settings.ffmpeg.executable.as_path(), settings.ffprobe.executable.as_path()] {
        if private_parent.starts_with(input) || input.starts_with(&private_parent) {
            return Err(invalid("master finishing retained work overlaps source/tools"));
        }
    }
    crate::video_assembly::require_storage(&private_parent, operation.working_bytes()?, settings.minimum_free_bytes)?;
    if let Some(lut)=lut {
        if private_parent.starts_with(&lut.file)||lut.file.starts_with(&private_parent) {
            return Err(invalid("master finishing private work overlaps the selected LUT"));
        }
    }
    let observed = crate::video_assembly::observe_components(settings)?;
    let token = CancellationToken::default();
    let scratch = tempfile::Builder::new()
        .prefix(".master-finishing-")
        .tempdir_in(&private_parent)
        .map_err(|_| invalid("cannot reserve master finishing scratch"))?;
    let root = scratch
        .path()
        .canonicalize()
        .map_err(|_| invalid("cannot resolve master finishing scratch"))?;
    let _retained = scratch.keep();
    crate::video_assembly::require_storage(&root, operation.working_bytes()?, settings.minimum_free_bytes)?;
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
        if let Some(lut)=lut {
            copy_pinned_with_reserve(&lut.file,&root.join(lut::PRIVATE_NAME),
                &(lut.sha256.clone(),lut.byte_count),lut::MAXIMUM_BYTES,&token,settings.minimum_free_bytes)?;
            lut.observe_at(&root.join(lut::PRIVATE_NAME),&token)?;
        }
        let candidate = root.join("candidate.mp4");
        let (media,temporal_evidence) = crate::video_assembly::media::master_finishing::execute(
            &operation,
            &private_settings,
            &private_source,
            &candidate,
            &root,
            &token,
        )?;
        let pin = identity(&candidate, operation.output_limit())?;
        if pin.1 == 0
            || pin
                != (
                    media.candidate.source_sha256.clone(),
                    media.candidate.source_size_bytes,
                )
        {
            return Err(invalid(
                "master finishing candidate differs from complete native observations",
            ));
        }
        copy_pinned_with_reserve(&candidate, output, &pin, operation.output_limit(), &token, settings.minimum_free_bytes)?;
        if identity(source, settings.maximum_source_bytes)? != source_pin
            || crate::video_assembly::observe_components(settings)? != observed
            || identity(&private_source, settings.maximum_source_bytes)? != source_pin
        {
            return Err(invalid(
                "master finishing source or tools changed before native report",
            ));
        }
        if let Some(lut)=lut {
            lut.observe(&token)?;
            lut.observe_at(&root.join(lut::PRIVATE_NAME),&token)?;
        }
        let report = Report {
            schema: operation.intent.payload.request.configuration.profile.versioned_schema(REPORT_SCHEMA),
            operation: operation.clone(),
            provider_lock_sha256: request.provider_lock_sha256.clone(),
            output_sha256: pin.0,
            output_bytes: pin.1,
            filter_sha256: local::hash(operation.intent.payload.filter.as_bytes()),
            output_artifact_id: OUTPUT_ARTIFACT_ID.into(),
            output_relative_path: OUTPUT_RELATIVE_PATH.into(),
            precision_scope: operation.intent.payload.request.configuration.profile.precision_scope().into(),
            temporal_evidence,
            clean_parent_role: "retained_clean_archival_master; unchanged_bypass_control".into(),
            output_role: "restored_archival_candidate; not_approved_clean".into(),
            media,
            creative_review: "awaiting; actual full candidate restoration/color remains separately reviewed".into(),
            publication_authority: "none".into(),
        };
        let bytes = canonical_json_bytes(&report)?;
        if bytes.len() as u64 > REPORT_BYTES {
            return Err(invalid("master finishing native report exceeds 64 MiB"));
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
            .map_err(|_| invalid("cannot reserve master finishing report"))?;
        let guard = crate::cache_v3::storage_guard::StorageGuard::new(parent, settings.minimum_free_bytes)?;
        for chunk in bytes.chunks(65_536) {
            cancelled(&token)?;
            guard.check_destination(&file, chunk.len() as u64)?;
            file.write_all(chunk).map_err(|_| invalid("cannot write master finishing report"))?;
        }
        file.sync_all().map_err(|_| invalid("cannot sync master finishing report"))?;
        guard.check()?;
        Ok(())
    })();
    if result.is_err() {
        let _=local::write(&root.join("failure.json"),b"{\"accepted\":false,\"cause\":\"unproven\",\"schema\":\"aniflow.master-finishing-failure/v1\"}");
    }
    result
}
