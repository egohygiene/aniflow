//! Explicit archival-master caption profile; legacy caption v1 stays separate.
use super::*;
use crate::final_video::{FinalVideoArtifact, FinalVideoVariant};
use crate::temporal::RationalTime;
use serde::{Deserialize, Serialize};

pub const MASTER_REQUEST_SCHEMA: &str = "aniflow.caption-request/v2";
pub const MASTER_CONFIGURATION_SCHEMA: &str = "aniflow.caption-configuration/v2";
pub const MASTER_OPERATION_SCHEMA: &str = "aniflow.caption-operation/v2";
pub const MASTER_DELIVERY_SCHEMA: &str = "aniflow.caption-delivery-report/v2";
pub const MASTER_REPORT_SCHEMA: &str = "aniflow.caption-master-delivery-report/v1";
pub(crate) const MASTER_PIXEL_POLICY: &str =
    "direct_archival_master_drawtext_burn_in_and_single_H264_encode; original_frame_identity_not_asserted";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasterCaptionMetadata {
    pub receipt: crate::delivery_metadata::MetadataPrivateReceipt,
    pub container: crate::delivery_metadata::mp4::Mp4MetadataObservation,
}

/// The nested delivery has its own v2 identifier; it never impersonates a v1
/// report. Native metadata/container evidence is mandatory for this profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasterCaptionDeliveryReport {
    pub schema: String,
    pub delivery: CaptionDeliveryReport,
    pub metadata: MasterCaptionMetadata,
}

/// Serializes legacy status without an added tag or fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum CaptionDeliveryObservation {
    Legacy(CaptionDeliveryReport),
    Master(MasterCaptionDeliveryReport),
    Branded(MasterCaptionDeliveryReport),
    Png(MasterCaptionDeliveryReport),
}
impl CaptionDeliveryObservation {
    #[must_use]
    pub fn delivery(&self) -> &CaptionDeliveryReport {
        match self { Self::Legacy(value) => value, Self::Master(value) | Self::Branded(value) | Self::Png(value) => &value.delivery }
    }
    #[must_use]
    pub fn metadata(&self) -> Option<&MasterCaptionMetadata> {
        match self { Self::Legacy(_) => None, Self::Master(value) | Self::Branded(value) | Self::Png(value) => Some(&value.metadata) }
    }
}

impl CaptionRequest {
    #[must_use]
    pub fn is_archival_master_profile(&self) -> bool {
        matches!(self.schema.as_str(), MASTER_REQUEST_SCHEMA | super::branded::REQUEST_SCHEMA | super::image::REQUEST_SCHEMA)
    }
}
impl CaptionOperation {
    pub(crate) fn is_archival_master_profile(&self) -> bool {
        self.request.is_archival_master_profile()
    }
}

/// Pure source-profile check. Current completion, source bytes and complete
/// native observations remain the existing owners' responsibilities.
pub(crate) fn check_master_source(source: &FinalVideoArtifact, configuration: &CaptionConfiguration) -> Result<()> {
    if configuration.schema != MASTER_CONFIGURATION_SCHEMA
        || configuration.mode != CaptionMode::BurnIn
        || configuration.settings.delivery_metadata.is_none()
        || source.variant != FinalVideoVariant::CleanArchivalMaster
        || source.video_codec != "ffv1"
        || !matches!(source.pixel_format.as_str(), "bgr0" | "rgb24" | "gbrp")
        || source.color_primaries != "bt709" || source.color_transfer != "bt709"
        || !matches!(source.color_matrix.as_str(), "rgb" | "gbr")
        || source.color_range != "pc"
        || !crate::final_video::square_pixels(&source.sample_aspect_ratio)
        || source.orientation_degrees != 0 || source.video_interval.start != RationalTime::ZERO
        || source.frame_count == 0 || source.frame_count > 100_000
        || source.byte_count == 0 || source.byte_count > configuration.settings.maximum_source_bytes
        || u64::from(source.width) * u64::from(source.height) > configuration.settings.maximum_pixels
        || configuration.style.bottom_margin >= source.height
        || source.audio.as_ref().is_some_and(|audio| {
            audio.codec != "aac" || audio.profile != "LC" || audio.sample_rate_hz != 48_000
                || !matches!((audio.channels, audio.channel_layout.as_str()), (1, "mono") | (2, "stereo"))
        })
    {
        return Err(invalid("caption v2 requires the exact clean FFV1 RGB/BT709 master, burn-in, explicit metadata policy and optional copied 48k AAC"));
    }
    crate::destination::video::resolve_geometry(source.width, source.height,
        &crate::destination::video::GeometryRule::ExactAspect { width: source.width, height: source.height }, false)?;
    Ok(())
}

pub(crate) fn validate_request_paths(request: &CaptionRequest) -> Result<()> {
    for path in [
        &request.video_run_directory, &request.lyrics_run_directory, &request.lyrics_delivery_directory,
        &request.configuration.font.file, &request.configuration.settings.ffmpeg.executable,
        &request.configuration.settings.ffprobe.executable,
    ] {
        let value = path.to_str().ok_or_else(|| invalid("caption v2 paths require normalized absolute UTF-8"))?;
        if !path.is_absolute() || value.len() > 4096 || value.chars().any(char::is_control)
            || value.split(['/', '\\']).any(|part| matches!(part, "." | ".."))
        {
            return Err(invalid("caption v2 paths require finite normalized absolute UTF-8 without traversal"));
        }
    }
    Ok(())
}
pub(crate) fn request_shape(value: &serde_json::Value) -> Result<()> {
    let object = |v: Option<&serde_json::Value>| v.is_some_and(serde_json::Value::is_object);
    let cfg = value.get("configuration");
    let settings = cfg.and_then(|v| v.get("settings"));
    let metadata = settings.and_then(|v| v.get("delivery_metadata"));
    if !value.is_object() || !object(cfg) || !object(settings)
        || !object(cfg.and_then(|v| v.get("font"))) || !object(cfg.and_then(|v| v.get("style")))
        || !cfg.and_then(|v| v.get("mode")).is_some_and(serde_json::Value::is_string)
        || !object(settings.and_then(|v| v.get("ffmpeg"))) || !object(settings.and_then(|v| v.get("ffprobe")))
        || !object(metadata) || !object(metadata.and_then(|v| v.get("approved")))
        || !metadata.and_then(|v| v.get("mode")).is_some_and(serde_json::Value::is_string)
    {
        return Err(invalid("caption v2 JSON requires closed object records and string mode selections"));
    }
    Ok(())
}

#[cfg(test)]
mod tests;

pub(crate) fn validate_configuration_paths(configuration: &CaptionConfiguration) -> Result<()> {
    for path in [&configuration.font.file, &configuration.settings.ffmpeg.executable,
        &configuration.settings.ffprobe.executable] {
        let value = path.to_str().ok_or_else(|| invalid("caption v2 configuration paths require UTF-8"))?;
        if !path.is_absolute() || value.len() > 4096 || value.chars().any(char::is_control)
            || value.split(['/', '\\']).any(|part| matches!(part, "." | ".."))
        {
            return Err(invalid("caption v2 configuration requires finite normalized absolute paths"));
        }
    }
    Ok(())
}
