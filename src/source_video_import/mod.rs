//! Admit an explicit local MP4 through the existing native v3 runtime.
//! Imported processing history remains unattested; originals are never replaced.
mod provider;
pub(crate) mod runtime;
pub use provider::execute_invocation;
pub use runtime::{observe, plan, resume, run};
use crate::destination::local;
use crate::provider::{canonical_json_bytes, canonical_sha256};
use crate::video_assembly::AssemblyConfiguration;
use crate::{CancellationToken, Error, ErrorCategory, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const PROVIDER_ID: &str = "org.egohygiene.aniflow.source-video-import";
pub const CAPABILITY_ID: &str = "aniflow/import-source-video";
pub const REQUEST_SCHEMA: &str = "aniflow.source-video-import-request/v1";
pub const INTENT_SCHEMA: &str = "aniflow.source-video-import-intent/v1";
pub const OPERATION_SCHEMA: &str = "aniflow.source-video-import-operation/v1";
pub const REPORT_SCHEMA: &str = "aniflow.source-video-import-report/v1";
pub const OBSERVATION_SCHEMA: &str = "aniflow.source-video-import-observation/v1";
pub const OUTPUT_ARTIFACT_ID: &str = "imported_archival_master";
pub const OUTPUT_RELATIVE_PATH: &str = "artifacts/source-video-import/master.mp4";
pub const CONVERSION: &str = "scale=in_range=limited:out_range=full:in_color_matrix=bt709:out_color_matrix=bt709:flags=accurate_rnd+full_chroma_int,format=pix_fmts=bgr0,setsar=1";
pub const PRECISION_SCOPE: &str = "explicit BT709 limited YUV420p8 decoded source to full RGB8; lossless FFV1 only relative to that conversion; original compression and history remain unattested";
pub(crate) const REPORT_BYTES: u64 = 67_108_864;
pub(crate) fn invalid(message: &str) -> Error { Error::new(ErrorCategory::Input, message) }
pub(crate) fn cancelled(token: &CancellationToken) -> Result<()> {
    if token.is_cancelled() { Err(Error::new(ErrorCategory::Execution,"source-video import cancelled")) } else { Ok(()) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioSelection { AacStream1, NoAudio }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Configuration {
    pub schema: String,
    pub tools: AssemblyConfiguration,
    pub audio: AudioSelection,
}
impl Configuration {
    pub fn validate(&self) -> Result<()> {
        self.tools.validate()?;
        if self.schema != "aniflow.source-video-import-configuration/v1"
            || self.tools.delivery_metadata.is_none()
        { return Err(invalid("source-video import needs explicit metadata policy and pinned finite native tools")); }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub source_video: PathBuf,
    pub configuration: Configuration,
    pub provider_executable: PathBuf,
}
impl Request {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let value: serde_json::Value = local::read_bounded(path.as_ref(), 65_536)?;
        Self::from_json_slice(&canonical_json_bytes(&value)?)
    }
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 65_536 { return Err(invalid("source-video import request exceeds 64 KiB")); }
        let value: serde_json::Value = crate::provider::decode_json(bytes,"source-video import request")?;
        let object = |v: Option<&serde_json::Value>| v.is_some_and(serde_json::Value::is_object);
        let tools = value.get("configuration").and_then(|c|c.get("tools"));
        let metadata = tools.and_then(|c|c.get("delivery_metadata"));
        if !value.is_object() || !object(value.get("configuration")) || !object(tools)
            || !value.get("configuration").and_then(|c|c.get("audio")).is_some_and(serde_json::Value::is_string)
            || !object(tools.and_then(|c|c.get("ffmpeg"))) || !object(tools.and_then(|c|c.get("ffprobe")))
            || !object(metadata) || !object(metadata.and_then(|c|c.get("approved")))
        { return Err(invalid("source-video import requires closed JSON object records")); }
        let request: Self = crate::provider::decode_json(bytes,"source-video import request")?;
        request.validate()?;
        Ok(request)
    }
    pub fn validate(&self) -> Result<()> {
        self.configuration.validate()?;
        let absolute = |p: &Path| p.is_absolute() && p.to_str().is_some_and(|s|
            !s.chars().any(char::is_control) && s.len() <= 4096 && !s.split('/').any(|c|matches!(c,"."|"..")));
        if self.schema != REQUEST_SCHEMA || !absolute(&self.source_video)
            || !absolute(&self.provider_executable)
            || !absolute(&self.configuration.tools.ffmpeg.executable)
            || !absolute(&self.configuration.tools.ffprobe.executable)
        { return Err(invalid("source-video import requires explicit normalized absolute local paths")); }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntentPayload { pub request: Request, pub source_sha256: String, pub source_bytes: u64 }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Intent { pub schema: String, pub payload: IntentPayload, pub intent_sha256: String }
/// Read-only file identity and declared conversion; no media process or acceptance.
pub fn intent(request: &Request, token: &CancellationToken) -> Result<Intent> {
    cancelled(token)?;
    request.validate()?;
    let pin = crate::frame_io::identity(&request.source_video, request.configuration.tools.maximum_source_bytes)?;
    if pin.1 == 0 { return Err(invalid("source-video import refuses an empty source")); }
    let payload = IntentPayload { request:request.clone(),source_sha256:pin.0,source_bytes:pin.1 };
    cancelled(token)?;
    Ok(Intent { schema:INTENT_SCHEMA.into(),intent_sha256:canonical_sha256(&payload)?,payload })
}
pub fn recheck(expected: &Intent, token: &CancellationToken) -> Result<()> {
    if intent(&expected.payload.request,token)? != *expected { return Err(invalid("source-video import source or settings changed")); }
    Ok(())
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation { pub schema: String, pub intent: Intent }
impl Operation {
    pub(crate) fn validate(&self) -> Result<()> {
        let p = &self.intent.payload;
        p.request.validate()?;
        crate::provider::require_sha256(&p.source_sha256,"import source SHA256")?;
        if self.schema != OPERATION_SCHEMA || self.intent.schema != INTENT_SCHEMA
            || canonical_sha256(p)? != self.intent.intent_sha256 || p.source_bytes == 0
            || p.source_bytes > p.request.configuration.tools.maximum_source_bytes
            || canonical_json_bytes(self)?.len() > 262_144
        { return Err(invalid("source-video import operation differs from exact declared source intent")); }
        Ok(())
    }
    fn reference(&self) -> crate::ConfigurationSchemaReference {
        crate::ConfigurationSchemaReference { id:OPERATION_SCHEMA.into(),version:"1.0.0".into(),
            sha256:local::hash(include_bytes!("../../docs/contracts/source-video-import-operation-v1.schema.json")) }
    }
    pub(crate) fn configuration(&self) -> Result<crate::ProviderConfiguration> {
        self.validate()?;
        let value = serde_json::to_value(self).map_err(|_| invalid("cannot serialize source-video import operation"))?;
        crate::ProviderConfiguration::new(
            crate::ProviderReference { id: PROVIDER_ID.into(), version: "1.0.0".into() },
            crate::CapabilityReference { id: CAPABILITY_ID.into(), version: "1.0.0".into() },
            self.reference(),
            value.as_object().ok_or_else(|| invalid("source-video import operation must be an object"))?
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
            "provider":{"id":PROVIDER_ID,"version":"1.0.0","display_name":"aniflow selected source-video import"},
            "configuration_schemas":[self.reference()],
            "capabilities":[{
                "id":CAPABILITY_ID,"version":"1.0.0","kind":"assembler_encoder","configuration_schema":self.reference(),
                "inputs":[port("source","video/mp4","temporal_source","video")],
                "outputs":[port("media","video/mp4","candidate_master","video"),port("evidence","application/vnd.aniflow.source-video-import-report+json","validation_evidence","timed_metadata")],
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

    pub(crate) fn output_limit(&self) -> u64 { self.intent.payload.request.configuration.tools.maximum_output_bytes }
    pub(crate) fn working_bytes(&self) -> Result<u64> {
        let value = self.intent.payload.source_bytes.checked_mul(2)
            .and_then(|v|v.checked_add(self.output_limit().checked_mul(3)?))
            .and_then(|v|v.checked_add(REPORT_BYTES * 3 + 268_435_456))
            .ok_or_else(||invalid("source-video import working allowance overflow"))?;
        if value > self.intent.payload.request.configuration.tools.maximum_working_bytes
            { return Err(invalid("source-video import exceeds declared maximum_working_bytes")); }
        Ok(value)
    }
    pub(crate) fn selection(&self) -> crate::temporal::StreamSelection {
        let audio = self.intent.payload.request.configuration.audio == AudioSelection::AacStream1;
        crate::temporal::StreamSelection { video_stream:Some(0),audio_stream:audio.then_some(1),no_audio:!audio,
            discard_streams:Vec::new(), audio_extent:audio.then_some(crate::temporal::AudioExtentPolicy::PreserveExact) }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrameIdentity {
    pub schema: String,
    pub frame_count: u64,
    pub source_decoded_rgb8_sha256: String,
    pub master_decoded_rgb8_sha256: String,
}
impl FrameIdentity {
    pub(crate) fn validate(&self, count: u64) -> Result<()> {
        crate::provider::require_sha256(&self.source_decoded_rgb8_sha256,"source decoded RGB8")?;
        crate::provider::require_sha256(&self.master_decoded_rgb8_sha256,"master decoded RGB8")?;
        if self.schema != "aniflow.imported-master-frame-identity/v1" || count == 0 || count > 100_000
            || self.frame_count != count || self.source_decoded_rgb8_sha256 != self.master_decoded_rgb8_sha256
        { return Err(invalid("imported FFV1 master lacks complete decoded RGB8 identity")); }
        Ok(())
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
    pub output_artifact_id: String,
    pub output_relative_path: String,
    pub conversion: String,
    pub precision_scope: String,
    pub processing_history: String,
    pub frames: FrameIdentity,
    pub media: crate::destination::video::VideoExportMedia,
    pub creative_review: String,
    pub publication_authority: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub schema: String, pub run_directory: PathBuf, pub candidate_path: PathBuf,
    pub report_sha256: String, pub report_bytes: u64, pub report: Report,
}
pub(crate) fn read_document<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> { local::read_bounded(path,REPORT_BYTES) }
#[cfg(test)]
mod tests;
