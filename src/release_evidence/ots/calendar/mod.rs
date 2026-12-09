//! Explicit selected-calendar candidates; never independent chain/time trust.
mod intent;
mod provider;
mod runtime;
pub use intent::{intent, recheck};
pub use provider::execute_invocation;
pub use runtime::{observe, plan, resume, run};

use crate::release_evidence::detached::{ProofReceipt, ProofSubject};
use crate::destination::{cancelled, invalid, local};
use crate::provider::{canonical_json_bytes, canonical_sha256};
use crate::audio_inspection::AudioToolPin;
use crate::{CancellationToken, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const REQUEST_SCHEMA: &str = "aniflow.ots-calendar-request/v1";
pub const INTENT_SCHEMA: &str = "aniflow.ots-calendar-intent/v1";
pub const REPORT_SCHEMA: &str = "aniflow.ots-calendar-report/v1";
pub const PROVIDER_ID: &str = "org.egohygiene.aniflow.ots-calendar";
pub const CAPABILITY_ID: &str = "aniflow/ots-selected-calendar";
pub const CLIENT_SOURCE: &str = "f3a9e92e4dcb89ed93396d71ec808b3290a438c4";
pub(crate) const MAX_PROOF: u64 = 1_048_576;
pub(crate) const MAX_SUBJECT: u64 = 268_435_456;
pub(crate) const MAX_REPORT: u64 = 2_097_152;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Source {
    Stamp {
        bundle_directory: PathBuf,
        manifest_sha256: String,
        subject: ProofSubject,
        minimum_calendar_replies: u8,
    },
    Upgrade { retained_directory: PathBuf, receipt_sha256: String },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub source: Source,
    pub client: AudioToolPin,
    pub client_source_revision: String,
    pub provider_executable: PathBuf,
    pub calendars: Vec<String>,
    pub network_authorization: String,
    pub calendar_timeout_seconds: u16,
    pub timeout_milliseconds: u64,
    pub maximum_working_bytes: u64,
    pub minimum_free_bytes: u64,
}
fn absolute(path: &Path) -> bool {
    path.is_absolute() && path.to_str().is_some_and(|s| s.len() <= 4096 && !s.chars().any(char::is_control)
        && !s.split('/').any(|v| matches!(v, "." | "..")))
}
fn digest(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn calendar(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("https://") else { return false; };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    !host.is_empty() && host.len() <= 253 && s.len() <= 512
        && host.contains('.') && !host.starts_with('.') && !host.ends_with('.')
        && host.split('.').all(|p| !p.is_empty() && p.len() <= 63 && !p.starts_with('-')
            && !p.ends_with('-') && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        && path.split('/').all(|p| !matches!(p, "." | ".."))
        && path.bytes().all(|b| b.is_ascii_alphanumeric() || b"/-._~".contains(&b))
}
impl Request {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        use std::io::Read as _;
        let file = crate::audio_inspection::process::open_regular(path.as_ref())
            .map_err(|_| invalid("calendar request requires a regular nonsymlink file"))?;
        if file.metadata().map_err(|_| invalid("calendar request metadata unavailable"))?.len() > 65_536 {
            return Err(invalid("calendar request exceeds 64 KiB"));
        }
        let mut bytes = Vec::new();
        file.take(65_537).read_to_end(&mut bytes).map_err(|_| invalid("calendar request cannot be read"))?;
        Self::from_json_slice(&bytes)
    }
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 65_536 { return Err(invalid("calendar request exceeds 64 KiB")); }
        let value: serde_json::Value = crate::provider::decode_json(bytes, "OTS calendar request").map_err(|_| invalid("calendar request must be closed finite JSON"))?;
        if !value.is_object() || !value.get("source").is_some_and(serde_json::Value::is_object)
            || !value.get("client").is_some_and(serde_json::Value::is_object)
            || !value["source"]["kind"].is_string()
            || value["source"]["subject"].is_array()
        { return Err(invalid("calendar request requires closed object records and a string source kind")); }
        let request: Self = crate::provider::decode_json(bytes, "OTS calendar request")?;
        request.validate()?;
        Ok(request)
    }
    pub fn validate(&self) -> Result<()> {
        if self.schema != REQUEST_SCHEMA || self.client_source_revision != CLIENT_SOURCE
            || self.client.version != "0.8.0" || !digest(&self.client.sha256)
            || !absolute(&self.client.executable) || !absolute(&self.provider_executable)
            || self.calendars.is_empty() || self.calendars.len() > 4
            || self.calendars.iter().any(|s| !calendar(s))
            || self.calendars.iter().enumerate().any(|(i,s)| self.calendars[..i].contains(s))
            || self.network_authorization != "selected_calendars_only"
            || !(1..=120).contains(&self.calendar_timeout_seconds)
            || !(1_000..=600_000).contains(&self.timeout_milliseconds)
            || !(4_194_304..=1_073_741_824).contains(&self.maximum_working_bytes)
            || self.minimum_free_bytes > 1_099_511_627_776
        { return Err(invalid("calendar operation requires pinned client v0.8.0, explicit HTTPS calendars/network authority and finite bounds")); }
        match &self.source {
            Source::Stamp { bundle_directory, manifest_sha256, subject, minimum_calendar_replies } => {
                if !absolute(bundle_directory) || !digest(manifest_sha256)
                    || *minimum_calendar_replies == 0 || usize::from(*minimum_calendar_replies) > self.calendars.len()
                    || matches!(subject, ProofSubject::Subject { id } if !crate::release_evidence::identifier(id))
                { return Err(invalid("stamp needs an exact sealed subject and bounded explicit reply count")); }
            }
            Source::Upgrade { retained_directory, receipt_sha256 } => {
                if !absolute(retained_directory) || !digest(receipt_sha256) {
                    return Err(invalid("upgrade needs an exact retained pair/receipt"));
                }
            }
        }
        if canonical_json_bytes(self)?.len() > 65_536 { return Err(invalid("calendar request exceeds 64 KiB")); }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Intent {
    pub schema: String,
    pub request: Request,
    pub subject_sha256: String,
    pub subject_bytes: u64,
    pub previous_receipt: Option<ProofReceipt>,
}
impl Intent {
    pub(crate) fn validate(&self) -> Result<()> {
        self.request.validate()?;
        if self.schema != INTENT_SCHEMA || !digest(&self.subject_sha256) || self.subject_bytes > MAX_SUBJECT
            || matches!(&self.request.source, Source::Stamp { .. }) != self.previous_receipt.is_none()
            || self.previous_receipt.as_ref().is_some_and(|r|
                r.subject_sha256 != self.subject_sha256 || r.subject_bytes != self.subject_bytes)
            || canonical_json_bytes(self)?.len() as u64 > MAX_REPORT
        { return Err(invalid("calendar intent differs from the exact selected subject/pair")); }
        Ok(())
    }
    pub(crate) fn working_bytes(&self) -> Result<u64> {
        let bytes = self.subject_bytes.checked_mul(3).and_then(|v| v.checked_add(MAX_PROOF * 6 + MAX_REPORT * 3))
            .ok_or_else(|| invalid("calendar working allowance overflow"))?;
        if bytes > self.request.maximum_working_bytes { return Err(invalid("calendar working allowance exceeds selected maximum")); }
        Ok(bytes)
    }
    pub(crate) fn reference() -> crate::ConfigurationSchemaReference {
        crate::ConfigurationSchemaReference { id: INTENT_SCHEMA.into(), version: "1.0.0".into(),
            sha256: local::hash(include_bytes!("../../../../docs/contracts/ots-calendar-intent-v1.schema.json")) }
    }
    pub(crate) fn configuration(&self) -> Result<crate::ProviderConfiguration> {
        self.validate()?;
        let value = serde_json::to_value(self).map_err(|_| invalid("cannot encode calendar intent"))?;
        crate::ProviderConfiguration::new(
            crate::ProviderReference { id: PROVIDER_ID.into(), version: "1.0.0".into() },
            crate::CapabilityReference { id: CAPABILITY_ID.into(), version: "1.0.0".into() },
            Self::reference(), value.as_object().ok_or_else(|| invalid("calendar intent must be an object"))?
                .iter().map(|(k,v)| (k.clone(),v.clone())).collect(),
        )
    }
    pub(crate) fn components(&self) -> crate::ComponentInventory {
        crate::ComponentInventory { tools: vec![crate::ComponentIdentity {
            id: "ots-client".into(), version: "0.8.0".into(), sha256: Some(self.request.client.sha256.clone()),
        }], codecs: vec![], models: vec![] }
    }
    pub(crate) fn manifest(&self) -> Result<crate::ProviderManifest> {
        self.validate()?;
        let port = |name: &str, media: &str, role: &str, stream: &str| serde_json::json!({
            "name":name,"artifact_type":media,"artifact_role":role,"stream_role":stream,"cardinality":"one","immutable":true
        });
        let mut inputs = vec![port("subject","application/octet-stream","intermediate","attachment")];
        if self.previous_receipt.is_some() { inputs.push(port("previous","application/vnd.opentimestamps.ots","intermediate","attachment")); }
        let value = serde_json::json!({
            "schema":"aniflow.provider-manifest/v1",
            "provider":{"id":PROVIDER_ID,"version":"1.0.0","display_name":"aniflow selected OTS calendar"},
            "configuration_schemas":[Self::reference()],
            "capabilities":[{"id":CAPABILITY_ID,"version":"1.0.0","kind":"artifact_validator","configuration_schema":Self::reference(),
                "inputs":inputs,"outputs":[port("subject","application/octet-stream","intermediate","attachment"),
                    port("proof","application/vnd.opentimestamps.ots","validation_evidence","timed_metadata"),
                    port("evidence","application/vnd.aniflow.ots-calendar-report+json","run_evidence","timed_metadata")],
                "batching":"whole_artifact","max_concurrency":1,
                "requirements":{"tools":[{"id":"ots-client","version_requirement":"=0.8.0","sha256":self.request.client.sha256}],
                    "codecs":[],"models":[],"compute":{"minimum_cpu_threads":1,"minimum_memory_mib":0,"minimum_storage_mib":0,"gpu":"forbidden","network":"required"}},
                "behavior":{"determinism":"nondeterministic","fidelity":"observational","cacheable":false,"content_changes":false,
                    "side_effects":["filesystem_read","filesystem_write","environment_read","subprocess","network"]},
                "lifecycle":{"progress":"none","cancellation":"process_signal"}}],
            "provenance":{"required":["input_digests","output_digests","pipeline_configuration","effective_configuration","provider_identity","capability_identity","tool_versions","codec_versions","model_identities","validation_evidence"]}
        });
        crate::ProviderManifest::from_json_slice(&canonical_json_bytes(&value)?)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CandidateState { PendingCalendar, BitcoinAttestationPresent, NoSupportedAttestation }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema: String,
    pub intent: Intent,
    pub provider_lock_sha256: String,
    pub subject_sha256: String,
    pub subject_bytes: u64,
    pub proof_sha256: String,
    pub proof_bytes: u64,
    pub client_exit_code: i32,
    pub stdout_sha256: String,
    pub stdout_bytes: u64,
    pub stderr_sha256: String,
    pub stderr_bytes: u64,
    pub candidate_state: CandidateState,
    pub inspection: super::ProofInspection,
    pub timestamp_state: String,
    pub ownership: String,
    pub client_qualification: String,
}
impl Report {
    pub fn public_summary(&self) -> serde_json::Value {
        serde_json::json!({"schema":"aniflow.ots-calendar-summary/v1","subject_sha256":self.subject_sha256,
            "subject_bytes":self.subject_bytes,"proof_sha256":self.proof_sha256,"proof_bytes":self.proof_bytes,
            "client_exit_code":self.client_exit_code,"candidate_state":self.candidate_state,
            "timestamp_state":"not_verified","ownership":"not_established",
            "chain_verification":"not_performed","producer_acceptance":"not_reobserved; archival_bytes_only"})
    }
}

#[cfg(test)]
mod tests;
