//! Fixed admission of an ordinary MP4; no extracted image sequence or scaler model.
use super::*;
use crate::destination::video::{GeometryRule, resolve_geometry};
use crate::source_video_import::{FrameIdentity, Operation, CONVERSION};

pub(crate) fn execute(
    operation: &Operation,
    settings: &AssemblyConfiguration,
    source: &Path,
    output: &Path,
    scratch: &Path,
    token: &CancellationToken,
) -> Result<(crate::destination::video::VideoExportMedia, FrameIdentity)> {
    operation.validate()?;
    verify_versions(settings,scratch,token,&GroupPolicy::Inherit)?;
    let selection = operation.selection();
    let before = observe(source,&selection,settings,scratch,token,
        settings.maximum_source_bytes,&GroupPolicy::Inherit)?;
    admitted_source_video(&before)?;
    let video = stream(&before.inventory,0)?;
    source_profile(video)?;
    if array(&before.inventory,"streams")?.len() != 1 + usize::from(before.audio.is_some()) {
        return Err(refused("source-video import refuses unselected tracks"));
    }
    let tags = crate::delivery_metadata::inventory(&before.inventory)?;
    if !tags.chapters.is_empty() || !tags.programs.is_empty() {
        return Err(refused("source-video import refuses chapters, programs and unselected tracks"));
    }
    if before.audio.as_ref().is_some_and(|audio|audio.codec != "aac" || audio.profile != "LC"
        || audio.sample_rate != 48_000 || !matches!((audio.channels,audio.channel_layout.as_str()),(1,"mono")|(2,"stereo")))
    { return Err(refused("source-video import requires exact 48k AAC-LC mono/stereo; audio is never normalized or transcoded")); }
    // The existing observer compares coded and displayed geometry on every frame.
    // Native H264 display cropping remains source display semantics, not a new crop.
    let g = &before.video_geometry;
    let geometry = resolve_geometry(g.display_width,g.display_height,
        &GeometryRule::ExactAspect { width:g.display_width,height:g.display_height },false)?;
    let timeline = before.temporal.video_timeline().map_err(media_error)?;
    if timeline.frames.is_empty() || timeline.frames.len() > 100_000 {
        return Err(refused("source-video import frame count must be within 1..100000"));
    }
    let frames = FrameSet { directory:None,width:geometry.width,height:geometry.height,
        period:timeline.frame_period.ok_or_else(||refused("source-video import requires exact CFR"))?,
        frame_count:timeline.frames.len(),source_inspection:before.temporal.clone(),derived_video_clock:None };
    validate_grid(&before,&frames)?;
    // Bounded atom scan verifies a real MP4 without requiring the original to
    // have faststart. Only the new retained master requires faststart.
    let _source_layout = faststart(source,settings.maximum_source_bytes)?;
    let source_filter = format!("{CONVERSION},format=pix_fmts=rgb24");
    let source_hashes = decoded_hashes(source,&frames,settings,scratch,token,&source_filter)?;
    let args = super::master_finishing::observed_arguments(&geometry,frames.frame_count,
        CONVERSION,operation.output_limit(),settings,source,output,&before)?;
    run(&settings.ffmpeg,"ffmpeg",&args,settings,scratch,token)?;
    let media = super::master_finishing::postflight(before,&selection,&geometry,
        operation.output_limit(),settings,source,output,scratch,token)?;
    let master_hashes = master_hashes(output,&frames,settings,scratch,token)?;
    if source_hashes != master_hashes {
        return Err(refused("imported FFV1 master does not match every explicitly converted source RGB8 frame"));
    }
    let identity = FrameIdentity { schema:"aniflow.imported-master-frame-identity/v1".into(),
        frame_count:frames.frame_count as u64,
        source_decoded_rgb8_sha256:crate::provider::canonical_sha256(&source_hashes)?,
        master_decoded_rgb8_sha256:crate::provider::canonical_sha256(&master_hashes)? };
    identity.validate(frames.frame_count as u64)?;
    verify_versions(settings,scratch,token,&GroupPolicy::Inherit)?;
    if crate::frame_io::identity(source,settings.maximum_source_bytes)?
        != (media.source.source_sha256.clone(),media.source.source_size_bytes)
        || crate::frame_io::identity(output,operation.output_limit())?
            != (media.candidate.source_sha256.clone(),media.candidate.source_size_bytes)
    { return Err(refused("source-video import source/master changed during decoded identity checks")); }
    Ok((media,identity))
}

fn source_profile(video: &Value) -> Result<()> {
    admitted_source_video_inventory(video)?;
    if text(video,"codec_name")? != "h264" || text(video,"pix_fmt")? != "yuv420p"
        || text(video,"color_space")? != "bt709" || text(video,"color_range")? != "tv"
    { return Err(refused("import profile requires explicit H264 BT709 limited YUV420p8 video")); }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn foreign_profile_never_guesses_unknown_color_rotation_or_precision() {
        let value=json!({"codec_name":"h264","pix_fmt":"yuv420p","color_space":"bt709",
            "color_range":"tv","color_primaries":"bt709","color_transfer":"bt709",
            "sample_aspect_ratio":"1:1","field_order":"progressive"});
        source_profile(&value).unwrap();
        for (field,bad) in [("codec_name","hevc"),("pix_fmt","yuv420p10le"),
            ("color_space","unknown"),("color_range","pc"),("color_primaries","bt2020"),
            ("color_transfer","smpte2084"),("sample_aspect_ratio","4:3"),("field_order","tt")] {
            let mut changed=value.clone();changed[field]=json!(bad);
            assert!(source_profile(&changed).is_err(),"{field}");
        }
        let mut changed=value;changed["side_data_list"]=json!([{"side_data_type":"Display Matrix","rotation":90}]);
        assert!(source_profile(&changed).is_err());
    }
}
