//! Experimental data only. This is not an upload or inference authority.
use aniflow::frame_extraction::references::{ReferenceImage, ReferenceManifest};
use aniflow::temporal::RationalTime;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub type LabResult<T> = Result<T, Box<dyn std::error::Error>>;
pub const MAX_DOCUMENT: u64 = 1_048_576;
pub const MAX_RETURNED: u64 = 67_108_864;

pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
pub fn json_bytes<T: Serialize>(value: &T) -> LabResult<Vec<u8>> {
    // Value uses the existing serde_json sorted object map, without preserve_order.
    Ok(serde_json::to_vec(&serde_json::to_value(value)?)?)
}
pub fn digest<T: Serialize>(value: &T) -> LabResult<String> {
    Ok(sha256(&json_bytes(value)?))
}
pub fn bounded_text(value: &str, limit: usize) -> bool {
    !value.is_empty() && value.len() <= limit && !value.chars().any(char::is_control)
}
pub fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
pub fn identifier(value: &str) -> bool {
    !value.is_empty() && value.len() <= 64
        && value.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub schema: String,
    pub manifest_sha256: String,
    pub selected_sha256: Vec<String>,
    pub reviewer: String,
    pub reviewed_at: String,
    pub decision: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrivateRequest {
    pub schema: String,
    pub producer_label: String,
    pub account_label: String,
    pub prompt: String,
    pub upload_approval: Option<String>,
    pub spending_approval: Option<String>,
    pub maximum_cost_minor: u64,
    pub currency: String,
    pub deadline_unix_seconds: u64,
    pub maximum_attempts: u32,
    pub maximum_returned_bytes: u64,
}
impl PrivateRequest {
    pub fn validate_static(&self) -> LabResult<()> {
        if self.schema != "aniflow.reference-handoff-private-lab/v1"
            || !bounded_text(&self.producer_label, 256)
            || !bounded_text(&self.account_label, 256)
            || self.prompt.len() > 16_384
            || self.prompt.contains('\0')
            || self.upload_approval.as_ref().is_some_and(|s| !bounded_text(s, 256))
            || self.spending_approval.as_ref().is_some_and(|s| !bounded_text(s, 256))
            || self.maximum_cost_minor > 1_000_000
            || (self.maximum_cost_minor > 0 && self.spending_approval.is_none())
            || self.currency.len() != 3
            || !self.currency.bytes().all(|c| c.is_ascii_uppercase())
            || self.deadline_unix_seconds == 0
            || self.maximum_attempts != 1
            || !(1..=MAX_RETURNED).contains(&self.maximum_returned_bytes)
        {
            return Err("private request needs explicit finite permissions/budget/deadline and one attempt".into());
        }
        Ok(())
    }
    pub fn validate(&self, now: u64) -> LabResult<()> {
        self.validate_static()?;
        if self.deadline_unix_seconds <= now
            || self.deadline_unix_seconds.saturating_sub(now) > 86_400
        {
            return Err("fresh submission deadline must be within the next 24 hours".into());
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Handoff {
    pub schema: String,
    pub request_id: String,
    pub reference_manifest_sha256: String,
    pub review_sha256: String,
    pub source_sha256: String,
    pub first: ReferenceImage,
    pub last: ReferenceImage,
    pub experiment: String,
}
impl Handoff {
    pub fn from_review(
        request_id: &str, manifest_bytes: &[u8], manifest: &ReferenceManifest,
        review_bytes: &[u8], review: &Review,
    ) -> LabResult<Self> {
        manifest.validate()?;
        let first = manifest.images.first().ok_or("missing first reference")?.clone();
        let last = manifest.images.last().ok_or("missing last reference")?.clone();
        let selected = if first.sample_ordinal == last.sample_ordinal {
            vec![first.sha256.clone()]
        } else {
            vec![first.sha256.clone(), last.sha256.clone()]
        };
        if !identifier(request_id)
            || review.schema != "aniflow.reference-handoff-review-lab/v1"
            || review.manifest_sha256 != sha256(manifest_bytes)
            || review.selected_sha256 != selected
            || !bounded_text(&review.reviewer, 256)
            || review.decision != "reviewed-for-handoff"
            || chrono::DateTime::parse_from_rfc3339(&review.reviewed_at).is_err()
            || first.source_ordinal != 0
            || last.source_ordinal != manifest.source_frames - 1
        {
            return Err("review does not bind the exact first/last reference proposal".into());
        }
        Ok(Self {
            schema: "aniflow.reference-handoff-lab/v1".into(),
            request_id: request_id.into(),
            reference_manifest_sha256: sha256(manifest_bytes),
            review_sha256: sha256(review_bytes),
            source_sha256: manifest.source_sha256.clone(),
            first, last,
            experiment: "synthetic-local-copy; no generation, runtime acceptance or human authenticity claim".into(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Submission {
    pub schema: String,
    pub handoff_sha256: String,
    pub private_request_sha256: String,
    pub candidate_sha256: String,
    pub candidate_bytes: u64,
    pub submissions: u32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Admission {
    pub candidate_sha256: String,
    pub report_sha256: String,
    pub width: u32,
    pub height: u32,
    pub frame_count: u64,
    pub frame_period: RationalTime,
    pub duration: RationalTime,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase { Prepared, Returned, Admitted }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub schema: String,
    pub handoff_sha256: String,
    pub private_request_sha256: String,
    pub phase: Phase,
    pub admission: Option<Admission>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PublicStatus {
    pub schema: &'static str,
    pub request_id: String,
    pub handoff_sha256: String,
    pub state: &'static str,
    pub candidate_sha256: Option<String>,
    pub admission: Option<Admission>,
    pub external_generation_provider_called: bool,
    pub human_review_authenticated: bool,
}
