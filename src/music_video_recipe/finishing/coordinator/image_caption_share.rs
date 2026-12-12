//! One current PNG-caption review, independent full/share/native sibling owners.
use super::*;
pub const REQUEST_SCHEMA_V9:&str="aniflow.finishing-coordinator-request/v9";
pub const PLAN_SCHEMA_V9:&str="aniflow.finishing-coordinator-plan/v9";
pub const STATUS_SCHEMA_V9:&str="aniflow.finishing-coordinator-status/v9";
fn selected_share(request:&Request)->Result<share::ShareRequest>{
    let review=request.caption_review.as_ref().ok_or_else(||invalid("PNG-caption share requires a genuine combined preview declaration"))?;
    Ok(share::ShareRequest {
        schema:share::REQUEST_SCHEMA_V4.into(),source_run_directory:request.project.video_run_directory.clone(),
        artifact_id:request.project.master_artifact_id.clone(),output_name:"share.mp4".into(),
        configuration:request.share.clone().ok_or_else(||invalid("PNG-caption share settings missing"))?,
        provider_executable:request.provider_executable.clone(),creator_image:request.creator_image.clone(),
        captions:Some(share::CaptionSelection {request:image_captions::native(request)?,
            preview_run_directory:review.preview_run_directory.clone(),declaration:review.declaration.clone()}),
    })
}
pub(super) fn validate(request:&Request)->Result<()>{
    let image=request.creator_image.as_ref().ok_or_else(||invalid("PNG-caption share requires its exact logo"))?;
    image.validate()?;
    selected_share(request)?.validate()?;
    if request.schema!=REQUEST_SCHEMA_V9||request.project.schema!=variants::REQUEST_SCHEMA_V8
        ||request.creator_text.is_some()||image.tools!=request.project.delivery
        ||request.project.captions.as_ref().is_none_or(|s|s.configuration.settings!=request.project.delivery)
        ||request.project.watermark_owner_configuration_sha256.as_ref()!=Some(&canonical_sha256(image)?)
        ||!request.project.variants.iter().any(|v|v.role==VariantRole::WatermarkedCaptionedShare)
        ||request.project.variants.iter().any(|v|!matches!(v.role,
            VariantRole::WatermarkedCaptionedShare|VariantRole::WatermarkedCaptioned|VariantRole::WatermarkedShare
            |VariantRole::Watermarked|VariantRole::Clean|VariantRole::CleanShare))
    {return Err(invalid("PNG-caption sharing requires explicit coordinator v9/project v8 and one reviewed finite compositor family"));}
    Ok(())
}
pub(super) fn share_owner(request:&Request)->Result<share::ShareRequest>{
    validate(request)?;selected_share(request)
}
pub(super) fn caption_owner(request:&Request)->Result<CaptionOwnerRequest>{
    validate(request)?;
    let review=request.caption_review.as_ref().ok_or_else(||invalid("PNG-caption review missing"))?;
    Ok(CaptionOwnerRequest {request:image_captions::native(request)?,preview_run_directory:review.preview_run_directory.clone(),
        declaration:review.declaration.clone(),provider_executable:request.provider_executable.clone()})
}
pub(super) fn image_share_owner(request:&Request)->Result<share::ShareRequest>{
    validate(request)?;
    let owner=share::ShareRequest {schema:share::REQUEST_SCHEMA_V3.into(),
        source_run_directory:request.project.video_run_directory.clone(),artifact_id:request.project.master_artifact_id.clone(),
        output_name:"share.mp4".into(),configuration:request.share.clone().ok_or_else(||invalid("share settings missing"))?,
        provider_executable:request.provider_executable.clone(),captions:None,creator_image:request.creator_image.clone()};
    owner.validate()?;Ok(owner)
}
pub(super) fn shape(value:&serde_json::Value)->Result<()>{
    let project=&value["project"];let captions=&project["captions"];let review=&value["caption_review"];
    if !value["creator_image"].is_object()||!value["creator_text"].is_null()||!value["share"].is_object()
        ||!captions.is_object()||!review.is_object()
    {return Err(invalid("PNG-caption share requires object settings/review and no text-branding selection"));}
    share::ShareRequest::from_json_slice(&canonical_json_bytes(&serde_json::json!({
        "schema":share::REQUEST_SCHEMA_V4,"source_run_directory":project["video_run_directory"],
        "artifact_id":project["master_artifact_id"],"output_name":"share.mp4","configuration":value["share"],
        "provider_executable":value["provider_executable"],"creator_image":value["creator_image"],
        "captions":{"request":{"schema":crate::subtitle_delivery::PNG_REQUEST_SCHEMA,
            "video_run_directory":project["video_run_directory"],"artifact_id":project["master_artifact_id"],
            "lyrics_run_directory":captions["lyrics_run_directory"],"lyrics_delivery_directory":captions["lyrics_delivery_directory"],
            "configuration":captions["configuration"],"creator_image":value["creator_image"]},
            "preview_run_directory":review["preview_run_directory"],"declaration":review["declaration"]}
    }))?)?;
    Ok(())
}
#[cfg(test)]
mod tests;
