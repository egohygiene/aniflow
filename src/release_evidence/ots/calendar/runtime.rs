use super::*;
use crate::frame_io::{ensure_canonical_directory, identity};
use crate::{PipelineV3Plan, PipelineV3RunOutcome, PipelineV3RunProgress};
use serde_json::json;

struct Prepared { plan: PipelineV3Plan, registry: crate::ProviderRegistry, bindings: Vec<crate::PipelineInputBinding>, intent: Intent }
fn context() -> crate::PipelinePlanningContext {
    let mut context = crate::audio_inspection::context();
    // Explicit request permission/capability selection, not a connectivity probe.
    context.offline = false;
    context.host.network_available = true;
    context.allowed_side_effects.push(crate::SideEffect::Network);
    context
}
fn prepare(request: &Request, token: &CancellationToken) -> Result<Prepared> {
    let (value, subject, previous) = intent::selected(request, token)?;
    let mut inputs = vec![json!({"id":"proof_subject","artifact_type":"application/octet-stream","artifact_role":"intermediate","stream_role":"attachment"})];
    let mut ports = vec![json!({"port":"subject","artifacts":["proof_subject"]})];
    let mut bindings = vec![crate::PipelineInputBinding::new("proof_subject", subject)];
    if let Some(previous) = previous {
        inputs.push(json!({"id":"previous_proof","artifact_type":"application/vnd.opentimestamps.ots","artifact_role":"intermediate","stream_role":"attachment"}));
        ports.push(json!({"port":"previous","artifacts":["previous_proof"]}));
        bindings.push(crate::PipelineInputBinding::new("previous_proof", previous));
    }
    let spec = json!({"schema":"aniflow.pipeline/v3","name":"ots-selected-calendar","inputs":inputs,
        "stages":[{"id":"ots_calendar","depends_on":[],"capability":{"id":CAPABILITY_ID,"version_requirement":"=1.0.0"},
            "provider":{"primary":{"registration_id":"ots_calendar"},"fallbacks":[]},"inputs":ports,
            "outputs":[{"port":"subject","artifacts":[{"id":"calendar_subject","relative_path":"artifacts/ots/subject.bin","kind":"file"}]},
                {"port":"proof","artifacts":[{"id":"calendar_proof","relative_path":"artifacts/ots/proof.ots","kind":"file"}]},
                {"port":"evidence","artifacts":[{"id":"calendar_report","relative_path":"artifacts/ots/report.json","kind":"file"}]}],
            "validations":[{"id":"ots_subject_integrity","artifact":"calendar_subject","contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1},
                {"id":"ots_proof_integrity","artifact":"calendar_proof","contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1},
                {"id":"ots_report_integrity","artifact":"calendar_report","contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1}]}],
        "outputs":[{"id":"calendar_subject","artifact":"calendar_subject","required_validations":["ots_subject_integrity"]},
            {"id":"calendar_proof","artifact":"calendar_proof","required_validations":["ots_proof_integrity"]},
            {"id":"calendar_report","artifact":"calendar_report","required_validations":["ots_report_integrity"]}]});
    let pipeline = crate::PipelineV3Configuration::from_yaml_slice(&canonical_json_bytes(&spec)?).map_err(|e| invalid(&e.message))?;
    let mut registry = crate::ProviderRegistry::new();
    registry.register(crate::ProviderRegistration::new("ots_calendar", value.manifest()?, value.configuration()?,
        request.provider_executable.clone(), "aniflow-ots-calendar-v1", value.components())?)?;
    let plan = crate::resolve_pipeline_v3(&pipeline, &bindings, &registry, &context()).map_err(|e| invalid(&e.message))?;
    let selected = plan.payload.inputs.iter().find(|i| i.id == "proof_subject")
        .ok_or_else(|| invalid("planned calendar subject missing"))?;
    if selected.content_sha256 != value.subject_sha256 || selected.byte_count != value.subject_bytes
        || plan.payload.inputs.len() != bindings.len()
        || value.previous_receipt.as_ref().is_some_and(|r| !plan.payload.inputs.iter().any(|i|
            i.id == "previous_proof" && i.content_sha256 == r.proof_sha256 && i.byte_count == r.proof_bytes))
    { return Err(invalid("calendar input bytes changed during planning")); }
    recheck(&value, token)?;
    Ok(Prepared { plan, registry, bindings, intent: value })
}
fn bounds(value: &Intent) -> crate::ProviderExecutionLimits {
    crate::ProviderExecutionLimits {
        timeout: std::time::Duration::from_millis(value.request.timeout_milliseconds.saturating_add(120_000)),
        termination_grace_period: std::time::Duration::from_millis(2_000),
        maximum_stdout_bytes: 1_048_576, maximum_stderr_bytes: 1_048_576,
        maximum_artifact_files: 3, maximum_artifact_bytes: value.subject_bytes + MAX_PROOF + MAX_REPORT,
    }
}
fn disjoint(root: &Path, value: &Request) -> Result<()> {
    let source = match &value.source {
        Source::Stamp { bundle_directory, .. } => bundle_directory,
        Source::Upgrade { retained_directory, .. } => retained_directory,
    };
    for input in [source.as_path(), value.client.executable.as_path(), value.provider_executable.as_path()] {
        if root.starts_with(input) || input.starts_with(root) { return Err(invalid("calendar run overlaps source or selected executable")); }
    }
    Ok(())
}
pub fn plan(request: &Request, token: &CancellationToken) -> Result<PipelineV3Plan> {
    Ok(prepare(request, token)?.plan)
}
/// One explicitly authorized bounded attempt; never an automatic wait/retry.
pub fn run<F: FnMut(&PipelineV3RunProgress)>(request: Request, parent: &Path, token: &CancellationToken, progress: F) -> Result<PipelineV3RunOutcome> {
    ensure_canonical_directory(parent)?;
    disjoint(parent, &request)?;
    let p = prepare(&request, token)?;
    crate::video_assembly::require_storage(parent, p.intent.working_bytes()?, request.minimum_free_bytes)?;
    let limits = bounds(&p.intent);
    let outcome = crate::run_v3_with_progress_and_cancellation(
        crate::PipelineV3RunRequest::new(p.plan, p.bindings, p.registry).with_output_directory(parent).with_execution_limits(limits),
        token, progress)?;
    recheck(&p.intent, token)?;
    Ok(outcome)
}
/// Explicit resume keeps the exact selected intent and existing v3 attempt rules.
pub fn resume<F: FnMut(&PipelineV3RunProgress)>(request: Request, root: &Path, token: &CancellationToken, progress: F) -> Result<PipelineV3RunOutcome> {
    ensure_canonical_directory(root)?;
    disjoint(root, &request)?;
    let p = prepare(&request, token)?;
    let workspace = crate::PipelineV3Workspace::open_read_only(root)?;
    let stored: serde_json::Value = local::read(&workspace.plan())?;
    if PipelineV3Plan::from_json_slice(&canonical_json_bytes(&stored)?).map_err(|e| invalid(&e.message))? != p.plan {
        return Err(invalid("calendar source/pair/tool/calendars/bounds changed; no stale resume"));
    }
    crate::video_assembly::require_storage(root, p.intent.working_bytes()?, request.minimum_free_bytes)?;
    let limits = bounds(&p.intent);
    let outcome = crate::resume_v3_with_progress_and_cancellation(
        crate::PipelineV3ResumeRequest::new(root, p.bindings, p.registry).with_execution_limits(limits), token, progress)?;
    recheck(&p.intent, token)?;
    Ok(outcome)
}
/// Current native candidate integrity, never trusted timestamp/chain validation.
pub fn observe(root: &Path, token: &CancellationToken) -> Result<Report> {
    cancelled(token)?;
    ensure_canonical_directory(root)?;
    let workspace = crate::PipelineV3Workspace::open_read_only(root)?;
    let stored: serde_json::Value = local::read(&workspace.plan())?;
    let plan = PipelineV3Plan::from_json_slice(&canonical_json_bytes(&stored)?).map_err(|e| invalid(&e.message))?;
    let before = crate::status_v3(root)?;
    if plan.payload.pipeline_name != "ots-selected-calendar" || plan.payload.stages.len() != 1 || plan.payload.outputs.len() != 3
        || before.payload.state != crate::PipelineV3RunState::Complete || before.payload.plan_sha256 != plan.plan_sha256
        || before.payload.delivery.is_none() || plan.payload.stages[0].provider_lock.payload.provider.id != PROVIDER_ID
    { return Err(invalid("calendar observation requires exact current v3 completion")); }
    let locate = |id: &str, maximum: u64| -> Result<(PathBuf, crate::ArtifactEvidence)> {
        let found = before.payload.outputs.iter().filter(|a| a.id == id).collect::<Vec<_>>();
        if found.len() != 1 { return Err(invalid("calendar completed output missing or ambiguous")); }
        let value = found[0];
        let path = root.join(value.relative_path.as_deref().ok_or_else(|| invalid("calendar output locator missing"))?);
        if !path.starts_with(root) || identity(&path, maximum)? != (value.sha256.clone(), value.byte_count) {
            return Err(invalid("calendar completed output changed"));
        }
        Ok((path, value.clone()))
    };
    let (subject_path, subject) = locate("calendar_subject", MAX_SUBJECT)?;
    let (proof_path, proof) = locate("calendar_proof", MAX_PROOF)?;
    let (report_path, evidence) = locate("calendar_report", MAX_REPORT)?;
    let report: Report = local::read(&report_path)?;
    let prepared = prepare(&report.intent.request, token)?;
    let stage = &plan.payload.stages[0];
    let (inspection, state) = intent::candidate(&report.intent, &intent::proof_bytes(&proof_path, token)?, report.client_exit_code, token)?;
    if prepared.plan != plan || prepared.intent != report.intent || report.schema != REPORT_SCHEMA
        || report.provider_lock_sha256 != stage.provider_lock.lock_sha256
        || report.subject_sha256 != subject.sha256 || report.subject_bytes != subject.byte_count
        || report.subject_sha256 != report.intent.subject_sha256 || report.subject_bytes != report.intent.subject_bytes
        || report.proof_sha256 != proof.sha256 || report.proof_bytes != proof.byte_count
        || report.inspection != inspection || report.candidate_state != state
        || !digest(&report.stdout_sha256) || !digest(&report.stderr_sha256)
        || report.stdout_bytes > 1_048_576 || report.stderr_bytes > 1_048_576
        || report.timestamp_state != "not_verified" || report.ownership != "not_established"
        || report.client_qualification != "selected_executable_pin_only; declared_v0.8.0_source_profile; transitive_runtime_dependencies_and_native_behavior_not_qualified"
    { return Err(invalid("calendar report differs from exact current intent/bytes/profile")); }
    let checkpoint_ref = before.payload.stages.iter().find(|s| s.stage_id == "ots_calendar")
        .and_then(|s| s.checkpoint.as_ref()).ok_or_else(|| invalid("calendar native checkpoint missing"))?;
    let checkpoint = crate::load_stage_checkpoint(&workspace, checkpoint_ref)?;
    if checkpoint.payload.plan_sha256 != plan.plan_sha256 || checkpoint.payload.provider_lock_sha256 != stage.provider_lock.lock_sha256
        || [&subject, &proof, &evidence].into_iter().any(|a| !checkpoint.payload.validations.iter().any(|v|
            v.artifact_id == a.id && v.artifact_sha256 == a.sha256 && v.accepted
                && v.contract == crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1))
    { return Err(invalid("calendar candidate lacks its exact native integrity gates")); }
    recheck(&report.intent, token)?;
    if crate::status_v3(root)? != before || identity(&subject_path, MAX_SUBJECT)? != (subject.sha256, subject.byte_count)
        || identity(&proof_path, MAX_PROOF)? != (proof.sha256, proof.byte_count)
        || identity(&report_path, MAX_REPORT)? != (evidence.sha256, evidence.byte_count)
    { return Err(invalid("calendar current authority changed during observation")); }
    Ok(report)
}
