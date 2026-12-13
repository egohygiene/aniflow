//! Same CPU native admission disk math, with current file bytes and available storage.
use super::*;
use serde::Serialize;
pub const REPORT_SCHEMA:&str="aniflow.cpu-resource-report/v1";
#[derive(Debug,Serialize)]
pub struct Report{
    pub schema:String,pub configuration_sha256:String,pub plan_sha256:String,
    pub source_sha256:String,pub frame_index_sha256:String,
    pub disk:crate::upscayl_recovery::resources::RecoveryDiskBudget,
    pub cpu_prefix_verified_bytes:u64,pub cpu_prefix_verified_files:u64,
    pub measured_rss_bytes:Option<u64>,pub native_qualified:bool,pub output_reuse_authority:String,
}
pub fn observe(request:&Request,placement:&Path,token:&CancellationToken)->Result<Report>{
    check(token)?;ensure_canonical_directory(placement)?;
    let before=super::plan(request,token)?;
    let admitted=crate::frame_import::prepare_inputs(&request.import_request(),token)?;
    let c=&request.settings;let component_bytes=components(c,token)?;
    let mut disk=crate::upscayl_recovery::declared_disk_budget(&crate::upscayl_recovery::DiskPolicy{
        execution:crate::upscayl_recovery::UpscaylExecutionPolicy::BoundedChunk{
            frames_per_chunk:u32::from(c.frames_per_chunk),timeout_milliseconds:c.chunk_timeout_milliseconds,
            maximum_tool_output_bytes:c.maximum_capture_bytes},
        maximum_input_frame_bytes:c.import.maximum_frame_bytes,maximum_output_frame_bytes:c.maximum_output_frame_bytes,
        maximum_working_bytes:c.maximum_working_bytes,minimum_free_bytes:c.minimum_free_bytes,
    },admitted.index.frames.len() as u64,admitted.source.1,admitted.raw_index.1,admitted.frame_bytes,component_bytes)?;
    let available=crate::cache_v3::available_storage(placement)?;
    disk.available_bytes_observed=Some(available);
    disk.fits_available_storage=Some(available>=disk.required_free_including_margin_bytes);
    if super::plan(request,token)?!=before{return Err(invalid("CPU source/runtime/model/provider/settings changed during resource observation"));}
    check(token)?;
    Ok(Report{schema:REPORT_SCHEMA.into(),configuration_sha256:crate::provider::canonical_sha256(c)?,
        plan_sha256:before.plan_sha256,source_sha256:admitted.source.0,frame_index_sha256:admitted.raw_index.0,
        disk,cpu_prefix_verified_bytes:c.runtime.byte_count,cpu_prefix_verified_files:c.runtime.file_count,
        measured_rss_bytes:None,native_qualified:false,output_reuse_authority:"none; actual resume revalidates independently".into()})
}
