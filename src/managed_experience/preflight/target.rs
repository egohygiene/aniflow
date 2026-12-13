//! Early bounded target source observation, before any neural role lookup.
use super::*;
pub(super) fn observe_without_neural(request:&Request,token:&CancellationToken)->Result<Option<Report>>{
    let settings=&request.configuration;
    let policy=settings.upscale_target.as_ref().ok_or_else(||configuration("missing selected target policy"))?;
    check(token)?;settings.validate()?;request.scan.validate()?;
    if settings.interpolation.is_some(){return Err(configuration("target storage review does not yet represent selected RIFE costs"));}
    if let Some(path)=&settings.ffmpeg{super::super::resolve::hash_file(&super::super::resolve::absolute(path.clone())?,true)?;}
    let parent=super::super::resolve::absolute(request.output_directory.clone())?;
    let cpu=super::super::cpu::selected(settings);
    let native_scale=cpu.map_or(4,|(selection,_)|selection.model().scale() as u8);
    let input=operator_preflight::Request{
        schema:(if cpu.is_some(){operator_preflight::CPU_REQUEST_SCHEMA}else{operator_preflight::REQUEST_SCHEMA}).into(),
        source_video:super::super::resolve::absolute(request.source_video.clone())?,
        ffprobe:available_probe(settings)?,stream_selection:settings.source_selection.clone(),
        source_limits:read_only::Limits{maximum_source_bytes:settings.maximum_source_bytes,
            timeout_milliseconds:request.scan.maximum_elapsed_milliseconds,maximum_capture_bytes:request.scan.maximum_capture_bytes,
            maximum_video_frames:usize::try_from(settings.maximum_frames).map_err(|_|configuration("target frame count unsupported"))?,
            maximum_observations:1_000_000,maximum_source_pixels:settings.maximum_source_pixels},
        maximum_elapsed_milliseconds:request.scan.maximum_elapsed_milliseconds,
        native_scale,output_scale:settings.output_scale,frames_per_checkpoint:u16::try_from(settings.frames_per_chunk)
            .map_err(|_|configuration("target checkpoint partition unsupported"))?,
        selected_component_bytes:2*TOOL_COPY_ALLOWANCE,
        workspaces:WorkspacePaths{extracted:parent.clone(),upscaled:parent.clone(),assembly:parent.clone(),components:parent},
        reserves:Reserves{extracted:settings.minimum_free_bytes,upscaled:settings.minimum_free_bytes,
            assembly:settings.minimum_free_bytes,components:settings.minimum_free_bytes},
        additional_allowances:AdditionalAllowances{source_copy_bytes:mul(3,settings.maximum_source_bytes)?,
            master_bytes:settings.maximum_video_output_bytes,delivery_bytes:settings.maximum_video_output_bytes,
            mux_and_faststart_bytes:mul(2,settings.maximum_video_output_bytes)?,future_retained_failure_bytes:0},
    };
    let (operator,target_geometry)=operator_preflight::observe_target(&input,policy,token)?;
    if target_geometry.as_ref().is_some_and(|target|target.output_scale.is_some()){return Ok(None);}
    let unknown=target_geometry.is_none();
    Ok(Some(Report{schema:REPORT_SCHEMA.into(),configuration_sha256:canonical_sha256(settings)?,
        selected:Selection{package_id:String::new(),version:"not_selected".into(),model:"not_selected".into(),
            backend:if unknown{"target_geometry_pending"}else{"target_bypass_no_neural_selection"}.into(),
            declared_native_scale:native_scale,native_scale_basis:"conditional_model_profile_not_selected".into(),
            requested_output_scale:settings.output_scale,target_geometry,frames_per_checkpoint:settings.frames_per_chunk,
            offline:settings.tools.offline,no_download:settings.tools.no_download,roles:vec![],acquisition:None},
        processing_policy:ProcessingPolicy{maximum_source_bytes:settings.maximum_source_bytes,
            maximum_video_output_bytes:settings.maximum_video_output_bytes,maximum_capture_bytes_per_native_call:settings.maximum_capture_bytes,
            maximum_input_frame_bytes:settings.maximum_input_frame_bytes,maximum_output_frame_bytes:settings.maximum_output_frame_bytes,
            maximum_output_pixels:settings.maximum_output_pixels,maximum_frames:settings.maximum_frames,
            maximum_total_frame_bytes:settings.maximum_total_frame_bytes,maximum_working_bytes:settings.maximum_working_bytes,
            minimum_free_bytes:settings.minimum_free_bytes,chunk_timeout_milliseconds:settings.chunk_timeout_milliseconds,
            delivery_crf:settings.delivery_crf,preset:settings.preset.clone()},
        allowance_basis:AllowanceBasis{catalog_declared_closure_bytes:0,cpu_runtime_declared_bytes:None,observed_explicit_role_bytes:0,
            declared_external_tool_copy_allowance_bytes:2*TOOL_COPY_ALLOWANCE,selected_component_allowance_bytes:2*TOOL_COPY_ALLOWANCE,
            source_copy_allowance_count:3,final_output_allowance_bytes_per_role:settings.maximum_video_output_bytes,
            mux_copy_allowance_count:2,measured_full_peak:false,cache_acquisition_compared_with_workspace_free_space:false,
            interpretation:"Target source observation precedes neural selection. Bypass/unknown carries no neural acquisition or PNG estimate; extraction/import/assembly/validator costs remain with native resource review.".into()},
        operator,selection_elapsed_milliseconds:0,acquisition_performed:false,processing_authorized:false,
        application_outputs_created:false,native_qualified:false,selected_processing_compatibility_established:false}))
}
