//! Public-only signature inputs; private credentials have no representation.
use super::*;
use crate::audio_inspection::AudioToolPin;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrepareRequest {
    pub schema:String,
    pub bundle_directory:PathBuf,
    pub manifest_sha256:String,
    pub subject_ids:Vec<String>,
    pub certificate_sha256:String,
    pub spki_sha256:String,
    pub creator_label:String,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedSubject {
    pub id:String,
    pub role:super::super::SubjectRole,
    pub sha256:String,
    pub byte_count:u64,
    pub parents:Vec<String>,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Statement {
    pub schema:String,
    pub release_id:String,
    pub version:String,
    pub creator_id:String,
    pub creator_label:String,
    pub certificate_sha256:String,
    pub spki_sha256:String,
    pub algorithm:String,
    pub subjects:Vec<SignedSubject>,
    pub identity_scope:String,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreparePlan {
    pub schema:String,
    pub statement:Statement,
    pub statement_sha256:String,
    pub statement_byte_count:u64,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubjectFile {
    pub id:String,
    pub file:PathBuf,
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum ValidityPolicy { RequireCurrent, ArchivalMathOnly }
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum RevocationPolicy {
    NotChecked,
    PinnedLocalDenylist { file:PathBuf, sha256:String },
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Denylist {
    pub schema:String,
    pub policy_id:String,
    pub issued_at:chrono::DateTime<chrono::Utc>,
    pub expires_at:chrono::DateTime<chrono::Utc>,
    pub revoked_spki_sha256:Vec<String>,
    pub revoked_certificate_sha256:Vec<String>,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub maximum_subject_bytes:u64,
    pub maximum_total_subject_bytes:u64,
    pub maximum_working_bytes:u64,
    pub minimum_free_bytes:u64,
    pub tool_timeout_milliseconds:u64,
    pub overall_timeout_milliseconds:u64,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema:String,
    pub statement_file:PathBuf,
    pub statement_sha256:String,
    pub certificate_file:PathBuf,
    pub certificate_sha256:String,
    pub signature_file:PathBuf,
    pub signature_sha256:String,
    /// An externally selected key fingerprint; a name is never a key lookup.
    pub spki_sha256:String,
    pub subjects:Vec<SubjectFile>,
    pub openssl:AudioToolPin,
    pub openssl_version_line:String,
    pub provider_executable:PathBuf,
    pub verification_work_directory:PathBuf,
    pub validity:ValidityPolicy,
    pub revocation:RevocationPolicy,
    pub limits:Limits,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputIdentity {
    pub id:String,
    pub sha256:String,
    pub byte_count:u64,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    pub schema:String,
    pub request:Request,
    pub statement:Statement,
    pub inputs:Vec<InputIdentity>,
    pub tool_byte_count:u64,
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum CertificateTime { Current, Expired, NotYetValid }
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verification {
    pub schema:String,
    pub statement_sha256:String,
    pub certificate_sha256:String,
    pub signature_sha256:String,
    pub spki_sha256:String,
    pub creator_id:String,
    pub subjects:Vec<SignedSubject>,
    pub algorithm:String,
    pub signature_state:String,
    pub observed_at:chrono::DateTime<chrono::Utc>,
    pub clock_authority:String,
    pub not_before:chrono::DateTime<chrono::Utc>,
    pub not_after:chrono::DateTime<chrono::Utc>,
    pub certificate_time:CertificateTime,
    pub validity_policy:ValidityPolicy,
    pub revocation_state:String,
    pub revocation_policy_sha256:Option<String>,
    pub identity_scope:String,
    pub certificate_chain:String,
    pub signing_time:String,
    pub byte_scope:String,
    pub tool:crate::ComponentIdentity,
    pub tool_version_line:String,
    pub runtime_trust:String,
    pub native_qualified:bool,
    pub publication_authority:String,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputIdentity {
    pub id:String,
    pub relative_path:String,
    pub sha256:String,
    pub byte_count:u64,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema:String,
    pub operation:Operation,
    pub provider_lock_sha256:String,
    pub verification:Verification,
    /// Stable final workspace paths, never invocation attempt/candidate locators.
    pub outputs:Vec<OutputIdentity>,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputLocator {
    pub id:String,
    pub file:PathBuf,
    pub sha256:String,
    pub byte_count:u64,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Status {
    pub schema:String,
    pub plan_sha256:String,
    pub run_sha256:String,
    pub state:String,
    pub current:Option<Verification>,
    pub outputs:Vec<OutputLocator>,
    pub private_signing:String,
    pub publication_authority:String,
}
