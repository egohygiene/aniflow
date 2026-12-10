//! PNG share is selected independently of full-quality PNG and clean siblings.
use super::*;
pub const REQUEST_SCHEMA_V8:&str="aniflow.finishing-coordinator-request/v8";
pub const PLAN_SCHEMA_V8:&str="aniflow.finishing-coordinator-plan/v8";
pub const STATUS_SCHEMA_V8:&str="aniflow.finishing-coordinator-status/v8";
pub(super) fn validate(request:&Request)->Result<()> {
    let image=request.creator_image.as_ref().ok_or_else(||invalid("PNG share coordinator requires selected logo settings"))?;
    image.validate()?;
    let config=request.share.as_ref().ok_or_else(||invalid("PNG share coordinator requires bounded share settings"))?;
    config.validate()?;
    if request.project.schema!=variants::REQUEST_SCHEMA_V7||request.creator_text.is_some()
        ||request.project.captions.is_some()||request.caption_review.is_some()
        ||image.tools!=request.project.delivery||config.tools!=request.project.delivery||config.watermark.is_some()
        ||config.policy.exclusive_maximum_bytes>share::SHARE_EXCLUSIVE_BYTES
        ||request.project.watermark_owner_configuration_sha256.as_ref()!=Some(&canonical_sha256(image)?)
        ||!request.project.variants.iter().any(|v|v.role==VariantRole::WatermarkedShare)
        ||request.project.variants.iter().any(|v|!matches!(v.role,VariantRole::WatermarkedShare|VariantRole::Watermarked|VariantRole::Clean|VariantRole::CleanShare))
    {return Err(invalid("PNG share coordinator v8 requires project v7, exact pinned image/share tools, independent finite roles and an exclusive cap at most105000000 bytes"));}
    Ok(())
}
pub(super) fn owner(request:&Request)->Result<share::ShareRequest> {
    validate(request)?;
    let result=share::ShareRequest {
        schema:share::REQUEST_SCHEMA_V3.into(),source_run_directory:request.project.video_run_directory.clone(),
        artifact_id:request.project.master_artifact_id.clone(),output_name:"share.mp4".into(),
        configuration:request.share.clone().ok_or_else(||invalid("PNG share policy missing"))?,
        provider_executable:request.provider_executable.clone(),captions:None,creator_image:request.creator_image.clone(),
    };
    result.validate()?;Ok(result)
}
pub(super) fn shape(value:&serde_json::Value)->Result<()> {
    if !value["creator_image"].is_object()||!value["creator_text"].is_null()||!value["share"].is_object()
        ||!value["project"]["captions"].is_null()||value.get("caption_review").is_some()
    {return Err(invalid("PNG share coordination requires image/share objects and excludes captions and text branding"));}
    share::ShareRequest::from_json_slice(&canonical_json_bytes(&serde_json::json!({
        "schema":share::REQUEST_SCHEMA_V3,"source_run_directory":value["project"]["video_run_directory"],
        "artifact_id":value["project"]["master_artifact_id"],"output_name":"share.mp4",
        "configuration":value["share"],"provider_executable":value["provider_executable"],
        "creator_image":value["creator_image"]
    }))?)?;
    Ok(())
}
