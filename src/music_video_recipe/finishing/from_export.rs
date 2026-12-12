//! Prepare ordinary finishing requests from an existing accepted native export.
//! Current native owners retain all media, checkpoint and review authority.
use super::{coordinator, variants, FinishingCaptions};
use crate::destination::{invalid, local};
use crate::final_video::{self, finishing_parent};
use crate::provider::{canonical_json_bytes, canonical_sha256};
use crate::{CancellationToken, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
pub const REQUEST_SCHEMA: &str="aniflow.finishing-from-export-request/v1";
pub const PLAN_SCHEMA: &str="aniflow.finishing-from-export-plan/v1";
pub const RECEIPT_SCHEMA: &str="aniflow.finishing-from-export-receipt/v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub coordinator_schema: String,
    pub output_directory: PathBuf,
    pub delivery: crate::video_assembly::AssemblyConfiguration,
    pub provider_executable: PathBuf,
    pub variants: Vec<variants::VariantSelection>,
    #[serde(default)] pub captions: Option<FinishingCaptions>,
    #[serde(default)] pub creator_text: Option<crate::creator_watermark::Configuration>,
    #[serde(default)] pub creator_image: Option<crate::creator_watermark::image::Configuration>,
    #[serde(default)] pub share: Option<crate::destination::video::share::ShareConfiguration>,
    #[serde(default)] pub clean_delivery: Option<crate::destination::video::VideoExportConfiguration>,
    #[serde(default)] pub caption_review: Option<coordinator::CaptionReviewSelection>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub exported_run_directory: PathBuf,
    pub exported_artifact_id: String,
    pub original_source_id: String,
    pub settings: Settings,
}
fn project_schema(settings:&Settings)->Result<&'static str> {
    Ok(match settings.coordinator_schema.as_str() {
        coordinator::REQUEST_SCHEMA=>variants::REQUEST_SCHEMA,
        coordinator::REQUEST_SCHEMA_V2=>variants::REQUEST_SCHEMA_V2,
        coordinator::REQUEST_SCHEMA_V3=>if settings.captions.is_some(){variants::REQUEST_SCHEMA_V2}else{variants::REQUEST_SCHEMA},
        coordinator::REQUEST_SCHEMA_V4=>variants::REQUEST_SCHEMA_V3,
        coordinator::REQUEST_SCHEMA_V5=>variants::REQUEST_SCHEMA_V4,
        coordinator::REQUEST_SCHEMA_V6=>variants::REQUEST_SCHEMA_V5,
        coordinator::REQUEST_SCHEMA_V7=>variants::REQUEST_SCHEMA_V6,
        coordinator::REQUEST_SCHEMA_V8=>variants::REQUEST_SCHEMA_V7,
        coordinator::REQUEST_SCHEMA_V9=>variants::REQUEST_SCHEMA_V8,
        _=>return Err(invalid("select a supported explicit finite coordinator schema")),
    })
}
impl Request {
    pub fn from_json_slice(bytes:&[u8])->Result<Self> {
        if bytes.len()>262_144{return Err(invalid("from-export request exceeds256KiB"));}
        let raw:serde_json::Value=serde_json::from_slice(bytes).map_err(|_|invalid("closed from-export JSON required"))?;
        if !raw.is_object()||!raw["settings"].is_object()||!raw["settings"]["delivery"].is_object()
            ||!raw["settings"]["variants"].is_array()
            ||["ffmpeg","ffprobe"].iter().any(|key|!raw["settings"]["delivery"][*key].is_object())
            ||["captions","creator_text","creator_image","share","clean_delivery","caption_review"].iter().any(|key|
                raw["settings"].get(*key).is_some_and(|v|!v.is_null()&&!v.is_object()))
        {return Err(invalid("from-export settings require closed object records and explicit variant rows"));}
        let result:Self=serde_json::from_value(raw).map_err(|_|invalid("from-export request differs from its closed contract"))?;
        result.validate()?;Ok(result)
    }
    pub fn validate(&self)->Result<()> {
        project_schema(&self.settings)?;
        self.settings.delivery.validate()?;
        if self.schema!=REQUEST_SCHEMA||!self.exported_run_directory.is_absolute()
            ||self.exported_run_directory.to_str().is_none_or(|s|s.len()>4096||s.chars().any(char::is_control)
                ||s.split(['/', '\\']).any(|p|matches!(p,"."|"..")))
            ||self.exported_artifact_id.is_empty()||self.exported_artifact_id.len()>64
            ||self.original_source_id.is_empty()||self.original_source_id.len()>64
            ||(self.settings.creator_text.is_some()&&self.settings.creator_image.is_some())
        {return Err(invalid("select one exact accepted export, original source ID and explicit finishing family"));}
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Plan {
    pub schema: String,
    pub exported_artifact_id: String,
    pub accepted_export_chain: Vec<finishing_parent::Witness>,
    pub coordinator_request: coordinator::Request,
    pub coordinator_request_sha256: String,
    pub coordination_sha256: String,
    pub extraction_requested: bool,
    pub upscale_requested: bool,
    pub media_processing_started: bool,
    pub creative_approval: String,
    pub publication_authority: String,
}
fn build(request:&Request,token:&CancellationToken)->Result<(Plan,finishing_parent::AcceptedParent)> {
    crate::destination::cancelled(token)?;request.validate()?;
    let parent=finishing_parent::observe(&request.exported_run_directory,&request.exported_artifact_id,token)?;
    let completion=parent.completion();
    if completion.source_lineage.iter().filter(|s|s.id==request.original_source_id).count()!=1 {
        return Err(invalid("original source ID must match the retained accepted master's exact lineage"));
    }
    let master=completion.artifacts.iter().find(|a|a.variant==final_video::FinalVideoVariant::CleanArchivalMaster)
        .ok_or_else(||invalid("accepted clean master missing"))?;
    let s=&request.settings;
    let watermark=if let Some(image)=&s.creator_image {Some(canonical_sha256(image)?)}else{
        s.creator_text.as_ref().map(canonical_sha256).transpose()?};
    let share=s.share.as_ref().map(|selected|Ok::<_,crate::Error>(variants::ShareSelection {
        owner_configuration_sha256:canonical_sha256(selected)?,exclusive_maximum_bytes:selected.policy.exclusive_maximum_bytes,
    })).transpose()?;
    let owner=coordinator::Request {
        schema:s.coordinator_schema.clone(),
        project:variants::VariantProjectRequest {
            schema:project_schema(s)?.into(),video_run_directory:parent.run_directory().to_path_buf(),
            original_source_id:request.original_source_id.clone(),master_artifact_id:master.artifact_id.clone(),
            output_directory:s.output_directory.clone(),delivery:s.delivery.clone(),captions:s.captions.clone(),
            watermark_owner_configuration_sha256:watermark,share,variants:s.variants.clone(),
        },
        creator_text:s.creator_text.clone(),share:s.share.clone(),provider_executable:s.provider_executable.clone(),
        caption_review:s.caption_review.clone(),clean_delivery:s.clean_delivery.clone(),creator_image:s.creator_image.clone(),
    };
    let owner=coordinator::Request::from_json_slice(&canonical_json_bytes(&owner)?)?;
    let native=coordinator::plan(&owner,token)?;
    parent.recheck(token)?;
    let result=Plan {schema:PLAN_SCHEMA.into(),exported_artifact_id:request.exported_artifact_id.clone(),
        accepted_export_chain:parent.chain().to_vec(),coordinator_request_sha256:canonical_sha256(&owner)?,
        coordinator_request:owner,coordination_sha256:native.coordination_sha256,
        extraction_requested:false,upscale_requested:false,media_processing_started:false,
        creative_approval:"not_granted_by_export_navigation".into(),publication_authority:"none".into()};
    if canonical_json_bytes(&result)?.len()>1_048_576{return Err(invalid("from-export plan exceeds1MiB"));}
    Ok((result,parent))
}
pub fn plan(request:&Request,token:&CancellationToken)->Result<Plan>{Ok(build(request,token)?.0)}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Receipt {
    pub schema:String,pub directory:PathBuf,pub plan:Plan,
    pub request_file_sha256:String,pub request_file_bytes:u64,pub completed:bool,
}
pub fn prepare(request:&Request,directory:&Path,token:&CancellationToken)->Result<Receipt>{
    let (plan,parent)=build(request,token)?;
    crate::destination::cancelled(token)?;
    if directory.to_str().is_none_or(|s|s.len()>4096||s.chars().any(char::is_control)
        ||s.split(['/', '\\']).any(|p|matches!(p,"."|".."))) {
        return Err(invalid("from-export packet path must be normalized UTF-8 without controls"));
    }
    local::parent(directory)?;
    let owner=&plan.coordinator_request;
    let mut protected=vec![owner.provider_executable.as_path(),owner.project.output_directory.as_path(),
        owner.project.delivery.ffmpeg.executable.as_path(),owner.project.delivery.ffprobe.executable.as_path()];
    protected.extend(parent.chain().iter().map(|w|w.run_directory.as_path()));
    if let Some(s)=&owner.project.captions {protected.extend([s.lyrics_run_directory.as_path(),
        s.lyrics_delivery_directory.as_path(),s.configuration.font.file.as_path()]);}
    if let Some(s)=&owner.creator_text {protected.push(s.text.font.file.as_path());}
    if let Some(s)=&owner.creator_image {protected.push(s.image.file.as_path());}
    if let Some(s)=&owner.caption_review {protected.push(s.preview_run_directory.as_path());}
    for path in protected {if directory.starts_with(path)||path.starts_with(directory){
        return Err(invalid("from-export request packet must be disjoint from all accepted source/settings/output paths"));}}
    let bytes=canonical_json_bytes(owner)?;
    local::directory(directory)?;
    local::write(&directory.join("finishing-request.json"),&bytes)?;
    parent.recheck(token)?;
    if coordinator::plan(owner,token)?.coordination_sha256!=plan.coordination_sha256{
        return Err(invalid("from-export native selection changed before request packet completion"));
    }
    let receipt=Receipt {schema:RECEIPT_SCHEMA.into(),directory:directory.to_path_buf(),plan,
        request_file_sha256:local::hash(&bytes),request_file_bytes:bytes.len() as u64,completed:true};
    local::write(&directory.join("receipt.json"),&canonical_json_bytes(&receipt)?)?;
    local::sync(directory)?;crate::destination::cancelled(token)?;Ok(receipt)
}

#[cfg(test)]
mod tests;
