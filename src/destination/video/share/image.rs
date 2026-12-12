//! Versioned PNG share profile over the existing two-pass/final-byte owner.
use super::*;
use crate::creator_watermark::image as logo;
use std::path::Path;
pub const REQUEST_SCHEMA_V3:&str="aniflow.share-video-request/v3";
pub const INTENT_SCHEMA_V3:&str="aniflow.share-video-intent/v3";
pub const OPERATION_SCHEMA_V3:&str="aniflow.share-video-operation/v3";
pub const REPORT_SCHEMA_V3:&str="aniflow.share-video-report/v3";
pub const STATUS_SCHEMA_V3:&str="aniflow.share-video-status/v3";

pub(crate) fn request_shape(value:&serde_json::Value)->Result<()> {
    if !matches!(value["schema"].as_str(),Some(REQUEST_SCHEMA_V3 | image_captioned::REQUEST_SCHEMA_V4)) {
        if value.get("creator_image").is_some(){return Err(invalid("legacy shares exclude creator_image, including null"));}
        return Ok(());
    }
    if !value["creator_image"].is_object()
        || (value["schema"].as_str()==Some(REQUEST_SCHEMA_V3) && value.get("captions").is_some())
        || (value["schema"].as_str()==Some(image_captioned::REQUEST_SCHEMA_V4) && !value["captions"].is_object())
        ||!value["configuration"]["watermark"].is_null()
    {return Err(invalid("PNG share v3 requires one image configuration, no captions and no text watermark"));}
    logo::Request::from_json_slice(&canonical_json_bytes(&serde_json::json!({
        "schema":logo::REQUEST_SCHEMA,"source_run_directory":value["source_run_directory"],
        "artifact_id":value["artifact_id"],"configuration":value["creator_image"],
        "provider_executable":value["provider_executable"]
    }))?)?;
    Ok(())
}
pub(crate) fn validate_request(request:&ShareRequest)->Result<()> {
    if !matches!(request.schema.as_str(),REQUEST_SCHEMA_V3 | image_captioned::REQUEST_SCHEMA_V4) {
        if request.creator_image.is_some(){return Err(invalid("PNG share selection requires explicit v3"));}
        return Ok(());
    }
    let selected=request.creator_image.as_ref().ok_or_else(||invalid("PNG share image settings missing"))?;
    logo::Request {schema:logo::REQUEST_SCHEMA.into(),source_run_directory:request.source_run_directory.clone(),
        artifact_id:request.artifact_id.clone(),configuration:selected.clone(),provider_executable:request.provider_executable.clone()}.validate()?;
    if selected.tools!=request.configuration.tools||request.configuration.watermark.is_some()
        ||(request.schema==REQUEST_SCHEMA_V3 && request.captions.is_some())||request.configuration.policy.exclusive_maximum_bytes>SHARE_EXCLUSIVE_BYTES
    {return Err(invalid("PNG share v3 requires identical tools, exclusive cap at most105000000 and no unselected text/caption compositor"));}
    Ok(())
}
pub(crate) fn capture(request:&ShareRequest,source:&crate::final_video::FinalVideoArtifact,
    token:&CancellationToken)->Result<Option<logo::ImageBinding>>
{
    if !matches!(request.schema.as_str(),REQUEST_SCHEMA_V3 | image_captioned::REQUEST_SCHEMA_V4){return Ok(None);}
    validate_request(request)?;
    if source.color_range!="pc"||!matches!(source.color_matrix.as_str(),"gbr"|"rgb") {
        return Err(invalid("PNG sharing requires the explicit full-range RGB/BT709 clean master"));
    }
    let selected=request.creator_image.as_ref().ok_or_else(||invalid("PNG share settings missing"))?;
    Ok(Some(logo::bind(&selected.image,source.width,source.height,token)?))
}
pub(crate) fn validate_operation(op:&ShareOperation)->Result<()> {
    let p=&op.intent.payload;
    if !matches!(p.request.schema.as_str(),REQUEST_SCHEMA_V3 | image_captioned::REQUEST_SCHEMA_V4) {
        if p.creator_image.is_some(){return Err(invalid("legacy share operations exclude PNG bindings"));}
        return Ok(());
    }
    let binding=p.creator_image.as_ref().ok_or_else(||invalid("PNG share binding missing"))?;
    binding.validate()?;
    let selected=p.request.creator_image.as_ref().ok_or_else(||invalid("PNG share settings missing"))?;
    if p.watermark.is_some()||(p.request.schema==REQUEST_SCHEMA_V3 && p.captions.is_some())||binding.payload.settings!=selected.image
        ||binding.payload.width!=p.artifact.width||binding.payload.height!=p.artifact.height
        ||p.artifact.color_range!="pc"||!matches!(p.artifact.color_matrix.as_str(),"rgb"|"gbr")
    {return Err(invalid("PNG share differs from the exact clean-parent/image/geometry identity"));}
    Ok(())
}
pub(crate) fn recheck(op:&ShareOperation,token:&CancellationToken)->Result<()> {
    if capture(&op.intent.payload.request,&op.intent.payload.artifact,token)?!=op.intent.payload.creator_image {
        return Err(invalid("PNG share source image or bound composition changed"));
    }
    Ok(())
}
pub(crate) fn filter(binding:&logo::ImageBinding)->Result<String> {
    // Share has one original master input; the same PNG is input 1 in both
    // passes/retries. The original PNG owner's input-2 program stays unchanged.
    let original=logo::filter(binding)?;
    if original.matches("[2:v:0]").count()!=1{return Err(invalid("fixed PNG owner input label changed"));}
    Ok(original.replacen("[2:v:0]","[1:v:0]",1))
}
pub(crate) fn inputs(op:&ShareOperation)->Vec<captioned::Input<'_>> {
    op.intent.payload.creator_image.iter().map(|b|captioned::Input {
        id:"share_creator_logo",port:"creator_logo",media:"image/png",
        role:crate::ArtifactRole::Intermediate,stream:crate::StreamRole::Attachment,
        path:&b.payload.settings.file,sha:&b.payload.settings.sha256,bytes:b.payload.byte_count,
        maximum:logo::MAXIMUM_IMAGE_BYTES,
    }).collect()
}
pub(crate) fn assets(op:&ShareOperation)->Vec<(String,u64)> {
    op.intent.payload.creator_image.iter().flat_map(|b|[
        (logo::asset::IMAGE_FILENAME.into(),b.payload.byte_count),
        (logo::asset::RAW_FILENAME.into(),u64::from(b.payload.settings.width)*u64::from(b.payload.settings.height)*4),
    ]).collect()
}
pub(crate) fn materialize(op:&ShareOperation,settings:&crate::video_assembly::AssemblyConfiguration,
    root:&Path,token:&CancellationToken)->Result<Option<logo::DecodedImage>>
{
    let Some(binding)=&op.intent.payload.creator_image else{return Ok(None)};
    recheck(op,token)?;
    logo::asset::materialize(binding,root,token,settings.minimum_free_bytes)?;
    crate::video_assembly::media::creator_watermark::require_image_filters(settings,root,token)?;
    let decoded=crate::video_assembly::media::creator_watermark::decode_image_binding(binding,settings,root,token)?;
    verify_materialized(op,root,Some(&decoded),token)?;
    Ok(Some(decoded))
}
fn validate_decode(binding:&logo::ImageBinding,decoded:&logo::DecodedImage)->Result<()> {
    crate::provider::require_sha256(&decoded.rgba_sha256,"decoded PNG share")?;
    let p=&binding.payload;
    if decoded.source_sha256!=p.settings.sha256||decoded.width!=p.settings.width||decoded.height!=p.settings.height
        ||decoded.rgba_byte_count!=u64::from(p.settings.width)*u64::from(p.settings.height)*4
        ||decoded.pixel_format!="rgba"||decoded.alpha_mode!="straight"||decoded.color_intent!="explicit_srgb_declaration"
    {return Err(invalid("PNG share decode differs from its exact encoded asset and declared shape/color/alpha"));}
    Ok(())
}
pub(crate) fn verify_materialized(op:&ShareOperation,root:&Path,
    decoded:Option<&logo::DecodedImage>,token:&CancellationToken)->Result<()>
{
    match (&op.intent.payload.creator_image,decoded) {
        (None,None)=>Ok(()),
        (Some(binding),Some(decoded))=>{
            validate_decode(binding,decoded)?;
            logo::asset::verify_materialized(binding,root,token)?;
            if crate::frame_io::identity(&root.join(logo::asset::RAW_FILENAME),decoded.rgba_byte_count)?
                !=(decoded.rgba_sha256.clone(),decoded.rgba_byte_count) {
                return Err(invalid("PNG share private complete RGBA snapshot changed between passes"));
            }
            crate::destination::cancelled(token)
        }
        _=>Err(invalid("PNG share native decode membership differs from selected image")),
    }
}
pub(crate) fn validate_report(report:&ShareReport)->Result<()> {
    match (&report.operation.intent.payload.creator_image,&report.creator_image_decode) {
        (None,None)=>Ok(()),
        (Some(binding),Some(decoded))=>validate_decode(binding,decoded),
        _=>Err(invalid("PNG share report requires exactly its observed complete image decode")),
    }
}
pub(crate) fn operation_shape(value:&serde_json::Value)->Result<()> {
    let p=&value["intent"]["payload"];request_shape(&p["request"])?;
    if !matches!(value["schema"].as_str(),Some(OPERATION_SCHEMA_V3 | image_captioned::OPERATION_SCHEMA_V4)) {
        if p.get("creator_image").is_some(){return Err(invalid("legacy operation JSON excludes PNG bindings, including null"));}
        return Ok(());
    }
    let b=&p["creator_image"];let s=&b["payload"]["settings"];
    if !b.is_object()||!b["payload"].is_object()||!s.is_object()||!s["style"].is_object()
        ||!s["style"]["position"].is_string()||!s["color_intent"].is_string()||!s["alpha_mode"].is_string()
    {return Err(invalid("PNG share operation requires exact closed object image bindings"));}
    Ok(())
}
pub(crate) fn report_shape(value:&serde_json::Value)->Result<()> {
    if matches!(value["schema"].as_str(),Some(REPORT_SCHEMA_V3 | image_captioned::REPORT_SCHEMA_V4)) {
        if !value["creator_image_decode"].is_object(){return Err(invalid("PNG share report requires object decode facts"));}
    }else if value.get("creator_image_decode").is_some(){
        return Err(invalid("legacy share reports exclude image decode facts, including null"));
    }
    Ok(())
}
#[cfg(test)]
pub(crate) mod tests;
