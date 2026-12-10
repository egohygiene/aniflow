//! Fixed native worker; v3 owns stage lifecycle and acceptance.
use super::*;
use crate::frame_io::{copy_pinned, ensure_parent, require_absent};
fn copy_selected(
    operation: &CaptionOperation, source: &Path, target: &Path, pin: &(String, u64),
    maximum_bytes: u64, token: &CancellationToken,
) -> Result<()> {
    if operation.is_archival_master_profile() {
        crate::frame_io::copy_pinned_with_reserve(source, target, pin, maximum_bytes, token,
            operation.request.configuration.settings.minimum_free_bytes)
    } else {
        copy_pinned(source, target, pin, maximum_bytes, token)
    }
}
pub(crate) fn execute_invocation(invocation: &crate::ProviderInvocationRequest) -> Result<()> {
    invocation.validate()?;
    let values = serde_json::to_value(&invocation.configuration.values)
        .map_err(|_| invalid("invalid caption operation values"))?;
    branded::operation_shape(&values)?;
    let operation: CaptionOperation = serde_json::from_value(
        serde_json::to_value(&invocation.configuration.values)
            .map_err(|_| invalid("invalid caption configuration"))?,
    )
    .map_err(|_| invalid("invalid closed caption operation"))?;
    operation.validate()?;
    if operation.is_archival_master_profile()
        && serde_json::to_value(&operation).map_err(|_| invalid("caption v2 cannot be encoded"))?
            != serde_json::to_value(&invocation.configuration.values).map_err(|_| invalid("caption v2 values cannot be encoded"))?
    { return Err(invalid("caption v2 requires the exact object/string wire shape")); }
    let work = operation.work;
    if !cfg!(unix)
        || invocation.configuration != operation.configuration()?
        || invocation.stage_id != work.stage()
        || invocation.inputs.len() != 3 + usize::from(operation.creator_text.is_some()) + usize::from(operation.creator_image.is_some())
        || invocation.outputs.len() != 2
    {
        return Err(invalid(
            "invocation is outside the fixed Unix caption profile",
        ));
    }
    let input = |port: &str,
                 id: &str,
                 kind: &str,
                 role: crate::ArtifactRole,
                 stream: crate::StreamRole|
     -> Result<&Path> {
        let entries = invocation
            .inputs
            .iter()
            .filter(|i| i.port == port)
            .collect::<Vec<_>>();
        if entries.len() != 1 {
            return Err(invalid("caption input is absent or ambiguous"));
        }
        let entry = entries[0];
        if entry.artifact_id != id
            || entry.artifact_type != kind
            || entry.artifact_role != role
            || entry.stream_role != Some(stream)
            || entry.kind != crate::ArtifactKind::File
        {
            return Err(invalid("caption input contract differs"));
        }
        Ok(&entry.path)
    };
    let source = input(
        "source",
        "caption_source",
        "video/mp4",
        crate::ArtifactRole::TemporalSource,
        crate::StreamRole::Video,
    )?;
    let srt = input(
        "srt",
        "caption_srt",
        "application/x-subrip",
        crate::ArtifactRole::TemporalComponent,
        crate::StreamRole::Subtitle,
    )?;
    let font = input(
        "font",
        "caption_font",
        "application/octet-stream",
        crate::ArtifactRole::Intermediate,
        crate::StreamRole::Attachment,
    )?;
    let creator_font = if operation.creator_text.is_some() {
        Some(input("creator_font", "caption_creator_font", "application/octet-stream",
            crate::ArtifactRole::Intermediate, crate::StreamRole::Attachment)?)
    } else { None };
    let creator_logo = if operation.creator_image.is_some() {
        Some(input("creator_logo", "caption_creator_logo", "image/png",
            crate::ArtifactRole::Intermediate, crate::StreamRole::Attachment)?)
    } else { None };
    let output = |port: &str,
                  id: &str,
                  kind: &str,
                  role: crate::ArtifactRole,
                  stream: crate::StreamRole,
                  directory: bool|
     -> Result<&Path> {
        let entries = invocation
            .outputs
            .iter()
            .filter(|i| i.port == port)
            .collect::<Vec<_>>();
        if entries.len() != 1 {
            return Err(invalid("caption output absent or ambiguous"));
        }
        let entry = entries[0];
        if entry.artifact_id != id
            || entry.artifact_type != kind
            || entry.artifact_role != role
            || entry.stream_role != Some(stream)
            || entry.kind
                != if directory {
                    crate::ArtifactKind::Directory
                } else {
                    crate::ArtifactKind::File
                }
        {
            return Err(invalid("caption output contract differs"));
        }
        Ok(&entry.path)
    };
    let media = output(
        "media",
        work.artifact(),
        work.media_type(),
        if work == CaptionWork::Preview {
            crate::ArtifactRole::Intermediate
        } else {
            crate::ArtifactRole::CandidateMaster
        },
        crate::StreamRole::Video,
        work == CaptionWork::Preview,
    )?;
    let evidence = output(
        "evidence",
        work.evidence(),
        "application/vnd.aniflow.caption-report+json",
        crate::ArtifactRole::ValidationEvidence,
        crate::StreamRole::TimedMetadata,
        false,
    )?;
    let parent = media
        .parent()
        .ok_or_else(|| invalid("caption output parent missing"))?;
    if evidence.parent() != Some(parent) || media == evidence {
        return Err(invalid("caption outputs must be distinct siblings"));
    }
    let settings = &operation.request.configuration.settings;
    let token = CancellationToken::default();
    let renderer =
        std::env::current_exe().map_err(|_| invalid("cannot identify caption renderer"))?;
    if identity(&renderer, crate::video_assembly::MAXIMUM_TOOL_BYTES)?.0
        != operation.renderer_sha256
    {
        return Err(invalid(
            "caption renderer implementation changed after preview binding",
        ));
    }
    for path in [media, evidence] {
        require_absent(path)?;
        for source in [
            source,
            srt,
            font,
            settings.ffmpeg.executable.as_path(),
            settings.ffprobe.executable.as_path(),
            renderer.as_path(),
        ] {
            if source.starts_with(path) || path.starts_with(source) {
                return Err(invalid("caption output overlaps input bytes"));
            }
        }
    }
    if let Some(creator_font) = creator_font {
        for output in [media,evidence] {
            if output.starts_with(creator_font) || creator_font.starts_with(output) {
                return Err(invalid("caption outputs overlap selected creator font"));
            }
        }
    }
    if let Some(logo) = creator_logo {
        for output in [media, evidence] {
            if output.starts_with(logo) || logo.starts_with(output) { return Err(invalid("caption outputs overlap selected PNG")); }
        }
    }
    let mut expected = vec![
        (
            operation.source.artifact.sha256.clone(),
            operation.source.artifact.byte_count,
        ),
        (
            operation.lyrics.srt_sha256.clone(),
            operation.lyrics.srt_byte_count,
        ),
        (
            operation.request.configuration.font.sha256.clone(),
            operation.font_byte_count,
        ),
    ];
    let mut sources = vec![source, srt, font];
    let mut bounds = vec![
        settings.maximum_source_bytes,
        local::DOCUMENT_BYTES,
        FONT_BYTES,
    ];
    if let Some(binding) = &operation.creator_text {
        sources.push(creator_font.ok_or_else(|| invalid("combined creator font input missing"))?);
        expected.push((binding.creator.payload.settings.font.sha256.clone(),binding.creator.font_byte_count()));
        bounds.push(crate::creator_watermark::text::MAXIMUM_FONT_BYTES);
    }
    if let Some(binding) = &operation.creator_image {
        sources.push(creator_logo.ok_or_else(|| invalid("PNG caption input missing"))?);
        expected.push((binding.logo.payload.settings.sha256.clone(), binding.logo.payload.byte_count));
        bounds.push(crate::creator_watermark::image::MAXIMUM_IMAGE_BYTES);
    }
    branded::recheck(&operation, &token)?;
    image::recheck(&operation, &token)?;
    for i in 0..sources.len() {
        if identity(sources[i], bounds[i])? != expected[i] {
            return Err(invalid("caption input bytes changed"));
        }
    }
    ensure_parent(parent)?;
    crate::video_assembly::require_storage(
        parent,
        operation.working_bytes()?,
        settings.minimum_free_bytes,
    )?;
    let tools = crate::video_assembly::observe_components(settings)?;
    let private_parent = if operation.is_archival_master_profile() {
        crate::frame_io::provider_work_parent(parent)?
    } else { parent.to_path_buf() };
    if operation.is_archival_master_profile() {
        let mut selected = vec![source, srt, font, settings.ffmpeg.executable.as_path(), settings.ffprobe.executable.as_path(), renderer.as_path()];
        selected.extend(creator_font);
        selected.extend(creator_logo);
        for source in selected {
            if private_parent.starts_with(source) || source.starts_with(&private_parent) {
                return Err(invalid("caption retained work overlaps selected inputs"));
            }
        }
        crate::video_assembly::require_storage(&private_parent, operation.working_bytes()?, settings.minimum_free_bytes)?;
    }
    let private = tempfile::Builder::new()
        .prefix(".caption-native-")
        .tempdir_in(&private_parent)
        .map_err(|_| invalid("cannot reserve private caption work"))?;
    let root = private
        .path()
        .canonicalize()
        .map_err(|_| invalid("cannot resolve private caption work"))?;
    let private = if operation.is_archival_master_profile() {
        let _retained = private.keep();
        None
    } else { Some(private) };
    let result: Result<()> = (|| {
        let mut native = settings.clone();
        native.ffmpeg.executable = root.join("ffmpeg");
        native.ffprobe.executable = root.join("ffprobe");
        for (pin, destination, expected) in [
            (&settings.ffmpeg, &native.ffmpeg.executable, &tools[0]),
            (&settings.ffprobe, &native.ffprobe.executable, &tools[1]),
        ] {
            copy_selected(&operation,
                &pin.executable,
                destination,
                expected,
                crate::video_assembly::MAXIMUM_TOOL_BYTES,
                &token,
            )?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(destination, std::fs::Permissions::from_mode(0o700))
                    .map_err(|_| invalid("cannot make caption tool executable"))?;
            }
        }
        let mut snapshots = vec![
            root.join("source.mp4"),
            root.join("captions.srt"),
            root.join("font.ttf"),
        ];
        if let Some(binding) = &operation.creator_text {
            crate::creator_watermark::text::materialize(&binding.creator, &root, &token, settings.minimum_free_bytes)?;
            snapshots.push(root.join(crate::creator_watermark::text::FONT_FILENAME));
        }
        if let Some(binding) = &operation.creator_image {
            crate::creator_watermark::image::asset::materialize(&binding.logo, &root, &token, settings.minimum_free_bytes)?;
            snapshots.push(root.join(crate::creator_watermark::image::asset::IMAGE_FILENAME));
            image::decoded_image(&operation, &native, &root, &token)?;
        }
        for i in 0..3 {
            copy_selected(&operation, sources[i], &snapshots[i], &expected[i], bounds[i], &token)?;
        }
        let candidate = root.join("captioned.mp4");
        let report = if work == CaptionWork::Preview {
            let frames = crate::video_assembly::media::captions::preview(
                &operation,
                &native,
                &snapshots[0],
                media,
                &root,
                &token,
            )?;
            local::bytes(&CaptionPreviewReport {
                schema: branded::preview_schema(&operation).into(),
                operation: operation.clone(),
                provider_lock_sha256: invocation.provider_lock_sha256.clone(),
                context_sha256: operation.context()?,
                subject_sha256: canonical_sha256(&frames)?,
                frames,
                review_scope: PREVIEW_SCOPE.into(),
                native_qualified: false,
                creative_approval: "not_performed".into(),
            })?
        } else {
            let (observed, metadata) = if operation.is_archival_master_profile() {
                let (media, metadata) = crate::video_assembly::media::captions::deliver_master(
                    &operation, &native, &snapshots[0], &snapshots[1], &candidate, &root, &token,
                )?;
                (media, Some(metadata))
            } else {
                (crate::video_assembly::media::captions::deliver(
                    &operation, &native, &snapshots[0], &snapshots[1], &candidate, &root, &token,
                )?, None)
            };
            copy_selected(&operation,
                &candidate,
                media,
                &(observed.output_sha256.clone(), observed.output_byte_count),
                settings.maximum_output_bytes,
                &token,
            )?;
            let delivery = CaptionDeliveryReport {
                schema: branded::delivery_schema(&operation).into(),
                operation: operation.clone(),
                provider_lock_sha256: invocation.provider_lock_sha256.clone(),
                media: observed,
                review_scope: DELIVERY_SCOPE.into(),
                lyrics_video_audio_binding:
                    "operator_declared; not established_by_PCM_to_compressed_audio_analysis".into(),
                native_qualified: false,
                creative_approval: "not_performed".into(),
                publication_authority: "none".into(),
            };
            match metadata {
                Some(metadata) => local::bytes(&MasterCaptionDeliveryReport { schema: branded::wrapper_schema(&operation).into(), delivery, metadata })?,
                None => local::bytes(&delivery)?,
            }
        };
        for i in 0..sources.len() {
            if identity(sources[i], bounds[i])? != expected[i]
                || identity(&snapshots[i], bounds[i])? != expected[i]
            {
                return Err(invalid(
                    "caption input or private snapshot changed during rendering",
                ));
            }
        }
        branded::recheck(&operation, &token)?;
        image::recheck(&operation, &token)?;
        if let Some(binding) = &operation.creator_image {
            crate::creator_watermark::image::asset::verify_materialized(&binding.logo, &root, &token)?;
        }
        if let Some(binding) = &operation.creator_text {
            crate::creator_watermark::text::verify_materialized(&binding.creator, &root, &token)?;
        }
        if crate::video_assembly::observe_components(settings)? != tools
            || crate::video_assembly::observe_components(&native)? != tools
        {
            return Err(invalid("caption tool bytes changed during rendering"));
        }
        if operation.is_archival_master_profile() {
            crate::cache_v3::storage_guard::StorageGuard::new(parent, settings.minimum_free_bytes)?.check()?;
        }
        local::write(evidence, &report)?;
        if operation.is_archival_master_profile() {
            crate::cache_v3::storage_guard::StorageGuard::new(parent, settings.minimum_free_bytes)?.check()?;
        }
        local::sync(parent)?;
        Ok(())
    })();
    match result {
        Ok(()) => Ok(()),
        Err(error) => {
            if let Some(private) = private { let _retained = private.keep(); }
            Err(error)
        }
    }
}
