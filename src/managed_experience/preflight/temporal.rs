//! Complete selected spatial + serial RIFE + derived assembly declarations.
//! Reuses source/target/operator, temporal and filesystem owners without acquisition.
use super::*;
use crate::video_interpolation::storage;
use crate::managed_experience::{ManagedRifeConfiguration,ManagedExperiencePlan};
use crate::upscayl_recovery::storage_preflight::filesystem;
pub mod cache;
pub const REPORT_SCHEMA:&str="aniflow.managed-temporal-resource-review/v1";
#[derive(Debug,Clone,PartialEq,Eq,Serialize)]
pub struct FileObservation{pub path:PathBuf,pub sha256:String,pub byte_count:u64}
#[derive(Debug,Clone,PartialEq,Eq,Serialize)]
pub struct Dependency{
    pub plan:ManagedExperiencePlan,pub declared_component_bytes:u64,
    pub explicit_files:Vec<FileObservation>,
    pub interpretation:String,
}
#[derive(Debug,Clone,Serialize)]
pub struct Review{
    pub schema:String,pub configuration_sha256:String,pub dependency:Dependency,
    pub allowance:Option<storage::Allowance>,pub findings:Vec<advice::Finding>,
    pub derived_assembly_allowance_bytes:Option<u64>,pub workspace_declared_allowance_bytes:Option<u64>,
    pub original_clock_admission_deferred:bool,pub current_frames_observed:bool,
    pub measured_host_memory:bool,pub processing_authorized:bool,pub native_qualified:bool,
}
#[derive(Debug,Clone,Serialize)]
pub struct Report{
    pub schema:String,pub configuration_sha256:String,pub spatial:native_policy::Report,pub temporal:Review,
    pub capacity_observation:Option<filesystem::Report>,pub capacity_comparison:Option<filesystem::Comparison>,
    pub managed_cache_composition_complete:bool,pub managed_caches:Option<cache::CacheSet>,pub findings:Vec<advice::Finding>,
    pub processing_authorized:bool,pub output_reuse_authorized:bool,pub configuration_changed:bool,pub native_qualified:bool,
}
fn fail(message:&str)->Error{configuration(message)}
pub(super) fn dependency(settings:&ManagedRifeConfiguration,catalog:&ManagedCatalog,token:&CancellationToken)->Result<Dependency>{
    check(token)?;settings.validate()?;
    let plan=super::super::plan_experience(catalog,&settings.tools,false,true)?;
    let tool=plan.tools.first().filter(|_|plan.tools.len()==1)
        .filter(|tool|tool.provider==ManagedProvider::Rife).ok_or_else(||fail("exactly one selected RIFE dependency required"))?;
    let mut bytes=if tool.package_id.is_empty(){0}else{
        catalog.package(&tool.package_id)?.files().try_fold(0u64,|n,f|add(n,f.length))?};
    let mut pins=vec![];
    for role in &tool.roles{
        check(token)?;
        if role.origin=="explicit"{
            let(sha256,byte_count)=super::super::resolve::hash_file(&role.path,role.role=="executable")?;
            bytes=add(bytes,byte_count)?;pins.push(FileObservation{path:role.path.clone(),sha256,byte_count});
        }
    }
    check(token)?;
    Ok(Dependency{plan,declared_component_bytes:bytes,explicit_files:pins,
        interpretation:"catalog member ceilings plus current explicit-role bytes; installed occupancy is not processing scratch or host/runtime qualification".into()})
}
fn note(code:&str,severity:advice::Severity,message:String)->advice::Finding{
    advice::Finding{code:code.into(),severity,message,next_action:"Review the explicit spatial scale, RIFE device/host/preset and finite frame/work caps; preserve the original and use a fresh request for changes.".into()}
}
pub(super) fn assess(settings:&ManagedMusicVideoConfiguration,spatial:&native_policy::Report,dependency:Dependency)->Result<Review>{
    settings.validate()?;
    let rife=settings.interpolation.as_ref().ok_or_else(||fail("explicit temporal selection required"))?;
    let sha=canonical_sha256(settings)?;
    if spatial.inspection.storage.configuration_sha256!=sha||spatial.native_policy.configuration_sha256!=sha{
        return Err(fail("temporal and spatial declarations require one exact managed selection"));
    }
    let mut review=Review{schema:"aniflow.managed-temporal-resource-policy/v1".into(),configuration_sha256:sha,
        dependency,allowance:None,findings:vec![],derived_assembly_allowance_bytes:None,
        workspace_declared_allowance_bytes:None,original_clock_admission_deferred:true,current_frames_observed:false,
        measured_host_memory:false,processing_authorized:false,native_qualified:false};
    let Some(source)=&spatial.inspection.storage.operator.source_observation else{
        review.findings.push(note("temporal_source_unobserved",advice::Severity::Warning,"Temporal costs remain unavailable until source geometry/cardinality is observed.".into()));return Ok(review);};
    if !source.temporal_policy_supported{
        review.findings.push(note("temporal_source_refused",advice::Severity::Blocker,"Current source temporal profile is unsupported; resource declarations cannot admit a new clock.".into()));return Ok(review);
    }
    let target=spatial.inspection.storage.selected.target_geometry.as_ref();
    if settings.upscale_target.is_some()&&target.is_none(){
        review.findings.push(note("temporal_target_pending",advice::Severity::Warning,"Source-bound target decision is pending; no spatial/temporal dimensions are guessed.".into()));return Ok(review);
    }
    let scale=target.map_or(settings.output_scale,|d|d.output_scale.unwrap_or(1));
    let width=source.width.checked_mul(u32::from(scale)).ok_or_else(||fail("temporal width overflow"))?;
    let height=source.height.checked_mul(u32::from(scale)).ok_or_else(||fail("temporal height overflow"))?;
    let frame=storage::png_frame_bound(width,height,67_108_864)?;
    let input_bytes=source.frame_count.checked_mul(frame.min(settings.maximum_output_frame_bytes))
        .ok_or_else(||fail("temporal input-set allowance overflow"))?.min(settings.maximum_total_frame_bytes);
    let declaration=storage::Declaration{schema:storage::SCHEMA.into(),host:rife.host.clone(),preset:rife.preset,device_id:rife.device_id,
        width,height,source_frame_count:source.frame_count,maximum_frame_bytes:67_108_864,maximum_artifact_bytes:68_719_476_736,
        input_frame_bytes:input_bytes,component_bytes:review.dependency.declared_component_bytes,
        input_index_bytes:67_108_864,output_index_bytes:16_777_216,capture_bytes:1_048_576};
    let allowance=match storage::declare(&declaration){Ok(value)=>value,Err(error)=>{
        review.findings.push(note("temporal_profile_refused",advice::Severity::Blocker,error.message().chars().take(2048).collect()));return Ok(review);}};
    if !allowance.minimum_reservation_fits_selected_limit{
        review.findings.push(note("temporal_native_limit_impossible",advice::Severity::Blocker,
            "Native generated-frame/pair reservation alone exceeds the selected RIFE artifact policy, before source/model/index bytes.".into()));
    }else if !allowance.fits_selected_native_artifact_limit{
        review.findings.push(note("temporal_native_ceiling",advice::Severity::Warning,
            "Selected-ceiling RIFE native-stage allowance exceeds its64GiB artifact policy; actual files remain independently admitted.".into()));
    }
    let derived_set=allowance.output_frame_bytes.min(settings.maximum_total_frame_bytes);
    let assembly=crate::video_assembly::working_allowance(source.source_byte_count,derived_set,2*TOOL_COPY_ALLOWANCE,
        settings.maximum_video_output_bytes,settings.maximum_capture_bytes as u64)?;
    if allowance.declared_child_additional_bytes>settings.maximum_working_bytes||assembly>settings.maximum_working_bytes{
        review.findings.push(note("temporal_working_ceiling",advice::Severity::Warning,
            "Temporal/derived-assembly selected-ceiling allowances exceed maximum_working_bytes; no measured fit is implied.".into()));
    }
    if let Some(base)=spatial.native_policy.workspace_declared_allowance_bytes{
        let old=spatial.native_policy.stages.iter().find(|s|s.role=="assembly")
            .ok_or_else(||fail("spatial declaration omitted assembly"))?.declared_upper_allowance_bytes;
        let replaced=base.checked_sub(old).and_then(|n|n.checked_add(assembly)).ok_or_else(||fail("derived assembly allowance overflow"))?;
        review.workspace_declared_allowance_bytes=Some(add(base.max(replaced),allowance.declared_child_additional_bytes)?);
    }
    review.derived_assembly_allowance_bytes=Some(assembly);review.allowance=Some(allowance);
    Ok(review)
}
pub fn observe(request:&Request,catalog:&ManagedCatalog,token:&CancellationToken)->Result<Report>{
    check(token)?;request.configuration.validate()?;
    let settings=request.configuration.interpolation.as_ref().ok_or_else(||fail("temporal resource review requires selected RIFE"))?;
    // Preserve the original complete configuration identity. No clone clears interpolation.
    let storage=super::observe_spatial(request,catalog,token)?;
    let advice=advice::assess(&request.configuration,&storage)?;
    let inspection=advice::Report{schema:advice::REPORT_SCHEMA.into(),storage,advice};
    let policy=native_policy::assess(&request.configuration,&inspection)?;
    let spatial=native_policy::Report{schema:native_policy::REPORT_SCHEMA.into(),inspection,native_policy:policy,
        capacity_observation:None,capacity_comparison:None,diagnostics:vec![],managed_cache:None,
        processing_authorized:false,output_reuse_authorized:false,configuration_changed:false,native_qualified:false};
    let selected=dependency(settings,catalog,token)?;
    let temporal=assess(&request.configuration,&spatial,selected.clone())?;
    let mut report=Report{schema:REPORT_SCHEMA.into(),configuration_sha256:canonical_sha256(&request.configuration)?,
        spatial,temporal,capacity_observation:None,capacity_comparison:None,
        managed_cache_composition_complete:false,managed_caches:None,findings:vec![],processing_authorized:false,
        output_reuse_authorized:false,configuration_changed:false,native_qualified:false};
    if let Some(bytes)=report.temporal.workspace_declared_allowance_bytes{
        let temporary=std::env::temp_dir().canonicalize().map_err(|_|fail("validator temporary filesystem unavailable"))?;
        let observed=filesystem::observe(&[
            filesystem::Placement{role:"recipe_workspace".into(),directory:super::super::resolve::absolute(request.output_directory.clone())?},
            filesystem::Placement{role:"native_validator_tmp".into(),directory:temporary}],token)?;
        let comparison=observed.compare(&[
            filesystem::Demand{role:"recipe_workspace".into(),additional_bytes:bytes,minimum_free_bytes:request.configuration.minimum_free_bytes},
            filesystem::Demand{role:"native_validator_tmp".into(),additional_bytes:report.spatial.native_policy.validator_temporary_allowance_bytes,
                minimum_free_bytes:request.configuration.minimum_free_bytes}])?;
        report.capacity_observation=Some(observed.report().clone());report.capacity_comparison=Some(comparison);
    }
    if dependency(settings,catalog,token)?!=selected{return Err(fail("selected temporal dependency changed during resource observation"));}
    check(token)?;Ok(report)
}

