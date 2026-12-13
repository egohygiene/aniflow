//! Read-only remaining-work estimates from the existing runtime acceptance owner.
//! This module cannot authorize reuse or execution, acquire a component, create
//! a cache/session, publish acceptance, or mutate an existing run.
use super::{prepare, storage_preflight as declared, UpscaylRecoveryRequest};
use crate::provider::canonical_sha256;
use crate::read_only_budget::Budget;
use crate::{CancellationToken, Error, ErrorCategory, Result};
use serde::Serialize;
use std::path::Path;
pub use crate::read_only_budget::{Cost, Limits};

pub mod request;
mod cpu;
pub use cpu::observe as observe_cpu;
pub const CPU_REPORT_SCHEMA:&str="aniflow.cpu-storage-remaining-report/v1";
#[derive(Clone,Copy,PartialEq,Eq)]
enum Profile{Ncnn,Cpu}
pub const REPORT_SCHEMA: &str = "aniflow.upscayl-storage-remaining-report/v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VerifiedSummary {
    pub plan_sha256: String,
    pub manifest_sha256: String,
    pub current_configuration_sha256: String,
    pub checked_stages: u64,
    pub uncredited_stages: u64,
    pub verified_checkpoint_units: u64,
    pub verified_accepted_pngs: u64,
    /// Logical bytes of the single accepted unit output, excluding collector
    /// duplicates, reports, metadata, extracted inputs and delivery artifacts.
    pub verified_accepted_png_bytes: u64,
}
struct Unit { frames: u64, bytes: u64 }

/// Opaque, non-deserializable, single-use observation. Only observe() can create
/// one. Callers cannot replace owner observations with booleans, counts or hashes.
/// All facts are volatile; actual resume independently revalidates acceptance.
pub struct ValidatedCredit {
    profile:Profile,
    source: declared::Geometry,
    native_scale: u8,
    output_scale: u8,
    frames_per_checkpoint: u16,
    units: Vec<Unit>,
    summary: VerifiedSummary,
    limits: Limits,
    cost: Cost,
}

fn refusal(category: ErrorCategory, message: &'static str) -> Error { Error::new(category, message) }
fn add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or_else(|| refusal(ErrorCategory::Configuration, "remaining estimate byte sum overflow"))
}
fn mul(a: u64, b: u64) -> Result<u64> {
    a.checked_mul(b).ok_or_else(|| refusal(ErrorCategory::Configuration, "remaining estimate byte product overflow"))
}

