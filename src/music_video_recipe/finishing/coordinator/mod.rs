//! Finite finishing coordination. Existing native children retain media authority.
mod runtime;
mod storage;
mod captions;
mod share_captions;
mod image;
mod image_captions;
mod image_share;
mod image_caption_share;
pub use image_caption_share::{REQUEST_SCHEMA_V9,PLAN_SCHEMA_V9,STATUS_SCHEMA_V9};
pub use image_share::{REQUEST_SCHEMA_V8,PLAN_SCHEMA_V8,STATUS_SCHEMA_V8};
pub use image_captions::{REQUEST_SCHEMA_V7,PLAN_SCHEMA_V7,STATUS_SCHEMA_V7};
pub use image::{REQUEST_SCHEMA_V6,PLAN_SCHEMA_V6,STATUS_SCHEMA_V6};
pub use share_captions::{REQUEST_SCHEMA_V5,PLAN_SCHEMA_V5,STATUS_SCHEMA_V5};
mod parent;
pub use parent::{accepted_parent, AcceptedParent};
mod clean;
pub use clean::{PLAN_SCHEMA_V3, REQUEST_SCHEMA_V3, STATUS_SCHEMA_V3};
pub use captions::{CaptionOwnerRequest, CaptionReviewSelection, PLAN_SCHEMA_V2, REQUEST_SCHEMA_V2, STATUS_SCHEMA_V2,
    PLAN_SCHEMA_V4, REQUEST_SCHEMA_V4, STATUS_SCHEMA_V4};
