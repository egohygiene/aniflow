use super::*;
use crate::destination::posting::PublicReleaseMetadata;
use crate::music_video_recipe::finishing::variants::VariantRole;
use serde::{Deserialize,Serialize};
use std::path::{Component,Path,PathBuf};
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AudioQcSelection {
    pub variant_id:String,
    pub directory:PathBuf,
    pub receipt_sha256:String,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema:String,
    pub coordinator_run_directory:PathBuf,
    pub selected_variant_ids:Vec<String>,
    pub public_metadata:PublicReleaseMetadata,
    /// Optional current complete-final-file measurement receipts. A supplied
    /// stale/missing receipt refuses rather than becoming a pending success.
    pub final_audio_qc:Vec<AudioQcSelection>,
    pub maximum_bundle_bytes:u64,
    pub minimum_free_bytes:u64,
}
pub(super) fn absolute(path:&Path)->bool {
    path.is_absolute() && path.to_str().is_some_and(|s|s.len()<=4096 && s.starts_with('/')
        && !s.chars().any(char::is_control) && !s.split('/').any(|v|matches!(v,"."|"..")))
        && !path.components().any(|c|matches!(c,Component::CurDir|Component::ParentDir))
}
impl Request {
    pub fn from_json_slice(bytes:&[u8])->Result<Self> {
        if bytes.len()>MAXIMUM_REQUEST_BYTES {return Err(invalid("media bundle request exceeds 64 KiB"));}
        let shape:serde_json::Value=serde_json::from_slice(bytes)
            .map_err(|_|invalid("media bundle request requires closed bounded JSON"))?;
        if !shape.is_object() || !shape.get("public_metadata").is_some_and(serde_json::Value::is_object)
            || !shape.get("selected_variant_ids").and_then(serde_json::Value::as_array)
                .is_some_and(|v|v.iter().all(serde_json::Value::is_string))
            || !shape.get("final_audio_qc").and_then(serde_json::Value::as_array)
                .is_some_and(|v|v.iter().all(serde_json::Value::is_object)) {
            return Err(invalid("media bundle request requires object records and explicit selection arrays"));
        }
        let value:Self=serde_json::from_slice(bytes)
            .map_err(|_|invalid("media bundle request does not match its closed contract"))?;
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self)->Result<()> {
        self.public_metadata.validate().map_err(|_|invalid("invalid explicit public release metadata"))?;
        if self.schema!=REQUEST_SCHEMA || !absolute(&self.coordinator_run_directory)
            || self.selected_variant_ids.is_empty() || self.selected_variant_ids.len()>MAXIMUM_VARIANTS
            || !(1..=MAXIMUM_BUNDLE_BYTES).contains(&self.maximum_bundle_bytes)
            || self.minimum_free_bytes>MAXIMUM_BUNDLE_BYTES
            || self.selected_variant_ids.iter().enumerate().any(|(i,id)|!identifier(id)
                || self.selected_variant_ids[..i].contains(id))
            || self.final_audio_qc.len()>MAXIMUM_VARIANTS
            || self.final_audio_qc.iter().enumerate().any(|(i,q)|!self.selected_variant_ids.contains(&q.variant_id)
                || !absolute(&q.directory) || self.final_audio_qc[..i].iter().any(|old|old.variant_id==q.variant_id)) {
            return Err(invalid("media bundle requires 1..16 unique selected variants, explicit paths and finite storage limits"));
        }
        if crate::provider::canonical_json_bytes(self)?.len()>MAXIMUM_REQUEST_BYTES {
            return Err(invalid("media bundle request exceeds 64 KiB"));
        }
        for q in &self.final_audio_qc {crate::provider::require_sha256(&q.receipt_sha256,"selected final audio QC receipt")
            .map_err(|_|invalid("selected final audio QC receipt requires an exact digest"))?;}
        Ok(())
    }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum AudioQcState {Pending,Observed,NotApplicableSilent}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measurement {
    pub unit:crate::audio_signal::AudioSignalUnit,
    pub value:crate::audio_signal::AudioSignalValue,
}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AudioQc {
    pub state:AudioQcState,
    pub receipt_sha256:Option<String>,
    pub measurement_intent_sha256:Option<String>,
    pub measurement_configuration_sha256:Option<String>,
    pub native_signal_report_sha256:Option<String>,
    pub integrated_loudness:Option<Measurement>,
    pub true_peak:Option<Measurement>,
    pub observation_scope:String,
    pub goal_evaluation:String,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Media {
    pub width:u32,
    pub height:u32,
    pub frame_count:u64,
    pub frame_rate:crate::temporal::RationalTime,
    pub video_interval:crate::temporal::TimeRange,
    pub video_duration:crate::temporal::RationalTime,
    pub video_codec:String,
    pub pixel_format:String,
    pub color_primaries:String,
    pub color_transfer:String,
    pub color_matrix:String,
    pub color_range:String,
    pub sample_aspect_ratio:String,
    pub orientation_degrees:u16,
    pub audio:Option<crate::final_video::FinalAudioProperties>,
    pub metadata:Option<crate::delivery_metadata::MetadataPublicSummary>,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Acceptance {
    pub accepted_binding_sha256:String,
    pub child_plan_sha256:String,
    pub completion_id:String,
    pub run_manifest_sha256:String,
    pub delivery_acceptance_sha256:String,
    pub producer_lock_sha256:String,
    pub stage_invocation_sha256:String,
    pub stage_checkpoint_sha256:String,
    pub private_report_sha256:String,
    pub configuration_binding_scope:String,
    pub native_media_scope:String,
}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    pub variant_id:String,
    pub role:VariantRole,
    /// Relative to the public folder. No input locator enters this record.
    pub relative_path:String,
    pub sha256:String,
    pub byte_count:u64,
    pub media:Media,
    pub acceptance:Acceptance,
    pub audio_qc:AudioQc,
    pub creative_review:String,
    pub proof_state:String,
}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema:String,
    pub request_sha256:String,
    pub parent_binding_sha256:String,
    pub public_metadata:PublicReleaseMetadata,
    pub members:Vec<Member>,
    pub projected_package_bytes:u64,
    pub package_size_basis:String,
    pub publication_ready:bool,
    pub publication_authority:String,
    pub native_qualified:bool,
    pub publication_gates:String,
}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema:String,
    pub bundle_id:String,
    pub plan:Plan,
    pub integrity_state:String,
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum IntegrityState {Incomplete,Complete}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Status {
    pub schema:String,
    pub integrity:IntegrityState,
    pub present_variant_ids:Vec<String>,
    pub manifest_sha256:Option<String>,
    pub manifest:Option<Manifest>,
    pub publication_ready:bool,
    pub publication_authority:String,
}
