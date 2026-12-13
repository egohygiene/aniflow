use super::*;
use crate::frame_io::{ensure_canonical_directory, identity};
use crate::{CancellationToken, PipelineV3Plan, PipelineV3RunOutcome, PipelineV3RunProgress};
use serde_json::json;
use std::path::{Path, PathBuf};
pub(crate) struct Prepared {
    pub plan: PipelineV3Plan,
    pub registry: crate::ProviderRegistry,
    pub bindings: Vec<crate::PipelineInputBinding>,
    pub operation: Operation,
}
pub(crate) fn prepare(request: &Request, token: &CancellationToken) -> Result<Prepared> {
    let selected = intent(request, token)?;
    let operation = Operation {
        schema: OPERATION_SCHEMA.into(),
        intent: selected,
    };
    operation.validate()?;
    operation.working_bytes()?;
    let tools = &request.configuration.tools;
    crate::video_assembly::observe_components(tools)?;
    let selection = operation.selection();
    let value = json!({"schema":"aniflow.pipeline/v3","name":"source-video-import","inputs":[{"id":"source_video","artifact_type":"video/mp4","artifact_role":"temporal_source","stream_role":"video"}],
        "stages":[{"id":"source_video_import","depends_on":[],"capability":{"id":CAPABILITY_ID,"version_requirement":"=1.0.0"},"provider":{"primary":{"registration_id":"source_video_import"},"fallbacks":[]},"inputs":[{"port":"source","artifacts":["source_video"]}],
            "outputs":[{"port":"media","artifacts":[{"id":"imported_archival_master","relative_path":"artifacts/source-video-import/master.mp4","kind":"file"}]},{"port":"evidence","artifacts":[{"id":"source_video_import_evidence","relative_path":"artifacts/source-video-import/private.json","kind":"file"}]}],
            "validations":[{"id":"source_video_import_temporal","artifact":"imported_archival_master","contract":crate::validation::TEMPORAL_MEDIA_VALIDATION_CONTRACT_V1,
                "validator":{"capability":{"id":crate::validation::native::NATIVE_VALIDATION_CAPABILITY_ID,"version_requirement":"=1.0.0"},"provider":{"primary":{"registration_id":"import_validator"},"fallbacks":[]}},
                "temporal":{"source_artifact":"source_video","source_selection":selection,"artifact_selection":selection,"allow_authored_subtitles":false}},
                {"id":"source_video_import_integrity","artifact":"imported_archival_master","contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1},{"id":"source_video_import_evidence_integrity","artifact":"source_video_import_evidence","contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1}]}],
        "outputs":[{"id":"imported_archival_master","artifact":"imported_archival_master","required_validations":["source_video_import_temporal","source_video_import_integrity"]},{"id":"source_video_import_evidence","artifact":"source_video_import_evidence","required_validations":["source_video_import_evidence_integrity"]}]});
    let pipeline = crate::PipelineV3Configuration::from_yaml_slice(&canonical_json_bytes(&value)?)
        .map_err(|e| invalid(&e.message))?;
    let mut registry = crate::ProviderRegistry::new();
    registry.register(crate::ProviderRegistration::new(
        "source_video_import",
        operation.manifest()?,
        operation.configuration()?,
        request.provider_executable.clone(),
        "aniflow-source-video-import-v1",
        crate::video_assembly::component_inventory(tools),
    )?)?;
    registry.register(crate::validation::native::registration(
        "import_validator",
        request.provider_executable.clone(),
        crate::video_assembly::native_validation_settings(&validator_tools(&operation)),
        "video/mp4",
        "video/mp4",
    )?)?;
    let bindings = vec![
        crate::PipelineInputBinding::new("source_video", &operation.intent.payload.request.source_video),
    ];
    let plan = crate::resolve_pipeline_v3(
        &pipeline,
        &bindings,
        &registry,
        &crate::audio_inspection::context(),
    )
    .map_err(|e| invalid(&e.message))?;
    let source_input = plan.payload.inputs.iter().find(|i| i.id == "source_video");
    if plan.payload.inputs.len() != 1
        || source_input.is_none_or(|i| i.content_sha256 != operation.intent.payload.source_sha256
            || i.byte_count != operation.intent.payload.source_bytes)
    {
        return Err(invalid(
            "accepted source-video import source changed during planning",
        ));
    }
    recheck(&operation.intent, token)?;
    Ok(Prepared {
        plan,
        registry,
        bindings,
        operation,
    })
}
fn bounds(op: &Operation) -> crate::ProviderExecutionLimits {
    crate::ProviderExecutionLimits {
        timeout: std::time::Duration::from_millis(
            op.intent
                .payload
                .request
                .configuration
                .tools
                .timeout_milliseconds
                .saturating_add(120_000),
        ),
        termination_grace_period: std::time::Duration::from_millis(2_000),
        maximum_stdout_bytes: 1_048_576,
        maximum_stderr_bytes: 1_048_576,
        maximum_artifact_files: 2,
        maximum_artifact_bytes: op.output_limit() + REPORT_BYTES,
    }
}
fn validator_tools(op: &Operation) -> crate::video_assembly::AssemblyConfiguration {
    let mut tools = op.intent.payload.request.configuration.tools.clone();
    tools.maximum_source_bytes = op.intent.payload.source_bytes;
    tools.maximum_output_bytes = op.output_limit();
    tools
}
fn disjoint(root: &Path, request: &Request) -> Result<()> {
    for input in [
        &request.source_video,
        &request.configuration.tools.ffmpeg.executable,
        &request.configuration.tools.ffprobe.executable,
        &request.provider_executable,
    ] {
        if root.starts_with(input) || input.starts_with(root) {
            return Err(invalid(
                "source-video import output overlaps its source evidence or tools",
            ));
        }
    }
    Ok(())
}
pub fn plan(request: &Request, token: &CancellationToken) -> Result<PipelineV3Plan> {
    Ok(prepare(request, token)?.plan)
}
pub fn run<F: FnMut(&PipelineV3RunProgress)>(
    request: Request,
    parent: &Path,
    token: &CancellationToken,
    progress: F,
) -> Result<PipelineV3RunOutcome> {
    ensure_canonical_directory(parent)?;
    disjoint(parent, &request)?;
    let p = prepare(&request, token)?;
    crate::video_assembly::require_storage(
        parent,
        p.operation.working_bytes()?,
        request.configuration.tools.minimum_free_bytes,
    )?;
    crate::video_assembly::require_validator_storage(&validator_tools(&p.operation))?;
    let limits = bounds(&p.operation);
    let result = crate::run_v3_with_progress_and_cancellation(
        crate::PipelineV3RunRequest::new(p.plan, p.bindings, p.registry)
            .with_output_directory(parent)
            .with_execution_limits(limits),
        token,
        progress,
    )?;
    recheck(&p.operation.intent, token)?;
    Ok(result)
}
pub fn resume<F: FnMut(&PipelineV3RunProgress)>(
    request: Request,
    root: &Path,
    token: &CancellationToken,
    progress: F,
) -> Result<PipelineV3RunOutcome> {
    ensure_canonical_directory(root)?;
    disjoint(root, &request)?;
    let p = prepare(&request, token)?;
    let workspace = crate::PipelineV3Workspace::open_read_only(root)?;
    let v: serde_json::Value = read_document(&workspace.plan())?;
    if PipelineV3Plan::from_json_slice(&canonical_json_bytes(&v)?)
        .map_err(|e| invalid(&e.message))?
        != p.plan
    {
        return Err(invalid(
            "source-video import source/profile/geometry/metadata/tools changed; no stale resume",
        ));
    }
    crate::video_assembly::require_storage(
        root,
        p.operation.working_bytes()?,
        request.configuration.tools.minimum_free_bytes,
    )?;
    crate::video_assembly::require_validator_storage(&validator_tools(&p.operation))?;
    let limits = bounds(&p.operation);
    let result = crate::resume_v3_with_progress_and_cancellation(
        crate::PipelineV3ResumeRequest::new(root, p.bindings, p.registry)
            .with_execution_limits(limits),
        token,
        progress,
    )?;
    recheck(&p.operation.intent, token)?;
    Ok(result)
}
pub(crate) fn accepted(
    root: &Path,
    token: &CancellationToken,
) -> Result<(
    PipelineV3Plan,
    crate::PipelineV3RunManifest,
    Report,
    PathBuf,
)> {
    cancelled(token)?;
    ensure_canonical_directory(root)?;
    let workspace = crate::PipelineV3Workspace::open_read_only(root)?;
    let v: serde_json::Value = read_document(&workspace.plan())?;
    let plan = PipelineV3Plan::from_json_slice(&canonical_json_bytes(&v)?)
        .map_err(|e| invalid(&e.message))?;
    let before = crate::status_v3(root)?;
    if plan.payload.pipeline_name != "source-video-import"
        || plan.payload.stages.len() != 1
        || plan.payload.outputs.len() != 2
        || plan.payload.stages[0].provider_lock.payload.provider.id != PROVIDER_ID
        || before.payload.plan_sha256 != plan.plan_sha256
        || before.payload.state != crate::PipelineV3RunState::Complete
        || before.payload.delivery.is_none()
    {
        return Err(invalid(
            "source-video import observation requires exact current native completion",
        ));
    }
    let select = |id: &str| -> Result<&crate::ArtifactEvidence> {
        let values = before
            .payload
            .outputs
            .iter()
            .filter(|a| a.id == id)
            .collect::<Vec<_>>();
        if values.len() != 1 {
            return Err(invalid("source-video import output missing or ambiguous"));
        }
        Ok(values[0])
    };
    let media = select("imported_archival_master")?;
    let evidence = select("source_video_import_evidence")?;
    let locate = |a: &crate::ArtifactEvidence| -> Result<PathBuf> {
        let path = root.join(
            a.relative_path
                .as_deref()
                .ok_or_else(|| invalid("source-video import output locator missing"))?,
        );
        if !path.starts_with(root)
            || identity(&path, REPORT_BYTES.max(a.byte_count))? != (a.sha256.clone(), a.byte_count)
        {
            return Err(invalid("accepted source-video import output changed"));
        }
        Ok(path)
    };
    if media.relative_path.as_deref() != Some(OUTPUT_RELATIVE_PATH)
        || evidence.relative_path.as_deref() != Some("artifacts/source-video-import/private.json")
        || media.kind != crate::ArtifactKind::File || evidence.kind != crate::ArtifactKind::File
    { return Err(invalid("source-video import outputs differ from fixed owned paths")); }
    let media_path = locate(media)?;
    let report_path = locate(evidence)?;
    let report: Report = read_document(&report_path)?;
    report.operation.validate()?;
    let expected = prepare(&report.operation.intent.payload.request, token)?;
    if expected.plan != plan || expected.operation != report.operation {
        return Err(invalid("source-video import native plan differs from current source/profile/provider closure"));
    }
    let stage = &plan.payload.stages[0];
    if report.schema != REPORT_SCHEMA
        || report.provider_lock_sha256 != stage.provider_lock.lock_sha256
        || report
            .operation
            .configuration()?
            .effective_configuration_sha256
            != stage.provider_lock.payload.effective_configuration_sha256
        || report.output_sha256 != media.sha256
        || report.output_bytes != media.byte_count
        || report.output_bytes == 0
        || report.output_bytes > report.operation.output_limit()
        || !report.media.audio_packets_preserved
        || !report.media.complete_clock_preserved
        || !report.media.full_decode_observed
        || report.media.native_qualified
        || report.media.source.source_sha256 != report.operation.intent.payload.source_sha256
        || report.media.source.source_size_bytes
            != report.operation.intent.payload.source_bytes
        || report.media.candidate.source_sha256 != media.sha256
        || report.media.candidate.source_size_bytes != media.byte_count
        || crate::destination::video::resolve_geometry(report.media.geometry.width, report.media.geometry.height,
            &crate::destination::video::GeometryRule::ExactAspect { width:report.media.geometry.width,height:report.media.geometry.height },false)?
            != report.media.geometry
        || u64::from(report.media.geometry.width) * u64::from(report.media.geometry.height)
            > report.operation.intent.payload.request.configuration.tools.maximum_pixels
        || report.media.metadata.source_sha256 != report.media.source.source_sha256
        || report.media.metadata.candidate_sha256 != media.sha256
        || report.media.metadata.public_summary.status
            != crate::delivery_metadata::MetadataInspectionStatus::CleanWithinScope
        || report.media.playback.audio.is_some()
            != (report.operation.intent.payload.request.configuration.audio == AudioSelection::AacStream1)
        || report.media.playback.audio.as_ref().is_some_and(|a|a.codec != "aac" || a.profile != "LC"
            || a.sample_rate_hz != 48_000 || !matches!((a.channels,a.channel_layout.as_str()),(1,"mono")|(2,"stereo")))
        || report.media.playback.video_codec != "ffv1"
        || report.media.playback.pixel_format != "bgr0"
        || report.media.playback.color_primaries != "bt709"
        || report.media.playback.color_transfer != "bt709"
        || !matches!(report.media.playback.color_matrix.as_str(), "rgb" | "gbr")
        || report.media.playback.color_range != "pc"
        || !crate::final_video::square_pixels(&report.media.playback.sample_aspect_ratio)
        || report.media.playback.orientation_degrees != 0
        || !report.media.playback.faststart
        || report.media.metadata.effective_policy
            != report
                .operation
                .intent
                .payload
                .request
                .configuration
                .tools
                .delivery_metadata
                .clone()
                .ok_or_else(|| invalid("accepted source-video import metadata policy missing"))?
        || published_candidate(root, &report.output_artifact_id, &report.output_relative_path)? != media_path
        || report.conversion != CONVERSION || report.precision_scope != PRECISION_SCOPE
        || report.processing_history != "unattested_foreign_source; original_retained"
        || report.creative_review != "not_recorded; baked_source_marks_or_captions_remain"
        || report.publication_authority != "none"
    {
        return Err(invalid(
            "source-video import report differs from current native identities/profile/acceptance",
        ));
    }
    report.frames.validate(report.media.candidate.video_timeline()
        .map_err(|_|invalid("imported master timeline missing"))?.frames.len() as u64)?;
    let checkpoint_ref = before
        .payload
        .stages
        .iter()
        .find(|s| s.stage_id == "source_video_import")
        .and_then(|s| s.checkpoint.as_ref())
        .ok_or_else(|| invalid("source-video import native checkpoint missing"))?;
    let checkpoint = crate::load_stage_checkpoint(&workspace, checkpoint_ref)?;
    if checkpoint.payload.plan_sha256 != plan.plan_sha256
        || checkpoint.payload.provider_lock_sha256 != stage.provider_lock.lock_sha256
        || !checkpoint.payload.validations.iter().any(|v| {
            v.artifact_id == media.id
                && v.artifact_sha256 == media.sha256
                && v.accepted
                && v.contract == crate::validation::TEMPORAL_MEDIA_VALIDATION_CONTRACT_V1
        })
        || !checkpoint.payload.validations.iter().any(|v| {
            v.artifact_id == evidence.id
                && v.artifact_sha256 == evidence.sha256
                && v.accepted
                && v.contract == crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1
        })
    {
        return Err(invalid(
            "source-video import lacks exact accepted native temporal/report gates",
        ));
    }
    crate::delivery_metadata::mp4::agrees(&report.media.container, &report.media.metadata.after)?;
    recheck(&report.operation.intent, token)?;
    crate::temporal::validate_reconstruction(&report.media.source, &report.media.candidate, false)
        .map_err(|_| invalid("accepted source-video import report clock changed"))?;
    if crate::status_v3(root)? != before
        || identity(&report_path, REPORT_BYTES)? != (evidence.sha256.clone(), evidence.byte_count)
    {
        return Err(invalid(
            "source-video import native authority changed during observation",
        ));
    }
    Ok((plan, before, report, media_path))
}
pub(super) fn published_candidate(root: &Path, artifact_id: &str, relative_path: &str) -> Result<PathBuf> {
    if artifact_id != OUTPUT_ARTIFACT_ID || relative_path != OUTPUT_RELATIVE_PATH {
        return Err(invalid("source-video import report must bind its stable published artifact identity"));
    }
    Ok(root.join(OUTPUT_RELATIVE_PATH))
}
pub fn observe(root: &Path, token: &CancellationToken) -> Result<Observation> {
    let (_, native, report, candidate_path) = accepted(root, token)?;
    let evidence = native.payload.outputs.iter()
        .find(|entry| entry.id == "source_video_import_evidence")
        .ok_or_else(|| invalid("accepted source-video import report identity missing"))?;
    Ok(Observation {
        schema: OBSERVATION_SCHEMA.into(), run_directory: root.to_path_buf(),
        candidate_path, report_sha256: evidence.sha256.clone(),
        report_bytes: evidence.byte_count, report,
    })
}
