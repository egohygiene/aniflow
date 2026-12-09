use super::*;
use crate::frame_extraction::{FrameExtractionConfiguration,references::SamplingPolicy};
use crate::music_video_recipe::manual::ManualReview;
use serde::{Deserialize,Serialize};
use std::path::{Path,PathBuf};
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceSelection {
    pub video_run_directory:PathBuf,pub artifact_id:String,pub reference_run_directory:PathBuf,
    pub extraction_configuration:FrameExtractionConfiguration,pub sampling_policy:SamplingPolicy,
    pub provider_executable:PathBuf,pub selected_sample_ordinals:Vec<u64>,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {pub schema:String,pub enabled:bool,pub source:Option<SourceSelection>,pub review:Option<ManualReview>}
fn absolute(p:&Path)->bool {p.is_absolute()&&p.to_str().is_some_and(|s|s.len()<=4096&&!s.chars().any(char::is_control)
    &&!s.split('/').any(|v|matches!(v,"."|"..")))}
impl Request {
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()>262_144{return Err(invalid("vision request exceeds256KiB"));}
        let raw:serde_json::Value=serde_json::from_slice(bytes).map_err(|_|invalid("vision request requires closed JSON"))?;
        if !raw.is_object()||!raw["enabled"].is_boolean()
            ||raw.get("source").is_none_or(|s|!s.is_null()&&!s.is_object())
            ||raw.get("review").is_none_or(|s|!s.is_null()&&(!s.is_object()||!s["decision"].is_string()))
        {return Err(invalid("vision request requires explicit source/review object records"));}
        if raw["source"].is_object() {
            let s=&raw["source"];let c=&s["extraction_configuration"];let stream=&c["source_selection"];
            if !c.is_object()||!stream.is_object()||!stream["no_audio"].is_boolean()
                ||stream.get("audio_extent").is_some_and(|v|!v.is_null()&&!v.is_string())
                ||!c["ffmpeg"].is_object()||!c["ffprobe"].is_object()||!s["sampling_policy"].is_object()||!s["sampling_policy"]["overflow"].is_string()
                ||!s["selected_sample_ordinals"].is_array()
            {return Err(invalid("vision source uses typed extraction/sampling object records"));}
        }
        let value:Self=serde_json::from_slice(bytes).map_err(|_|invalid("vision request differs from closed contract"))?;
        value.validate()?;Ok(value)
    }
    pub fn validate(&self)->Result<()> {
        if self.schema!=REQUEST_SCHEMA{return Err(invalid("unsupported sampled-vision request"));}
        if !self.enabled{return Ok(());}
        let source=self.source.as_ref().ok_or_else(||invalid("enabled vision needs selected current native references"))?;
        source.extraction_configuration.validate()?;source.sampling_policy.validate()?;
        if !crate::destination::identifier(&source.artifact_id)
            ||[&source.video_run_directory,&source.reference_run_directory,&source.provider_executable].iter().any(|p|!absolute(p))
            ||source.selected_sample_ordinals.is_empty()||source.selected_sample_ordinals.len()>8
            ||source.selected_sample_ordinals.iter().any(|n|*n>255)
            ||source.selected_sample_ordinals.windows(2).any(|a|a[0]>=a[1])
        {return Err(invalid("vision needs normalized private inputs and1..8ordered unique selected samples"));}
        if let Some(review)=&self.review{review.validate()?;}
        Ok(())
    }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Modality {ReviewedPngFrames}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Configuration {
    pub schema:String,pub deployment:super::super::runtime::Configuration,pub modality:Modality,
    pub maximum_images:u16,pub maximum_image_bytes:u64,pub maximum_total_image_bytes:u64,
    pub maximum_pixels:u64,pub maximum_request_bytes:u64,pub maximum_working_bytes:u64,pub minimum_free_bytes:u64,
}
impl Configuration {
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()>32_768{return Err(invalid("vision deployment exceeds32KiB"));}
        let raw:serde_json::Value=serde_json::from_slice(bytes).map_err(|_|invalid("vision deployment requires closed JSON"))?;
        if !raw.is_object()||!raw["deployment"].is_object()||!raw["modality"].is_string(){
            return Err(invalid("vision deployment requires explicit model and modality records"));}
        let value:Self=serde_json::from_slice(bytes).map_err(|_|invalid("vision deployment differs from closed contract"))?;
        value.validate()?;Ok(value)
    }
    pub fn validate(&self)->Result<()>{
        self.deployment.validate()?;
        if self.schema!=CONFIGURATION_SCHEMA||!(1..=8).contains(&self.maximum_images)
            ||!(1..=8_388_608).contains(&self.maximum_image_bytes)
            ||!(1..=16_777_216).contains(&self.maximum_total_image_bytes)
            ||self.maximum_image_bytes>self.maximum_total_image_bytes
            ||!(1..=16_777_216).contains(&self.maximum_pixels)
            ||!(262_144..=33_554_432).contains(&self.maximum_request_bytes)
            ||!(1_048_576..=268_435_456).contains(&self.maximum_working_bytes)||self.minimum_free_bytes>1_099_511_627_776
        {return Err(invalid("vision needs explicit finite image/count/pixel/request bounds"));}
        Ok(())
    }
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Image {
    pub image_id:String,pub sha256:String,pub byte_count:u64,pub width:u32,pub height:u32,
    pub final_frame_ordinal:u64,pub final_pts:crate::temporal::RationalTime,
    pub source_interval:crate::temporal::TimeRange,pub decoded_rgb24_sha256:String,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Packet {
    pub schema:String,pub packet_sha256:String,pub record_packet:super::super::Packet,
    pub reference_manifest_sha256:String,pub reference_plan_sha256:String,pub reference_run_manifest_sha256:String,
    pub reference_checkpoint_sha256:String,pub images:Vec<Image>,pub full_movie_reviewed:bool,pub omissions:Vec<String>,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preparation {
    pub schema:String,pub enabled:bool,pub packet:Option<Packet>,pub review_context_sha256:Option<String>,
    pub review_subject_sha256:Option<String>,pub review_ready:bool,pub review_authority:String,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Citation {pub fact_id:Option<String>,pub image_id:Option<String>,pub final_frame_ordinal:Option<u64>,pub final_pts:Option<crate::temporal::RationalTime>}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {pub text:String,pub citations:Vec<Citation>}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    pub schema:String,pub packet_sha256:String,pub declared_identity:super::super::CandidateIdentity,
    pub observed_fact_ids:Vec<String>,pub observed_image_ids:Vec<String>,pub suggestions:Vec<Note>,pub questions:Vec<Note>,
}
impl Candidate {
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()>65_536{return Err(invalid("vision candidate exceeds64KiB"));}
        {
            let raw:serde_json::Value=serde_json::from_slice(bytes).map_err(|_|invalid("vision candidate requires JSON records"))?;
            candidate_shape(&raw)?;
            serde_json::from_slice(bytes).map_err(|_|invalid("vision candidate differs from closed contract"))
        }
    }
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Advisory {
    pub schema:String,pub advisory_sha256:String,pub packet_sha256:String,pub candidate_sha256:String,
    pub declared_identity:super::super::CandidateIdentity,pub observed_record_facts:Vec<super::super::Fact>,
    pub observed_images:Vec<Image>,pub suggestions:Vec<Note>,pub questions:Vec<Note>,pub omissions:Vec<String>,
    pub semantic_grounding:String,pub media_samples:u64,pub full_movie_reviewed:bool,
    pub technical_acceptance_authority:bool,pub creative_approval:String,pub publication_authority:String,
    pub input_kind:String,pub provider_execution_observed:bool,
}
impl Packet {
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()>131_072{return Err(invalid("vision packet exceeds128KiB"));}
        let raw:serde_json::Value=serde_json::from_slice(bytes).map_err(|_|invalid("vision packet requires JSON records"))?;
        packet_shape(&raw)?;
        let value:Self=serde_json::from_slice(bytes).map_err(|_|invalid("vision packet differs from closed contract"))?;
        value.validate()?;Ok(value)
    }
    pub fn validate(&self)->Result<()> {
        self.record_packet.validate()?;
        for hash in [&self.packet_sha256,&self.reference_manifest_sha256,&self.reference_plan_sha256,
            &self.reference_run_manifest_sha256,&self.reference_checkpoint_sha256]{
            crate::provider::require_sha256(hash,"vision packet identity")?;
        }
        if self.schema!=PACKET_SCHEMA||self.packet_sha256!=super::owner::packet_hash(self)?
            ||self.images.is_empty()||self.images.len()>8||self.full_movie_reviewed||self.omissions!=super::owner::omissions()
        {return Err(invalid("vision packet differs from its bounded explicit coverage"));}
        let period=self.record_packet.frame_rate.reciprocal().map_err(|_|invalid("vision record clock unavailable"))?;
        let mut ids=std::collections::BTreeSet::new();let mut total=0_u64;let mut previous=None;
        for image in &self.images {
            total=total.checked_add(image.byte_count).filter(|n|*n<=16_777_216).ok_or_else(||invalid("vision packet raw aggregate exceeds16MiB"))?;
            let pixels=u64::from(image.width).checked_mul(u64::from(image.height));
            crate::provider::require_sha256(&image.sha256,"selected vision PNG")?;
            crate::provider::require_sha256(&image.decoded_rgb24_sha256,"selected native RGB evidence")?;
            let expected=self.record_packet.selected_final_video_interval.start.checked_add(
                period.checked_mul(image.final_frame_ordinal).map_err(|_|invalid("vision ordinal clock overflow"))?)
                .map_err(|_|invalid("vision frame PTS overflow"))?;
            if !crate::destination::identifier(&image.image_id)||!ids.insert(&image.image_id)
                ||image.final_frame_ordinal>=self.record_packet.frame_count||image.final_frame_ordinal>99_999
                ||previous.is_some_and(|n|n>=image.final_frame_ordinal)||!(1..=8_388_608).contains(&image.byte_count)
                ||image.width==0||image.height==0||pixels.is_none_or(|n|n>16_777_216)
                ||image.final_pts!=expected||image.source_interval.start!=expected
                ||image.source_interval.end!=expected.checked_add(period).map_err(|_|invalid("vision frame end overflow"))?
            {return Err(invalid("vision selected image identity/frame/PTS differs"));}
            previous=Some(image.final_frame_ordinal);
        }
        Ok(())
    }
}

fn rational_shape(v:&serde_json::Value)->bool{v.is_object()}
fn interval_shape(v:&serde_json::Value)->bool{v.is_object()&&rational_shape(&v["start"])&&rational_shape(&v["end"])}
pub(super) fn candidate_shape(v:&serde_json::Value)->Result<()> {
    if !v.is_object()||!v["declared_identity"].is_object(){return Err(invalid("vision candidate requires named records"));}
    for field in ["suggestions","questions"] {
        let values=v[field].as_array().ok_or_else(||invalid("vision notes require arrays"))?;
        for note in values {
            if !note.is_object(){return Err(invalid("vision notes require records"));}
            for c in note["citations"].as_array().ok_or_else(||invalid("vision citations require arrays"))? {
                if !c.is_object()||["fact_id","image_id","final_frame_ordinal","final_pts"].iter().any(|key|c.get(*key).is_none())
                    ||c.get("final_pts").is_none_or(|p|!p.is_null()&&!rational_shape(p)){
                    return Err(invalid("vision citations require named rational records"));}
            }
        }
    }
    Ok(())
}
fn packet_shape(v:&serde_json::Value)->Result<()> {
    let record=&v["record_packet"];
    if !v.is_object()||!record.is_object()||!rational_shape(&record["frame_rate"])
        ||!interval_shape(&record["selected_final_video_interval"]){return Err(invalid("vision packet requires named record clocks"));}
    for fact in record["facts"].as_array().ok_or_else(||invalid("vision facts require arrays"))? {
        let value=&fact["value"];
        if !fact.is_object()||!value.is_object()||!value["kind"].is_string()
            ||value["kind"]=="rational"&&!rational_shape(&value["value"])
            ||value["kind"]=="interval"&&!interval_shape(&value["value"])
        {return Err(invalid("vision facts require named value/clock records"));}
    }
    for image in v["images"].as_array().ok_or_else(||invalid("vision images require arrays"))? {
        if !image.is_object()||!rational_shape(&image["final_pts"])||!interval_shape(&image["source_interval"]){
            return Err(invalid("vision image clock requires named records"));}
    }
    Ok(())
}
