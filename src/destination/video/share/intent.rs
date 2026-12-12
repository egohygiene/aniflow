use super::*;
use crate::destination::video::{resolve_geometry,GeometryRule};
use crate::final_video::{self,FinalVideoArtifact,FinalVideoVariant};
pub(crate) fn check_source(a:&FinalVideoArtifact,c:&ShareConfiguration)->Result<()> {
    a.frame_rate.validate().map_err(|_|invalid("invalid accepted share clock"))?;
    if a.variant!=FinalVideoVariant::CleanArchivalMaster || a.video_codec!="ffv1"
        || !matches!(a.pixel_format.as_str(),"bgr0"|"rgb24"|"gbrp")
        || a.byte_count==0 || a.byte_count>c.tools.maximum_source_bytes
        || a.frame_count==0 || a.frame_count>100_000
        || u64::from(a.width)*u64::from(a.height)>c.tools.maximum_pixels
        || a.video_interval.start!=crate::temporal::RationalTime::ZERO
        || a.video_interval.duration().map_err(|_|invalid("invalid accepted video interval"))?!=a.video_duration
        || a.frame_rate<=crate::temporal::RationalTime::ZERO
        || a.frame_rate.reciprocal().and_then(|p|p.checked_mul(a.frame_count)).map_err(|_|invalid("invalid accepted video extent"))?!=a.video_duration
        || a.color_primaries!="bt709" || a.color_transfer!="bt709"
        || !matches!(a.color_matrix.as_str(),"bt709"|"gbr") || !matches!(a.color_range.as_str(),"tv"|"pc")
        || !crate::final_video::square_pixels(&a.sample_aspect_ratio) || a.orientation_degrees!=0
    { return Err(invalid("share requires the complete accepted opaque even-size FFV1 SDR clean master; no recursive lossy conversion")); }
    if let Some(audio)=&a.audio {
        if audio.codec!="aac" || audio.profile!="LC" || audio.sample_rate_hz!=48_000
            || !matches!(audio.channels,1|2) || !matches!(audio.channel_layout.as_str(),"mono"|"stereo") {
            return Err(invalid("share can only copy accepted AAC-LC 48 kHz mono/stereo packets; AAC reencoding is not supported"));
        }
    }
    Ok(())
}
pub(crate) fn filter(payload:&SharePayload)->Result<String> {
    if payload.request.schema==image_captioned::REQUEST_SCHEMA_V4 { return image_captioned::filter(payload); }
    if let Some(image)=&payload.creator_image { return super::image::filter(image); }
    if let Some(captions)=&payload.captions {
        return crate::video_assembly::media::captions::selected_filter(captions);
    }
    let mut value=payload.geometry.filter(&payload.artifact.color_range)?;
    if let Some(w)=&payload.watermark {
        value.push(',');
        value.push_str(&crate::creator_watermark::text::filter(w)?);
    }
    Ok(value)
}
pub(crate) fn filter_identity(payload:&SharePayload)->Result<String> {
    if payload.request.schema==image_captioned::REQUEST_SCHEMA_V4 {
        return canonical_sha256(&("aniflow.share-filter-identity/v4",filter(payload)?,&payload.creator_image,&payload.captions));
    }
    if let Some(image)=&payload.creator_image {
        return canonical_sha256(&("aniflow.share-filter-identity/v3",filter(payload)?,image));
    }
    if let Some(captions)=&payload.captions {
        return canonical_sha256(&("aniflow.share-filter-identity/v2",filter(payload)?,captions));
    }
    canonical_sha256(&serde_json::json!({"schema":"aniflow.share-filter-identity/v1",
        "program":filter(payload)?,"watermark":payload.watermark.as_ref().map(|w|w.filter_sha256()),
        "width":payload.geometry.width,"height":payload.geometry.height}))
}
pub fn intent(request:&ShareRequest,token:&CancellationToken)->Result<ShareIntent> {
    crate::destination::cancelled(token)?;
    request.validate()?;
    let source=final_video::observe(&request.source_run_directory)?;
    let matches=source.artifacts.iter().filter(|a|a.artifact_id==request.artifact_id).collect::<Vec<_>>();
    if matches.len()!=1 { return Err(invalid("share clean master selection is missing or ambiguous")); }
    let artifact=(*matches[0]).clone();
    check_source(&artifact,&request.configuration)?;
    let geometry=resolve_geometry(artifact.width,artifact.height,&GeometryRule::ExactAspect{width:artifact.width,height:artifact.height},false)?;
    let budget=allocate(&request.configuration.policy,artifact.video_duration,
        artifact.audio.as_ref().map(|a|a.interval.duration()).transpose().map_err(|_|invalid("invalid accepted audio duration"))?)?;
    let watermark=request.configuration.watermark.as_ref()
        .map(|s|crate::creator_watermark::text::bind(s,artifact.width,artifact.height,token)).transpose()?;
    let captions=captioned::capture(request,token)?;
    let creator_image=super::image::capture(request,&artifact,token)?;
    let mut payload=SharePayload{request:request.clone(),source,artifact,geometry,budget,watermark,filter_identity_sha256:String::new(),captions,creator_image};
    payload.filter_identity_sha256=filter_identity(&payload)?;
    final_video::recheck(&payload.source,&request.source_run_directory)?;
    crate::destination::cancelled(token)?;
    Ok(ShareIntent{schema:captioned::intent_schema(request).into(),intent_sha256:canonical_sha256(&payload)?,payload})
}
pub fn recheck(expected:&ShareIntent,token:&CancellationToken)->Result<()> {
    if expected.schema!=captioned::intent_schema(&expected.payload.request) || canonical_sha256(&expected.payload)?!=expected.intent_sha256
        || intent(&expected.payload.request,token)?!=*expected {
        return Err(invalid("share source, policy, tools, font, filters or accepted clock changed"));
    }
    Ok(())
}
