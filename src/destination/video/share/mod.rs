//! Complete, size-bounded sharing derivatives of a current accepted clean master.
//! Uses the existing native video, Pipeline v3, packet and metadata owners.
mod model;
pub(crate) mod captioned;
pub(crate) mod image;
pub(crate) mod image_captioned;
pub use image_captioned::{REQUEST_SCHEMA_V4,INTENT_SCHEMA_V4,OPERATION_SCHEMA_V4,REPORT_SCHEMA_V4,STATUS_SCHEMA_V4};
pub use image::{REQUEST_SCHEMA_V3,INTENT_SCHEMA_V3,OPERATION_SCHEMA_V3,REPORT_SCHEMA_V3,STATUS_SCHEMA_V3};
pub use captioned::{CaptionSelection,REQUEST_SCHEMA_V2,OPERATION_SCHEMA_V2,REPORT_SCHEMA_V2,INTENT_SCHEMA_V2,STATUS_SCHEMA_V2};
mod allocation;
pub(crate) mod intent;
mod native;
mod runtime;
pub use model::*;
pub use allocation::{allocate,decimal_megabytes,is_under_cap,retry_rate};
pub use intent::{intent,recheck};
pub use native::execute_invocation;
pub use runtime::{observe,plan,resume,run,status,ShareStatus};
pub(crate) use runtime::accepted as accepted_export;
pub(crate) use runtime::run_at;
use crate::destination::{invalid,local};
use crate::provider::{canonical_json_bytes,canonical_sha256};
use crate::{CancellationToken,Result};
pub const PROVIDER_ID:&str="org.egohygiene.aniflow.share-video";
pub const CAPABILITY_ID:&str="aniflow/encode-share-video";
pub(crate) const COMPLETION_CREATIVE_APPROVAL:&str="not_recorded_by_fixed_automated_profile";
pub(crate) const REPORT_BYTES:u64=67_108_864;
pub(crate) fn read_document<T:serde::de::DeserializeOwned>(path:&std::path::Path)->Result<T> {
    local::read_bounded(path,REPORT_BYTES)
}
#[cfg(test)]
pub(crate) mod tests;

