use super::*;
use crate::destination::cancelled;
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
    let value = json!({"schema":"aniflow.pipeline/v3","name":"creator-text-watermark","inputs":[{"id":"source_video","artifact_type":"video/mp4","artifact_role":"temporal_source","stream_role":"video"},{"id":"creator_font","artifact_type":"application/octet-stream","artifact_role":"intermediate","stream_role":"attachment"}],
        "stages":[{"id":"creator_text","depends_on":[],"capability":{"id":CAPABILITY_ID,"version_requirement":"=1.0.0"},"provider":{"primary":{"registration_id":"creator_text"},"fallbacks":[]},"inputs":[{"port":"source","artifacts":["source_video"]},{"port":"font","artifacts":["creator_font"]}],
            "outputs":[{"port":"media","artifacts":[{"id":"watermarked_delivery","relative_path":"artifacts/watermark/delivery.mp4","kind":"file"}]},{"port":"evidence","artifacts":[{"id":"watermark_evidence","relative_path":"artifacts/watermark/private.json","kind":"file"}]}],
            "validations":[{"id":"watermark_temporal","artifact":"watermarked_delivery","contract":crate::validation::TEMPORAL_MEDIA_VALIDATION_CONTRACT_V1,
                "validator":{"capability":{"id":crate::validation::native::NATIVE_VALIDATION_CAPABILITY_ID,"version_requirement":"=1.0.0"},"provider":{"primary":{"registration_id":"creator_validator"},"fallbacks":[]}},
                "temporal":{"source_artifact":"source_video","source_selection":selection,"artifact_selection":selection,"allow_authored_subtitles":false}},
                {"id":"watermark_integrity","artifact":"watermarked_delivery","contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1},{"id":"watermark_evidence_integrity","artifact":"watermark_evidence","contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1}]}],
        "outputs":[{"id":"watermarked_delivery","artifact":"watermarked_delivery","required_validations":["watermark_temporal","watermark_integrity"]},{"id":"watermark_evidence","artifact":"watermark_evidence","required_validations":["watermark_evidence_integrity"]}]});
    let pipeline = crate::PipelineV3Configuration::from_yaml_slice(&canonical_json_bytes(&value)?)
        .map_err(|e| invalid(&e.message))?;
    let mut registry = crate::ProviderRegistry::new();
    registry.register(crate::ProviderRegistration::new(
        "creator_text",
        operation.manifest()?,
        operation.configuration()?,
        request.provider_executable.clone(),
        "aniflow-creator-text-v1",
        crate::video_assembly::component_inventory(tools),
    )?)?;
    registry.register(crate::validation::native::registration(
        "creator_validator",
        request.provider_executable.clone(),
        crate::video_assembly::native_validation_settings(&validator_tools(&operation)),
        "video/mp4",
        "video/mp4",
    )?)?;
    let bindings = vec![
        crate::PipelineInputBinding::new("source_video", &operation.intent.payload.artifact.locator),
        crate::PipelineInputBinding::new("creator_font", &operation.intent.payload.text.payload.settings.font.file),
    ];
    let plan = crate::resolve_pipeline_v3(
        &pipeline,
        &bindings,
        &registry,
        &crate::audio_inspection::context(),
    )
    .map_err(|e| invalid(&e.message))?;
    let source_input = plan.payload.inputs.iter().find(|i| i.id == "source_video");
    let font_input = plan.payload.inputs.iter().find(|i| i.id == "creator_font");
    if plan.payload.inputs.len() != 2
        || source_input.is_none_or(|i| i.content_sha256 != operation.intent.payload.artifact.sha256
            || i.byte_count != operation.intent.payload.artifact.byte_count)
        || font_input.is_none_or(|i| i.content_sha256 != operation.intent.payload.text.payload.settings.font.sha256
            || i.byte_count != operation.intent.payload.text.font_byte_count())
    {
        return Err(invalid(
            "accepted creator text source changed during planning",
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
    tools.maximum_source_bytes = op.intent.payload.artifact.byte_count;
    tools.maximum_output_bytes = op.output_limit();
    tools
}
fn disjoint(root: &Path, request: &Request) -> Result<()> {
    for input in [
        &request.source_run_directory,
        &request.configuration.tools.ffmpeg.executable,
        &request.configuration.tools.ffprobe.executable,
        &request.configuration.text.font.file,
        &request.provider_executable,
    ] {
        if root.starts_with(input) || input.starts_with(root) {
            return Err(invalid(
                "creator text output overlaps its source evidence or tools",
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
pub(crate) fn run_at<F: FnMut(&PipelineV3RunProgress)>(
    request: Request,
    root: &Path,
    expected: &PipelineV3Plan,
    token: &CancellationToken,
    progress: F,
) -> Result<PipelineV3RunOutcome> {
    let parent = crate::run_v3::exact_run_parent(root)?;
    disjoint(root, &request)?;
    let p = prepare(&request, token)?;
    if p.plan != *expected {
        return Err(invalid(
            "creator text child intent changed before initialization",
        ));
    }
    crate::video_assembly::require_storage(
        &parent,
        p.operation.working_bytes()?,
        request.configuration.tools.minimum_free_bytes,
    )?;
    crate::video_assembly::require_validator_storage(&validator_tools(&p.operation))?;
    let limits = bounds(&p.operation);
    let result = crate::run_v3::run_v3_at_with_progress_and_cancellation(
        crate::PipelineV3RunRequest::new(p.plan, p.bindings, p.registry)
            .with_output_directory(parent)
            .with_execution_limits(limits),
        root,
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
    let p = prepare(&request, token)?;
    let workspace = crate::PipelineV3Workspace::open_read_only(root)?;
    let v: serde_json::Value = read_document(&workspace.plan())?;
    if PipelineV3Plan::from_json_slice(&canonical_json_bytes(&v)?)
        .map_err(|e| invalid(&e.message))?
        != p.plan
    {
        return Err(invalid(
            "creator text source/profile/geometry/metadata/tools changed; no stale resume",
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
    if plan.payload.pipeline_name != "creator-text-watermark"
        || plan.payload.stages.len() != 1
        || plan.payload.outputs.len() != 2
        || plan.payload.stages[0].provider_lock.payload.provider.id != PROVIDER_ID
        || before.payload.plan_sha256 != plan.plan_sha256
        || before.payload.state != crate::PipelineV3RunState::Complete
        || before.payload.delivery.is_none()
    {
        return Err(invalid(
            "creator text observation requires exact current native completion",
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
            return Err(invalid("creator text output missing or ambiguous"));
        }
        Ok(values[0])
    };
    let media = select("watermarked_delivery")?;
    let evidence = select("watermark_evidence")?;
    let locate = |a: &crate::ArtifactEvidence| -> Result<PathBuf> {
        let path = root.join(
            a.relative_path
                .as_deref()
                .ok_or_else(|| invalid("creator text output locator missing"))?,
        );
        if !path.starts_with(root)
            || identity(&path, REPORT_BYTES.max(a.byte_count))? != (a.sha256.clone(), a.byte_count)
        {
            return Err(invalid("accepted creator text output changed"));
        }
        Ok(path)
    };
    let media_path = locate(media)?;
    let report_path = locate(evidence)?;
    let report: Report = read_document(&report_path)?;
    report.operation.validate()?;
    let expected = prepare(&report.operation.intent.payload.request, token)?;
    if expected.plan != plan || expected.operation != report.operation {
        return Err(invalid("creator native plan differs from its current accepted source/font/provider closure"));
    }
    let stage = &plan.payload.stages[0];
    if report.schema != "aniflow.creator-text-report/v1"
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
        || report.media.source.source_sha256 != report.operation.intent.payload.artifact.sha256
        || report.media.source.source_size_bytes
            != report.operation.intent.payload.artifact.byte_count
        || report.media.candidate.source_sha256 != media.sha256
        || report.media.candidate.source_size_bytes != media.byte_count
        || report.media.geometry != report.operation.intent.payload.geometry
        || report.media.metadata.source_sha256 != report.media.source.source_sha256
        || report.media.metadata.candidate_sha256 != media.sha256
        || report.media.metadata.public_summary.status
            != crate::delivery_metadata::MetadataInspectionStatus::CleanWithinScope
        || report.media.playback.audio != report.operation.intent.payload.artifact.audio
        || report.media.playback.video_codec != "h264"
        || report.media.playback.pixel_format != "yuv420p"
        || report.media.playback.color_primaries != "bt709"
        || report.media.playback.color_transfer != "bt709"
        || report.media.playback.color_matrix != "bt709"
        || report.media.playback.color_range != "tv"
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
                .ok_or_else(|| invalid("accepted creator text metadata policy missing"))?
        || report.filter_sha256 != report.operation.intent.payload.text.filter_sha256()
        || report.clean_parent_role != "retained_clean_archival_master; not_a_new_clean_encode"
        || report.output_role != "watermarked_delivery"
        || report.glyph_mapping_scope != "consistent_selected_cmap4_or12_mapping_and_global_metric_allowance_only; not_shaping_or_visual_approval"
        || report.creative_review != "awaiting; actual full candidate appearance remains separately reviewed"
        || report.publication_authority != "none"
    {
        return Err(invalid(
            "creator text report differs from current native identities/profile/acceptance",
        ));
    }
    let checkpoint_ref = before
        .payload
        .stages
        .iter()
        .find(|s| s.stage_id == "creator_text")
        .and_then(|s| s.checkpoint.as_ref())
        .ok_or_else(|| invalid("creator text native checkpoint missing"))?;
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
            "creator text lacks exact accepted native temporal/report gates",
        ));
    }
    crate::delivery_metadata::mp4::agrees(&report.media.container, &report.media.metadata.after)?;
    recheck(&report.operation.intent, token)?;
    crate::temporal::validate_reconstruction(&report.media.source, &report.media.candidate, false)
        .map_err(|_| invalid("accepted creator text report clock changed"))?;
    if crate::status_v3(root)? != before
        || identity(&report_path, REPORT_BYTES)? != (evidence.sha256.clone(), evidence.byte_count)
    {
        return Err(invalid(
            "creator text native authority changed during observation",
        ));
    }
    Ok((plan, before, report, media_path))
}
pub fn observe(root: &Path, token: &CancellationToken) -> Result<Report> {
    Ok(accepted(root, token)?.2)
}


/// Current accepted branded candidate, with its original clean parent retained.
pub fn completion(root: &Path, token: &CancellationToken) -> Result<FinalVideoHandoff> {
    cancelled(token)?;
    crate::final_video::observe_creator_text(root)
}
