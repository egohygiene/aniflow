//! Exact retained OTS commitment verification against one explicitly pinned
//! Bitcoin header. Header selection never authenticates chain membership/time.
use super::{AttestationDetail, ProofInspection, StructureState, SubjectBinding};
use crate::destination::{cancelled, invalid};
use crate::frame_io::identity;
use crate::release_evidence::detached::inspection;
use crate::{CancellationToken, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

pub const REQUEST_SCHEMA: &str = "aniflow.ots-selected-header-request/v1";
pub const REPORT_SCHEMA: &str = "aniflow.ots-selected-header-verification/v1";
const MAX_REQUEST: usize = 16_384;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeaderSelection {
    pub file: PathBuf,
    pub sha256: String,
    /// Bitcoin display order: reverse of double-SHA256(header bytes).
    pub bitcoin_block_hash: String,
    /// Selected height is not encoded in the 80-byte header.
    pub height: u32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub retained_directory: PathBuf,
    pub receipt_sha256: String,
    pub header: Option<HeaderSelection>,
}
fn normalized(path: &Path) -> bool {
    path.is_absolute() && path.to_str().is_some_and(|s| s.len() <= 4096
        && !s.chars().any(char::is_control)
        && !s.split(['/', '\\']).any(|v| matches!(v, "." | "..")))
        && !path.components().any(|c| matches!(c, Component::CurDir | Component::ParentDir))
}
impl Request {
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_REQUEST { return Err(invalid("selected-header request exceeds 16 KiB")); }
        let shape: serde_json::Value = serde_json::from_slice(bytes)
            .map_err(|_| invalid("selected-header request requires closed JSON"))?;
        if !shape.is_object() || shape.get("header").is_none_or(|v| !v.is_null() && !v.is_object()) {
            return Err(invalid("selected-header request requires an explicit nullable header"));
        }
        let value: Self = crate::provider::decode_json(bytes, "selected OTS header request")?;
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> Result<()> {
        if self.schema != REQUEST_SCHEMA || !normalized(&self.retained_directory) {
            return Err(invalid("selected-header request requires its version and normalized absolute retained directory"));
        }
        crate::provider::require_sha256(&self.receipt_sha256, "retained OTS receipt")?;
        if let Some(header) = &self.header {
            if !normalized(&header.file) { return Err(invalid("selected header requires a normalized absolute file")); }
            crate::provider::require_sha256(&header.sha256, "selected header file")?;
            crate::provider::require_sha256(&header.bitcoin_block_hash, "selected Bitcoin block")?;
        }
        if crate::provider::canonical_json_bytes(self)?.len() > MAX_REQUEST {
            return Err(invalid("selected-header request exceeds 16 KiB"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeaderBinding {
    NoHeaderSelected,
    ProofUnsupported,
    SubjectMismatch,
    PendingCalendar,
    NoBitcoinAttestation,
    NoAttestationAtSelectedHeight,
    MerkleRootMismatch,
    MatchesSelectedHeader,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeaderObservation {
    pub sha256: String,
    pub byte_count: u64,
    pub bitcoin_block_hash: String,
    pub selected_height: u32,
    pub merkle_root_hex: String,
    pub merkle_root_sha256: String,
    /// Parsed header nTime, not an independently established UTC/time bound.
    pub header_time_unix_seconds: u32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatchedPath {
    pub operation_path_sha256: String,
    pub commitment_sha256: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema: String,
    pub request_sha256: String,
    pub receipt_sha256: String,
    pub subject_sha256: String,
    pub subject_byte_count: u64,
    pub proof_sha256: String,
    pub proof_byte_count: u64,
    pub proof_structure: StructureState,
    pub subject_binding: SubjectBinding,
    pub header: Option<HeaderObservation>,
    pub header_binding: HeaderBinding,
    pub matched_paths: Vec<MatchedPath>,
    pub timestamp_state: String,
    pub chain_verification: String,
    pub ownership: String,
    pub producer_acceptance: String,
}
fn header_observation(bytes: &[u8], selected: &HeaderSelection) -> Result<HeaderObservation> {
    if bytes.len() != 80 || super::sha(bytes) != selected.sha256 {
        return Err(invalid("selected Bitcoin header is not exactly 80 bytes with the supplied file digest"));
    }
    let second = Sha256::digest(Sha256::digest(bytes));
    let block_hash = super::hex(&second.iter().rev().copied().collect::<Vec<_>>());
    if block_hash != selected.bitcoin_block_hash {
        return Err(invalid("selected Bitcoin header differs from the expected double-SHA256 block identity"));
    }
    let time = u32::from_le_bytes(bytes[68..72].try_into()
        .map_err(|_| invalid("selected header timestamp field unavailable"))?);
    Ok(HeaderObservation { sha256: selected.sha256.clone(), byte_count: 80,
        bitcoin_block_hash: block_hash, selected_height: selected.height,
        merkle_root_hex: super::hex(&bytes[36..68]), merkle_root_sha256: super::sha(&bytes[36..68]),
        header_time_unix_seconds: time })
}
fn evaluate(proof: &ProofInspection, header: Option<&HeaderObservation>, token: &CancellationToken)
    -> Result<(HeaderBinding, Vec<MatchedPath>)>
{
    cancelled(token)?;
    if proof.structure != StructureState::Parsed { return Ok((HeaderBinding::ProofUnsupported, Vec::new())); }
    if proof.subject_binding != SubjectBinding::MatchesExpectedSha256 { return Ok((HeaderBinding::SubjectMismatch, Vec::new())); }
    let bitcoin = proof.attestations.iter().any(|a| matches!(a.detail, AttestationDetail::BitcoinBlockHeader { .. }));
    if !bitcoin {
        let pending = proof.attestations.iter().any(|a| matches!(a.detail, AttestationDetail::PendingCalendar { .. }));
        return Ok((if pending { HeaderBinding::PendingCalendar } else { HeaderBinding::NoBitcoinAttestation }, Vec::new()));
    }
    let Some(header) = header else { return Ok((HeaderBinding::NoHeaderSelected, Vec::new())); };
    let mut at_height = 0; let mut matched = Vec::new();
    for attestation in &proof.attestations {
        cancelled(token)?;
        if let AttestationDetail::BitcoinBlockHeader { claimed_block_height, claimed_merkle_root_hex } = &attestation.detail {
            if *claimed_block_height == header.selected_height {
                at_height += 1;
                if claimed_merkle_root_hex == &header.merkle_root_hex
                    && attestation.commitment_byte_count == 32
                    && attestation.commitment_sha256 == header.merkle_root_sha256
                {
                    matched.push(MatchedPath { operation_path_sha256: attestation.operation_path_sha256.clone(),
                        commitment_sha256: attestation.commitment_sha256.clone() });
                }
            }
        }
    }
    let binding = if !matched.is_empty() { HeaderBinding::MatchesSelectedHeader }
        else if at_height > 0 { HeaderBinding::MerkleRootMismatch }
        else { HeaderBinding::NoAttestationAtSelectedHeight };
    Ok((binding, matched))
}
/// Read-only verification of actual retained subject/proof bytes and evaluated
/// OTS paths against one actual pinned header. No calendar, node, key, clock or
/// process is accessed; no caller setting can confer verified-chain authority.
pub fn verify_retained(request: &Request, token: &CancellationToken) -> Result<Report> {
    cancelled(token)?; request.validate()?;
    let pair = inspection::inspect(&request.retained_directory, &request.receipt_sha256, token)?;
    let header = request.header.as_ref().map(|selected| {
        let pin = identity(&selected.file, 80)?;
        if pin != (selected.sha256.clone(), 80) { return Err(invalid("selected header file differs from its exact 80-byte pin")); }
        let mut bytes = Vec::new();
        crate::audio_inspection::process::open_regular(&selected.file)
            .map_err(|_| invalid("cannot open selected nonsymlink Bitcoin header"))?
            .take(81).read_to_end(&mut bytes)
            .map_err(|_| invalid("cannot read selected bounded Bitcoin header"))?;
        cancelled(token)?;
        let observed = header_observation(&bytes, selected)?;
        if identity(&selected.file, 80)? != pin { return Err(invalid("selected Bitcoin header changed during observation")); }
        Ok(observed)
    }).transpose()?;
    let (header_binding, matched_paths) = evaluate(&pair.proof, header.as_ref(), token)?;
    if inspection::inspect(&request.retained_directory, &request.receipt_sha256, token)? != pair {
        return Err(invalid("retained subject or OTS proof changed during selected-header verification"));
    }
    if let Some(selected) = &request.header {
        if identity(&selected.file, 80)? != (selected.sha256.clone(), 80) {
            return Err(invalid("selected Bitcoin header changed before the report"));
        }
    }
    cancelled(token)?;
    Ok(Report { schema: REPORT_SCHEMA.into(), request_sha256: crate::provider::canonical_sha256(request)?,
        receipt_sha256: request.receipt_sha256.clone(), subject_sha256: pair.retained.subject_sha256,
        subject_byte_count: pair.retained.subject_bytes, proof_sha256: pair.retained.proof_sha256,
        proof_byte_count: pair.retained.proof_bytes, proof_structure: pair.proof.structure,
        subject_binding: pair.proof.subject_binding, header, header_binding, matched_paths,
        timestamp_state: "not_verified_against_independently_trusted_chain".into(),
        chain_verification: "not_performed; selected_header_hash_and_height_are_operator_supplied; no_consensus_or_network_membership_check".into(),
        ownership: "not_established".into(), producer_acceptance: "not_reobserved; archival_bytes_only".into() })
}
#[cfg(test)]
mod tests;