impl ShareOperation {
    pub(crate) fn validate(&self) -> Result<()> {
        let p = &self.intent.payload;
        p.request.validate()?;
        captioned::validate_operation(self)?;
        image::validate_operation(self)?;
        image_captioned::validate_operation(self)?;
        if self.schema != captioned::operation_schema(&p.request)
            || self.intent.schema != captioned::intent_schema(&p.request)
            || self.intent.intent_sha256 != canonical_sha256(p)?
            || p.request.artifact_id != p.artifact.artifact_id
            || !p.source.artifacts.contains(&p.artifact)
            || crate::destination::video::resolve_geometry(p.artifact.width,p.artifact.height,
                &crate::destination::video::GeometryRule::ExactAspect{width:p.artifact.width,height:p.artifact.height},false)?!=p.geometry
            || allocate(&p.request.configuration.policy,p.artifact.video_duration,
                p.artifact.audio.as_ref().map(|a|a.interval.duration()).transpose().map_err(|_|invalid("invalid share audio interval"))?)?!=p.budget
            || intent::filter_identity(p)?!=p.filter_identity_sha256
            || p.watermark.is_some()!=p.request.configuration.watermark.is_some()
        {
            return Err(invalid(
                "share native operation differs from its exact source/configuration/geometry intent",
            ));
        }
        intent::check_source(&p.artifact, &p.request.configuration)?;
        if let Some(w)=&p.watermark {
            w.validate()?;
            if Some(&w.payload.settings)!=p.request.configuration.watermark.as_ref()
                || w.payload.width!=p.geometry.width || w.payload.height!=p.geometry.height {
                return Err(invalid("share watermark binding differs from the selected settings/geometry"));
            }
        }
        if canonical_json_bytes(self)?.len() > if matches!(p.request.schema.as_str(), REQUEST_SCHEMA_V2 | REQUEST_SCHEMA_V4) { 2_097_152 } else { 262_144 } {
            return Err(invalid("share operation exceeds 256 KiB"));
        }
        Ok(())
    }
    fn reference(&self) -> crate::ConfigurationSchemaReference {
        if self.intent.payload.request.schema == REQUEST_SCHEMA_V4 {
            return crate::ConfigurationSchemaReference {id:OPERATION_SCHEMA_V4.into(),version:"4.0.0".into(),
                sha256:local::hash(include_bytes!("../../../../docs/contracts/share-video-operation-v4.schema.json"))};
        }
        if self.intent.payload.request.schema == REQUEST_SCHEMA_V3 {
            return crate::ConfigurationSchemaReference {id:OPERATION_SCHEMA_V3.into(),version:"3.0.0".into(),
                sha256:local::hash(include_bytes!("../../../../docs/contracts/share-video-operation-v3.schema.json"))};
        }
        if self.intent.payload.request.schema == REQUEST_SCHEMA_V2 {
            return crate::ConfigurationSchemaReference {id:OPERATION_SCHEMA_V2.into(),version:"2.0.0".into(),
                sha256:local::hash(include_bytes!("../../../../docs/contracts/share-video-operation-v2.schema.json"))};
        }
        crate::ConfigurationSchemaReference {
            id: OPERATION_SCHEMA.into(),
            version: "1.0.0".into(),
            sha256: local::hash(include_bytes!(
                "../../../../docs/contracts/share-video-operation-v1.schema.json"
            )),
        }
    }
    pub(crate) fn configuration(&self) -> Result<crate::ProviderConfiguration> {
        self.validate()?;
        let v = serde_json::to_value(self)
            .map_err(|_| invalid("cannot serialize share operation"))?;
        crate::ProviderConfiguration::new(
            crate::ProviderReference {
                id: PROVIDER_ID.into(),
                version: "1.0.0".into(),
            },
            crate::CapabilityReference {
                id: CAPABILITY_ID.into(),
                version: "1.0.0".into(),
            },
            self.reference(),
            v.as_object()
                .unwrap()
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        )
    }
    pub(crate) fn manifest(&self) -> Result<crate::ProviderManifest> {
        self.validate()?;
        let settings = &self.intent.payload.request.configuration.tools;
        let port = |name: &str, media: &str, role: &str, stream: &str| serde_json::json!({"name":name,"artifact_type":media,"artifact_role":role,"stream_role":stream,"cardinality":"one","immutable":true});
        let mut value = serde_json::json!({"schema":"aniflow.provider-manifest/v1","provider":{"id":PROVIDER_ID,"version":"1.0.0","display_name":"aniflow complete size-bounded share video encoder"},"configuration_schemas":[self.reference()],"capabilities":[{
            "id":CAPABILITY_ID,"version":"1.0.0","kind":"assembler_encoder","configuration_schema":self.reference(),"inputs":[port("source","video/mp4","temporal_source","video")],"outputs":[port("media","video/mp4","candidate_master","video"),port("evidence","application/vnd.aniflow.share-video-report+json","validation_evidence","timed_metadata")],
            "batching":"whole_artifact","max_concurrency":1,"requirements":{"tools":crate::video_assembly::component_inventory(settings).tools.iter().map(|t|serde_json::json!({"id":t.id,"version_requirement":format!("={}",t.version),"sha256":t.sha256})).collect::<Vec<_>>(),"codecs":[],"models":[],"compute":{"minimum_cpu_threads":1,"minimum_memory_mib":0,"minimum_storage_mib":0,"gpu":"forbidden","network":"forbidden"}},
            "behavior":{"determinism":"environment_dependent","fidelity":"lossy","cacheable":false,"content_changes":true,"side_effects":["filesystem_read","filesystem_write","environment_read","subprocess"]},"lifecycle":{"progress":"none","cancellation":"process_signal"}}],
            "provenance":{"required":["input_digests","output_digests","pipeline_configuration","effective_configuration","provider_identity","capability_identity","tool_versions","codec_versions","model_identities","validation_evidence"]}});
        for input in captioned::inputs(self) {
            value["capabilities"][0]["inputs"].as_array_mut().ok_or_else(||invalid("share inputs missing"))?
                .push(port(input.port,input.media,input.role_name(),input.stream_name()));
        }
        crate::ProviderManifest::from_json_slice(&canonical_json_bytes(&value)?)
    }
    pub(crate) fn output_limit(&self)->u64 {
        self.intent.payload.request.configuration.policy.exclusive_maximum_bytes-1
    }
    pub(crate) fn working_bytes(&self)->Result<u64> {
        let p=&self.intent.payload;
        let policy=&p.request.configuration.policy;
        let asset=if let Some(w)=&p.watermark { w.font_byte_count().checked_add(w.text_byte_count()).ok_or_else(||invalid("share asset allowance overflow"))? }else{0};
        let asset=asset.checked_add(captioned::asset_bytes(self)?).ok_or_else(||invalid("caption share assets overflow"))?;
        // Retain every attempted candidate and pass logs, allow faststart's temporary
        // candidate, provider/promoted output copies, both source snapshots,
        // two private tools, all reports and bounded text/font copies per attempt.
        let per_attempt=policy.maximum_candidate_bytes.checked_mul(2)
            .and_then(|n|n.checked_add(policy.maximum_pass_log_bytes))
            .and_then(|n|n.checked_add(asset)).ok_or_else(||invalid("share attempt allowance overflow"))?;
        let value=per_attempt.checked_mul(u64::from(policy.maximum_attempts))
            .and_then(|n|n.checked_add(p.artifact.byte_count.checked_mul(2)?))
            .and_then(|n|n.checked_add(self.output_limit().checked_mul(3)?))
            .and_then(|n|n.checked_add(REPORT_BYTES*3+268_435_456))
            .and_then(|n|n.checked_add(captioned::retained_input_bytes(self).ok()?.checked_mul(2)?))
            .ok_or_else(||invalid("share working allowance overflow"))?;
        if value>p.request.configuration.tools.maximum_working_bytes {
            return Err(invalid(&format!("all share attempts, copies, faststart scratch, logs, reports and assets require {value} bytes, exceeding maximum_working_bytes")));
        }
        Ok(value)
    }
    pub(crate) fn selection(&self) -> crate::temporal::StreamSelection {
        let audio = self.intent.payload.artifact.audio.is_some();
        crate::temporal::StreamSelection {
            video_stream: Some(0),
            audio_stream: audio.then_some(1),
            no_audio: !audio,
            discard_streams: Vec::new(),
            audio_extent: audio.then_some(crate::temporal::AudioExtentPolicy::PreserveExact),
        }
    }
}

