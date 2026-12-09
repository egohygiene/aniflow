use super::*;
use crate::destination::posting::PublicReleaseMetadata;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Explicit selection of an already attached recipe SRT. Word and timing
/// decisions must be supplied to the existing recipe/manual owners beforehand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewedSrtSelection {
    pub recipe_run_directory: PathBuf,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub coordinator_run_directory: PathBuf,
    pub selected_variant_ids: Vec<String>,
    pub include_archival_master: bool,
    pub reviewed_srt: Option<ReviewedSrtSelection>,
    pub public_metadata: PublicReleaseMetadata,
    pub final_audio_qc: Vec<super::super::AudioQcSelection>,
    pub maximum_bundle_bytes: u64,
    pub minimum_free_bytes: u64,
}
impl Request {
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAXIMUM_REQUEST_BYTES {
            return Err(invalid("archive bundle request exceeds 64 KiB"));
        }
        let shape: serde_json::Value = serde_json::from_slice(bytes)
            .map_err(|_| invalid("archive bundle requires closed bounded JSON"))?;
        if !shape.is_object() || !shape["public_metadata"].is_object()
            || !shape["selected_variant_ids"].as_array().is_some_and(|v| v.iter().all(serde_json::Value::is_string))
            || !shape["final_audio_qc"].as_array().is_some_and(|v| v.iter().all(serde_json::Value::is_object))
            || !shape["include_archival_master"].is_boolean()
            || shape.get("reviewed_srt").is_none_or(|v| !v.is_null() && !v.is_object())
        { return Err(invalid("archive bundle requires explicit selection arrays, Boolean master selection and nullable SRT record")); }
        let value: Self = serde_json::from_slice(bytes)
            .map_err(|_| invalid("archive bundle request differs from its closed contract"))?;
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> Result<()> {
        self.public_metadata.validate().map_err(|_| invalid("invalid explicit public release metadata"))?;
        if self.schema != REQUEST_SCHEMA || !super::super::types::absolute(&self.coordinator_run_directory)
            || self.selected_variant_ids.len() > MAXIMUM_VARIANTS
            || (!self.include_archival_master && self.reviewed_srt.is_none())
            || !(1..=MAXIMUM_BUNDLE_BYTES).contains(&self.maximum_bundle_bytes)
            || self.minimum_free_bytes > MAXIMUM_BUNDLE_BYTES
            || self.selected_variant_ids.iter().enumerate().any(|(i,id)|
                !identifier(id) || self.selected_variant_ids[..i].contains(id))
            || self.final_audio_qc.len() > MAXIMUM_VARIANTS
            || self.final_audio_qc.iter().enumerate().any(|(i,q)|
                !self.selected_variant_ids.contains(&q.variant_id)
                || !super::super::types::absolute(&q.directory)
                || self.final_audio_qc[..i].iter().any(|old|old.variant_id == q.variant_id))
            || self.reviewed_srt.as_ref().is_some_and(|s|
                !super::super::types::absolute(&s.recipe_run_directory))
        { return Err(invalid("archive bundle needs explicit archival or SRT selection, normalized paths and finite unique variant/QC limits")); }
        for q in &self.final_audio_qc {
            crate::provider::require_sha256(&q.receipt_sha256,"selected final-audio receipt")
                .map_err(|_| invalid("selected final-audio receipt requires an exact digest"))?;
        }
        if crate::provider::canonical_json_bytes(self)?.len() > MAXIMUM_REQUEST_BYTES {
            return Err(invalid("archive bundle request exceeds 64 KiB"));
        }
        Ok(())
    }
    /// Only construct a valid legacy input when a nonempty derivative subset
    /// was selected; an empty v1 document is never embedded or serialized.
    pub(crate) fn variants_request(&self) -> Option<super::super::Request> {
        (!self.selected_variant_ids.is_empty()).then(|| super::super::Request {
            schema: super::super::REQUEST_SCHEMA.into(),
            coordinator_run_directory: self.coordinator_run_directory.clone(),
            selected_variant_ids: self.selected_variant_ids.clone(), public_metadata: self.public_metadata.clone(),
            final_audio_qc: self.final_audio_qc.clone(), maximum_bundle_bytes: self.maximum_bundle_bytes,
            minimum_free_bytes: self.minimum_free_bytes,
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParentAcceptance {
    pub accepted_binding_sha256: String,
    pub completion_id: String,
    pub plan_sha256: String,
    pub run_manifest_sha256: String,
    pub delivery_acceptance_sha256: String,
    pub artifact_id: String,
    pub producer_lock_sha256: String,
    pub stage_invocation_sha256: String,
    pub stage_checkpoint_sha256: String,
    pub private_report_sha256: String,
    pub observation_scope: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchivalMaster {
    pub relative_path: String,
    pub sha256: String,
    pub byte_count: u64,
    pub media: super::super::Media,
    pub acceptance: ParentAcceptance,
    pub audio_qc: String,
    pub creative_review: String,
    pub proof_state: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewedSrt {
    pub relative_path: String,
    pub sha256: String,
    pub byte_count: u64,
    pub attachment_sha256: String,
    pub recipe_intent_sha256: String,
    pub assembly_manifest_sha256: String,
    pub audio_receipt_sha256: String,
    pub delivery_receipt_sha256: String,
    pub request_sha256: String,
    pub input_sha256: String,
    pub timeline_sha256: String,
    pub words_review_sha256: String,
    pub timing_review_sha256: String,
    pub offset: crate::temporal::RationalTime,
    pub delivery_extent: crate::temporal::TimeRange,
    pub loss_count: u64,
    pub loss_kinds: Vec<crate::timed_text::ConversionLossKind>,
    pub carrier_omissions: Vec<crate::timed_text::CarrierOmission>,
    pub review_scope: String,
    pub render_review: String,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema: String,
    pub request_sha256: String,
    pub parent_binding_sha256: String,
    pub public_metadata: PublicReleaseMetadata,
    pub variants: Vec<super::super::Member>,
    pub archival_master: Option<ArchivalMaster>,
    pub reviewed_srt: Option<ReviewedSrt>,
    pub projected_package_bytes: u64,
    pub package_size_basis: String,
    pub publication_ready: bool,
    pub publication_authority: String,
    pub native_qualified: bool,
    pub publication_gates: String,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: String,
    pub bundle_id: String,
    pub plan: Plan,
    pub integrity_state: String,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Status {
    pub schema: String,
    pub integrity: super::super::IntegrityState,
    pub present_variant_ids: Vec<String>,
    pub archival_master_present: bool,
    pub reviewed_srt_present: bool,
    pub manifest_sha256: Option<String>,
    pub manifest: Option<Manifest>,
    pub publication_ready: bool,
    pub publication_authority: String,
}
