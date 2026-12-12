//! Closed sharing profile; the byte cap is exclusive and never a truncation flag.
use super::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const SHARE_EXCLUSIVE_BYTES: u64 = 105_000_000;
pub const REQUEST_SCHEMA: &str = "aniflow.share-video-request/v1";
pub const OPERATION_SCHEMA: &str = "aniflow.share-video-operation/v1";
pub const REPORT_SCHEMA: &str = "aniflow.share-video-report/v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum ShareAudio {
    /// Preserve accepted AAC-LC packets, or preserve an actually silent source.
    /// The rate is a planning reserve, never an AAC encoder target.
    CopyAcceptedAacOrSilent { reserve_bits_per_second: u64, extra_bytes: u64 },
    RequireSilent,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharePolicy {
    pub exclusive_maximum_bytes: u64,
    pub overhead_parts_per_million: u32,
    pub audio: ShareAudio,
    pub minimum_video_bits_per_second: u64,
    pub maximum_video_bits_per_second: u64,
    pub maximum_attempts: u8,
    pub retry_safety_parts_per_million: u32,
    pub maximum_candidate_bytes: u64,
    pub maximum_pass_log_bytes: u64,
    pub overall_timeout_milliseconds: u64,
}
impl Default for SharePolicy {
    fn default() -> Self {
        Self {
            exclusive_maximum_bytes: SHARE_EXCLUSIVE_BYTES,
            overhead_parts_per_million: 50_000,
            audio: ShareAudio::CopyAcceptedAacOrSilent { reserve_bits_per_second: 192_000, extra_bytes: 65_536 },
            minimum_video_bits_per_second: 100_000,
            maximum_video_bits_per_second: 100_000_000,
            maximum_attempts: 3,
            retry_safety_parts_per_million: 50_000,
            maximum_candidate_bytes: 210_000_000,
            maximum_pass_log_bytes: 67_108_864,
            overall_timeout_milliseconds: 3_600_000,
        }
    }
}
impl SharePolicy {
    pub fn validate(&self) -> Result<()> {
        if !(1_000_000..=2_147_483_648).contains(&self.exclusive_maximum_bytes)
            || !(1..=250_000).contains(&self.overhead_parts_per_million)
            || self.minimum_video_bits_per_second < 100_000
            || self.minimum_video_bits_per_second > self.maximum_video_bits_per_second
            || self.maximum_video_bits_per_second > 500_000_000
            || !(1..=4).contains(&self.maximum_attempts)
            || !(1..=250_000).contains(&self.retry_safety_parts_per_million)
            || self.maximum_candidate_bytes < self.exclusive_maximum_bytes
            || self.maximum_candidate_bytes > 4_294_967_296
            || !(65_536..=268_435_456).contains(&self.maximum_pass_log_bytes)
            || !(1..=21_600_000).contains(&self.overall_timeout_milliseconds)
        {
            return Err(invalid("unsupported finite exclusive share size/rate/attempt/resource policy"));
        }
        if let ShareAudio::CopyAcceptedAacOrSilent { reserve_bits_per_second, extra_bytes } = &self.audio {
            if !(8_000..=2_000_000).contains(reserve_bits_per_second) || *extra_bytes > 16_777_216 {
                return Err(invalid("copied AAC reserve must be explicit and finite; it never requests reencoding"));
            }
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareConfiguration {
    pub schema: String,
    pub tools: crate::video_assembly::AssemblyConfiguration,
    pub policy: SharePolicy,
    pub watermark: Option<crate::creator_watermark::text::TextSettings>,
}
impl ShareConfiguration {
    pub fn validate(&self) -> Result<()> {
        self.tools.validate()?;
        self.policy.validate()?;
        if let Some(w)=&self.watermark {w.validate()?;}
        if self.schema != "aniflow.share-video-configuration/v1"
            || self.tools.maximum_output_bytes < self.policy.maximum_candidate_bytes
            || self.tools.delivery_metadata.is_none()
            || self.tools.preset!="medium"
        {
            return Err(invalid("share requires explicit tools, sufficient candidate allowance and delivery metadata policy"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareRequest {
    pub schema: String,
    pub source_run_directory: PathBuf,
    pub artifact_id: String,
    /// One portable basename under the isolated run, never an external output.
    pub output_name: String,
    pub configuration: ShareConfiguration,
    pub provider_executable: PathBuf,
    /// Only the explicit reviewed-caption v2 profile carries this selection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captions: Option<super::captioned::CaptionSelection>,
    /// Pinned image branding only in explicit share v3.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creator_image: Option<crate::creator_watermark::image::Configuration>,
}
impl ShareRequest {
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 65_536 { return Err(invalid("share request exceeds 64 KiB")); }
        let shape: serde_json::Value = serde_json::from_slice(bytes)
            .map_err(|_| invalid("share requires complete closed JSON"))?;
        if !shape.is_object() || !shape.get("configuration").is_some_and(serde_json::Value::is_object) {
            return Err(invalid("share requires object request/configuration records"));
        }
        super::captioned::request_shape(&shape)?;
        super::image::request_shape(&shape)?;
        let config=&shape["configuration"];
        let objects=[&config["tools"], &config["tools"]["ffmpeg"], &config["tools"]["ffprobe"],
            &config["policy"], &config["policy"]["audio"], &config["tools"]["delivery_metadata"],
            &config["tools"]["delivery_metadata"]["approved"]];
        if objects.iter().any(|v| !v.is_object()) || config.get("watermark").is_none()
            || !(config["watermark"].is_null() || config["watermark"].is_object())
            || !config["policy"]["audio"]["mode"].is_string()
            || !config["tools"]["delivery_metadata"]["mode"].is_string()
        {
            return Err(invalid("share requires closed object records and an explicit nullable watermark"));
        }
        if let Some(w)=config["watermark"].as_object() {
            if !w.get("font").is_some_and(serde_json::Value::is_object)
                || w.get("style").is_some_and(|s|!s.is_object() || !s["position"].is_string()) {
                return Err(invalid("share watermark requires an object font pin"));
            }
        }
        let value: Self = serde_json::from_slice(bytes).map_err(|_| invalid("share request does not match the closed contract"))?;
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> Result<()> {
        self.configuration.validate()?;
        super::captioned::validate_request(self)?;
        super::image::validate_request(self)?;
        let mut paths=vec![self.source_run_directory.as_path(),self.provider_executable.as_path(),
            self.configuration.tools.ffmpeg.executable.as_path(),self.configuration.tools.ffprobe.executable.as_path()];
        if let Some(w)=&self.configuration.watermark {paths.push(w.font.file.as_path());}
        for path in paths {
            let text=path.to_str().ok_or_else(||invalid("share paths require UTF-8"))?;
            if text.chars().any(char::is_control) || text.split('/').any(|v|matches!(v,"."|".."))
                || path.components().any(|c|matches!(c,std::path::Component::ParentDir|std::path::Component::CurDir)) {
                return Err(invalid("share paths cannot contain traversal, dot segments or controls"));
            }
        }
        if !matches!(self.schema.as_str(), REQUEST_SCHEMA | super::captioned::REQUEST_SCHEMA_V2 | super::image::REQUEST_SCHEMA_V3 | super::image_captioned::REQUEST_SCHEMA_V4) || self.artifact_id.is_empty() || self.artifact_id.len() > 64
            || !self.source_run_directory.is_absolute() || !self.provider_executable.is_absolute()
            || self.output_name.is_empty() || self.output_name.len() > 240
            || self.output_name.chars().any(char::is_control)
            || self.output_name.contains(['/', '\\', ':'])
            || self.output_name.starts_with('.') || self.output_name.ends_with(" .mp4") || !self.output_name.ends_with(".mp4")
        { return Err(invalid("share requires an exact accepted source and one new MP4 basename")); }
        let stem=self.output_name.split('.').next().unwrap_or_default().trim_end_matches([' ','.']).to_ascii_uppercase();
        if matches!(stem.as_str(),"CON"|"PRN"|"AUX"|"NUL"|"COM1"|"COM2"|"COM3"|"COM4"|"COM5"|"COM6"|"COM7"|"COM8"|"COM9"|"LPT1"|"LPT2"|"LPT3"|"LPT4"|"LPT5"|"LPT6"|"LPT7"|"LPT8"|"LPT9") {
            return Err(invalid("share output is a reserved portable filename"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareBudget {
    pub video_duration: crate::temporal::RationalTime,
    pub audio_duration: Option<crate::temporal::RationalTime>,
    pub accepted_maximum_bytes: u64,
    pub payload_allowance_bytes: u64,
    pub audio_reserve_bytes: u64,
    pub initial_video_bits_per_second: u64,
    pub estimate_is_size_guarantee: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharePayload {
    pub request: ShareRequest,
    pub source: crate::final_video::FinalVideoHandoff,
    pub artifact: crate::final_video::FinalVideoArtifact,
    pub geometry: super::super::ResolvedGeometry,
    pub budget: ShareBudget,
    pub watermark: Option<crate::creator_watermark::text::TextBinding>,
    pub filter_identity_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captions: Option<crate::subtitle_delivery::CaptionOperation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creator_image: Option<crate::creator_watermark::image::ImageBinding>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareIntent {
    pub schema: String,
    pub intent_sha256: String,
    pub payload: SharePayload,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareOperation {
    pub schema: String,
    pub intent: ShareIntent,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareAttempt {
    pub ordinal: u8,
    pub video_bits_per_second: u64,
    pub pass_filter_identity_sha256: Vec<String>,
    pub final_candidate_bytes: u64,
    pub final_candidate_sha256: String,
    pub pass_logs: Vec<PassLogIdentity>,
    pub under_exclusive_cap: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PassLogIdentity {
    pub name: String,
    pub sha256: String,
    pub byte_count: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareReport {
    pub schema: String,
    pub operation: ShareOperation,
    pub provider_lock_sha256: String,
    pub output_sha256: String,
    pub output_bytes: u64,
    pub media: super::super::VideoExportMedia,
    pub attempts: Vec<ShareAttempt>,
    pub observed_copied_audio_payload_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creator_image_decode: Option<crate::creator_watermark::image::DecodedImage>,
    pub quality_approval: String,
    pub publication_authority: String,
}
