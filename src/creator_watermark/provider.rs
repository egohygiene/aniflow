use super::*;
use super::native::{NativeOperation,NativeReport};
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
        return Err(invalid("creator text native port missing or ambiguous"));
    }
    let v = selected[0];
    if v.kind != kind
        || v.artifact_role != role
        || v.stream_role != Some(stream)
        || v.artifact_type != media
    {
        return Err(invalid(
            "creator text native port differs from its fixed profile",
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
            .map_err(|_| invalid("cannot prepare private creator text tool"))?;
    }
    Ok(())
}
pub fn execute_invocation(request: &ProviderInvocationRequest) -> Result<()> {
    request.validate()?;
    if !cfg!(unix) {
        return Err(crate::Error::new(crate::ErrorCategory::Dependency,
            "creator text native execution requires the existing Unix provider runtime"));
    }
    let supplied=serde_json::to_value(&request.configuration.values).map_err(|_|invalid("invalid creator native values"))?;
    let operation=NativeOperation::from_value(&supplied)?;
    let profile=operation.profile();
    let canonical = operation.value()?;
    if canonical != supplied { return Err(invalid("creator operation must use its exact object/string wire form")); }
    operation.validate()?;
    if request.configuration.provider.id != profile.provider || request.configuration.capability.id != profile.capability
        || operation.configuration()? != request.configuration
        || request.inputs.len() != 2
        || request.outputs.len() != 2
    {
        return Err(invalid(
            "creator text native operation/port set differs from the lock",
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
    let font = port(
        &request.inputs, profile.asset_port, ArtifactKind::File, ArtifactRole::Intermediate,
        StreamRole::Attachment, profile.asset_type,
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
        profile.evidence_type,
    )?;
    let parent = output
        .parent()
        .ok_or_else(|| invalid("creator text output needs a parent"))?;
    if evidence.parent() != Some(parent) || output == evidence {
        return Err(invalid(
            "creator text outputs must be distinct fixed siblings",
        ));
    }
    let settings = operation.tools();
    let asset=operation.asset();
    let source_pin = (
        operation.artifact().sha256.clone(),
        operation.artifact().byte_count,
    );
    if identity(source, settings.maximum_source_bytes)? != source_pin {
        return Err(invalid(
            "creator text source differs from the exact accepted input",
        ));
    }
    let font_pin = (asset.sha256.to_owned(),asset.bytes);
    if identity(font, asset.maximum)? != font_pin {
        return Err(invalid("creator font input differs from the exact frozen asset"));
    }
    for out in [output, evidence] {
        require_absent(out)?;
        for input in [
            source,
            font,
            settings.ffmpeg.executable.as_path(),
            settings.ffprobe.executable.as_path(),
        ] {
            if out.starts_with(input) || input.starts_with(out) {
                return Err(invalid("creator text candidate overlaps source or tools"));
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
    for input in [source, font, settings.ffmpeg.executable.as_path(), settings.ffprobe.executable.as_path()] {
        if private_parent.starts_with(input) || input.starts_with(&private_parent) {
            return Err(invalid("creator retained work overlaps source/font/tools"));
        }
    }
    crate::video_assembly::require_storage(&private_parent, operation.working_bytes()?, settings.minimum_free_bytes)?;
    let observed = crate::video_assembly::observe_components(settings)?;
    let token = CancellationToken::default();
    let scratch = tempfile::Builder::new()
        .prefix(if operation.is_image() {".creator-image-"} else {".creator-text-"})
        .tempdir_in(&private_parent)
        .map_err(|_| invalid("cannot reserve creator text scratch"))?;
    let root = scratch
        .path()
        .canonicalize()
        .map_err(|_| invalid("cannot resolve creator text scratch"))?;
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
        operation.materialize(&root,&token,settings.minimum_free_bytes)?;
        let candidate = root.join("candidate.mp4");
        let observed_media = crate::video_assembly::media::creator_watermark::execute(
            &operation,
            &private_settings,
            &private_source,
            &candidate,
            &root,
            &token,
        )?;
        let media=&observed_media.media;
        let pin = identity(&candidate, operation.output_limit())?;
        if pin.1 == 0
            || pin
                != (
                    media.candidate.source_sha256.clone(),
                    media.candidate.source_size_bytes,
                )
        {
            return Err(invalid(
                "creator text candidate differs from complete native observations",
            ));
        }
        copy_pinned_with_reserve(&candidate, output, &pin, operation.output_limit(), &token, settings.minimum_free_bytes)?;
        if identity(source, settings.maximum_source_bytes)? != source_pin
            || crate::video_assembly::observe_components(settings)? != observed
            || identity(&private_source, settings.maximum_source_bytes)? != source_pin
            || identity(font, asset.maximum)? != font_pin
        {
            return Err(invalid(
                "creator text source or tools changed before native report",
            ));
        }
        operation.verify_asset(&root,&token)?;
        let report=match &operation {
            NativeOperation::Text(op)=>NativeReport::Text(Report {
                schema:REPORT_SCHEMA.into(),operation:op.clone(),provider_lock_sha256:request.provider_lock_sha256.clone(),
                output_sha256:pin.0,output_bytes:pin.1,filter_sha256:op.intent.payload.text.filter_sha256().into(),
                clean_parent_role:"retained_clean_archival_master; not_a_new_clean_encode".into(),output_role:"watermarked_delivery".into(),
                media:observed_media.media,
                glyph_mapping_scope:"consistent_selected_cmap4_or12_mapping_and_global_metric_allowance_only; not_shaping_or_visual_approval".into(),
                creative_review:"awaiting; actual full candidate appearance remains separately reviewed".into(),publication_authority:"none".into(),
            }),
            NativeOperation::Image(op)=>NativeReport::Image(image::Report {
                schema:image::REPORT_SCHEMA.into(),operation:op.clone(),provider_lock_sha256:request.provider_lock_sha256.clone(),
                output_sha256:pin.0,output_bytes:pin.1,filter_sha256:op.intent.payload.image.payload.filter_sha256.clone(),
                clean_parent_role:"retained_clean_archival_master; not_a_new_clean_encode".into(),output_role:"watermarked_delivery".into(),
                media:observed_media.media,image_decode:observed_media.image_decode.ok_or_else(||invalid("complete PNG decode evidence missing"))?,
                image_inspection_scope:image::INSPECTION_SCOPE.into(),
                creative_review:"awaiting; actual full candidate appearance remains separately reviewed".into(),publication_authority:"none".into(),
            }),
        };
        report.validate_specific()?;
        let bytes = canonical_json_bytes(&report)?;
        if bytes.len() as u64 > REPORT_BYTES {
            return Err(invalid("creator text native report exceeds 64 MiB"));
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
            .map_err(|_| invalid("cannot reserve creator text report"))?;
        let guard = crate::cache_v3::storage_guard::StorageGuard::new(parent, settings.minimum_free_bytes)?;
        for chunk in bytes.chunks(65_536) {
            cancelled(&token)?;
            guard.check_destination(&file, chunk.len() as u64)?;
            file.write_all(chunk).map_err(|_| invalid("cannot write creator text report"))?;
        }
        file.sync_all().map_err(|_| invalid("cannot sync creator text report"))?;
        guard.check()?;
        Ok(())
    })();
    if result.is_err() {
        let failure=if operation.is_image() {b"{\"accepted\":false,\"cause\":\"unproven\",\"schema\":\"aniflow.creator-image-failure/v1\"}".as_slice()} else {b"{\"accepted\":false,\"cause\":\"unproven\",\"schema\":\"aniflow.creator-text-failure/v1\"}".as_slice()};
        let _=local::write(&root.join("failure.json"),failure);
    }
    result
}
