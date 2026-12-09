use super::*;
use crate::cache_v3::ExclusiveWriter;
use crate::destination::local;
use crate::final_video::{FinalVideoArtifact, FinalVideoHandoff};
use crate::frame_io::ensure_canonical_directory;
use crate::PipelineV3RunProgress;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedVariant {
    root: PathBuf,
    id: String,
    role: VariantRole,
    binding: String,
    parent: String,
    artifact: FinalVideoArtifact,
    completion: FinalVideoHandoff,
    child: PathBuf,
    native_plan_sha256: String,
    parent_run_directory: PathBuf,
}
impl AcceptedVariant {
    pub fn variant_id(&self) -> &str { &self.id }
    pub fn role(&self) -> VariantRole { self.role }
    pub fn binding_sha256(&self) -> &str { &self.binding }
    pub fn parent_binding_sha256(&self) -> &str { &self.parent }
    pub fn artifact(&self) -> &FinalVideoArtifact { &self.artifact }
    pub fn completion(&self) -> &FinalVideoHandoff { &self.completion }
    pub fn child_run_directory(&self) -> &Path { &self.child }
    pub fn child_plan_sha256(&self) -> &str { &self.native_plan_sha256 }
    pub fn parent_run_directory(&self) -> &Path { &self.parent_run_directory }
    pub fn recheck(&self, token: &CancellationToken) -> Result<()> {
        if accepted(&self.root, &self.id, token)? != *self {
            return Err(invalid("accepted finishing selection changed during use"));
        }
        Ok(())
    }
}
fn exact_plan(root: &Path, selected: &VariantPlan) -> Result<()> {
    let retained = crate::music_video_recipe::workspace::retained_plan(root)?;
    if retained != selected.native_plan { return Err(invalid("finishing child differs from its frozen native plan")); }
    Ok(())
}
fn completion(root: &Path, selected: &VariantPlan, token: &CancellationToken) -> Result<(FinalVideoHandoff, FinalVideoArtifact)> {
    stopped(token)?;
    exact_plan(root, selected)?;
    let before = crate::status_v3(root)?;
    let artifact_id = match &selected.owner {
        OwnerRequest::CleanDelivery { request } => {
            let report = crate::destination::video::observe(root, token)?;
            if report.operation.intent.payload.request != *request {
                return Err(invalid("accepted clean child is not this exact requested master/profile derivative"));
            }
            "destination_video"
        }
        OwnerRequest::CreatorImage { request } => {
            let report=creator_watermark::image::observe(root,token)?;
            if report.operation.intent.payload.request!=*request {return Err(invalid("accepted image child is not this exact pinned PNG clean-master derivative"));}
            "watermarked_delivery"
        }
        OwnerRequest::CreatorText { request } => {
            let report = creator_watermark::observe(root, token)?;
            if report.operation.intent.payload.request != *request {
                return Err(invalid("accepted text child is not this exact requested clean-master derivative"));
            }
            "watermarked_delivery"
        }
        OwnerRequest::Share { request } => {
            let report = share::observe(root, token)?;
            if report.operation.intent.payload.request != *request {
                return Err(invalid("accepted share child is not this exact requested clean-master derivative"));
            }
            "share_video"
        }
        OwnerRequest::Caption { request } => {
            let report = crate::subtitle_delivery::observe_delivery(root, token)?;
            if report.metadata().is_none() { return Err(invalid("finishing caption child requires explicit metadata-bearing master profile")); }
            let operation = &report.delivery().operation;
            if operation.request != request.request
                || operation.preview.as_ref().map(|value| &value.run_directory) != Some(&request.preview_run_directory)
                || operation.declaration.as_ref() != Some(&request.declaration)
            {
                return Err(invalid("accepted caption child is not this exact master/SRT/font/style/preview/review selection"));
            }
            "captioned_delivery"
        }
    };
    let handoff = crate::final_video::observe(root)?;
    let matches = handoff.artifacts.iter().filter(|a| a.artifact_id == artifact_id).collect::<Vec<_>>();
    if matches.len() != 1 || before != crate::status_v3(root)? {
        return Err(invalid("accepted finishing child changed or has ambiguous output"));
    }
    let artifact = matches[0].clone();
    Ok((handoff, artifact))
}
fn state_path(root: &Path, selected: &VariantPlan) -> PathBuf {
    root.join("states").join(format!("{}.json", selected.selection.id))
}
fn empty(root: &Path, plan: &Plan, selected: &VariantPlan) -> VariantStatus {
    VariantStatus {
        id:selected.selection.id.clone(), role:selected.selection.role, required:selected.selection.required,
        binding_sha256:selected.binding_sha256.clone(), state:VariantState::Pending,
        child_run_directory:storage::child(root, selected), output_path:storage::output(plan, selected),
        artifact_sha256:None, artifact_bytes:None, failure_category:None,
    }
}
fn observe_variant(root: &Path, plan: &Plan, selected: &VariantPlan, token: &CancellationToken) -> Result<VariantStatus> {
    let mut result = empty(root, plan, selected);
    let generation = storage::generation(root, selected);
    if !storage::exists(&generation)? { return Ok(result); }
    storage::check_generation(root, selected)?;
    if !storage::exists(&result.child_run_directory)? {
        if storage::exists(&state_path(root, selected))? {
            let prior: VariantStatus = local::read(&state_path(root, selected))?;
            if prior.binding_sha256 == selected.binding_sha256 && prior.state == VariantState::Failed {
                result.state = VariantState::Failed;
                result.failure_category = prior.failure_category;
            }
        }
        return Ok(result);
    }
    exact_plan(&result.child_run_directory, selected)?;
    let native = crate::status_v3(&result.child_run_directory)?;
    if native.payload.state == crate::PipelineV3RunState::Complete {
        let (_, artifact) = completion(&result.child_run_directory, selected, token)?;
        if let Some(mapped) = storage::check_export(root, plan, selected, &artifact)? {
            result.state = VariantState::Accepted;
            result.artifact_sha256 = Some(mapped.sha256);
            result.artifact_bytes = Some(mapped.byte_count);
        }
    } else if native.payload.state == crate::PipelineV3RunState::Running {
        result.state = VariantState::Running;
    } else {
        result.state = VariantState::Failed;
        result.failure_category = Some("execution".into());
    }
    Ok(result)
}
fn observe_plan(root: &Path, plan: &Plan, token: &CancellationToken) -> Result<Status> {
    let before = current_plan(&plan.payload.request, token)?;
    if before != *plan { return Err(invalid("active finishing source/tool/font/configuration changed; explicit new revision is required")); }
    let mut variants = Vec::new();
    for selected in &plan.payload.variants {
        stopped(token)?;
        let result = match observe_variant(root, plan, selected, token) {
            Ok(value) => value,
            Err(error) => {
                stopped(token)?;
                let mut value = empty(root, plan, selected);
                value.state = VariantState::Failed;
                value.failure_category = Some(format!("{:?}", error.category()).to_ascii_lowercase());
                value
            }
        };
        variants.push(result);
    }
    if current_plan(&plan.payload.request, token)? != before {
        return Err(invalid("finishing parent or selected assets changed during status observation"));
    }
    Ok(Status {
        schema:captions::status_schema(&plan.payload.request).into(), coordination_sha256:plan.coordination_sha256.clone(),
        parent_binding_sha256:plan.payload.parent_binding_sha256.clone(),
        required_ready:variants.iter().filter(|v| v.required).all(|v| v.state == VariantState::Accepted),
        all_selected_ready:variants.iter().all(|v| v.state == VariantState::Accepted),
        variants, clean_parent_role:if plan.payload.request.clean_delivery.is_some() {
            "retained_clean_archival_master; clean_delivery_is_independent_derivative"
        } else { "retained_clean_archival_master; not_a_new_clean_encode" }.into(),
        creative_approval:"not_recorded_by_fixed_automated_profile".into(), publication_authority:"none".into(),
    })
}
/// Read-only actual observations; persisted phase labels never grant acceptance.
pub fn status(root: &Path, token: &CancellationToken) -> Result<Status> {
    stopped(token)?;
    let plan = storage::active(root)?;
    let result = observe_plan(root, &plan, token)?;
    if storage::active(root)? != plan { return Err(invalid("active coordination changed during status")); }
    Ok(result)
}
/// Opaque, current accepted selection for downstream packaging.
pub fn accepted(root: &Path, id: &str, token: &CancellationToken) -> Result<AcceptedVariant> {
    stopped(token)?;
    let plan = storage::active(root)?;
    if current_plan(&plan.payload.request, token)? != plan {
        return Err(invalid("accepted selection requires current source/assets/tools and exact active plan"));
    }
    let selected = plan.payload.variants.iter().find(|v| v.selection.id == id)
        .ok_or_else(|| invalid("variant ID is not explicitly selected in the active plan"))?;
    storage::check_generation(root, selected)?;
    let child = storage::child(root, selected);
    let (completion, artifact) = completion(&child, selected, token)?;
    let mapped = storage::check_export(root, &plan, selected, &artifact)?
        .ok_or_else(|| invalid("accepted native child has no completed verified mapped copy"))?;
    if current_plan(&plan.payload.request, token)? != plan || storage::active(root)? != plan {
        return Err(invalid("finishing authority changed while selecting accepted media"));
    }
    Ok(AcceptedVariant {
        root:root.to_path_buf(), id:id.into(), role:selected.selection.role, binding:selected.binding_sha256.clone(),
        parent:plan.payload.parent_binding_sha256.clone(), artifact:mapped, completion, child,
        native_plan_sha256:selected.native_plan.plan_sha256.clone(),
        parent_run_directory:plan.payload.request.project.video_run_directory.clone(),
    })
}
fn publish_state(root: &Path, selected: &VariantPlan, state: &VariantStatus) -> Result<()> {
    storage::replace(&root.join("states"), &format!("{}.json", selected.selection.id), state)
}
fn execute<F: FnMut(&PipelineV3RunProgress)>(root: &Path, plan: &Plan, token: &CancellationToken, mut progress: F) -> Result<Status> {
    let mut required_failed = false;
    for selected in &plan.payload.variants {
        stopped(token)?;
        if current_plan(&plan.payload.request, token)? != *plan {
            return Err(invalid("current source/assets/tools changed before a finishing child"));
        }
        storage::prepare_generation(root, selected)?;
        let mut observed = observe_variant(root, plan, selected, token)?;
        if observed.state == VariantState::Accepted { continue; }
        observed.state = VariantState::Running;
        observed.failure_category = None;
        publish_state(root, selected, &observed)?;
        let child = storage::child(root, selected);
        let attempt = (|| -> Result<()> {
            let exists = storage::exists(&child)?;
            if exists { exact_plan(&child, selected)?; }
            match &selected.owner {
                OwnerRequest::CleanDelivery { request } => {
                    if exists { crate::destination::video::resume(request.clone(), &child, token, &mut progress)?; }
                    else { crate::destination::video::run_at(request.clone(), &child, &selected.native_plan, token, &mut progress)?; }
                }
                OwnerRequest::CreatorImage { request } => {
                    if exists {creator_watermark::image::resume(request.clone(),&child,token,&mut progress)?;}
                    else {creator_watermark::image::run_at(request.clone(),&child,&selected.native_plan,token,&mut progress)?;}
                }
                OwnerRequest::CreatorText { request } => {
                    if exists { creator_watermark::resume(request.clone(), &child, token, &mut progress)?; }
                    else { creator_watermark::run_at(request.clone(), &child, &selected.native_plan, token, &mut progress)?; }
                }
                OwnerRequest::Share { request } => {
                    if exists { share::resume(request.clone(), &child, token, &mut progress)?; }
                    else { share::run_at(request.clone(), &child, &selected.native_plan, token, &mut progress)?; }
                }
                OwnerRequest::Caption { request } => {
                    if exists { crate::subtitle_delivery::delivery_resume(request.native(), &child, token, &mut progress)?; }
                    else { crate::subtitle_delivery::delivery_run_at(request.native(), &child, &selected.native_plan, token, &mut progress)?; }
                }
            }
            let _child_writer = ExclusiveWriter::acquire(&child, "writer.lock")?;
            let (_, artifact) = completion(&child, selected, token)?;
            storage::export(root, plan, selected, &artifact, token)?;
            // Reobserve owner acceptance after copying; source and output bytes both remain pinned.
            let _ = completion(&child, selected, token)?;
            Ok(())
        })();
        match attempt {
            Ok(()) => {
                observed = observe_variant(root, plan, selected, token)?;
                if observed.state != VariantState::Accepted { return Err(invalid("finishing export did not acquire actual current acceptance")); }
            }
            Err(error) => {
                observed.state = VariantState::Failed;
                observed.failure_category = Some(format!("{:?}", error.category()).to_ascii_lowercase());
                required_failed |= selected.selection.required;
                publish_state(root, selected, &observed)?;
                stopped(token)?;
            }
        }
        publish_state(root, selected, &observed)?;
    }
    let result = observe_plan(root, plan, token)?;
    if required_failed || !result.required_ready {
        return Err(crate::Error::new(crate::ErrorCategory::Execution,
            "required finishing variants are incomplete; retained coordinator status identifies the exact children"));
    }
    Ok(result)
}
/// Initialize one exact fresh coordination root. Existing outputs refuse.
pub fn run<F: FnMut(&PipelineV3RunProgress)>(request: Request, root: &Path,
    token: &CancellationToken, progress: F) -> Result<Status> {
    let plan = super::plan(&request, token)?;
    storage::disjoint(root, &request)?;
    storage::create(root, &plan)?;
    let _writer = ExclusiveWriter::acquire(root, "writer.lock")?;
    execute(root, &plan, token, progress)
}
/// Explicitly select a current revision. Native children are reused only by exact binding.
pub fn resume<F: FnMut(&PipelineV3RunProgress)>(request: Request, root: &Path,
    token: &CancellationToken, progress: F) -> Result<Status> {
    ensure_canonical_directory(root)?;
    let _writer = ExclusiveWriter::acquire(root, "writer.lock")?;
    let old = storage::active(root)?;
    let selected = current_plan(&request, token)?;
    storage::verify(root, &selected)?;
    // An occupied new mapping must belong to this exact previous accepted selection.
    for next in &selected.payload.variants {
        if storage::exists(&storage::output(&selected, next))? {
            let previous = old.payload.variants.iter().find(|v|
                v.binding_sha256 == next.binding_sha256 && v.selection == next.selection)
                .ok_or_else(|| invalid("changed finish needs a fresh output mapping; old published bytes are retained"))?;
            let (_, artifact) = completion(&storage::child(root, previous), previous, token)?;
            if storage::check_export(root, &old, previous, &artifact)?.is_none() {
                // A matching pending publication is recovered only inside export().
                storage::check_pending(root, &old, previous, &artifact)?;
            }
        }
    }
    storage::save_plan(root, &selected)?;
    execute(root, &selected, token, progress)
}
