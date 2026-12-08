//! Owner-only, finite re-observation of currently accepted checkpoints.
//! Never enumerates abandoned candidates or acquires a writer/cache session.
use super::*;
use crate::read_only_budget::Budget;

pub(crate) struct ReuseObservation {
    pub(crate) accepted: BTreeMap<String, Vec<ArtifactEvidence>>,
    pub(crate) plan_sha256: String,
    pub(crate) manifest_sha256: String,
    pub(crate) checked_stages: u64,
    pub(crate) uncredited_stages: u64,
}

fn binding_observations(
    plan: &PipelineV3Plan,
    bindings: &[PipelineInputBinding],
    budget: &Budget<'_>,
) -> Result<BTreeMap<String, BoundInput>> {
    if bindings.len() != plan.payload.inputs.len() {
        return Err(Error::new(ErrorCategory::State, "current input binding set differs from retained plan"));
    }
    let mut result = BTreeMap::new();
    for expected in &plan.payload.inputs {
        budget.check()?;
        // Both existing Upscayl planning profiles bind each PNG as a file.
        // No generic directory input or caller-supplied observation is admitted.
        if expected.kind != PipelineInputKind::File {
            return Err(Error::new(ErrorCategory::Configuration, "remaining storage credit supports explicit file input bindings only"));
        }
        let binding = bindings.iter().find(|binding| binding.artifact_id == expected.id)
            .ok_or_else(|| Error::new(ErrorCategory::State, "required current input binding is absent"))?;
        if result.contains_key(&expected.id) {
            return Err(Error::new(ErrorCategory::State, "duplicate current input binding"));
        }
        let observed = crate::provider_runtime::observe_existing_artifact_budgeted(
            &binding.path, ArtifactKind::File, budget.token(), budget);
        budget.check()?;
        let observed = observed.map_err(|_| Error::new(ErrorCategory::State, "current source input is unavailable or unstable"))?;
        if observed.sha256 != expected.content_sha256 || observed.byte_count != expected.byte_count
            || observed.file_count != expected.file_count || observed.kind != artifact_kind(expected.kind)
        {
            return Err(Error::new(ErrorCategory::State, "current source input differs from retained plan"));
        }
        let path = fs::canonicalize(&binding.path)
            .map_err(|_| Error::new(ErrorCategory::State, "current source input binding is unavailable"))?;
        result.insert(expected.id.clone(), BoundInput { identity: expected.clone(), path });
    }
    Ok(result)
}
fn absent_writer(workspace: &PipelineV3Workspace) -> Result<()> {
    match fs::symlink_metadata(workspace.root().join("writer.lock")) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        _ => Err(Error::new(ErrorCategory::State, "remaining storage observation requires no active or unreconciled run writer")),
    }
}
fn current_checkpoint(
    workspace: &PipelineV3Workspace, reference: &StageCheckpointReference, budget: &Budget<'_>,
) -> Result<StageCheckpoint> {
    reference.validate()?;
    validate_existing_confined_parent(workspace.root(), &workspace.root().join(&reference.relative_path))?;
    crate::state_v3::load_stage_checkpoint_controlled(workspace, reference, Some(budget))
}

