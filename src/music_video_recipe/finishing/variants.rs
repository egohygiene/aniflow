//! Finite, read-only finishing intent over one currently accepted clean master.
//! Native owners retain execution, validation, review and resume authority.
// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

use super::{FinishingCaptions, FinishingComponent};
use crate::destination::Destination;
use crate::final_video::{self, FinalSourceIdentity, FinalVideoArtifact, FinalVideoVariant};
use crate::music_video_recipe::{lyrics, state, workspace};
use crate::provider::{canonical_sha256, decode_json, require_sha256};
use crate::video_assembly::AssemblyConfiguration;
use crate::{CancellationToken, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const REQUEST_SCHEMA: &str = "aniflow.finishing-variants-request/v1";
pub const PLAN_SCHEMA: &str = "aniflow.finishing-variants-plan/v1";
pub const REQUEST_SCHEMA_V2: &str = "aniflow.finishing-variants-request/v2";
pub const PLAN_SCHEMA_V2: &str = "aniflow.finishing-variants-plan/v2";
pub const REQUEST_SCHEMA_V3: &str = "aniflow.finishing-variants-request/v3";
pub const PLAN_SCHEMA_V3: &str = "aniflow.finishing-variants-plan/v3";
pub const REQUEST_SCHEMA_V4:&str="aniflow.finishing-variants-request/v4";
pub const PLAN_SCHEMA_V4:&str="aniflow.finishing-variants-plan/v4";
pub const REQUEST_SCHEMA_V5:&str="aniflow.finishing-variants-request/v5";
pub const PLAN_SCHEMA_V5:&str="aniflow.finishing-variants-plan/v5";
pub const REQUEST_SCHEMA_V6:&str="aniflow.finishing-variants-request/v6";
pub const PLAN_SCHEMA_V6:&str="aniflow.finishing-variants-plan/v6";
pub const REQUEST_SCHEMA_V7:&str="aniflow.finishing-variants-request/v7";
pub const PLAN_SCHEMA_V7:&str="aniflow.finishing-variants-plan/v7";
pub const REQUEST_SCHEMA_V8:&str="aniflow.finishing-variants-request/v8";
pub const PLAN_SCHEMA_V8:&str="aniflow.finishing-variants-plan/v8";
const MAXIMUM_VARIANTS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VariantRole {
    Clean,
    Watermarked,
    Captioned,
    WatermarkedCaptioned,
    CleanShare,
    WatermarkedShare,
    CaptionedShare,
    WatermarkedCaptionedShare,
}
impl VariantRole {
    fn watermark(self) -> bool {
        matches!(
            self,
            Self::Watermarked
                | Self::WatermarkedCaptioned
                | Self::WatermarkedShare
                | Self::WatermarkedCaptionedShare
        )
    }
    fn captions(self) -> bool {
        matches!(
            self,
            Self::Captioned
                | Self::WatermarkedCaptioned
                | Self::CaptionedShare
                | Self::WatermarkedCaptionedShare
        )
    }
    fn share(self) -> bool {
        matches!(
            self,
            Self::CleanShare
                | Self::WatermarkedShare
                | Self::CaptionedShare
                | Self::WatermarkedCaptionedShare
        )
    }
}

/// A declared future-owner configuration identity, never admitted settings.
/// #254 retains actual bitrate, retry, mux-overhead and complete-file acceptance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareSelection {
    pub owner_configuration_sha256: String,
    pub exclusive_maximum_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VariantAudioPolicy {
    PreserveExact,
    RequireSilentSource,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantSelection {
    pub id: String,
    pub role: VariantRole,
    pub required: bool,
    pub output_path: PathBuf,
    /// Existing manual destination identifiers; this is not live preflight.
    pub destinations: Vec<Destination>,
    pub audio: VariantAudioPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantProjectRequest {
    pub schema: String,
    pub video_run_directory: PathBuf,
    pub original_source_id: String,
    pub master_artifact_id: String,
    pub output_directory: PathBuf,
    pub delivery: AssemblyConfiguration,
    pub captions: Option<FinishingCaptions>,
    /// Opaque, explicitly unadmitted #252 settings identity; no arbitrary argv.
    pub watermark_owner_configuration_sha256: Option<String>,
    pub share: Option<ShareSelection>,
    pub variants: Vec<VariantSelection>,
}

fn absolute(path: &Path) -> bool {
    let Some(text) = path.to_str() else {
        return false;
    };
    path.is_absolute()
        && text.starts_with('/')
        && !text.chars().any(char::is_control)
        && !text.split('/').any(|part| matches!(part, "." | ".."))
}
fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.as_bytes()[0].is_ascii_lowercase()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"-_".contains(&byte))
}
fn output_key(path: &Path) -> Result<String> {
    let text = path
        .to_str()
        .ok_or_else(|| state("variant outputs require portable UTF-8 paths"))?;
    if text.is_empty()
        || text.len() > 240
        || path.is_absolute()
        || path.extension().and_then(|value| value.to_str()) != Some("mp4")
        || text.split('/').any(|part| {
            part.is_empty()
                || matches!(part, "." | "..")
                || part.ends_with([' ', '.'])
                || {
                    let stem = part.split('.').next().unwrap_or_default().to_ascii_lowercase();
                    matches!(stem.as_str(), "con" | "prn" | "aux" | "nul")
                        || (stem.len() == 4
                            && (stem.starts_with("com") || stem.starts_with("lpt"))
                            && matches!(stem.as_bytes()[3], b'1'..=b'9'))
                }
                || !part.bytes().all(|byte| {
                    byte.is_ascii_alphanumeric() || b" ._-".contains(&byte)
                })
        })
    {
        return Err(state(
            "variant outputs require distinct relative portable ASCII .mp4 paths without traversal",
        ));
    }
    Ok(text.to_ascii_lowercase())
}

impl VariantProjectRequest {
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 262_144 {
            return Err(state("variant project request exceeds 256 KiB"));
        }
        if let Ok(shape) = serde_json::from_slice::<serde_json::Value>(bytes) {
            if matches!(shape["schema"].as_str(),Some(REQUEST_SCHEMA_V5|REQUEST_SCHEMA_V7)) {
                if !shape.is_object()||shape.get("captions").is_none_or(|v|!v.is_null())
                    ||shape.get("share").is_none_or(|v|!v.is_null()&&!v.is_object())
                    ||!shape["watermark_owner_configuration_sha256"].is_string()
                    ||!shape["delivery"].is_object()||!shape["delivery"]["ffmpeg"].is_object()
                    ||!shape["delivery"]["ffprobe"].is_object()||!shape["delivery"]["delivery_metadata"].is_object()
                    ||!shape["delivery"]["delivery_metadata"]["mode"].is_string()
                    ||!shape["delivery"]["delivery_metadata"]["approved"].is_object()
                    ||!shape["variants"].is_array()||shape["variants"].as_array().is_some_and(|rows|
                        rows.iter().any(|r|!r.is_object()||!r["role"].is_string()||!r["audio"].is_string()))
                {return Err(state("image project v5 requires explicit nullable object records, pinned branding identity and string selections"));}
            }
            if matches!(shape.get("schema").and_then(serde_json::Value::as_str), Some(REQUEST_SCHEMA_V2 | REQUEST_SCHEMA_V3 | REQUEST_SCHEMA_V4 | REQUEST_SCHEMA_V6 | REQUEST_SCHEMA_V8)) {
                if !shape.is_object() || !shape["captions"].is_object() || !shape["delivery"].is_object()
                    || !shape["variants"].is_array()
                    || shape["variants"].as_array().is_some_and(|rows| rows.iter().any(|row|
                        !row.is_object() || !row["role"].is_string() || !row["audio"].is_string()))
                {
                    return Err(state("caption project v2 requires object records and string selections"));
                }
                crate::subtitle_delivery::CaptionRequest::from_json_slice(&crate::provider::canonical_json_bytes(&serde_json::json!({
                    "schema":crate::subtitle_delivery::MASTER_REQUEST_SCHEMA,
                    "video_run_directory":shape["video_run_directory"],"artifact_id":shape["master_artifact_id"],
                    "lyrics_run_directory":shape["captions"]["lyrics_run_directory"],
                    "lyrics_delivery_directory":shape["captions"]["lyrics_delivery_directory"],
                    "configuration":shape["captions"]["configuration"]
                }))?)?;
            }
        }
        let request: Self = decode_json(bytes, "finite finishing variants request")?;
        request.validate()?;
        Ok(request)
    }

    pub fn validate(&self) -> Result<()> {
        self.delivery.validate()?;
        if !matches!(self.schema.as_str(), REQUEST_SCHEMA | REQUEST_SCHEMA_V2 | REQUEST_SCHEMA_V3 | REQUEST_SCHEMA_V4 | REQUEST_SCHEMA_V5 | REQUEST_SCHEMA_V6 | REQUEST_SCHEMA_V7 | REQUEST_SCHEMA_V8)
            || !absolute(&self.video_run_directory)
            || !absolute(&self.output_directory)
            || !absolute(&self.delivery.ffmpeg.executable)
            || !absolute(&self.delivery.ffprobe.executable)
            || self.original_source_id.is_empty()
            || self.original_source_id.len() > 64
            || self.master_artifact_id.is_empty()
            || self.master_artifact_id.len() > 64
            || self.variants.is_empty()
            || self.variants.len() > MAXIMUM_VARIANTS
            || self.output_directory.starts_with(&self.video_run_directory)
            || self.video_run_directory.starts_with(&self.output_directory)
        {
            return Err(state(
                "select 1..16 explicit variants and an independent output root outside the accepted source",
            ));
        }
        if let Some(digest) = &self.watermark_owner_configuration_sha256 {
            require_sha256(digest, "unadmitted watermark owner configuration")?;
        }
        if let Some(share) = &self.share {
            require_sha256(
                &share.owner_configuration_sha256,
                "unadmitted share owner configuration",
            )?;
            if share.exclusive_maximum_bytes < 1024
                || share.exclusive_maximum_bytes > self.delivery.maximum_output_bytes
            {
                return Err(state(
                    "share cap must be exclusive, at least 1024 bytes and within the delivery output bound",
                ));
            }
        }
        let mut keys = Vec::<String>::new();
        for (index, variant) in self.variants.iter().enumerate() {
            if !identifier(&variant.id)
                || self.variants[..index].iter().any(|other| other.id == variant.id)
                || variant.role.watermark() && self.watermark_owner_configuration_sha256.is_none()
                || variant.role.captions() && self.captions.is_none()
                || variant.role.share() && self.share.is_none()
            {
                return Err(state(
                    "variant IDs must be unique and selected roles require their explicit settings",
                ));
            }
            let key = output_key(&variant.output_path)?;
            if keys.iter().any(|other| {
                key == *other
                    || key.starts_with(&format!("{other}/"))
                    || other.starts_with(&format!("{key}/"))
            }) {
                return Err(state(
                    "variant output paths collide, including case-insensitive and ancestor collisions",
                ));
            }
            keys.push(key);
            if variant.destinations.iter().enumerate().any(|(i, destination)| {
                *destination != Destination::Tiktok
                    || variant.destinations[..i].contains(destination)
            }) {
                return Err(state(
                    "video variant destinations must be unique existing manual TikTok selections; audio destinations are separate",
                ));
            }
        }
        if self.schema==REQUEST_SCHEMA_V5 && (self.captions.is_some()
            ||!self.variants.iter().any(|v|v.role==VariantRole::Watermarked)
            ||self.variants.iter().any(|v|!matches!(v.role,VariantRole::Watermarked|VariantRole::Clean|VariantRole::CleanShare))
            ||self.delivery.delivery_crf!=18||self.delivery.preset!="medium"||self.delivery.delivery_metadata.is_none())
        {return Err(state("image project v5 requires independent watermarked/clean/clean-share roles and explicit CRF18/medium metadata policy; image caption/share composition is unsupported"));}
        if self.schema == REQUEST_SCHEMA_V7 && (self.captions.is_some() || self.share.is_none()
            || !self.variants.iter().any(|v|v.role==VariantRole::WatermarkedShare)
            || self.variants.iter().any(|v|!matches!(v.role,VariantRole::WatermarkedShare|VariantRole::Watermarked|VariantRole::Clean|VariantRole::CleanShare))
            || self.share.as_ref().is_some_and(|s|s.exclusive_maximum_bytes>crate::destination::video::share::SHARE_EXCLUSIVE_BYTES)
            || self.delivery.delivery_crf!=18 || self.delivery.preset!="medium" || self.delivery.delivery_metadata.is_none())
        {return Err(state("PNG share project v7 requires independent watermarked-share/PNG/clean/clean-share roles and an exclusive cap at most105000000 bytes"));}
        if self.schema == REQUEST_SCHEMA_V8 && (self.captions.is_none() || self.share.is_none()
            || !self.variants.iter().any(|v|v.role==VariantRole::WatermarkedCaptionedShare)
            || self.variants.iter().any(|v|!matches!(v.role,VariantRole::WatermarkedCaptionedShare|VariantRole::WatermarkedCaptioned
                |VariantRole::WatermarkedShare|VariantRole::Watermarked|VariantRole::Clean|VariantRole::CleanShare))
            || self.share.as_ref().is_some_and(|s|s.exclusive_maximum_bytes>crate::destination::video::share::SHARE_EXCLUSIVE_BYTES)
            || self.delivery.delivery_crf!=18 || self.delivery.preset!="medium" || self.delivery.delivery_metadata.is_none())
        {return Err(state("PNG-caption share project v8 requires one reviewed combined share and explicitly selected independent native siblings"));}
        if self.schema == REQUEST_SCHEMA_V6 && (self.captions.is_none()
            || !self.variants.iter().any(|v|v.role==VariantRole::WatermarkedCaptioned)
            || self.variants.iter().any(|v|!matches!(v.role,VariantRole::WatermarkedCaptioned|VariantRole::Watermarked|VariantRole::Clean|VariantRole::CleanShare))
            || self.delivery.delivery_crf!=18 || self.delivery.preset!="medium" || self.delivery.delivery_metadata.is_none())
        {return Err(state("PNG caption project v6 requires one explicit master PNG-caption family and independent clean/image/clean-share siblings"));}
        if self.schema == REQUEST_SCHEMA_V2 && (self.captions.is_none()
            || !self.variants.iter().any(|variant| variant.role == VariantRole::Captioned)
            || self.variants.iter().any(|variant| variant.role.captions() && variant.role != VariantRole::Captioned))
        { return Err(state("caption project v2 selects only independent direct-master captioned derivatives")); }
        if self.schema == REQUEST_SCHEMA_V3 && (self.captions.is_none()
            || !self.variants.iter().any(|variant| variant.role == VariantRole::WatermarkedCaptioned)
            || self.variants.iter().any(|variant| variant.role.captions() && variant.role != VariantRole::WatermarkedCaptioned))
        { return Err(state("combined project v3 selects one caption family: direct-master branded captions; plain and share captions need separate current reviews")); }
        if self.schema==REQUEST_SCHEMA_V4 {
            let plain=self.variants.iter().any(|v|matches!(v.role,VariantRole::Captioned|VariantRole::CaptionedShare));
            let combined=self.variants.iter().any(|v|matches!(v.role,VariantRole::WatermarkedCaptioned|VariantRole::WatermarkedCaptionedShare));
            if plain==combined||self.captions.is_none()||self.share.is_none()
                ||!self.variants.iter().any(|v|matches!(v.role,VariantRole::CaptionedShare|VariantRole::WatermarkedCaptionedShare))
                ||self.share.as_ref().is_some_and(|s|s.exclusive_maximum_bytes>crate::destination::video::share::SHARE_EXCLUSIVE_BYTES)
            {return Err(state("caption-share project v4 requires an explicit share role and exactly one reviewed compositor family within105000000 bytes"));}
        }
        if let Some(captions) = &self.captions {
            let expected = if matches!(self.schema.as_str(), REQUEST_SCHEMA_V2 | REQUEST_SCHEMA_V3 | REQUEST_SCHEMA_V4 | REQUEST_SCHEMA_V6 | REQUEST_SCHEMA_V8) { crate::subtitle_delivery::MASTER_CONFIGURATION_SCHEMA }
                else { "aniflow.caption-configuration/v1" };
            if captions.configuration.schema != expected {
                return Err(state("caption configuration version must match the explicit finite project profile"));
            }
            captions.configuration.validate()?;
            if !absolute(&captions.lyrics_run_directory)
                || !absolute(&captions.lyrics_delivery_directory)
                || !absolute(&captions.configuration.font.file)
                || !absolute(&captions.configuration.settings.ffmpeg.executable)
                || !absolute(&captions.configuration.settings.ffprobe.executable)
                || captions.configuration.preview_cue_indices.iter().any(|index| *index > 63)
            {
                return Err(state(
                    "caption presets require normalized absolute paths and preview cue indices within 0..63",
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VariantPhase {
    Branding,
    Captions,
    Color,
    InvisibleMark,
    Credentials,
    FinalEncode,
    MetadataMux,
    FinalValidation,
    FinalReview,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VariantReadiness {
    Omitted,
    PendingOwnerSupport,
    PendingNativePlan,
    PendingSuppliedReview,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantStep {
    pub phase: VariantPhase,
    pub readiness: VariantReadiness,
    pub reason: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantOutputPlan {
    pub selection: VariantSelection,
    pub media_binding_sha256: String,
    pub output_binding_sha256: String,
    pub encode_group_sha256: String,
    pub filter_chain_sha256: String,
    pub pass_count: u8,
    pub pass_filter_chain_sha256: Vec<String>,
    pub retained_output_upper_bound_bytes: u64,
    /// No native run, output or human decision exists merely because it is planned.
    pub actual_final_bytes: Option<u64>,
    pub actual_final_sha256: Option<String>,
    pub steps: Vec<VariantStep>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompatibleEncodeGroup {
    pub encode_group_sha256: String,
    pub variant_ids: Vec<String>,
    pub pass_count: u8,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantPlanPayload {
    pub request: VariantProjectRequest,
    pub accepted_completion_id: String,
    pub original_source: FinalSourceIdentity,
    pub archival_master: FinalVideoArtifact,
    pub components: Vec<FinishingComponent>,
    pub captions_binding_sha256: Option<String>,
    pub variants: Vec<VariantOutputPlan>,
    pub compatible_encode_groups: Vec<CompatibleEncodeGroup>,
    pub retained_outputs_upper_bound_bytes: u64,
    /// Future native owners must account for pass logs, candidates and retries.
    pub peak_working_bytes: Option<u64>,
    pub free_space_observed: bool,
    pub extraction_or_upscale_requested: bool,
    pub execution_available: bool,
    pub acceptance_scope: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantProjectPlan {
    pub schema: String,
    pub project_sha256: String,
    pub payload: VariantPlanPayload,
}

fn step(phase: VariantPhase, selected: bool, readiness: VariantReadiness, why: &str) -> VariantStep {
    VariantStep {
        phase,
        readiness: if selected { readiness } else { VariantReadiness::Omitted },
        reason: if selected { why.into() } else { "not selected by this variant".into() },
    }
}

/// Pure projection is private: callers cannot substitute an authored handoff for
/// current native acceptance. Tests exercise identities without fake media proof.
fn resolve(
    request: &VariantProjectRequest,
    completion: &final_video::FinalVideoHandoff,
    components: Vec<FinishingComponent>,
    captions_binding: Option<String>,
) -> Result<VariantProjectPlan> {
    request.validate()?;
    if request.variants.iter().any(|variant| variant.role.captions()) != captions_binding.is_some() {
        return Err(state("selected captions require current lyrics/font observations"));
    }
    if let Some(binding) = &captions_binding {
        require_sha256(binding, "observed caption binding")?;
    }
    let originals = completion
        .source_lineage
        .iter()
        .filter(|source| source.id == request.original_source_id)
        .collect::<Vec<_>>();
    let masters = completion
        .artifacts
        .iter()
        .filter(|artifact| artifact.artifact_id == request.master_artifact_id)
        .collect::<Vec<_>>();
    if originals.len() != 1
        || originals[0].file_count != 1
        || originals[0].byte_count == 0
        || !originals[0].artifact_type.starts_with("video/")
        || masters.len() != 1
        || masters[0].variant != FinalVideoVariant::CleanArchivalMaster
    {
        return Err(state(
            "variant planning requires independently identified original video and accepted clean archival master",
        ));
    }
    let master = masters[0];
    let original = originals[0];
    require_sha256(&original.sha256, "original source")?;
    require_sha256(&master.sha256, "accepted archival master")?;
    if master.byte_count > request.delivery.maximum_source_bytes {
        return Err(state("accepted master exceeds the selected source bound"));
    }
    let common = canonical_sha256(&("aniflow.variant-parent/v1", original, master))?;
    let mut encoder = request.delivery.clone();
    encoder.delivery_metadata = None;
    let mut variants = Vec::new();
    let mut groups = Vec::<CompatibleEncodeGroup>::new();
    let mut retained_bytes = 0_u64;
    for selection in &request.variants {
        if selection.audio == VariantAudioPolicy::RequireSilentSource && master.audio.is_some() {
            return Err(state("silent-source policy cannot silently discard accepted audio"));
        }
        let watermark = selection
            .role
            .watermark()
            .then_some(&request.watermark_owner_configuration_sha256);
        let captions = selection.role.captions().then_some(&captions_binding);
        let share = selection.role.share().then_some(&request.share);
        let filter = canonical_sha256(&("aniflow.variant-filters/v1", &common, watermark, captions))?;
        let encode = canonical_sha256(&(
            "aniflow.variant-encode/v1",
            &filter,
            &encoder,
            share,
            selection.audio,
        ))?;
        let media = canonical_sha256(&(
            "aniflow.variant-media/v1",
            &encode,
            &request.delivery.delivery_metadata,
        ))?;
        let output = canonical_sha256(&(
            "aniflow.variant-output/v1",
            &media,
            selection,
            &request.output_directory,
        ))?;
        let passes = if selection.role.share() { 2 } else { 1 };
        let upper = if selection.role.share() {
            request.share.as_ref().unwrap().exclusive_maximum_bytes - 1
        } else {
            request.delivery.maximum_output_bytes
        };
        retained_bytes = retained_bytes
            .checked_add(upper)
            .ok_or_else(|| state("variant retained-output bound overflow"))?;
        if let Some(group) = groups.iter_mut().find(|group| group.encode_group_sha256 == encode) {
            group.variant_ids.push(selection.id.clone());
        } else {
            groups.push(CompatibleEncodeGroup {
                encode_group_sha256: encode.clone(),
                variant_ids: vec![selection.id.clone()],
                pass_count: passes,
            });
        }
        let pending = VariantReadiness::PendingOwnerSupport;
        variants.push(VariantOutputPlan {
            selection: selection.clone(),
            media_binding_sha256: media,
            output_binding_sha256: output,
            encode_group_sha256: encode,
            filter_chain_sha256: filter.clone(),
            pass_count: passes,
            pass_filter_chain_sha256: vec![filter; usize::from(passes)],
            retained_output_upper_bound_bytes: upper,
            actual_final_bytes: None,
            actual_final_sha256: None,
            steps: vec![
                step(VariantPhase::Branding, selection.role.watermark(),
                    if matches!(request.schema.as_str(),REQUEST_SCHEMA_V5|REQUEST_SCHEMA_V6|REQUEST_SCHEMA_V7|REQUEST_SCHEMA_V8) {VariantReadiness::PendingNativePlan}else{pending},
                    if request.schema==REQUEST_SCHEMA_V8 {"explicit PNG-caption share coordinator v9 binds one genuine compositor through every capped pass/retry; siblings retain independent owners"}
                    else if request.schema==REQUEST_SCHEMA_V7 {"explicit PNG share coordinator v8 binds the identical PNG graph in every pass/retry and validates final post-mux bytes"}
                    else if request.schema==REQUEST_SCHEMA_V6 {"explicit PNG-caption coordinator v7 binds the exact logo/font/compositor preview; no review is inherited"}
                    else if request.schema==REQUEST_SCHEMA_V5 {"explicit image coordinator v6 must bind the pinned PNG/sRGB/straight-alpha native owner; declaration alone admits no image settings"}
                    else {"#252 must admit typed settings, fonts and the exact native overlay"}),
                step(VariantPhase::Captions, selection.role.captions(),
                    if matches!(request.schema.as_str(), REQUEST_SCHEMA_V2 | REQUEST_SCHEMA_V3 | REQUEST_SCHEMA_V4 | REQUEST_SCHEMA_V6 | REQUEST_SCHEMA_V8) { VariantReadiness::PendingNativePlan } else { pending },
                    if request.schema == REQUEST_SCHEMA_V8 {
                        "explicit PNG-caption share v4 and optional full caption owner require the same genuine current combined preview"
                    } else if request.schema == REQUEST_SCHEMA_V6 {
                        "explicit PNG-caption v4 owner requires one genuine current PNG/font/SRT preview and independent final review"
                    } else if request.schema == REQUEST_SCHEMA_V4 {
                        "explicit current caption-share owner requires one genuine compositor preview for every capped pass/retry"
                    } else if request.schema == REQUEST_SCHEMA_V3 {
                        "explicit combined master-caption v3 owner requires a genuine current combined preview and separate final creative review"
                    } else if request.schema == REQUEST_SCHEMA_V2 {
                        "explicit master-caption v2 owner requires current supplied preview/review and a separately accepted native child"
                    } else { "existing caption preview/review remains required; fused clean-master encoding is not implemented" }),
                step(VariantPhase::Color, false, pending, ""),
                step(VariantPhase::InvisibleMark, false, pending, ""),
                step(VariantPhase::FinalEncode, true,
                    if matches!(request.schema.as_str(),REQUEST_SCHEMA_V5|REQUEST_SCHEMA_V6|REQUEST_SCHEMA_V7|REQUEST_SCHEMA_V8) {VariantReadiness::PendingNativePlan}else{pending},
                    "one final lossy derivative from the accepted master; #254 owns selected two-pass/retry work; no intermediate branded H.264"),
                step(VariantPhase::MetadataMux, request.delivery.delivery_metadata.is_some(),
                    VariantReadiness::PendingNativePlan, "existing metadata owner must bind the actual accepted encode"),
                step(VariantPhase::Credentials, false, pending, ""),
                step(VariantPhase::FinalValidation, true, VariantReadiness::PendingNativePlan,
                    "existing native owners must observe full media, final hash/bytes and selected exclusive share cap"),
                step(VariantPhase::FinalReview, true, VariantReadiness::PendingSuppliedReview,
                    "separate exact-final-file and destination review; preview approval is insufficient"),
            ],
        });
    }
    let payload = VariantPlanPayload {
        request: request.clone(),
        accepted_completion_id: completion.completion_id.clone(),
        original_source: original.clone(),
        archival_master: master.clone(),
        components,
        captions_binding_sha256: captions_binding,
        variants,
        compatible_encode_groups: groups,
        retained_outputs_upper_bound_bytes: retained_bytes,
        peak_working_bytes: None,
        free_space_observed: false,
        extraction_or_upscale_requested: false,
        execution_available: false,
        acceptance_scope: "read_only_intent_only; groups_are_not_native_reuse; no_output_review_or_publication_acceptance".into(),
    };
    let schema = match request.schema.as_str() { REQUEST_SCHEMA_V8 => PLAN_SCHEMA_V8, REQUEST_SCHEMA_V7 => PLAN_SCHEMA_V7, REQUEST_SCHEMA_V6 => PLAN_SCHEMA_V6, REQUEST_SCHEMA_V5 => PLAN_SCHEMA_V5, REQUEST_SCHEMA_V4 => PLAN_SCHEMA_V4, REQUEST_SCHEMA_V3 => PLAN_SCHEMA_V3, REQUEST_SCHEMA_V2 => PLAN_SCHEMA_V2, _ => PLAN_SCHEMA };
    Ok(VariantProjectPlan {
        schema: schema.into(),
        project_sha256: canonical_sha256(&(schema, &payload))?,
        payload,
    })
}

fn observed_components(request: &VariantProjectRequest) -> Result<Vec<FinishingComponent>> {
    let mut components = Vec::new();
    for settings in std::iter::once(&request.delivery).chain(
        request.captions.iter().filter(|_| request.variants.iter().any(|v| v.role.captions()))
            .map(|captions| &captions.configuration.settings),
    ) {
        for (pin, (sha256, byte_count)) in [&settings.ffmpeg, &settings.ffprobe]
            .into_iter()
            .zip(crate::video_assembly::observe_components(settings)?)
        {
            if byte_count == 0 {
                return Err(crate::Error::new(
                    crate::ErrorCategory::Dependency,
                    "variant tool pins must identify nonempty executable files",
                ));
            }
            components.push(FinishingComponent { path: pin.executable.clone(), sha256, byte_count });
        }
    }
    components.sort_by(|a, b| a.path.cmp(&b.path));
    components.dedup();
    Ok(components)
}

fn caption_binding(request: &VariantProjectRequest, master: &FinalVideoArtifact) -> Result<Option<String>> {
    if !request.variants.iter().any(|variant| variant.role.captions()) {
        return Ok(None);
    }
    let captions = request.captions.as_ref().ok_or_else(|| state("selected captions are missing"))?;
    let lyrics = lyrics::observe_delivery(
        &captions.lyrics_run_directory,
        &captions.lyrics_delivery_directory,
    )?;
    if lyrics.delivery.delivery_extent != master.video_interval {
        return Err(state("caption lyrics must bind the complete accepted master interval"));
    }
    let font = crate::subtitle_delivery::observe_font(&captions.configuration.font)?;
    Ok(Some(canonical_sha256(&(captions, &lyrics, font))?))
}

fn inspect_directory_ancestor(path: &Path) -> Result<()> {
    let mut ancestor = path;
    loop {
        match std::fs::symlink_metadata(ancestor) {
            Ok(_) => {
                workspace::require_existing_canonical(ancestor)?;
                if !ancestor.is_dir() {
                    return Err(state("variant output ancestors must be directories"));
                }
                return Ok(());
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                ancestor = ancestor.parent().ok_or_else(|| state("variant output root has no parent"))?;
            }
            Err(_) => return Err(state("cannot inspect variant output ancestor")),
        }
    }
}

fn inspect_output_root(request: &VariantProjectRequest) -> Result<()> {
    inspect_directory_ancestor(&request.output_directory)?;
    for variant in &request.variants {
        let path = request.output_directory.join(&variant.output_path);
        inspect_directory_ancestor(path.parent().ok_or_else(|| state("variant output has no parent"))?)?;
        match std::fs::symlink_metadata(&path) {
            Ok(_) => return Err(state("variant output already exists; no replacement is planned")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(state("cannot inspect planned variant output")),
        }
    }
    Ok(())
}

/// Reobserve current native parent/components without granting output replacement.
/// Coordinator resume separately verifies every retained mapped output.
pub(crate) fn observe_plan(request: &VariantProjectRequest, token: &CancellationToken) -> Result<VariantProjectPlan> {
    if token.is_cancelled() { return Err(state("variant planning cancelled")); }
    request.validate()?;
    workspace::require_existing_canonical(&request.video_run_directory)?;
    inspect_directory_ancestor(&request.output_directory)?;
    let completion = final_video::observe(&request.video_run_directory)?;
    let master = completion.artifacts.iter()
        .find(|artifact| artifact.artifact_id == request.master_artifact_id)
        .ok_or_else(|| state("selected archival master is missing"))?;
    let components = observed_components(request)?;
    let captions = caption_binding(request, master)?;
    let result = resolve(request, &completion, components.clone(), captions.clone())?;
    if final_video::observe(&request.video_run_directory)? != completion
        || observed_components(request)? != components
        || caption_binding(request, master)? != captions || token.is_cancelled() {
        return Err(state("variant source, components or reviewed lyrics changed during planning"));
    }
    Ok(result)
}

/// Genuinely read-only creation plan; occupied outputs still refuse.
pub fn plan(request: &VariantProjectRequest, token: &CancellationToken) -> Result<VariantProjectPlan> {
    if token.is_cancelled() { return Err(state("variant planning cancelled")); }
    request.validate()?;
    workspace::require_existing_canonical(&request.video_run_directory)?;
    inspect_output_root(request)?;
    let result = observe_plan(request, token)?;
    inspect_output_root(request)?;
    Ok(result)
}

#[cfg(test)]
mod tests;
