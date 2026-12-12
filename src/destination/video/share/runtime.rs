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
    pub operation: ShareOperation,
}
pub(crate) fn prepare(request: &ShareRequest, token: &CancellationToken) -> Result<Prepared> {
    let selected = intent(request, token)?;
    let operation = ShareOperation {
        schema: captioned::operation_schema(request).into(),
        intent: selected,
    };
    operation.validate()?;
    operation.working_bytes()?;
    let tools = &request.configuration.tools;
    crate::video_assembly::observe_components(tools)?;
    let selection = operation.selection();
    let mut value = json!({"schema":"aniflow.pipeline/v3","name":"complete-size-bounded-share-video","inputs":[{"id":"source_video","artifact_type":"video/mp4","artifact_role":"temporal_source","stream_role":"video"}],
        "stages":[{"id":"share_export","depends_on":[],"capability":{"id":CAPABILITY_ID,"version_requirement":"=1.0.0"},"provider":{"primary":{"registration_id":"share_export"},"fallbacks":[]},"inputs":[{"port":"source","artifacts":["source_video"]}],
            "outputs":[{"port":"media","artifacts":[{"id":"share_video","relative_path":format!("artifacts/share/{}",request.output_name),"kind":"file"}]},{"port":"evidence","artifacts":[{"id":"share_evidence","relative_path":"artifacts/share/private.json","kind":"file"}]}],
            "validations":[{"id":"share_temporal","artifact":"share_video","contract":crate::validation::TEMPORAL_MEDIA_VALIDATION_CONTRACT_V1,
                "validator":{"capability":{"id":crate::validation::native::NATIVE_VALIDATION_CAPABILITY_ID,"version_requirement":"=1.0.0"},"provider":{"primary":{"registration_id":"share_validator"},"fallbacks":[]}},
                "temporal":{"source_artifact":"source_video","source_selection":selection,"artifact_selection":selection,"allow_authored_subtitles":false}},
                {"id":"share_integrity","artifact":"share_video","contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1},{"id":"share_evidence_integrity","artifact":"share_evidence","contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1}]}],
        "outputs":[{"id":"share_video","artifact":"share_video","required_validations":["share_temporal","share_integrity"]},{"id":"share_evidence","artifact":"share_evidence","required_validations":["share_evidence_integrity"]}]});
    for input in captioned::inputs(&operation) {
        value["inputs"].as_array_mut().ok_or_else(||invalid("share inputs missing"))?.push(json!({
            "id":input.id,"artifact_type":input.media,"artifact_role":input.role,"stream_role":input.stream}));
        value["stages"][0]["inputs"].as_array_mut().ok_or_else(||invalid("share stage inputs missing"))?.push(json!({
            "port":input.port,"artifacts":[input.id]}));
    }
    let pipeline = crate::PipelineV3Configuration::from_yaml_slice(&canonical_json_bytes(&value)?)
        .map_err(|e| invalid(&e.message))?;
    let mut registry = crate::ProviderRegistry::new();
    registry.register(crate::ProviderRegistration::new(
        "share_export",
        operation.manifest()?,
        operation.configuration()?,
        request.provider_executable.clone(),
        "aniflow-share-video-v1",
        crate::video_assembly::component_inventory(tools),
    )?)?;
    registry.register(crate::validation::native::registration(
        "share_validator",
        request.provider_executable.clone(),
        crate::video_assembly::native_validation_settings(&validator_tools(&operation)),
        "video/mp4",
        "video/mp4",
    )?)?;
    let mut bindings = vec![crate::PipelineInputBinding::new(
        "source_video",
        &operation.intent.payload.artifact.locator,
    )];
    for input in captioned::inputs(&operation) { bindings.push(crate::PipelineInputBinding::new(input.id,input.path)); }
    let plan = crate::resolve_pipeline_v3(
        &pipeline,
        &bindings,
        &registry,
        &crate::audio_inspection::context(),
    )
    .map_err(|e| invalid(&e.message))?;
    captioned::check_inputs(&plan,&operation)?;
    let source_inputs:Vec<_>=plan.payload.inputs.iter().filter(|input|input.id=="source_video").collect();
    if source_inputs.len()!=1
        || source_inputs[0].content_sha256 != operation.intent.payload.artifact.sha256
        || source_inputs[0].byte_count != operation.intent.payload.artifact.byte_count
    {
        return Err(invalid(
            "accepted destination source changed during planning",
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
fn bounds(op: &ShareOperation) -> crate::ProviderExecutionLimits {
    crate::ProviderExecutionLimits {
        timeout: std::time::Duration::from_millis(op.intent.payload.request.configuration.policy.overall_timeout_milliseconds),
        termination_grace_period: std::time::Duration::from_millis(2_000),
        maximum_stdout_bytes: 1_048_576,
        maximum_stderr_bytes: 1_048_576,
        maximum_artifact_files: 2,
        maximum_artifact_bytes: op.output_limit() + REPORT_BYTES,
    }
}
fn validator_tools(op: &ShareOperation) -> crate::video_assembly::AssemblyConfiguration {
    let mut tools = op.intent.payload.request.configuration.tools.clone();
    tools.maximum_source_bytes = op.intent.payload.artifact.byte_count;
    tools.maximum_output_bytes = op.output_limit();
    tools
}
fn disjoint(root: &Path, request: &ShareRequest) -> Result<()> {
    for input in [
        &request.source_run_directory,
        &request.configuration.tools.ffmpeg.executable,
        &request.configuration.tools.ffprobe.executable,
        &request.provider_executable,
    ] {
        if root.starts_with(input) || input.starts_with(root) {
            return Err(invalid(
                "destination output overlaps its source evidence or tools",
            ));
        }
    }
    for input in captioned::protected(request) {
        if root.starts_with(input)||input.starts_with(root){return Err(invalid("share run overlaps selected lyrics, font or current preview"));}
    }
    Ok(())
}
pub fn plan(request: &ShareRequest, token: &CancellationToken) -> Result<PipelineV3Plan> {
    Ok(prepare(request, token)?.plan)
}
pub fn run<F: FnMut(&PipelineV3RunProgress)>(
    request: ShareRequest,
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
    request: ShareRequest,
    root: &Path,
    expected: &PipelineV3Plan,
    token: &CancellationToken,
    progress: F,
) -> Result<PipelineV3RunOutcome> {
    let parent = crate::run_v3::exact_run_parent(root)?;
    disjoint(root, &request)?;
    let p = prepare(&request, token)?;
    if p.plan != *expected { return Err(invalid("share child intent changed before initialization")); }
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
    request: ShareRequest,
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
            "share accepted source, policy, clock, filters, metadata or tools changed; no stale resume",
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
    ShareReport,
    PathBuf,
)> {
    cancelled(token)?;
    ensure_canonical_directory(root)?;
    let workspace = crate::PipelineV3Workspace::open_read_only(root)?;
    let v: serde_json::Value = read_document(&workspace.plan())?;
    let plan = PipelineV3Plan::from_json_slice(&canonical_json_bytes(&v)?)
        .map_err(|e| invalid(&e.message))?;
    let before = crate::status_v3(root)?;
    if plan.payload.pipeline_name != "complete-size-bounded-share-video"
        || plan.payload.stages.len() != 1
        || plan.payload.outputs.len() != 2
        || plan.payload.stages[0].provider_lock.payload.provider.id != PROVIDER_ID
        || before.payload.plan_sha256 != plan.plan_sha256
        || before.payload.state != crate::PipelineV3RunState::Complete
        || before.payload.delivery.is_none()
    {
        return Err(invalid(
            "destination observation requires exact current native completion",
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
            return Err(invalid("destination output missing or ambiguous"));
        }
        Ok(values[0])
    };
    let media = select("share_video")?;
    let evidence = select("share_evidence")?;
    let locate = |a: &crate::ArtifactEvidence| -> Result<PathBuf> {
        let path = root.join(
            a.relative_path
                .as_deref()
                .ok_or_else(|| invalid("destination output locator missing"))?,
        );
        if !path.starts_with(root)
            || identity(&path, REPORT_BYTES.max(a.byte_count))? != (a.sha256.clone(), a.byte_count)
        {
            return Err(invalid("accepted destination output changed"));
        }
        Ok(path)
    };
    let media_path = locate(media)?;
    let report_path = locate(evidence)?;
    let report: ShareReport = captioned::read_report(&report_path)?;
    report.operation.validate()?;
    report.validate_attempts()?;
    let stage = &plan.payload.stages[0];
    captioned::check_inputs(&plan,&report.operation)?;
    if report.schema != captioned::report_schema(&report.operation.intent.payload.request)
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
                .ok_or_else(|| invalid("accepted destination metadata policy missing"))?
        || report.quality_approval
            != "not_performed; sharing quality requires final creative review"
        || report.publication_authority != "none"
    {
        return Err(invalid(
            "destination report differs from current native identities/profile/acceptance",
        ));
    }
    let checkpoint_ref = before
        .payload
        .stages
        .iter()
        .find(|s| s.stage_id == "share_export")
        .and_then(|s| s.checkpoint.as_ref())
        .ok_or_else(|| invalid("destination native checkpoint missing"))?;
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
            "destination lacks exact accepted native temporal/report gates",
        ));
    }
    crate::delivery_metadata::mp4::agrees(&report.media.container, &report.media.metadata.after)?;
    recheck(&report.operation.intent, token)?;
    crate::temporal::validate_reconstruction(&report.media.source, &report.media.candidate, false)
        .map_err(|_| invalid("accepted destination report clock changed"))?;
    if crate::status_v3(root)? != before
        || identity(&report_path, REPORT_BYTES)? != (evidence.sha256.clone(), evidence.byte_count)
    {
        return Err(invalid(
            "destination native authority changed during observation",
        ));
    }
    Ok((plan, before, report, media_path))
}
pub fn observe(root: &Path, token: &CancellationToken) -> Result<ShareReport> {
    Ok(accepted(root, token)?.2)
}

#[derive(Debug,Clone,PartialEq,Eq,serde::Serialize)]
pub struct ShareStatus {
    pub schema:String,
    pub run:crate::PipelineV3RunManifest,
    pub accepted:Option<ShareReport>,
    pub publication_authority:String,
}
pub fn status(root:&Path,token:&CancellationToken)->Result<ShareStatus> {
    crate::destination::cancelled(token)?;
    let run=crate::status_v3(root)?;
    let accepted=if run.payload.state==crate::PipelineV3RunState::Complete {Some(observe(root,token)?)}else{None};
    if crate::status_v3(root)?!=run {return Err(invalid("share run changed during status observation"));}
    let workspace=crate::PipelineV3Workspace::open_read_only(root)?;
    let value:serde_json::Value=read_document(&workspace.plan())?;
    let plan=PipelineV3Plan::from_json_slice(&canonical_json_bytes(&value)?).map_err(|e|invalid(&e.message))?;
    if plan.plan_sha256!=run.payload.plan_sha256{return Err(invalid("share status plan changed"));}
    let new=plan.payload.stages.first().is_some_and(|stage|stage.provider_lock.payload.configuration_schema.id==OPERATION_SCHEMA_V2);
    if crate::status_v3(root)?!=run{return Err(invalid("share status authority changed"));}
    let png=plan.payload.stages.first().is_some_and(|stage|stage.provider_lock.payload.configuration_schema.id==OPERATION_SCHEMA_V3);
    let composed=plan.payload.stages.first().is_some_and(|stage|stage.provider_lock.payload.configuration_schema.id==OPERATION_SCHEMA_V4);
    Ok(ShareStatus{schema:if composed {STATUS_SCHEMA_V4}else if png {STATUS_SCHEMA_V3}else if new {STATUS_SCHEMA_V2}else{"aniflow.share-video-status/v1"}.into(),run,accepted,publication_authority:"none".into()})
}
