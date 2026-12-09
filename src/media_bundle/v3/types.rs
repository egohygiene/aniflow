use super::*;
use crate::delivery_audio::policy::Policy;
use crate::destination::{DestinationProfile, Destination, PreflightDisposition, CheckState};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Each embedded selection remains a valid version-specific request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum BundleRequest {
    Variants { request: super::super::Request },
    Archive { request: super::super::v2::Request },
}
impl BundleRequest {
    pub(crate) fn validate(&self)->Result<()> {match self {Self::Variants{request}=>request.validate(),Self::Archive{request}=>request.validate()}}
    pub(crate) fn ids(&self)->&[String] {match self {Self::Variants{request}=>&request.selected_variant_ids,Self::Archive{request}=>&request.selected_variant_ids}}
    pub(crate) fn coordinator(&self)->&Path {match self {Self::Variants{request}=>&request.coordinator_run_directory,Self::Archive{request}=>&request.coordinator_run_directory}}
    pub(crate) fn maximum(&self)->u64 {match self {Self::Variants{request}=>request.maximum_bundle_bytes,Self::Archive{request}=>request.maximum_bundle_bytes}}
    pub(crate) fn reserve(&self)->u64 {match self {Self::Variants{request}=>request.minimum_free_bytes,Self::Archive{request}=>request.minimum_free_bytes}}
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QcSelection {pub directory:PathBuf,pub receipt_sha256:String}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DestinationSelection {pub profile:DestinationProfile,pub evaluated_on:chrono::NaiveDate}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoalSelection {
    pub variant_id:String,
    /// Separate selected current goal evidence; never replaces a base receipt.
    pub final_audio_qc:Option<QcSelection>,
    pub audio_policy:Option<Policy>,
    pub destination:Option<DestinationSelection>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {pub schema:String,pub bundle:BundleRequest,pub goals:Vec<GoalSelection>}
fn rational_shape(v:&serde_json::Value)->bool {
    v.is_object()&&v["numerator"].is_number()&&v["denominator"].is_number()
}
fn destination_shape(v:&serde_json::Value)->bool {
    if v.is_null(){return true;}
    let p=&v["profile"];let evidence=&p["evidence"];let requirements=&p["requirements"];
    v.is_object()&&p.is_object()&&p["destination"].is_string()&&p["route"].is_string()
        &&rational_shape(&p["maximum_duration"])&&v["evaluated_on"].is_string()
        &&evidence.is_object()&&evidence["checked_on"].is_string()&&evidence["valid_through"].is_string()
        &&evidence["checked_by"].is_string()
        &&evidence["source_urls"].as_array().is_some_and(|a|a.iter().all(serde_json::Value::is_string))
        &&requirements.is_object()&&match requirements["kind"].as_str() {
            Some("video")=>rational_shape(&requirements["minimum_frame_rate"])&&rational_shape(&requirements["maximum_frame_rate"]),
            Some("pcm")=>requirements["encodings"].as_array().is_some_and(|a|a.iter().all(serde_json::Value::is_string))
                &&requirements["channels"].as_array().is_some_and(|a|a.iter().all(serde_json::Value::is_number))
                &&requirements["sample_rates_hz"].as_array().is_some_and(|a|a.iter().all(serde_json::Value::is_number)),
            _=>false,
        }
}
impl Request {
    pub fn from_json_slice(bytes:&[u8])->Result<Self> {
        if bytes.len()>MAXIMUM_REQUEST_BYTES{return Err(invalid("goal bundle request exceeds 64 KiB"));}
        let shape:serde_json::Value=serde_json::from_slice(bytes).map_err(|_|invalid("goal bundle requires closed bounded JSON"))?;
        let selected=&shape["bundle"];
        if !shape.is_object()||!selected.is_object()||!selected["kind"].is_string()||!selected["request"].is_object()
            ||!shape["goals"].as_array().is_some_and(|items|items.iter().all(|g|g.is_object()
                &&g["variant_id"].is_string()
                &&["final_audio_qc","audio_policy","destination"].iter().all(|k|
                    g.get(*k).is_some_and(|v|v.is_null()||v.is_object()))
                &&destination_shape(&g["destination"]))))
        {return Err(invalid("goal bundle requires explicit typed records, goal arrays and nullable selections"));}
        let raw=crate::provider::canonical_json_bytes(&selected["request"])?;
        match selected["kind"].as_str() {
            Some("variants")=>{super::super::Request::from_json_slice(&raw)?;},
            Some("archive")=>{super::super::v2::Request::from_json_slice(&raw)?;},
            _=>return Err(invalid("unsupported goal bundle member profile")),
        }
        let value:Self=serde_json::from_slice(bytes).map_err(|_|invalid("goal bundle differs from its closed contract"))?;
        value.validate()?;Ok(value)
    }
    pub fn validate(&self)->Result<()> {
        self.bundle.validate()?;
        if self.schema!=REQUEST_SCHEMA||self.goals.is_empty()||self.goals.len()>MAXIMUM_VARIANTS
            ||self.goals.iter().enumerate().any(|(i,g)|!self.bundle.ids().contains(&g.variant_id)
                ||self.goals[..i].iter().any(|old|old.variant_id==g.variant_id)
                ||(g.audio_policy.is_none()&&g.destination.is_none()))
        {return Err(invalid("goal bundle requires unique selected variant IDs and at least one explicit goal for each"));}
        for g in &self.goals {
            if let Some(policy)=&g.audio_policy {policy.validate()?;}
            if let Some(destination)=&g.destination {destination.profile.validate()?;}
            if let Some(qc)=&g.final_audio_qc {
                if !super::super::types::absolute(&qc.directory){return Err(invalid("goal QC requires a normalized absolute private directory"));}
                crate::provider::require_sha256(&qc.receipt_sha256,"goal final-audio receipt")
                    .map_err(|_|invalid("goal QC requires an exact receipt digest"))?;
            }
        }
        if crate::provider::canonical_json_bytes(self)?.len()>MAXIMUM_REQUEST_BYTES{return Err(invalid("goal bundle request exceeds 64 KiB"));}
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum BundlePlan {Variants{plan:super::super::Plan},Archive{plan:super::super::v2::Plan}}
impl BundlePlan {
    pub(crate) fn parent(&self)->&str {match self {Self::Variants{plan}=>&plan.parent_binding_sha256,Self::Archive{plan}=>&plan.parent_binding_sha256}}
    pub(crate) fn variant_ids(&self)->Vec<String> {match self {Self::Variants{plan}=>plan.members.iter().map(|m|m.variant_id.clone()).collect(),Self::Archive{plan}=>plan.variants.iter().map(|m|m.variant_id.clone()).collect()}}
    pub(crate) fn archive(&self)->bool {matches!(self,Self::Archive{plan} if plan.archival_master.is_some())}
    pub(crate) fn srt(&self)->bool {matches!(self,Self::Archive{plan} if plan.reviewed_srt.is_some())}
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum GoalState {Pending,Matches,OutsideTarget,Unavailable}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum AudioReason {NotSelected,MissingGoalQc,SilentSubject,DecodedTailUnverified,Compared}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum MetricScope {CompleteDecodedAudioWithoutTail,ExactCompletePresentedAudio}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AudioCheck {
    pub state:crate::delivery_audio::policy_check::State,
    pub unit:crate::audio_signal::AudioSignalUnit,
    pub value:crate::audio_signal::AudioSignalValue,
    pub minimum:Option<f64>,
    pub maximum:f64,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AudioGoal {
    pub state:GoalState,pub reason:AudioReason,pub policy_sha256:Option<String>,
    pub assessment_sha256:Option<String>,pub metric_scope:Option<MetricScope>,
    pub integrated_loudness:Option<AudioCheck>,pub true_peak:Option<AudioCheck>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DestinationCheck {pub id:String,pub state:CheckState}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DestinationGoal {
    pub state:GoalState,pub destination:Option<Destination>,pub profile_sha256:Option<String>,
    pub preflight_sha256:Option<String>,pub evaluated_on:Option<chrono::NaiveDate>,
    pub disposition:Option<PreflightDisposition>,pub checks:Vec<DestinationCheck>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantGoals {
    pub variant_id:String,pub variant_binding_sha256:String,pub parent_binding_sha256:String,pub subject_sha256:String,pub subject_bytes:u64,
    pub native_completion_id:String,pub native_plan_sha256:String,
    pub goal_selection_sha256:String,pub qc_receipt_sha256:Option<String>,
    pub qc_configuration_sha256:Option<String>,pub audio:AudioGoal,pub destination:DestinationGoal,
    pub authority:String,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema:String,pub request_sha256:String,pub source_bundle_plan:BundlePlan,
    pub goals:Vec<VariantGoals>,pub projected_package_bytes:u64,pub package_size_basis:String,
    pub native_qualified:bool,pub creative_approval:String,pub publication_authority:String,pub publication_ready:bool,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {pub schema:String,pub bundle_id:String,pub plan:Plan,pub integrity_state:String}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Status {
    pub schema:String,pub integrity:super::super::IntegrityState,pub present_variant_ids:Vec<String>,
    pub archival_master_present:bool,pub reviewed_srt_present:bool,pub manifest_sha256:Option<String>,
    pub manifest:Option<Manifest>,pub publication_ready:bool,pub publication_authority:String,
}
