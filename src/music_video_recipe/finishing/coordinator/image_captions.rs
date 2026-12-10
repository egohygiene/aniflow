//! A separate PNG-caption family; reviews never cross compositor families.
use super::*;
use crate::subtitle_delivery::{self as caption, CaptionRequest};
pub const REQUEST_SCHEMA_V7:&str="aniflow.finishing-coordinator-request/v7";
pub const PLAN_SCHEMA_V7:&str="aniflow.finishing-coordinator-plan/v7";
pub const STATUS_SCHEMA_V7:&str="aniflow.finishing-coordinator-status/v7";
pub(super) fn native(request:&Request)->Result<CaptionRequest> {
    let selected=request.project.captions.as_ref().ok_or_else(||invalid("PNG caption selection missing"))?;
    let result=CaptionRequest {
        schema:caption::PNG_REQUEST_SCHEMA.into(),
        video_run_directory:request.project.video_run_directory.clone(),
        artifact_id:request.project.master_artifact_id.clone(),
        lyrics_run_directory:selected.lyrics_run_directory.clone(),
        lyrics_delivery_directory:selected.lyrics_delivery_directory.clone(),
        configuration:selected.configuration.clone(),creator_text:None,creator_image:request.creator_image.clone(),
    };
    result.validate()?;Ok(result)
}
pub(super) fn validate(request:&Request)->Result<()> {
    native(request)?;
    let review=request.caption_review.as_ref().ok_or_else(||invalid("PNG captions require genuine combined preview review"))?;
    review.declaration.validate()?;
    if request.project.schema!=variants::REQUEST_SCHEMA_V6 || request.creator_text.is_some()
        || request.project.captions.as_ref().is_none_or(|s|s.configuration.settings!=request.project.delivery)
        || request.creator_image.as_ref().is_none_or(|c|c.tools!=request.project.delivery)
        || request.project.watermark_owner_configuration_sha256.as_ref()!=Some(&canonical_sha256(
            request.creator_image.as_ref().ok_or_else(||invalid("PNG settings missing"))?)?)
        || !request.project.variants.iter().any(|v|v.role==VariantRole::WatermarkedCaptioned)
        || request.project.variants.iter().any(|v|!matches!(v.role,
            VariantRole::WatermarkedCaptioned|VariantRole::Watermarked|VariantRole::Clean|VariantRole::CleanShare))
        || review.declaration.decision!=crate::music_video_recipe::manual::ReviewDecision::Approve
        || !review.preview_run_directory.is_absolute()
        || review.preview_run_directory.to_str().is_none_or(|p|p.len()>4096||p.chars().any(char::is_control)
            ||p.split(['/', '\\']).any(|s|matches!(s,"."|"..")))
    {return Err(invalid("PNG coordinator v7 requires project v6, exact image/caption tools and one supplied approved PNG preview family"));}
    Ok(())
}
pub(super) fn owner(request:&Request)->Result<CaptionOwnerRequest> {
    validate(request)?;
    let review=request.caption_review.as_ref().ok_or_else(||invalid("PNG caption review missing"))?;
    Ok(CaptionOwnerRequest {request:native(request)?,preview_run_directory:review.preview_run_directory.clone(),
        declaration:review.declaration.clone(),provider_executable:request.provider_executable.clone()})
}
pub(super) fn shape(value:&serde_json::Value)->Result<()> {
    let p=&value["project"];let selected=&p["captions"];let review=&value["caption_review"];
    if !value["creator_image"].is_object() || !value["creator_text"].is_null()
        || !selected.is_object() || !review.is_object() || !review["declaration"].is_object()
        || !review["declaration"]["decision"].is_string() || !review["preview_run_directory"].is_string()
    {return Err(invalid("PNG caption coordination needs object settings and a supplied review declaration"));}
    CaptionRequest::from_json_slice(&canonical_json_bytes(&serde_json::json!({
        "schema":caption::PNG_REQUEST_SCHEMA,"video_run_directory":p["video_run_directory"],
        "artifact_id":p["master_artifact_id"],"lyrics_run_directory":selected["lyrics_run_directory"],
        "lyrics_delivery_directory":selected["lyrics_delivery_directory"],"configuration":selected["configuration"],
        "creator_image":value["creator_image"]
    }))?)?;
    Ok(())
}