/// No acceptance, execution, repair or persistence takes place here. Every
/// candidate is passed to the existing layered-acceptance assessor.
pub(crate) fn observe_reusable(
    run: &Path,
    expected_plan: &PipelineV3Plan,
    bindings: &[PipelineInputBinding],
    bounds: ProviderExecutionBounds,
    budget: &Budget<'_>,
) -> Result<ReuseObservation> {
    budget.check()?;
    let root_metadata = fs::symlink_metadata(run)
        .map_err(|_| Error::new(ErrorCategory::State, "existing run is unavailable"))?;
    if root_metadata.file_type().is_symlink() || !root_metadata.is_dir() {
        return Err(Error::new(ErrorCategory::State, "existing run must be a real directory"));
    }
    let canonical_root = fs::canonicalize(run)
        .map_err(|_| Error::new(ErrorCategory::State, "existing run cannot be resolved"))?;
    let workspace = PipelineV3Workspace::open_read_only(canonical_root)?;
    absent_writer(&workspace)?;
    let plan = load_workspace_plan_controlled(&workspace, Some(budget))?;
    if plan != *expected_plan {
        return Err(Error::new(ErrorCategory::State, "current source, model, provider or settings differ from retained plan"));
    }
    validate_execution_subset(&plan)?;
    validate_resume_subset(&plan)?;
    validate_provider_lock_evidence_controlled(&workspace, &plan, Some(budget))?;
    let manifest = crate::state_v3::load_latest_run_manifest_controlled(&workspace, budget)?;
    validate_manifest_authority(&workspace, &plan, &manifest)?;
    let inputs = binding_observations(&plan, bindings, budget)?;
    let mut artifacts = initial_runtime_artifacts(&inputs);
    let mut checkpoints = BTreeMap::new();
    let mut references = BTreeMap::new();
    let mut accepted = BTreeMap::new();
    let mut uncredited_stages = 0;
    for stage in &plan.payload.stages {
        budget.entry()?;
        let record = manifest.payload.stages.iter().find(|record| record.stage_id == stage.id)
            .ok_or_else(|| Error::new(ErrorCategory::State, "retained manifest stage set differs"))?;
        let eligible = record.state == PipelineV3StageState::Complete && !record.rerun_required
            && stage.depends_on.iter().all(|id| checkpoints.contains_key(id));
        let Some(reference) = record.checkpoint.as_ref().filter(|reference| eligible
            && !record.excluded_checkpoints.contains(&reference.checkpoint_sha256)) else {
            uncredited_stages += 1;
            continue;
        };
        let candidate = current_checkpoint(&workspace, reference, budget);
        budget.check()?;
        let Ok(candidate) = candidate else { uncredited_stages += 1; continue; };
        let assessed = assess_checkpoint_candidate_controlled(
            &workspace, &plan, stage, &artifacts, &checkpoints, bounds,
            candidate, reference.clone(), Some(budget));
        budget.check()?;
        let Ok(Ok(reusable)) = assessed else { uncredited_stages += 1; continue; };
        accepted.insert(stage.id.clone(), reusable.checkpoint.payload.outputs.clone());
        references.insert(stage.id.clone(), reusable.reference.clone());
        checkpoints.insert(stage.id.clone(), reusable.checkpoint);
        for (id, artifact) in reusable.outputs { artifacts.insert(id, artifact); }
    }
    // Revalidate accepted evidence and all source bindings after traversal.
    // These remain volatile observations, not an atomic snapshot or attestation.
    binding_observations(&plan, bindings, budget)?;
    for stage in &plan.payload.stages {
        let Some(checkpoint) = checkpoints.get(&stage.id) else { continue; };
        let reference = references.get(&stage.id)
            .ok_or_else(|| Error::new(ErrorCategory::Internal, "accepted reference set inconsistent"))?;
        if current_checkpoint(&workspace, reference, budget)? != *checkpoint {
            return Err(Error::new(ErrorCategory::State, "accepted checkpoint changed during observation"));
        }
        let result = assess_checkpoint_candidate_controlled(
            &workspace, &plan, stage, &artifacts, &checkpoints, bounds,
            checkpoint.clone(), reference.clone(), Some(budget));
        budget.check()?;
        if !matches!(result, Ok(Ok(_))) {
            return Err(Error::new(ErrorCategory::State, "accepted artifacts or retained validation changed during observation"));
        }
    }
    binding_observations(&plan, bindings, budget)?;
    validate_provider_lock_evidence_controlled(&workspace, &plan, Some(budget))?;
    if load_workspace_plan_controlled(&workspace, Some(budget))? != plan
        || crate::state_v3::load_latest_run_manifest_controlled(&workspace, budget)? != manifest
    {
        return Err(Error::new(ErrorCategory::State, "run authority changed during observation"));
    }
    absent_writer(&workspace)?;
    let final_metadata = fs::symlink_metadata(run)
        .map_err(|_| Error::new(ErrorCategory::State, "existing run binding changed"))?;
    if !crate::read_only_budget::same_metadata(&root_metadata, &final_metadata)
        || final_metadata.file_type().is_symlink()
    {
        return Err(Error::new(ErrorCategory::State, "existing run binding changed during observation"));
    }
    budget.check()?;
    Ok(ReuseObservation { accepted, plan_sha256: plan.plan_sha256,
        manifest_sha256: manifest.manifest_sha256,
        checked_stages: plan.payload.stages.len() as u64, uncredited_stages })
}