pub use runtime::{accepted, resume, run, status, AcceptedVariant};
use super::variants::{self, VariantProjectPlan, VariantProjectRequest, VariantRole, VariantSelection};
use crate::creator_watermark;
use crate::destination::video::share;
use crate::provider::{canonical_json_bytes, canonical_sha256, decode_json};
use crate::{CancellationToken, PipelineV3Plan, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const REQUEST_SCHEMA: &str = "aniflow.finishing-coordinator-request/v1";
pub const PLAN_SCHEMA: &str = "aniflow.finishing-coordinator-plan/v1";
pub const STATUS_SCHEMA: &str = "aniflow.finishing-coordinator-status/v1";
const DOCUMENT_BYTES: u64 = 2_097_152;
fn invalid(message: &str) -> crate::Error {
    crate::Error::new(crate::ErrorCategory::Input, message)
}
fn stopped(token: &CancellationToken) -> Result<()> {
    if token.is_cancelled() {
        Err(crate::Error::new(crate::ErrorCategory::Execution, "finishing coordination cancelled"))
    } else { Ok(()) }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub project: VariantProjectRequest,
    pub creator_text: Option<creator_watermark::Configuration>,
    /// Unmarked share baseline; marked selections add the selected creator text.
    pub share: Option<share::ShareConfiguration>,
    pub provider_executable: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_review: Option<CaptionReviewSelection>,
    /// Explicit v3 clean-delivery policy; absent in every legacy serialized request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clean_delivery: Option<crate::destination::video::VideoExportConfiguration>,
    /// Explicit v6 pinned PNG profile, absent in every legacy wire record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creator_image: Option<creator_watermark::image::Configuration>,
}
impl Request {
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 262_144 { return Err(invalid("coordinator request exceeds 256 KiB")); }
        let shape: serde_json::Value = decode_json(bytes, "finishing coordinator request")
            .map_err(|_| invalid("coordinator requires finite closed JSON"))?;
        if !shape.is_object() || !shape["project"].is_object()
            || !shape["project"]["delivery"].is_object()
            || !shape["project"]["variants"].is_array()
            || !shape["project"]["delivery"]["delivery_metadata"].is_object()
            || !shape["project"]["delivery"]["delivery_metadata"]["mode"].is_string()
            || !shape["project"]["delivery"]["delivery_metadata"]["approved"].is_object()
            || !shape["provider_executable"].is_string()
            || ["creator_text", "share"].iter().any(|key| {
                shape.get(*key).is_none_or(|value| !value.is_null() && !value.is_object())
            })
            || shape["project"]["variants"].as_array().is_some_and(|values| values.iter().any(|v| {
                !v.is_object() || !v["role"].is_string() || !v["audio"].is_string()
            }))
        { return Err(invalid("coordinator requires object records, string roles and explicit nullable settings")); }
        image::shape(&shape)?;
        clean::shape(&shape)?;
        captions::shape(&shape)?;
        let value: Self = decode_json(bytes, "finishing coordinator request")
            .map_err(|_| invalid("coordinator request differs from the closed contract"))?;
        // Reuse the native owners' stricter JSON shape gates, including metadata enums.
        if value.creator_text.is_some() {
            creator_watermark::Request::from_json_slice(&canonical_json_bytes(&serde_json::json!({
                "schema":creator_watermark::REQUEST_SCHEMA,"source_run_directory":value.project.video_run_directory,
                "artifact_id":value.project.master_artifact_id,"configuration":shape["creator_text"],
                "provider_executable":value.provider_executable
            }))?)?;
        }
        if value.share.is_some() {
            share::ShareRequest::from_json_slice(&canonical_json_bytes(&serde_json::json!({
                "schema":share::REQUEST_SCHEMA,"source_run_directory":value.project.video_run_directory,
                "artifact_id":value.project.master_artifact_id,"output_name":"share.mp4","configuration":shape["share"],
                "provider_executable":value.provider_executable
            }))?)?;
        }
        // The original project parser remains the authority for its own record.
        VariantProjectRequest::from_json_slice(&canonical_json_bytes(&shape["project"])?)?;
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> Result<()> {
        self.project.validate()?;
        image::validate(self)?;
        clean::validate(self)?;
        captions::validate(self)?;
        let text = self.provider_executable.to_str().ok_or_else(|| invalid("provider path requires UTF-8"))?;
        if !self.provider_executable.is_absolute()
            || text.chars().any(char::is_control)
            || text.split('/').any(|part| matches!(part, "." | ".."))
        { return Err(invalid("initial coordinator requires normalized provider paths and no caption selection")); }
        for variant in &self.project.variants {
            if !matches!(variant.role, VariantRole::Watermarked | VariantRole::CleanShare | VariantRole::WatermarkedShare | VariantRole::Captioned | VariantRole::WatermarkedCaptioned | VariantRole::Clean | VariantRole::CaptionedShare | VariantRole::WatermarkedCaptionedShare)
                || !variant.destinations.is_empty()
            { return Err(invalid("initial coordinator supports independent text/share derivatives without destination publication")); }
        }
        let marked = self.project.variants.iter().any(|v| matches!(v.role, VariantRole::Watermarked | VariantRole::WatermarkedShare | VariantRole::WatermarkedCaptioned | VariantRole::WatermarkedCaptionedShare));
        let sharing = self.project.variants.iter().any(|v| matches!(v.role, VariantRole::CleanShare | VariantRole::WatermarkedShare | VariantRole::CaptionedShare | VariantRole::WatermarkedCaptionedShare));
        if marked && !matches!(self.schema.as_str(), REQUEST_SCHEMA_V6 | REQUEST_SCHEMA_V7 | REQUEST_SCHEMA_V8 | REQUEST_SCHEMA_V9) {
            let config = self.creator_text.as_ref().ok_or_else(|| invalid("marked variants require typed creator settings"))?;
            config.validate()?;
            if config.tools != self.project.delivery
                || self.project.watermark_owner_configuration_sha256.as_ref() != Some(&canonical_sha256(config)?)
            { return Err(invalid("creator tools/configuration differ from the declared project identity")); }
        }
        if sharing {
            let config = self.share.as_ref().ok_or_else(|| invalid("sharing variants require typed share settings"))?;
            config.validate()?;
            let selected = self.project.share.as_ref().ok_or_else(|| invalid("share identity missing"))?;
            if config.watermark.is_some() || config.tools != self.project.delivery
                || selected.owner_configuration_sha256 != canonical_sha256(config)?
                || selected.exclusive_maximum_bytes != config.policy.exclusive_maximum_bytes
            { return Err(invalid("share baseline, tools or exclusive cap differ from the declared project")); }
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum OwnerRequest {
    CreatorText { request: creator_watermark::Request },
    CreatorImage { request: creator_watermark::image::Request },
    Share { request: share::ShareRequest },
    Caption { request: CaptionOwnerRequest },
    CleanDelivery { request: crate::destination::video::VideoExportRequest },
}
impl OwnerRequest {
    fn plan(&self, token: &CancellationToken) -> Result<PipelineV3Plan> {
        match self {
            Self::CreatorText { request } => creator_watermark::plan(request, token),
            Self::CreatorImage { request } => creator_watermark::image::plan(request, token),
            Self::Share { request } => share::plan(request, token),
            Self::Caption { request } => crate::subtitle_delivery::delivery_plan(&request.native(), token),
            Self::CleanDelivery { request } => crate::destination::video::plan(request, token),
        }
    }
    fn minimum_free_bytes(&self) -> u64 {
        match self {
            Self::CreatorText { request } => request.configuration.tools.minimum_free_bytes,
            Self::CreatorImage { request } => request.configuration.tools.minimum_free_bytes,
            Self::Share { request } => request.configuration.tools.minimum_free_bytes,
            Self::Caption { request } => request.request.configuration.settings.minimum_free_bytes,
            Self::CleanDelivery { request } => request.configuration.tools.minimum_free_bytes,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantPlan {
    pub selection: VariantSelection,
    pub binding_sha256: String,
    pub owner: OwnerRequest,
    pub native_plan: PipelineV3Plan,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanPayload {
    pub request: Request,
    pub declared: VariantProjectPlan,
    pub parent_binding_sha256: String,
    pub variants: Vec<VariantPlan>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema: String,
    pub coordination_sha256: String,
    pub payload: PlanPayload,
}
fn owner(request: &Request, selection: &VariantSelection) -> Result<OwnerRequest> {
    match selection.role {
        VariantRole::Clean => Ok(OwnerRequest::CleanDelivery { request: clean::owner(request)? }),
        VariantRole::WatermarkedCaptionedShare if request.schema==REQUEST_SCHEMA_V9 => Ok(OwnerRequest::Share {request:image_caption_share::share_owner(request)?}),
        VariantRole::CaptionedShare | VariantRole::WatermarkedCaptionedShare => Ok(OwnerRequest::Share {request:share_captions::owner(request)?}),
        VariantRole::Captioned | VariantRole::WatermarkedCaptioned => Ok(OwnerRequest::Caption { request: captions::owner(request)? }),
        VariantRole::Watermarked if matches!(request.schema.as_str(), REQUEST_SCHEMA_V6 | REQUEST_SCHEMA_V7 | REQUEST_SCHEMA_V8 | REQUEST_SCHEMA_V9) => Ok(OwnerRequest::CreatorImage { request:image::owner(request)? }),
        VariantRole::Watermarked => Ok(OwnerRequest::CreatorText { request: creator_watermark::Request {
            schema: creator_watermark::REQUEST_SCHEMA.into(),
            source_run_directory: request.project.video_run_directory.clone(),
            artifact_id: request.project.master_artifact_id.clone(),
            configuration: request.creator_text.clone().ok_or_else(|| invalid("creator settings missing"))?,
            provider_executable: request.provider_executable.clone(),
        }}),
        VariantRole::WatermarkedShare if request.schema==REQUEST_SCHEMA_V9 => Ok(OwnerRequest::Share {request:image_caption_share::image_share_owner(request)?}),
        VariantRole::WatermarkedShare if request.schema==REQUEST_SCHEMA_V8 => Ok(OwnerRequest::Share {request:image_share::owner(request)?}),
        VariantRole::CleanShare | VariantRole::WatermarkedShare => {
            let mut config = request.share.clone().ok_or_else(|| invalid("share settings missing"))?;
            if selection.role == VariantRole::WatermarkedShare {
                config.watermark = Some(request.creator_text.as_ref().ok_or_else(|| invalid("creator settings missing"))?.text.clone());
            }
            Ok(OwnerRequest::Share { request: share::ShareRequest {
                captions: None,
                creator_image: None,
                schema: share::REQUEST_SCHEMA.into(),
                source_run_directory: request.project.video_run_directory.clone(),
                artifact_id: request.project.master_artifact_id.clone(),
                output_name: "share.mp4".into(), configuration: config,
                provider_executable: request.provider_executable.clone(),
            }})
        }
        _ => Err(invalid("selected finishing combination has no supported native owner")),
    }
}
fn binding(owner: &OwnerRequest, native: &PipelineV3Plan) -> Result<String> {
    canonical_sha256(&("aniflow.finishing-child/v1", owner, native))
}
fn assemble(request: &Request, declared: VariantProjectPlan, token: &CancellationToken) -> Result<Plan> {
    clean::master(request, &declared.payload.archival_master)?;
    let parent = canonical_sha256(&("aniflow.finishing-parent/v1",
        &declared.payload.accepted_completion_id, &declared.payload.original_source, &declared.payload.archival_master))?;
    let mut variants = Vec::new();
    for selection in &request.project.variants {
        stopped(token)?;
        let selected = owner(request, selection)?;
        let native = selected.plan(token)?;
        variants.push(VariantPlan { selection: selection.clone(), binding_sha256: binding(&selected, &native)?,
            owner: selected, native_plan: native });
    }
    let payload = PlanPayload { request: request.clone(), declared, parent_binding_sha256: parent, variants };
    let schema = captions::plan_schema(request);
    let result = Plan { schema: schema.into(), coordination_sha256: canonical_sha256(&(schema, &payload))?, payload };
    if canonical_json_bytes(&result)?.len() as u64 > DOCUMENT_BYTES { return Err(invalid("finite coordinator plan exceeds 2 MiB")); }
    Ok(result)
}
pub(crate) fn current_plan(request: &Request, token: &CancellationToken) -> Result<Plan> {
    stopped(token)?;
    request.validate()?;
    crate::frame_io::ensure_canonical_directory(&request.project.output_directory)?;
    let mut protected = vec![request.project.video_run_directory.as_path(), request.provider_executable.as_path(),
        request.project.delivery.ffmpeg.executable.as_path(), request.project.delivery.ffprobe.executable.as_path()];
    if let Some(c) = &request.creator_text { protected.push(c.text.font.file.as_path()); }
    protected.extend(image::protected(request));
    protected.extend(captions::protected(request));
    for input in protected {
        let output = &request.project.output_directory;
        if output.starts_with(input) || input.starts_with(output) {
            return Err(invalid("variant output root must be separate from source, tools and font"));
        }
    }
    let declared = variants::observe_plan(&request.project, token)?;
    let result = assemble(request, declared.clone(), token)?;
    if variants::observe_plan(&request.project, token)? != declared {
        return Err(invalid("accepted original/master or components changed during coordination planning"));
    }
    stopped(token)?;
    Ok(result)
}
/// Read-only planning creates no directories, locks, state or native media.
pub fn plan(request: &Request, token: &CancellationToken) -> Result<Plan> {
    stopped(token)?;
    request.validate()?;
    variants::plan(&request.project, token)?;
    current_plan(request, token)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VariantState { Pending, Running, Failed, Accepted }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantStatus {
    pub id: String,
    pub role: VariantRole,
    pub required: bool,
    pub binding_sha256: String,
    pub state: VariantState,
    pub child_run_directory: PathBuf,
    pub output_path: PathBuf,
    pub artifact_sha256: Option<String>,
    pub artifact_bytes: Option<u64>,
    pub failure_category: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Status {
    pub schema: String,
    pub coordination_sha256: String,
    pub parent_binding_sha256: String,
    pub variants: Vec<VariantStatus>,
    pub required_ready: bool,
    pub all_selected_ready: bool,
    pub clean_parent_role: String,
    pub creative_approval: String,
    pub publication_authority: String,
}
#[cfg(test)]
mod tests;