/// Existing current-source/component planning hashes are read-only and retain
/// their existing configured caps. Limits/Cost cover the controlled checkpoint
/// byte/file/evidence observation only; elapsed time also includes preparation.
/// They do not meter legacy prepare() resolver I/O. Cooperative
/// cancellation checks surround preparation, which launches no tools or models.
pub fn observe(
    run: impl AsRef<Path>,
    current: &UpscaylRecoveryRequest,
    limits: Limits,
    cancellation: &CancellationToken,
) -> Result<ValidatedCredit> {
    observe_inner(run.as_ref(), current, limits, cancellation).map_err(|error| {
        let category = error.category();
        let message = if category == ErrorCategory::Execution {
            "remaining storage observation cancelled or exceeded its cooperative allowance"
        } else if category == ErrorCategory::Dependency {
            "current pinned prerequisite is unavailable or changed"
        } else if category == ErrorCategory::Configuration || category == ErrorCategory::Input {
            "remaining storage request or current configuration is unsupported"
        } else {
            "existing run, current source or retained acceptance is unavailable, changed or inconsistent"
        };
        refusal(category, message)
    })
}
fn observe_inner(
    run: &Path, current: &UpscaylRecoveryRequest, limits: Limits, cancellation: &CancellationToken,
) -> Result<ValidatedCredit> {
    limits.validate()?;
    let budget = Budget::new(limits, cancellation)?;
    let prepared = prepare(current, cancellation)?;
    budget.check()?;
    let source=current_geometry(&prepared.plan,&current.frame_index,&budget)?;
    let observed = crate::run_v3::observe_reusable(run, &prepared.plan, &prepared.bindings,
        current.execution_limits.into(), &budget)?;
    let (units,verified_accepted_pngs,verified_accepted_png_bytes)=current_units(&observed.accepted,
        prepared.frame_weights.iter().map(|(id,weight)|(id.as_str(),*weight)),Profile::Ncnn,&budget)?;
    if verified_accepted_pngs > source.frame_count {
        return Err(refusal(ErrorCategory::Internal, "verified frame set exceeds current source"));
    }
    // Rebuild current source/component/provider identity again before issuing a
    // token. This existing read-only preparation is not counted as checkpoint I/O.
    let final_prepared = prepare(current, cancellation)?;
    budget.check()?;
    if final_prepared.plan != prepared.plan || final_prepared.frame_weights != prepared.frame_weights {
        return Err(refusal(ErrorCategory::State, "current source, model, provider or settings changed during observation"));
    }
    let frames_per_checkpoint = u16::try_from(current.configuration.execution.frames_per_chunk().unwrap_or(1))
        .map_err(|_| refusal(ErrorCategory::Configuration, "unsupported checkpoint partition"))?;
    budget.check()?;
    let summary = VerifiedSummary { plan_sha256: observed.plan_sha256,
        manifest_sha256: observed.manifest_sha256,
        current_configuration_sha256: canonical_sha256(&current.configuration)?,
        checked_stages: observed.checked_stages, uncredited_stages: observed.uncredited_stages,
        verified_checkpoint_units: units.len() as u64, verified_accepted_pngs, verified_accepted_png_bytes };
    Ok(ValidatedCredit { profile:Profile::Ncnn,source, native_scale: current.configuration.model.native_scale,
        output_scale: current.configuration.output_scale, frames_per_checkpoint,
        units, summary, limits, cost: budget.cost() })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    pub role: String,
    pub filesystem_id: String,
    pub fresh_additional_allowance_bytes: u64,
    pub verified_single_copy_credit_bytes: u64,
    pub remaining_additional_allowance_bytes: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FilesystemEstimate {
    pub id: String,
    pub declared_available_bytes: Option<u64>,
    pub reserve_bytes: u64,
    pub fresh_additional_allowance_bytes: u64,
    pub verified_single_copy_credit_bytes: u64,
    pub verified_already_allocated_png_bytes: u64,
    pub declared_other_existing_bytes: u64,
    pub remaining_additional_allowance_bytes: u64,
    pub required_free_after_verified_credit_bytes: u64,
    pub planning_fits_declared_free_after_verified_credit: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    pub schema: String,
    pub verified: VerifiedSummary,
    pub checkpoint_observation_limits: Limits,
    pub checkpoint_observation_cost: Cost,
    pub preparation_io_cost: String,
    pub fresh: declared::Report,
    pub items: Vec<Item>,
    pub filesystems: Vec<FilesystemEstimate>,
    pub verified_single_copy_credit_bytes: u64,
    pub remaining_additional_allowance_bytes: u64,
    pub observation_basis: String,
    pub placement_basis: String,
    pub allocated_blocks_measured: bool,
    pub free_space_observed: bool,
    pub processing_authorized: bool,
    pub output_reuse_authority: String,
    pub native_qualified: bool,
}
impl ValidatedCredit {
    pub fn summary(&self) -> &VerifiedSummary { &self.summary }
    /// Geometry comes from the exact current index bound by observe(), never caller credit.
    pub fn observed_geometry(&self)->&declared::Geometry{&self.source}

    /// Consume owner-derived credit against declarations matching the exact
    /// current source clock, geometry, native/output scale and checkpoint unit.
    /// Credit never exceeds one accepted-copy allowance or actual PNG bytes.
    /// Existing bytes are reported once, not subtracted again from free space.
    pub fn remaining_estimate(self, request: &declared::Request) -> Result<Report> {
        request.validate()?;
        let c = &request.existing_frame_claims;
        if request.schema!=(if self.profile==Profile::Cpu{declared::CPU_REQUEST_SCHEMA}else{declared::REQUEST_SCHEMA})
            || request.source != self.source || request.native_scale != self.native_scale
            || request.output_scale != self.output_scale || request.frames_per_checkpoint != self.frames_per_checkpoint
            || c.extracted_frames != 0 || c.extracted_bytes != 0 || c.upscaled_frames != 0 || c.upscaled_bytes != 0
        {
            return Err(refusal(ErrorCategory::Configuration,
                "remaining estimate must match observed source, scales and partition and contain zero caller reuse claims"));
        }
        let fresh = declared::estimate(request)?;
        let credit = self.units.iter().try_fold(0, |sum, unit| {
            add(sum, unit.bytes.min(mul(unit.frames, fresh.geometry.output_png_allowance_bytes)?))
        })?;
        let mut items = Vec::new();
        let mut total_remaining = 0;
        for item in &fresh.items {
            let item_credit = if item.role == "upscaled-candidate-and-accepted-pngs" { credit } else { 0 };
            let remaining = item.fresh_additional_allowance_bytes.checked_sub(item_credit)
                .ok_or_else(|| refusal(ErrorCategory::Internal, "verified credit exceeds fresh allowance"))?;
            total_remaining = add(total_remaining, remaining)?;
            items.push(Item { role: item.role.clone(), filesystem_id: item.filesystem_id.clone(),
                fresh_additional_allowance_bytes: item.fresh_additional_allowance_bytes,
                verified_single_copy_credit_bytes: item_credit, remaining_additional_allowance_bytes: remaining });
        }
        let mut filesystems = Vec::new();
        for filesystem in &fresh.filesystems {
            let is_upscaled = filesystem.id == request.placement.upscaled;
            let applied = if is_upscaled { credit } else { 0 };
            let remaining = filesystem.fresh_additional_allowance_bytes.checked_sub(applied)
                .ok_or_else(|| refusal(ErrorCategory::Internal, "verified filesystem credit exceeds fresh allowance"))?;
            let required = add(remaining, filesystem.reserve_bytes)?;
            filesystems.push(FilesystemEstimate { id: filesystem.id.clone(),
                declared_available_bytes: filesystem.declared_available_bytes, reserve_bytes: filesystem.reserve_bytes,
                fresh_additional_allowance_bytes: filesystem.fresh_additional_allowance_bytes,
                verified_single_copy_credit_bytes: applied,
                verified_already_allocated_png_bytes: if is_upscaled { self.summary.verified_accepted_png_bytes } else { 0 },
                declared_other_existing_bytes: filesystem.declared_already_allocated_bytes,
                remaining_additional_allowance_bytes: remaining, required_free_after_verified_credit_bytes: required,
                planning_fits_declared_free_after_verified_credit: filesystem.declared_available_bytes.map(|free| free >= required) });
        }
        Ok(Report { schema:(if self.profile==Profile::Cpu{CPU_REPORT_SCHEMA}else{REPORT_SCHEMA}).into(), verified: self.summary,
            checkpoint_observation_limits: self.limits, checkpoint_observation_cost: self.cost,
            preparation_io_cost: "existing source/component planning caps apply; resolver rereads are not metered by checkpoint_observation_cost".into(),
            fresh, items, filesystems, verified_single_copy_credit_bytes: credit,
            remaining_additional_allowance_bytes: total_remaining,
            observation_basis: "volatile same-run owner-validated artifacts and retained acceptance; no atomic snapshot or authenticated attestation".into(),
            placement_basis: "conditional declared role placement; actual accepted-output filesystem identity is not observed".into(),
            allocated_blocks_measured: false, free_space_observed: false, processing_authorized: false,
            output_reuse_authority: "none; actual resume revalidates independently".into(), native_qualified: false })
    }
}
#[cfg(test)]
mod tests;

fn current_geometry(plan:&crate::PipelineV3Plan,index_path:&Path,budget:&Budget<'_>)->Result<declared::Geometry>{
    let index_bytes = budget.read_evidence(index_path)?;
    let index = crate::video_interpolation::RifeFrameIndex::from_json_slice(&index_bytes)?;
    use sha2::{Digest, Sha256};
    let index_sha256 = format!("{:x}", Sha256::digest(&index_bytes));
    if !plan.payload.inputs.iter().any(|input| input.id == "source_index"
        && input.content_sha256 == index_sha256 && input.byte_count == index_bytes.len() as u64)
    {
        return Err(refusal(ErrorCategory::State, "current frame index changed during preparation"));
    }
    let timeline = index.temporal_inspection.video_timeline()
        .map_err(|_| refusal(ErrorCategory::Media, "current source clock unavailable"))?;
    let period = timeline.frame_period
        .ok_or_else(|| refusal(ErrorCategory::Media, "remaining storage requires a supported exact source clock"))?;
    let rate_denominator = u64::try_from(period.numerator())
        .ok().filter(|n| *n > 0)
        .ok_or_else(|| refusal(ErrorCategory::Media, "remaining storage source clock must be positive"))?;
    let source = declared::Geometry { width: index.width, height: index.height,
        frame_count: index.frames.len() as u64, frame_rate_numerator: period.denominator(),
        frame_rate_denominator: rate_denominator };
    Ok(source)
}

fn current_units<'a>(accepted:&std::collections::BTreeMap<String,Vec<crate::ArtifactEvidence>>,
    weights:impl IntoIterator<Item=(&'a str,u64)>,profile:Profile,budget:&Budget<'_>)->Result<(Vec<Unit>,u64,u64)>{
    let mut units = Vec::new();
    let mut verified_accepted_pngs = 0;
    let mut verified_accepted_png_bytes = 0;
    for (stage_id,weight) in weights {
        budget.check()?;
        let Some(outputs) = accepted.get(stage_id) else { continue; };
        let pngs:Vec<_>=outputs.iter().filter(|output|match profile{
            Profile::Ncnn=>(output.artifact_type=="image/png"&&output.port=="frame")
                ||(output.artifact_type=="application/vnd.aniflow.upscayl-chunk-frames"&&output.port=="frames"),
            Profile::Cpu=>output.artifact_type==crate::cpu_upscale::FRAMES_TYPE&&output.port=="frames"
                &&output.kind==crate::ArtifactKind::Directory,
        }).collect();
        // Exactly one output object is admitted for each existing frame/chunk
        // unit. Its actual file_count must equal the current planner's weight.
        if pngs.len() != 1 || pngs[0].file_count != weight || pngs[0].byte_count == 0 {
            continue;
        }
        let bytes = pngs[0].byte_count;
        verified_accepted_pngs = add(verified_accepted_pngs, weight)?;
        verified_accepted_png_bytes = add(verified_accepted_png_bytes, bytes)?;
        units.push(Unit { frames: weight, bytes });
    }
    Ok((units,verified_accepted_pngs,verified_accepted_png_bytes))
}
