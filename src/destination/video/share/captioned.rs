//! Reviewed caption composition inside the existing bounded share encoder.
use super::*;
use crate::subtitle_delivery::{self as caption, CaptionDeliveryRequest, CaptionOperation, CaptionRequest, CaptionRunRequest, CaptionWork};
use crate::music_video_recipe::manual::ManualReview;
use serde::{Deserialize,Serialize};
use std::path::Path;

pub const REQUEST_SCHEMA_V2:&str="aniflow.share-video-request/v2";
pub const INTENT_SCHEMA_V2:&str="aniflow.share-video-intent/v2";
pub const OPERATION_SCHEMA_V2:&str="aniflow.share-video-operation/v2";
pub const REPORT_SCHEMA_V2:&str="aniflow.share-video-report/v2";
pub const STATUS_SCHEMA_V2:&str="aniflow.share-video-status/v2";

#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptionSelection {
    pub request:CaptionRequest,
    pub preview_run_directory:std::path::PathBuf,
    pub declaration:ManualReview,
}
impl CaptionSelection {
    fn native(&self,provider:&Path)->CaptionDeliveryRequest {
        CaptionDeliveryRequest {run:CaptionRunRequest {request:self.request.clone(),provider_executable:provider.to_path_buf()},
            preview_run_directory:self.preview_run_directory.clone(),declaration:self.declaration.clone()}
    }
}
pub(crate) fn intent_schema(request:&ShareRequest)->&'static str {
    if request.schema==image_captioned::REQUEST_SCHEMA_V4 { return image_captioned::INTENT_SCHEMA_V4; }
    if request.schema==image::REQUEST_SCHEMA_V3 { return image::INTENT_SCHEMA_V3; }
    if request.schema==REQUEST_SCHEMA_V2 {INTENT_SCHEMA_V2}else{"aniflow.share-video-intent/v1"}
}
pub(crate) fn operation_schema(request:&ShareRequest)->&'static str {
    if request.schema==image_captioned::REQUEST_SCHEMA_V4 { return image_captioned::OPERATION_SCHEMA_V4; }
    if request.schema==image::REQUEST_SCHEMA_V3 { return image::OPERATION_SCHEMA_V3; }
    if request.schema==REQUEST_SCHEMA_V2 {OPERATION_SCHEMA_V2}else{OPERATION_SCHEMA}
}
pub(crate) fn report_schema(request:&ShareRequest)->&'static str {
    if request.schema==image_captioned::REQUEST_SCHEMA_V4 { return image_captioned::REPORT_SCHEMA_V4; }
    if request.schema==image::REQUEST_SCHEMA_V3 { return image::REPORT_SCHEMA_V3; }
    if request.schema==REQUEST_SCHEMA_V2 {REPORT_SCHEMA_V2}else{REPORT_SCHEMA}
}
pub(crate) fn validate_request(request:&ShareRequest)->Result<()> {
    if !matches!(request.schema.as_str(), REQUEST_SCHEMA_V2 | image_captioned::REQUEST_SCHEMA_V4) {
        if request.captions.is_some(){return Err(invalid("reviewed caption sharing requires explicit request v2"));}
        return Ok(());
    }
    image_captioned::validate_request(request)?;
    let selected=request.captions.as_ref().ok_or_else(||invalid("caption share v2 requires explicit current preview and caption selection"))?;
    selected.request.validate()?;
    selected.declaration.validate()?;
    let allowed = if request.schema==image_captioned::REQUEST_SCHEMA_V4 {
        selected.request.schema==caption::PNG_REQUEST_SCHEMA
    } else { matches!(selected.request.schema.as_str(), caption::MASTER_REQUEST_SCHEMA | caption::BRANDED_REQUEST_SCHEMA) };
    if !allowed
        || !selected.request.is_archival_master_profile()
        || selected.request.video_run_directory!=request.source_run_directory
        || selected.request.artifact_id!=request.artifact_id
        || selected.request.configuration.settings!=request.configuration.tools
        || request.configuration.watermark.is_some()
        || request.configuration.policy.exclusive_maximum_bytes>SHARE_EXCLUSIVE_BYTES
        || !selected.preview_run_directory.is_absolute()
        || selected.preview_run_directory.to_str().is_none_or(|v|v.len()>4096||v.chars().any(char::is_control)
            ||v.split(['/', '\\']).any(|p|matches!(p,"."|"..")))
        || selected.declaration.decision!=crate::music_video_recipe::manual::ReviewDecision::Approve
    {return Err(invalid("caption shares require the same clean master/tools, genuine approved preview, no duplicate watermark and an exclusive cap at most 105000000 bytes"));}
    Ok(())
}
pub(crate) fn request_shape(value:&serde_json::Value)->Result<()> {
    if !matches!(value.get("schema").and_then(serde_json::Value::as_str), Some(REQUEST_SCHEMA_V2 | image_captioned::REQUEST_SCHEMA_V4)) {
        if value.get("captions").is_some(){return Err(invalid("legacy share JSON excludes captions even null"));}
        return Ok(());
    }
    let c=&value["captions"];
    if !c.is_object()||!c["request"].is_object()||!c["preview_run_directory"].is_string()
        ||!c["declaration"].is_object()||!c["declaration"]["decision"].is_string()
    {return Err(invalid("caption share requires closed object request/review records"));}
    caption::CaptionRequest::from_json_slice(&canonical_json_bytes(&c["request"])?)?;
    Ok(())
}
pub(crate) fn capture(request:&ShareRequest,token:&CancellationToken)->Result<Option<CaptionOperation>> {
    let Some(selection)=&request.captions else{return Ok(None)};
    validate_request(request)?;
    Ok(Some(caption::current_delivery_operation(&selection.native(&request.provider_executable),token)?))
}
pub(crate) fn validate_operation(operation:&ShareOperation)->Result<()> {
    let p=&operation.intent.payload;
    if !matches!(p.request.schema.as_str(), REQUEST_SCHEMA_V2 | image_captioned::REQUEST_SCHEMA_V4) {
        if p.captions.is_some(){return Err(invalid("legacy share operation excludes resolved caption bindings"));}
        return Ok(());
    }
    let selection=p.request.captions.as_ref().ok_or_else(||invalid("caption share selection missing"))?;
    let cap=p.captions.as_ref().ok_or_else(||invalid("caption share resolved operation missing"))?;
    cap.validate()?;
    if cap.work!=CaptionWork::Deliver||cap.request!=selection.request
        ||cap.source.artifact!=p.artifact||cap.source.completion_id!=p.source.completion_id
        ||cap.source.plan_sha256!=p.source.plan_sha256||cap.source.run_manifest_sha256!=p.source.run_manifest_sha256
        ||cap.preview.as_ref().map(|v|v.run_directory.as_path())!=Some(selection.preview_run_directory.as_path())
        ||cap.declaration.as_ref()!=Some(&selection.declaration)
        ||p.watermark.is_some()
    {return Err(invalid("caption share differs from the exact clean master, current combined program or supplied preview declaration"));}
    Ok(())
}
pub(crate) fn operation_shape(value:&serde_json::Value)->Result<()> {
    image::operation_shape(value)?;
    let payload=&value["intent"]["payload"];
    request_shape(&payload["request"])?;
    if !matches!(value.get("schema").and_then(serde_json::Value::as_str), Some(OPERATION_SCHEMA_V2 | image_captioned::OPERATION_SCHEMA_V4)) {
        if payload.get("captions").is_some(){return Err(invalid("legacy share operation JSON excludes caption bindings even null"));}
    }else{
        if !payload["captions"].is_object(){return Err(invalid("caption share operation requires its resolved caption object"));}
        caption::branded::operation_shape(&payload["captions"])?;
    }
    Ok(())
}
pub(crate) fn read_report(path:&Path)->Result<ShareReport> {
    let value:serde_json::Value=read_document(path)?;
    operation_shape(&value["operation"])?;
    image::report_shape(&value)?;
    serde_json::from_value(value).map_err(|_|invalid("share report differs from its closed versioned shape"))
}
pub(crate) fn recheck(operation:&ShareOperation,token:&CancellationToken)->Result<()> {
    image::recheck(operation,token)?;
    if capture(&operation.intent.payload.request,token)?!=operation.intent.payload.captions {
        return Err(invalid("caption share source, SRT/font, compositor, preview or genuine declaration changed"));
    }
    Ok(())
}
pub(crate) fn protected(request:&ShareRequest)->Vec<&Path> {
    let mut paths=Vec::new();
    if let Some(image)=&request.creator_image { paths.push(image.image.file.as_path()); }
    if let Some(s)=&request.captions {
        paths.extend([s.request.lyrics_run_directory.as_path(),s.request.lyrics_delivery_directory.as_path(),
            s.request.configuration.font.file.as_path(),s.preview_run_directory.as_path()]);
        if let Some(c)=&s.request.creator_text {paths.push(c.text.font.file.as_path());}
    }
    paths
}
pub(crate) struct Input<'a> {
    pub id:&'static str,pub port:&'static str,pub media:&'static str,pub role:crate::ArtifactRole,
    pub stream:crate::StreamRole,pub path:&'a Path,pub sha:&'a str,pub bytes:u64,pub maximum:u64,
}
impl Input<'_> {
    pub fn role_name(&self)->&'static str {
        if self.port=="caption_srt"{"temporal_component"}else{"intermediate"}
    }
    pub fn stream_name(&self)->&'static str {
        if self.port=="caption_srt"{"subtitle"}else{"attachment"}
    }
}
pub(crate) fn inputs(operation:&ShareOperation)->Vec<Input<'_>> {
    let mut inputs=Vec::new();
    if let Some(c)=&operation.intent.payload.captions {
        inputs.push(Input {id:"share_caption_srt",port:"caption_srt",media:"application/x-subrip",
            role:crate::ArtifactRole::TemporalComponent,stream:crate::StreamRole::Subtitle,path:&c.lyrics.srt_file,
            sha:&c.lyrics.srt_sha256,bytes:c.lyrics.srt_byte_count,maximum:crate::destination::local::DOCUMENT_BYTES});
        inputs.push(Input {id:"share_caption_font",port:"caption_font",media:"application/octet-stream",
            role:crate::ArtifactRole::Intermediate,stream:crate::StreamRole::Attachment,path:&c.request.configuration.font.file,
            sha:&c.request.configuration.font.sha256,bytes:c.font_byte_count,maximum:16_777_216});
        if let Some(b)=&c.creator_text {
            inputs.push(Input {id:"share_creator_font",port:"creator_font",media:"application/octet-stream",
                role:crate::ArtifactRole::Intermediate,stream:crate::StreamRole::Attachment,path:&b.creator.payload.settings.font.file,
                sha:&b.creator.payload.settings.font.sha256,bytes:b.creator.font_byte_count(),maximum:16_777_216});
        }
    }
    inputs.extend(image::inputs(operation));
    inputs
}
pub(crate) fn check_inputs(plan:&crate::PipelineV3Plan,operation:&ShareOperation)->Result<()> {
    let expected=inputs(operation);
    if plan.payload.inputs.len()!=1+expected.len(){return Err(invalid("share caption native input membership changed"));}
    for pin in expected {
        let selected:Vec<_>=plan.payload.inputs.iter().filter(|i|i.id==pin.id).collect();
        if selected.len()!=1||selected[0].content_sha256!=pin.sha||selected[0].byte_count!=pin.bytes {
            return Err(invalid("share caption inputs differ from current exact SRT/font bindings"));
        }
    }
    Ok(())
}
pub(crate) fn retained_input_bytes(operation:&ShareOperation)->Result<u64> {
    inputs(operation).iter().try_fold(0u64,|n,i|n.checked_add(i.bytes).ok_or_else(||invalid("caption share input allowance overflow")))
}
pub(crate) fn assets(operation:&ShareOperation)->Vec<(String,u64)> {
    let mut result=Vec::new();
    if let Some(c)=&operation.intent.payload.captions {
        result.push(("font.ttf".into(),c.font_byte_count));
        result.extend(c.cues.iter().enumerate().map(|(i,c)|(format!("cue-{i:04}.txt"),c.text.len() as u64)));
        if let Some(b)=&c.creator_text {
            result.push(("watermark-font.ttf".into(),b.creator.font_byte_count()));
            result.push(("watermark.txt".into(),b.creator.text_byte_count()));
        }
    }
    result.extend(image::assets(operation));
    result
}
pub(crate) fn asset_bytes(operation:&ShareOperation)->Result<u64> {
    assets(operation).iter().try_fold(0u64,|n,(_,bytes)|n.checked_add(*bytes).ok_or_else(||invalid("caption share asset allowance overflow")))
}
pub(crate) fn materialize(operation:&ShareOperation,root:&Path,token:&CancellationToken,minimum_free_bytes:u64)->Result<()> {
    let Some(c)=&operation.intent.payload.captions else{return Ok(())};
    c.validate()?;
    crate::frame_io::copy_pinned_with_reserve(&c.request.configuration.font.file,&root.join("font.ttf"),
        &(c.request.configuration.font.sha256.clone(),c.font_byte_count),16_777_216,token,minimum_free_bytes)?;
    let guard=crate::cache_v3::storage_guard::StorageGuard::new(root,minimum_free_bytes)?;
    for (i,cue) in c.cues.iter().enumerate() {
        crate::destination::cancelled(token)?;guard.check()?;
        local::write(&root.join(format!("cue-{i:04}.txt")),cue.text.as_bytes())?;
        guard.check()?;
    }
    if let Some(binding)=&c.creator_text {
        crate::creator_watermark::text::materialize(&binding.creator,root,token,minimum_free_bytes)?;
    }
    verify_materialized(operation,root,token)
}
pub(crate) fn verify_materialized(operation:&ShareOperation,root:&Path,token:&CancellationToken)->Result<()> {
    let Some(c)=&operation.intent.payload.captions else{return Ok(())};
    crate::destination::cancelled(token)?;
    if crate::frame_io::identity(&root.join("font.ttf"),16_777_216)?
        !=(c.request.configuration.font.sha256.clone(),c.font_byte_count)
    {return Err(invalid("caption share private font bytes changed"));}
    for (i,cue) in c.cues.iter().enumerate() {
        crate::destination::cancelled(token)?;
        if crate::frame_io::identity(&root.join(format!("cue-{i:04}.txt")),2048)?
            !=(local::hash(cue.text.as_bytes()),cue.text.len() as u64)
        {return Err(invalid("caption share private cue bytes changed"));}
    }
    if let Some(binding)=&c.creator_text {crate::creator_watermark::text::verify_materialized(&binding.creator,root,token)?;}
    Ok(())
}
#[cfg(test)]
pub(crate) mod tests;