impl ShareReport {
    pub(crate) fn validate_attempts(&self)->Result<()> {
        image::validate_report(self)?;
        let p=&self.operation.intent.payload;
        let policy=&p.request.configuration.policy;
        if self.attempts.is_empty() || self.attempts.len()>usize::from(policy.maximum_attempts)
            || self.observed_copied_audio_payload_bytes>p.budget.audio_reserve_bytes
            || p.artifact.audio.is_some()!=(self.observed_copied_audio_payload_bytes>0) {
            return Err(invalid("share report exceeds its finite attempt/audio allowance"));
        }
        let mut rate=p.budget.initial_video_bits_per_second;
        for (index,a) in self.attempts.iter().enumerate() {
            let last=index+1==self.attempts.len();
            let mut total=0u64;
            let mut names=std::collections::BTreeSet::new();
            for log in &a.pass_logs {
                if !matches!(log.name.as_str(),"x264-0.log"|"x264-0.log.mbtree")
                    || !names.insert(log.name.as_str()) || (log.name=="x264-0.log" && log.byte_count==0)
                    || log.sha256.len()!=64 || !log.sha256.bytes().all(|b|b.is_ascii_hexdigit()&&!b.is_ascii_uppercase()) {
                    return Err(invalid("share statistics identities are invalid or duplicated"));
                }
                total=total.checked_add(log.byte_count).ok_or_else(||invalid("share statistics length overflow"))?;
            }
            if a.ordinal as usize!=index+1 || a.video_bits_per_second!=rate
                || a.pass_filter_identity_sha256!=vec![p.filter_identity_sha256.clone();2]
                || a.final_candidate_bytes==0 || a.final_candidate_bytes>policy.maximum_candidate_bytes
                || a.final_candidate_sha256.len()!=64 || !a.final_candidate_sha256.bytes().all(|b|b.is_ascii_hexdigit()&&!b.is_ascii_uppercase())
                || total>policy.maximum_pass_log_bytes || !names.contains("x264-0.log")
                || a.under_exclusive_cap!=is_under_cap(policy,a.final_candidate_bytes)
                || last!=a.under_exclusive_cap {
                return Err(invalid("share attempts differ from the exact filter/rate/size retry chain"));
            }
            if !last { rate=retry_rate(policy,rate,a.final_candidate_bytes)?; }
        }
        let last=self.attempts.last().unwrap();
        if last.final_candidate_bytes!=self.output_bytes || last.final_candidate_sha256!=self.output_sha256
            || !is_under_cap(policy,self.output_bytes) {
            return Err(invalid("share output is not the exact complete under-cap final attempt"));
        }
        Ok(())
    }
}

pub(crate) fn completion_lineage(
    direct:Vec<crate::final_video::FinalSourceIdentity>,
    payload:&SharePayload,
)->Result<Vec<crate::final_video::FinalSourceIdentity>> {
    // The handoff projects this stage's one accepted master. The complete
    // transitive parent handoff stays hash-bound in the private operation.
    if direct.len()!=1 || direct[0].id!="source_video" || direct[0].artifact_type!="video/mp4"
        || direct[0].sha256!=payload.artifact.sha256 || direct[0].byte_count!=payload.artifact.byte_count
        || direct[0].file_count!=1 {
        return Err(invalid("share completion lineage differs from its one exact accepted master"));
    }
    Ok(direct)
}
