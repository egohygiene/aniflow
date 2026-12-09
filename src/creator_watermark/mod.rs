//! Selected visible creator text, distinct from authorship/publication proof.
pub mod text;
pub mod image;
pub(crate) mod native;
mod intent;
mod provider;
mod runtime;
pub use intent::{intent, recheck};
pub use runtime::{completion, observe, plan, resume, run};
pub(crate) use runtime::{accepted, accepted_native};
pub(crate) use runtime::run_at;
pub use provider::execute_invocation;

use crate::destination::local;
use crate::destination::video::{ResolvedGeometry, VideoExportMedia};
use crate::final_video::{FinalVideoArtifact, FinalVideoHandoff};
use crate::provider::{canonical_json_bytes, canonical_sha256};
use crate::video_assembly::AssemblyConfiguration;
use crate::{Error, ErrorCategory, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const PROVIDER_ID: &str = "org.egohygiene.aniflow.creator-text-watermark";
pub const CAPABILITY_ID: &str = "aniflow/render-creator-text";
pub const REQUEST_SCHEMA: &str = "aniflow.creator-text-request/v1";
pub const INTENT_SCHEMA: &str = "aniflow.creator-text-intent/v1";
pub const OPERATION_SCHEMA: &str = "aniflow.creator-text-operation/v1";
pub const REPORT_SCHEMA: &str = "aniflow.creator-text-report/v1";
pub(crate) const REPORT_BYTES: u64 = 67_108_864;

pub(crate) fn invalid(message: &str) -> Error {
    Error::new(ErrorCategory::Input, message)
}
pub(crate) fn cancelled(token: &crate::CancellationToken) -> Result<()> {
    if token.is_cancelled() {
        Err(Error::new(ErrorCategory::Execution, "creator watermark operation cancelled"))
    } else { Ok(()) }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Configuration {
    pub schema: String,
    pub tools: AssemblyConfiguration,
    pub text: text::TextSettings,
}
impl Configuration {
    pub fn validate(&self) -> Result<()> {
        self.tools.validate()?;
        self.text.validate()?;
        if self.schema != "aniflow.creator-text-configuration/v1"
            || self.tools.delivery_metadata.is_none()
            || self.tools.delivery_crf != 18 || self.tools.preset != "medium"
        {
            return Err(invalid("initial creator text profile requires explicit metadata policy and H264 CRF18/medium"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub source_run_directory: PathBuf,
    pub artifact_id: String,
    pub configuration: Configuration,
    pub provider_executable: PathBuf,
}

impl Request {
    /// Read a bounded regular request without following a final symlink.
    pub fn load(path: impl AsRef<std::path::Path>) -> Result<Self> {
        use std::io::Read as _;
        let file = crate::audio_inspection::process::open_regular(path.as_ref())
            .map_err(|_| invalid("creator text request requires an available regular nonsymlink file"))?;
        let metadata = file.metadata().map_err(|_| invalid("creator text request metadata unavailable"))?;
        if metadata.len() > 65_536 {
            return Err(invalid("creator text request exceeds 64 KiB"));
        }
        let mut data = Vec::new();
        file.take(65_537).read_to_end(&mut data)
            .map_err(|_| invalid("creator text request cannot be read"))?;
        Self::from_json_slice(&data)
    }

    pub fn validate(&self) -> Result<()> {
        self.configuration.validate()?;
        let absolute = |path: &std::path::Path| path.is_absolute()
            && path.to_str().is_some_and(|text| !text.chars().any(char::is_control)
                && !text.split('/').any(|part| matches!(part, "." | "..")));
        if self.schema != REQUEST_SCHEMA || self.artifact_id.is_empty() || self.artifact_id.len() > 64
            || !absolute(&self.source_run_directory) || !absolute(&self.provider_executable)
            || !absolute(&self.configuration.tools.ffmpeg.executable)
            || !absolute(&self.configuration.tools.ffprobe.executable)
            || !absolute(&self.configuration.text.font.file)
        {
            return Err(invalid("creator text requires an exact accepted artifact and normalized absolute local paths"));
        }
        Ok(())
    }

    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 65_536 {
            return Err(invalid("creator text request exceeds 64 KiB"));
        }
        let value: serde_json::Value = crate::provider::decode_json(bytes, "creator text request")
            .map_err(|_| invalid("creator text request must be closed finite JSON"))?;
        let config = value.get("configuration");
        let object = |v: Option<&serde_json::Value>| v.is_some_and(serde_json::Value::is_object);
        let tools = config.and_then(|v| v.get("tools"));
        let text = config.and_then(|v| v.get("text"));
        let metadata = tools.and_then(|v| v.get("delivery_metadata"));
        let style = text.and_then(|v| v.get("style"));
        if !value.is_object() || !object(config) || !object(tools) || !object(text)
            || !object(tools.and_then(|v| v.get("ffmpeg")))
            || !object(tools.and_then(|v| v.get("ffprobe")))
            || !object(metadata)
            || !metadata.and_then(|v| v.get("mode")).is_some_and(serde_json::Value::is_string)
            || !object(metadata.and_then(|v| v.get("approved")))
            || !object(text.and_then(|v| v.get("font")))
            || style.is_some_and(|v| !v.is_object()
                || !v.get("position").is_some_and(serde_json::Value::is_string))
        {
            return Err(invalid("creator text JSON requires object records and a string position"));
        }
        let request: Self = crate::provider::decode_json(bytes, "creator text request")
            .map_err(|_| invalid("creator text request does not match the closed contract"))?;
        request.validate()?;
        Ok(request)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntentPayload {
    pub request: Request,
    pub source: FinalVideoHandoff,
    pub artifact: FinalVideoArtifact,
    pub geometry: ResolvedGeometry,
    pub text: text::TextBinding,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Intent {
    pub schema: String,
    pub intent_sha256: String,
    pub payload: IntentPayload,
    pub drawtext_capability: String,
    pub creative_review: String,
    pub publication_authority: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    pub schema: String,
    pub intent: Intent,
}

impl Operation {
    pub(crate) fn validate(&self) -> Result<()> {
        let p = &self.intent.payload;
        p.request.validate()?;
        intent::check_source(&p.artifact, &p.request.configuration)?;
        p.text.validate()?;
        if self.schema != OPERATION_SCHEMA || self.intent.schema != INTENT_SCHEMA
            || self.intent.intent_sha256 != canonical_sha256(p)?
            || !p.source.artifacts.contains(&p.artifact)
            || p.request.artifact_id != p.artifact.artifact_id
            || p.text.payload.settings != p.request.configuration.text
            || p.text.payload.width != p.artifact.width || p.text.payload.height != p.artifact.height
            || p.geometry != intent::geometry(&p.artifact)?
            || self.intent.drawtext_capability != "not_probed_by_read_only_intent"
            || self.intent.creative_review != "awaiting; cmap/metrics are not shaping or visual approval"
            || self.intent.publication_authority != "none"
            || canonical_json_bytes(self)?.len() > 262_144
        {
            return Err(invalid("creator text operation differs from exact source/filter/asset intent"));
        }
        Ok(())
    }

    fn reference() -> crate::ConfigurationSchemaReference {
        crate::ConfigurationSchemaReference {
            id: OPERATION_SCHEMA.into(), version: "1.0.0".into(),
            sha256: local::hash(include_bytes!("../../docs/contracts/creator-text-operation-v1.schema.json")),
        }
    }
    pub(crate) fn configuration(&self) -> Result<crate::ProviderConfiguration> {
        self.validate()?;
        let value = serde_json::to_value(self).map_err(|_| invalid("cannot serialize creator text operation"))?;
        crate::ProviderConfiguration::new(
            crate::ProviderReference { id: PROVIDER_ID.into(), version: "1.0.0".into() },
            crate::CapabilityReference { id: CAPABILITY_ID.into(), version: "1.0.0".into() },
            Self::reference(),
            value.as_object().ok_or_else(|| invalid("creator text operation must be an object"))?
                .iter().map(|(k,v)| (k.clone(),v.clone())).collect(),
        )
    }
    pub(crate) fn manifest(&self) -> Result<crate::ProviderManifest> {
        self.validate()?;
        let tools = &self.intent.payload.request.configuration.tools;
        let port = |name: &str, media: &str, role: &str, stream: &str| serde_json::json!({
            "name":name,"artifact_type":media,"artifact_role":role,"stream_role":stream,
            "cardinality":"one","immutable":true
        });
        let value = serde_json::json!({
            "schema":"aniflow.provider-manifest/v1",
            "provider":{"id":PROVIDER_ID,"version":"1.0.0","display_name":"aniflow selected creator text"},
            "configuration_schemas":[Self::reference()],
            "capabilities":[{
                "id":CAPABILITY_ID,"version":"1.0.0","kind":"assembler_encoder","configuration_schema":Self::reference(),
                "inputs":[port("source","video/mp4","temporal_source","video"),port("font","application/octet-stream","intermediate","attachment")],
                "outputs":[port("media","video/mp4","candidate_master","video"),port("evidence","application/vnd.aniflow.creator-text-report+json","validation_evidence","timed_metadata")],
                "batching":"whole_artifact","max_concurrency":1,
                "requirements":{"tools":crate::video_assembly::component_inventory(tools).tools.iter().map(|t|serde_json::json!({
                    "id":t.id,"version_requirement":format!("={}",t.version),"sha256":t.sha256
                })).collect::<Vec<_>>(),"codecs":[],"models":[],"compute":{"minimum_cpu_threads":1,"minimum_memory_mib":0,"minimum_storage_mib":0,"gpu":"forbidden","network":"forbidden"}},
                "behavior":{"determinism":"environment_dependent","fidelity":"lossy","cacheable":false,"content_changes":true,
                    "side_effects":["filesystem_read","filesystem_write","environment_read","subprocess"]},
                "lifecycle":{"progress":"none","cancellation":"process_signal"}
            }],
            "provenance":{"required":["input_digests","output_digests","pipeline_configuration","effective_configuration","provider_identity","capability_identity","tool_versions","codec_versions","model_identities","validation_evidence"]}
        });
        crate::ProviderManifest::from_json_slice(&canonical_json_bytes(&value)?)
    }
    pub(crate) fn output_limit(&self) -> u64 {
        self.intent.payload.request.configuration.tools.maximum_output_bytes
    }
    pub(crate) fn working_bytes(&self) -> Result<u64> {
        let p = &self.intent.payload;
        let value = p.artifact.byte_count.checked_mul(2)
            .and_then(|v| v.checked_add(self.output_limit().checked_mul(3)?))
            .and_then(|v| v.checked_add(REPORT_BYTES * 3 + 268_435_456))
            .and_then(|v| v.checked_add(p.text.font_byte_count().checked_mul(2)?))
            .and_then(|v| v.checked_add(p.text.text_byte_count().checked_mul(2)?))
            .ok_or_else(|| invalid("creator text working allowance overflow"))?;
        if value > p.request.configuration.tools.maximum_working_bytes {
            return Err(invalid("creator source/candidate/font/report allowance exceeds maximum_working_bytes"));
        }
        Ok(value)
    }
    pub(crate) fn selection(&self) -> crate::temporal::StreamSelection {
        let audio = self.intent.payload.artifact.audio.is_some();
        crate::temporal::StreamSelection {
            video_stream: Some(0), audio_stream: audio.then_some(1), no_audio: !audio,
            discard_streams: Vec::new(),
            audio_extent: audio.then_some(crate::temporal::AudioExtentPolicy::PreserveExact),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema: String,
    pub operation: Operation,
    pub provider_lock_sha256: String,
    pub output_sha256: String,
    pub output_bytes: u64,
    pub filter_sha256: String,
    pub clean_parent_role: String,
    pub output_role: String,
    pub media: VideoExportMedia,
    pub glyph_mapping_scope: String,
    pub creative_review: String,
    pub publication_authority: String,
}

pub(crate) fn read_document<T: serde::de::DeserializeOwned>(path: &std::path::Path) -> Result<T> {
    local::read_bounded(path, REPORT_BYTES)
}

#[cfg(test)]
mod tests;