#[cfg(test)]mod controls{
    use super::*;
    fn request()->Request{
        let mut configuration=ManagedMusicVideoConfiguration::default();
        configuration.interpolation=Some(ManagedRifeConfiguration{schema:super::super::super::MANAGED_RIFE_SCHEMA.into(),
            tools:Default::default(),host:crate::video_interpolation::RifeHost{
                operating_system:std::env::consts::OS.into(),architecture:std::env::consts::ARCH.into(),
                total_memory_mib:16384,available_memory_mib:8192},device_id:-1,preset:Default::default()});
        Request{source_video:"/missing/source.mp4".into(),output_directory:"/missing/work".into(),configuration,scan:Default::default()}
    }
    #[test]fn cancelled_complete_review_cannot_open_source_or_create_cache(){
        let token=CancellationToken::default();token.cancel();
        let catalog=crate::toolchain::managed::ManagedCatalog{schema:crate::toolchain::managed::MANAGED_CATALOG_SCHEMA.into(),
            revision:"synthetic-empty".into(),packages:vec![]};
        assert_eq!(observe(&request(),&catalog,&token).unwrap_err().category(),ErrorCategory::Execution);
    }
    #[test]fn plain_report_cannot_silently_drop_selected_interpolation(){
        let catalog=crate::toolchain::managed::ManagedCatalog{schema:crate::toolchain::managed::MANAGED_CATALOG_SCHEMA.into(),
            revision:"synthetic-empty".into(),packages:vec![]};
        let error=super::super::observe(&request(),&catalog,&CancellationToken::default()).unwrap_err();
        assert!(error.message().contains("complete temporal resource review"));
    }
}
