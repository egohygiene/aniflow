//! One genuinely reviewed compositor family, optionally encoded for sharing.
use super::*;
use crate::subtitle_delivery::{self as caption,CaptionRequest};
pub const REQUEST_SCHEMA_V5:&str="aniflow.finishing-coordinator-request/v5";
pub const PLAN_SCHEMA_V5:&str="aniflow.finishing-coordinator-plan/v5";
pub const STATUS_SCHEMA_V5:&str="aniflow.finishing-coordinator-status/v5";
pub(super) fn combined(request:&Request)->Result<bool> {
    let plain=request.project.variants.iter().any(|v|matches!(v.role,VariantRole::Captioned|VariantRole::CaptionedShare));
    let branded=request.project.variants.iter().any(|v|matches!(v.role,VariantRole::WatermarkedCaptioned|VariantRole::WatermarkedCaptionedShare));
    if plain==branded{return Err(invalid("caption-share coordination requires one plain OR combined compositor family, never mixed preview authority"));}
    Ok(branded)
}
pub(super) fn native_caption(request:&Request)->Result<CaptionRequest> {
    let combined=combined(request)?;
    let selected=request.project.captions.as_ref().ok_or_else(||invalid("caption-share settings missing"))?;
    Ok(CaptionRequest {creator_image:None,schema:if combined {caption::BRANDED_REQUEST_SCHEMA}else{caption::MASTER_REQUEST_SCHEMA}.into(),
        video_run_directory:request.project.video_run_directory.clone(),artifact_id:request.project.master_artifact_id.clone(),
        lyrics_run_directory:selected.lyrics_run_directory.clone(),lyrics_delivery_directory:selected.lyrics_delivery_directory.clone(),
        configuration:selected.configuration.clone(),creator_text:if combined {request.creator_text.clone()}else{None}})
}
pub(super) fn validate(request:&Request)->Result<()> {
    let native=native_caption(request)?;
    native.validate()?;
    let review=request.caption_review.as_ref().ok_or_else(||invalid("caption-share coordination requires a supplied genuine current preview"))?;
    review.declaration.validate()?;
    let share=request.share.as_ref().ok_or_else(||invalid("caption-share coordination requires the exact bounded share profile"))?;
    share.validate()?;
    if request.project.schema!=variants::REQUEST_SCHEMA_V4
        ||!request.project.variants.iter().any(|v|matches!(v.role,VariantRole::CaptionedShare|VariantRole::WatermarkedCaptionedShare))
        ||native.configuration.settings!=request.project.delivery
        ||share.tools!=request.project.delivery||share.watermark.is_some()
        ||share.policy.exclusive_maximum_bytes>share::SHARE_EXCLUSIVE_BYTES
        ||review.declaration.decision!=crate::music_video_recipe::manual::ReviewDecision::Approve
        ||!review.preview_run_directory.is_absolute()
        ||review.preview_run_directory.to_str().is_none_or(|v|v.len()>4096||v.chars().any(char::is_control)
            ||v.split(['/', '\\']).any(|p|matches!(p,"."|"..")))
    {return Err(invalid("caption-share coordinator v5 requires project v4, one supplied approved family, exact master tools and an exclusive cap at most105000000 bytes"));}
    Ok(())
}
pub(super) fn owner(request:&Request)->Result<share::ShareRequest> {
    validate(request)?;
    let review=request.caption_review.as_ref().ok_or_else(||invalid("caption-share preview missing"))?;
    let result=share::ShareRequest {creator_image:None,schema:share::REQUEST_SCHEMA_V2.into(),
        source_run_directory:request.project.video_run_directory.clone(),artifact_id:request.project.master_artifact_id.clone(),
        output_name:"share.mp4".into(),configuration:request.share.clone().ok_or_else(||invalid("share settings missing"))?,
        provider_executable:request.provider_executable.clone(),
        captions:Some(share::CaptionSelection {request:native_caption(request)?,
            preview_run_directory:review.preview_run_directory.clone(),declaration:review.declaration.clone()})};
    result.validate()?;
    Ok(result)
}
pub(super) fn shape(value:&serde_json::Value)->Result<()> {
    let project=&value["project"];let selected=&project["captions"];let review=&value["caption_review"];
    if !selected.is_object()||!review.is_object()||!review["declaration"].is_object()
        ||!review["declaration"]["decision"].is_string()||!review["preview_run_directory"].is_string()
    {return Err(invalid("caption-share coordinator requires object caption/review records"));}
    let combined=project["variants"].as_array().is_some_and(|rows|rows.iter().any(|v|
        matches!(v["role"].as_str(),Some("watermarked_captioned"|"watermarked_captioned_share"))));
    let mut native=serde_json::json!({"schema":if combined {caption::BRANDED_REQUEST_SCHEMA}else{caption::MASTER_REQUEST_SCHEMA},
        "video_run_directory":project["video_run_directory"],"artifact_id":project["master_artifact_id"],
        "lyrics_run_directory":selected["lyrics_run_directory"],"lyrics_delivery_directory":selected["lyrics_delivery_directory"],
        "configuration":selected["configuration"]});
    if combined {native["creator_text"]=value["creator_text"].clone();}
    caption::CaptionRequest::from_json_slice(&canonical_json_bytes(&native)?)?;
    Ok(())
}
