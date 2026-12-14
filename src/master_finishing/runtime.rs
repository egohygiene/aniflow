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
        schema: request.configuration.profile.versioned_schema(OPERATION_SCHEMA),
        intent: selected,
    };
    operation.validate()?;
    operation.working_bytes()?;
    let tools = &request.configuration.tools;
    crate::video_assembly::observe_components(tools)?;
    let selection = operation.selection();
    let value = json!({"schema":"aniflow.pipeline/v3","name":"master-finishing","inputs":[{"id":"source_video","artifact_type":"video/mp4","artifact_role":"temporal_source","stream_role":"video"}],
        "stages":[{"id":"master_finishing","depends_on":[],"capability":{"id":CAPABILITY_ID,"version_requirement":"=1.0.0"},"provider":{"primary":{"registration_id":"master_finishing"},"fallbacks":[]},"inputs":[{"port":"source","artifacts":["source_video"]}],
            "outputs":[{"port":"media","artifacts":[{"id":"restored_archival_candidate","relative_path":"artifacts/master-finishing/candidate.mp4","kind":"file"}]},{"port":"evidence","artifacts":[{"id":"master_finishing_evidence","relative_path":"artifacts/master-finishing/private.json","kind":"file"}]}],
            "validations":[{"id":"master_finishing_temporal","artifact":"restored_archival_candidate","contract":crate::validation::TEMPORAL_MEDIA_VALIDATION_CONTRACT_V1,
                "validator":{"capability":{"id":crate::validation::native::NATIVE_VALIDATION_CAPABILITY_ID,"version_requirement":"=1.0.0"},"provider":{"primary":{"registration_id":"master_validator"},"fallbacks":[]}},
                "temporal":{"source_artifact":"source_video","source_selection":selection,"artifact_selection":selection,"allow_authored_subtitles":false}},
                {"id":"master_finishing_integrity","artifact":"restored_archival_candidate","contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1},{"id":"master_finishing_evidence_integrity","artifact":"master_finishing_evidence","contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1}]}],
        "outputs":[{"id":"restored_archival_candidate","artifact":"restored_archival_candidate","required_validations":["master_finishing_temporal","master_finishing_integrity"]},{"id":"master_finishing_evidence","artifact":"master_finishing_evidence","required_validations":["master_finishing_evidence_integrity"]}]});
    let pipeline = crate::PipelineV3Configuration::from_yaml_slice(&canonical_json_bytes(&value)?)
        .map_err(|e| invalid(&e.message))?;
    let mut registry = crate::ProviderRegistry::new();
    registry.register(crate::ProviderRegistration::new(
        "master_finishing",
        operation.manifest()?,
        operation.configuration()?,
        request.provider_executable.clone(),
        "aniflow-master-finishing-v1",
        crate::video_assembly::component_inventory(tools),
    )?)?;
    registry.register(crate::validation::native::registration(
        "master_validator",
        request.provider_executable.clone(),
        crate::video_assembly::native_validation_settings(&validator_tools(&operation)),
        "video/mp4",
        "video/mp4",
    )?)?;
    let bindings = vec![
        crate::PipelineInputBinding::new("source_video", &operation.intent.payload.artifact.locator),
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
        || source_input.is_none_or(|i| i.content_sha256 != operation.intent.payload.artifact.sha256
            || i.byte_count != operation.intent.payload.artifact.byte_count)
    {
        return Err(invalid(
            "accepted master finishing source changed during planning",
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
        &request.provider_executable,
    ] {
        if root.starts_with(input) || input.starts_with(root) {
            return Err(invalid(
                "master finishing output overlaps its source evidence or tools",
            ));
        }
    }
    if let Some(lut)=&request.configuration.profile.lut3d {
        if root.starts_with(&lut.file)||lut.file.starts_with(root) {
            return Err(invalid("master finishing output overlaps the selected LUT"));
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
            "master finishing source/profile/geometry/metadata/tools changed; no stale resume",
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
    if plan.payload.pipeline_name != "master-finishing"
        || plan.payload.stages.len() != 1
        || plan.payload.outputs.len() != 2
        || plan.payload.stages[0].provider_lock.payload.provider.id != PROVIDER_ID
        || before.payload.plan_sha256 != plan.plan_sha256
        || before.payload.state != crate::PipelineV3RunState::Complete
        || before.payload.delivery.is_none()
    {
        return Err(invalid(
            "master finishing observation requires exact current native completion",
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
            return Err(invalid("master finishing output missing or ambiguous"));
        }
        Ok(values[0])
    };
    let media = select("restored_archival_candidate")?;
    let evidence = select("master_finishing_evidence")?;
    let locate = |a: &crate::ArtifactEvidence| -> Result<PathBuf> {
        let path = root.join(
            a.relative_path
                .as_deref()
                .ok_or_else(|| invalid("master finishing output locator missing"))?,
        );
        if !path.starts_with(root)
            || identity(&path, REPORT_BYTES.max(a.byte_count))? != (a.sha256.clone(), a.byte_count)
        {
            return Err(invalid("accepted master finishing output changed"));
        }
        Ok(path)
    };
    let media_path = locate(media)?;
    let report_path = locate(evidence)?;
    let report: Report = read_document(&report_path)?;
    report.operation.validate()?;
    match (&report.operation.intent.payload.request.configuration.profile.temporal,&report.temporal_evidence){
        (Some(_),Some(evidence))=>evidence.validate(&report.operation)?,
        (None,None)=>{},
        _=>return Err(invalid("accepted temporal report selection/evidence differs")),
    }
    let expected = prepare(&report.operation.intent.payload.request, token)?;
    if expected.plan != plan || expected.operation != report.operation {
        return Err(invalid("master finishing native plan differs from current source/profile/provider closure"));
    }
    let stage = &plan.payload.stages[0];
    if report.schema != report.operation.intent.payload.request.configuration.profile.versioned_schema(REPORT_SCHEMA)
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
                .ok_or_else(|| invalid("accepted master finishing metadata policy missing"))?
        || report.filter_sha256 != local::hash(report.operation.intent.payload.filter.as_bytes())
        || published_candidate(root, &report.output_artifact_id, &report.output_relative_path)? != media_path
        || report.precision_scope != report.operation.intent.payload.request.configuration.profile.precision_scope()
        || report.clean_parent_role != "retained_clean_archival_master; unchanged_bypass_control"
        || report.output_role != "restored_archival_candidate; not_approved_clean"
        || report.creative_review != "awaiting; actual full candidate restoration/color remains separately reviewed"
        || report.publication_authority != "none"
    {
        return Err(invalid(
            "master finishing report differs from current native identities/profile/acceptance",
        ));
    }
    let checkpoint_ref = before
        .payload
        .stages
        .iter()
        .find(|s| s.stage_id == "master_finishing")
        .and_then(|s| s.checkpoint.as_ref())
        .ok_or_else(|| invalid("master finishing native checkpoint missing"))?;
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
            "master finishing lacks exact accepted native temporal/report gates",
        ));
    }
    crate::delivery_metadata::mp4::agrees(&report.media.container, &report.media.metadata.after)?;
    recheck(&report.operation.intent, token)?;
    crate::temporal::validate_reconstruction(&report.media.source, &report.media.candidate, false)
        .map_err(|_| invalid("accepted master finishing report clock changed"))?;
    if crate::status_v3(root)? != before
        || identity(&report_path, REPORT_BYTES)? != (evidence.sha256.clone(), evidence.byte_count)
    {
        return Err(invalid(
            "master finishing native authority changed during observation",
        ));
    }
    Ok((plan, before, report, media_path))
}
pub(super) fn published_candidate(root: &Path, artifact_id: &str, relative_path: &str) -> Result<PathBuf> {
    if artifact_id != OUTPUT_ARTIFACT_ID || relative_path != OUTPUT_RELATIVE_PATH {
        return Err(invalid("master finishing report must bind its stable published artifact identity"));
    }
    Ok(root.join(OUTPUT_RELATIVE_PATH))
}
pub fn observe(root: &Path, token: &CancellationToken) -> Result<Observation> {
    let (_, native, report, candidate_path) = accepted(root, token)?;
    let evidence = native.payload.outputs.iter()
        .find(|entry| entry.id == "master_finishing_evidence")
        .ok_or_else(|| invalid("accepted master finishing report identity missing"))?;
    Ok(Observation {
        schema: report.operation.intent.payload.request.configuration.profile.versioned_schema(OBSERVATION_SCHEMA), run_directory: root.to_path_buf(),
        candidate_path, report_sha256: evidence.sha256.clone(),
        report_bytes: evidence.byte_count, report,
    })
}
