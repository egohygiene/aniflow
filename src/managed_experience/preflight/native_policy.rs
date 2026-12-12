//! Join actual native admission arithmetic to the existing source/storage scan.
//! No new transform/runner, setting mutation, reservation or reuse authority.
use super::{advice, Request};
use crate::managed_experience::ManagedMusicVideoConfiguration;
use crate::provider::canonical_sha256;
use crate::toolchain::managed::ManagedCatalog;
use crate::upscayl_recovery::{self, DiskPolicy, UpscaylExecutionPolicy};
use crate::upscayl_recovery::storage_preflight::filesystem;
use crate::{CancellationToken, Error, ErrorCategory, Result};
use serde::Serialize;

pub const POLICY_SCHEMA:&str="aniflow.managed-native-resource-policy/v1";
pub const REPORT_SCHEMA:&str="aniflow.managed-source-resource-review/v1";
#[derive(Debug,Clone,Serialize)]
pub struct Stage {
    pub role:String,
    pub native_lower_bound_bytes:u64,
    pub declared_upper_allowance_bytes:u64,
    pub maximum_working_bytes:u64,
    pub lower_bound_fits_policy:bool,
    pub upper_allowance_fits_policy:bool,
    pub interpretation:String,
}
#[derive(Debug,Clone,Serialize)]
pub struct Policy {
    pub schema:String,pub configuration_sha256:String,
    pub stages:Vec<Stage>,
    pub source_observed:bool,pub selected_partition_supported:Option<bool>,
    pub workspace_declared_allowance_bytes:Option<u64>,
    pub validator_temporary_allowance_bytes:u64,
    pub selected_gpu_id:Option<u32>,pub selected_tile_size:u32,
    #[serde(skip_serializing_if="Option::is_none")]
    pub spatial_backend:Option<&'static str>,
    pub maximum_source_pixels:u64,pub maximum_output_pixels:u64,
    pub findings:Vec<advice::Finding>,
    pub observed_native_peak:bool,pub cache_capacity_compared:bool,
    pub future_repeated_failure_bytes_bounded:bool,
}
#[derive(Debug,Clone,Serialize)]
pub struct Report {
    pub schema:String,pub inspection:advice::Report,pub native_policy:Policy,
    pub capacity_observation:Option<filesystem::Report>,
    pub capacity_comparison:Option<filesystem::Comparison>,
    pub diagnostics:Vec<String>,
    #[serde(skip_serializing_if="Option::is_none")]
    pub managed_cache:Option<super::cache::Review>,
    pub processing_authorized:bool,pub output_reuse_authorized:bool,
    pub configuration_changed:bool,pub native_qualified:bool,
}
fn invalid(message:&str)->Error{Error::new(ErrorCategory::Configuration,message)}
fn add(values:&[u64])->Result<u64>{
    values.iter().try_fold(0_u64,|sum,value|sum.checked_add(*value)
        .ok_or_else(||invalid("native resource envelope byte overflow")))
}
fn mul(left:u64,right:u64)->Result<u64>{
    left.checked_mul(right).ok_or_else(||invalid("native resource envelope byte overflow"))
}
fn finding(findings:&mut Vec<advice::Finding>,code:&str,severity:advice::Severity,message:String,next:&str){
    findings.push(advice::Finding{code:code.into(),severity,message,next_action:next.into()});
}
fn stage(role:&str,lower:u64,upper:u64,maximum:u64,interpretation:&str)->Stage{
    Stage{role:role.into(),native_lower_bound_bytes:lower,declared_upper_allowance_bytes:upper,
        maximum_working_bytes:maximum,lower_bound_fits_policy:lower<=maximum,
        upper_allowance_fits_policy:upper<=maximum,interpretation:interpretation.into()}
}
/// Reuse exact native formulas. Upper inputs are selected accepted-file ceilings;
/// the zero-variable-input lower bound can prove a selected policy impossible.
pub fn assess(configuration:&ManagedMusicVideoConfiguration,inspection:&advice::Report)->Result<Policy>{
    configuration.validate()?;
    let sha=canonical_sha256(configuration)?;
    if inspection.schema!=advice::REPORT_SCHEMA||inspection.storage.configuration_sha256!=sha
        ||inspection.advice.configuration_sha256!=sha {
        return Err(invalid("resource policy requires the exact inspected managed configuration"));
    }
    let mut result=Policy{schema:POLICY_SCHEMA.into(),configuration_sha256:sha,stages:vec![],
        source_observed:inspection.storage.operator.source_observation.is_some(),
        selected_partition_supported:None,workspace_declared_allowance_bytes:None,
        validator_temporary_allowance_bytes:crate::video_assembly::validator_storage_allowance(
            configuration.maximum_source_bytes,configuration.maximum_video_output_bytes)?,
        selected_gpu_id:if crate::managed_experience::cpu::selected(configuration).is_some(){None}else{Some(configuration.upscayl_gpu_id)},
        selected_tile_size:crate::managed_experience::cpu::selected(configuration).map_or(configuration.upscayl_tile_size,|(_,tile)|tile),
        spatial_backend:crate::managed_experience::cpu::selected(configuration).map(|_|"cpu_realesrgan"),
        maximum_source_pixels:configuration.maximum_source_pixels,maximum_output_pixels:configuration.maximum_output_pixels,
        findings:vec![],observed_native_peak:false,cache_capacity_compared:false,
        future_repeated_failure_bytes_bounded:false};
    let Some(source)=&inspection.storage.operator.source_observation else{return Ok(result);};
    let count=source.frame_count;
    let input_set=mul(count,configuration.maximum_input_frame_bytes)?.min(configuration.maximum_total_frame_bytes);
    let output_set=mul(count,configuration.maximum_output_frame_bytes)?.min(configuration.maximum_total_frame_bytes);
    let components=inspection.storage.allowance_basis.selected_component_allowance_bytes;
    let tools=inspection.storage.allowance_basis.declared_external_tool_copy_allowance_bytes;
    let source_bytes=source.source_byte_count;
    let extraction_lower=crate::frame_extraction::working_allowance(
        source_bytes,0,configuration.maximum_capture_bytes as u64)?;
    let extraction_upper=add(&[crate::frame_extraction::working_allowance(
        source_bytes,tools,configuration.maximum_capture_bytes as u64)?,mul(input_set,2)?])?;
    result.stages.push(stage("extraction",extraction_lower,extraction_upper,configuration.maximum_working_bytes,
        "native fixed snapshot/report/capture formula; upper adds two complete accepted-PNG ceiling sets. Actual PNG materialization is separately admitted at runtime."));
    let bypass=inspection.storage.selected.target_geometry.as_ref().is_some_and(|target|target.output_scale.is_none());
    if bypass{result.selected_partition_supported=Some(true);}else{
    let recovery=DiskPolicy{
        execution:UpscaylExecutionPolicy::BoundedChunk{frames_per_chunk:configuration.frames_per_chunk,
            timeout_milliseconds:configuration.chunk_timeout_milliseconds,maximum_tool_output_bytes:1_048_576},
        maximum_input_frame_bytes:configuration.maximum_input_frame_bytes,
        maximum_output_frame_bytes:configuration.maximum_output_frame_bytes,
        maximum_working_bytes:configuration.maximum_working_bytes,minimum_free_bytes:configuration.minimum_free_bytes};
    let lower=upscayl_recovery::declared_disk_budget(&recovery,count,source_bytes,0,0,0);
    match lower {
        Ok(lower)=>{
            let upper=upscayl_recovery::declared_disk_budget(&recovery,count,source_bytes,
                crate::frame_extraction::FRAME_EXTRACTION_MAXIMUM_INDEX_BYTES,input_set,components)?;
            result.selected_partition_supported=Some(true);
            result.stages.push(stage(if crate::managed_experience::cpu::selected(configuration).is_some(){"cpu_upscale_recovery"}else{"upscale_recovery"},lower.working_bound_bytes,upper.working_bound_bytes,
                configuration.maximum_working_bytes,
                "exact native recovery formula: three output-ceiling copies per frame, append-only checkpoint metadata, active chunk scratch and reports. Lower omits unknown index/input/component bytes; upper supplies selected complete-set/component ceilings."));
        }
        Err(error)=>{
            result.selected_partition_supported=Some(false);
            finding(&mut result.findings,"native_partition_refused",advice::Severity::Blocker,
                error.message().chars().take(2048).collect(),
                "Review --frames-per-chunk and the actual frame count within the existing native partition. Do not drop source frames or bypass the native limit.");
        }
    }
    }
    let assembly_lower=crate::video_assembly::working_allowance(source_bytes,0,0,
        configuration.maximum_video_output_bytes,configuration.maximum_capture_bytes as u64)?;
    let assembly_upper=crate::video_assembly::working_allowance(source_bytes,output_set,tools,
        configuration.maximum_video_output_bytes,configuration.maximum_capture_bytes as u64)?;
    result.stages.push(stage("assembly",assembly_lower,assembly_upper,configuration.maximum_working_bytes,
        "exact native formula includes six selected per-video output ceilings, two frame sets, source/tool snapshots and bounded report/capture costs; actual copied PNG bytes remain unknown."));
    for item in &result.stages {
        if !item.lower_bound_fits_policy {
            finding(&mut result.findings,"native_working_limit_impossible",advice::Severity::Blocker,
                format!("{} native lower bound {} bytes exceeds selected maximum_working_bytes {} before any unknown variable input costs.",item.role,item.native_lower_bound_bytes,item.maximum_working_bytes),
                "Review finite frame/video/work caps or select a smaller explicit scale. Do not lower caps merely to bypass admission; actual outputs must still fit.");
        } else if !item.upper_allowance_fits_policy {
            finding(&mut result.findings,"native_upper_allowance_exceeds_policy",advice::Severity::Warning,
                format!("{} selected-ceiling allowance {} bytes exceeds maximum_working_bytes {}; actual variable bytes are not measured.",item.role,item.declared_upper_allowance_bytes,item.maximum_working_bytes),
                "Review source-aware PNG advice and explicit caps together; a smaller measured frame set may fit, but no success is implied.");
        }
    }
    if result.selected_partition_supported==Some(true){
        let native_sum=add(&result.stages.iter().map(|stage|stage.declared_upper_allowance_bytes).collect::<Vec<_>>())?;
        let legacy=inspection.storage.operator.declared_estimate.as_ref()
            .map(|estimate|estimate.items.iter().try_fold(0_u64,|sum,item|sum.checked_add(item.fresh_additional_allowance_bytes)
                .ok_or_else(||invalid("existing planning allowance overflow")))).transpose()?.unwrap_or(0);
        result.workspace_declared_allowance_bytes=Some(native_sum.max(legacy));
    }
    Ok(result)
}
/// Explicit native source scan plus read-only grouped workspace/temp observations.
/// Identical device aliases are grouped by the existing filesystem owner.
pub fn observe(request:&Request,catalog:&ManagedCatalog,token:&CancellationToken)->Result<Report>{
    let inspection=advice::observe(request,catalog,token)?;
    let native_policy=assess(&request.configuration,&inspection)?;
    let mut diagnostics=vec![];
    let (capacity_observation,capacity_comparison)=if let Some(workspace)=native_policy.workspace_declared_allowance_bytes{
        let temporary=std::env::temp_dir().canonicalize();
        match temporary {
            Ok(temporary)=>{
                let workspace_path=super::super::resolve::absolute(request.output_directory.clone())?;
                let observed=filesystem::observe(&[
                    filesystem::Placement{role:"recipe_workspace".into(),directory:workspace_path},
                    filesystem::Placement{role:"native_validator_tmp".into(),directory:temporary},
                ],token)?;
                let comparison=observed.compare(&[
                    filesystem::Demand{role:"recipe_workspace".into(),additional_bytes:workspace,
                        minimum_free_bytes:request.configuration.minimum_free_bytes},
                    filesystem::Demand{role:"native_validator_tmp".into(),
                        additional_bytes:native_policy.validator_temporary_allowance_bytes,
                        minimum_free_bytes:request.configuration.minimum_free_bytes},
                ])?;
                (Some(observed.report().clone()),Some(comparison))
            }
            Err(_)=>{
                diagnostics.push("Native validator temporary filesystem is unavailable; no combined capacity conclusion is possible.".into());
                (None,None)
            }
        }
    }else{(None,None)};
    if token.is_cancelled(){return Err(Error::new(ErrorCategory::Execution,"native resource review cancelled"));}
    Ok(Report{schema:REPORT_SCHEMA.into(),inspection,native_policy,capacity_observation,capacity_comparison,
        diagnostics,managed_cache:None,processing_authorized:false,output_reuse_authorized:false,configuration_changed:false,native_qualified:false})
}
