//! Read-only managed preparation -> accepted native seam -> remaining storage.
use super::*;
use super::super::preparation::documents;
use crate::upscayl_recovery::{remaining,resources,storage_preflight as declared};
use crate::upscayl_recovery::storage_preflight::filesystem;
use serde::{Deserialize,Serialize};
pub const REQUEST_SCHEMA:&str="aniflow.managed-resume-resource-request/v1";
pub const REPORT_SCHEMA:&str="aniflow.managed-resume-resource-review/v1";
pub const CPU_REPORT_SCHEMA:&str="aniflow.managed-cpu-resume-resource-review/v1";
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema:String,pub preparation:documents::Pin,pub source_run_directory:PathBuf,
    #[serde(default)]pub checkpoint_observation_limits:remaining::Limits,
}
fn invalid(message:&str)->Error{Error::new(ErrorCategory::Configuration,message)}
impl Request{
    pub fn validate(&self)->Result<()>{
        self.checkpoint_observation_limits.validate()?;
        crate::provider::require_sha256(&self.preparation.receipt_sha256,"exact preparation marker")?;
        for path in [&self.preparation.directory,&self.source_run_directory]{
            if !path.is_absolute()||!path.to_str().is_some_and(|s|s.len()<=4096&&!s.chars().any(char::is_control)
                &&!s.split(['/', '\\']).any(|part|matches!(part,"."|".."))){
                return Err(invalid("remaining review requires normalized absolute preparation/run paths"));
            }
        }
        if self.schema!=REQUEST_SCHEMA{return Err(invalid("unsupported managed remaining resource request"));}
        Ok(())
    }
}
#[derive(Debug,Serialize)]
pub struct Report {
    pub schema:String,pub preparation_receipt_sha256:String,pub configuration_sha256:String,
    pub source_intent_sha256:String,pub remaining:remaining::Report,pub native_resources:resources::RecoveryResourceReport,
    pub upscale_remaining_additional_allowance_bytes:u64,pub future_assembly_allowance_bytes:u64,
    pub capacity_observation:filesystem::Report,pub capacity_comparison:filesystem::Comparison,
    pub credit_placement_basis:String,pub accepted_output_filesystem_identity_observed:bool,
    pub arbitrary_repeated_failure_lifetime_bounded:bool,pub processing_authorized:bool,
    pub output_reuse_authorized:bool,pub cleanup_authority:bool,pub native_qualified:bool,
}
#[derive(Debug,Serialize)]
pub struct CpuReport {
    pub schema:String,pub preparation_receipt_sha256:String,pub configuration_sha256:String,
    pub source_intent_sha256:String,pub remaining:remaining::Report,pub native_resources:crate::cpu_upscale::resources::Report,
    pub upscale_remaining_additional_allowance_bytes:u64,pub future_assembly_allowance_bytes:u64,
    pub capacity_observation:filesystem::Report,pub capacity_comparison:filesystem::Comparison,
    pub credit_placement_basis:String,pub accepted_output_filesystem_identity_observed:bool,
    pub arbitrary_repeated_failure_lifetime_bounded:bool,pub processing_authorized:bool,
    pub output_reuse_authorized:bool,pub cleanup_authority:bool,pub native_qualified:bool,
}


pub const TEMPORAL_REPORT_SCHEMA:&str="aniflow.managed-temporal-resume-resource-review/v1";
const CREDIT_BASIS:&str="conditional single-copy native spatial credit; accepted outputs must occupy the selected child filesystem. No temporal checkpoint credit, reservation, cleanup or reuse authority; native resume independently revalidates.";
fn sum(a:u64,b:u64)->Result<u64>{a.checked_add(b).ok_or_else(||invalid("remaining resource byte sum overflow"))}
fn require_plain(configuration:&ManagedMusicVideoConfiguration)->Result<()>{
    if configuration.interpolation.is_some(){return Err(invalid("selected RIFE requires the complete temporal remaining review"));}Ok(())
}
#[derive(Debug,Serialize)]
#[serde(untagged)]
pub enum NativeResources{Ncnn(resources::RecoveryResourceReport),Cpu(crate::cpu_upscale::resources::Report)}
impl NativeResources{
    fn disk(&self)->&resources::RecoveryDiskBudget{match self{Self::Ncnn(v)=>&v.disk,Self::Cpu(v)=>&v.disk}}
    fn configuration_sha256(&self)->&str{match self{Self::Ncnn(v)=>&v.configuration_sha256,Self::Cpu(v)=>&v.configuration_sha256}}
}
struct SpatialReview{
    remaining:remaining::Report,native:NativeResources,geometry:declared::Geometry,
    run_directory:PathBuf,source_intent_sha256:String,scale:u8,
}
fn current_seam(request:&Request,prepared:&crate::managed_experience::preparation::Prepared,token:&CancellationToken)
    ->Result<(PathBuf,String,String)>{
    if crate::managed_experience::cpu::selected(&prepared.effective).is_some(){
        let s=crate::music_video_recipe::remaining_storage::select_cpu(&request.source_run_directory,
            &prepared.source.path,&prepared.native_configuration,token)?;
        Ok((s.run_directory,s.source_intent_sha256,canonical_sha256(&s.request.settings)?))
    }else{
        let s=crate::music_video_recipe::remaining_storage::select(&request.source_run_directory,
            &prepared.source.path,&prepared.native_configuration,token)?;
        Ok((s.run_directory,s.source_intent_sha256,canonical_sha256(&s.request.configuration)?))
    }
}
fn spatial(request:&Request,prepared:&crate::managed_experience::preparation::Prepared,token:&CancellationToken)->Result<SpatialReview>{
    let cpu=crate::managed_experience::cpu::selected(&prepared.effective).is_some();
    let(run_directory,source_intent_sha256,native,credit,native_scale,scale,chunk)=if cpu{
        let s=crate::music_video_recipe::remaining_storage::select_cpu(&request.source_run_directory,
            &prepared.source.path,&prepared.native_configuration,token)?;
        let native=crate::cpu_upscale::resources::observe(&s.request,&s.run_directory,token)?;
        let credit=crate::cpu_upscale::remaining::observe(&s.run_directory,&s.request,request.checkpoint_observation_limits,token)?;
        let cfg=&s.request.settings;let scale=cfg.model.scale() as u8;
        (s.run_directory,s.source_intent_sha256,NativeResources::Cpu(native),credit,scale,scale,cfg.frames_per_chunk)
    }else{
        let s=crate::music_video_recipe::remaining_storage::select(&request.source_run_directory,
            &prepared.source.path,&prepared.native_configuration,token)?;
        let native=resources::observe(&s.request,&s.run_directory,token)?;
        let credit=remaining::observe(&s.run_directory,&s.request,request.checkpoint_observation_limits,token)?;
        let cfg=&s.request.configuration;
        let chunk=u16::try_from(cfg.execution.frames_per_chunk().unwrap_or(1)).map_err(|_|invalid("remaining partition unsupported"))?;
        (s.run_directory,s.source_intent_sha256,NativeResources::Ncnn(native),credit,cfg.model.native_scale,cfg.output_scale,chunk)
    };
    let geometry=credit.observed_geometry().clone();let output_cap=prepared.effective.maximum_video_output_bytes;
    let declaration=declared::Request{
        schema:(if cpu{declared::CPU_REQUEST_SCHEMA}else{declared::REQUEST_SCHEMA}).into(),source:geometry.clone(),
        native_scale,output_scale:scale,frames_per_checkpoint:chunk,selected_component_bytes:native.disk().external_original_component_bytes,
        placement:declared::Placement{extracted:"recipe".into(),upscaled:"recipe".into(),assembly:"recipe".into(),components:"recipe".into()},
        filesystems:vec![declared::FilesystemDeclaration{id:"recipe".into(),available_bytes:None,
            reserve_bytes:prepared.effective.minimum_free_bytes,other_existing_bytes:0}],
        existing_frame_claims:declared::ExistingFrameClaims{extracted_frames:0,extracted_bytes:0,upscaled_frames:0,upscaled_bytes:0},
        additional_allowances:declared::AdditionalAllowances{source_copy_bytes:0,master_bytes:output_cap,delivery_bytes:output_cap,
            mux_and_faststart_bytes:output_cap.checked_mul(2).ok_or_else(||invalid("remaining output allowance overflow"))?,
            future_retained_failure_bytes:0},prerequisites:vec![]};
    let remaining=credit.remaining_estimate(&declaration)?;
    Ok(SpatialReview{remaining,native,geometry,run_directory,source_intent_sha256,scale})
}
fn require_current(request:&Request,prepared:&crate::managed_experience::preparation::Prepared,
    review:&SpatialReview,token:&CancellationToken)->Result<()>{
    let(dir,intent,sha)=current_seam(request,prepared,token)?;
    if dir!=review.run_directory||intent!=review.source_intent_sha256||sha!=review.native.configuration_sha256()
        ||crate::status_v3(&dir)?.manifest_sha256!=review.remaining.verified.manifest_sha256{
        return Err(invalid("managed/native configuration, source or accepted spatial manifest changed during remaining review"));
    }
    documents::load_current(&request.preparation,token)?;check(token)
}
struct Capacity{
    upscale:u64,assembly:u64,temporal:u64,observed:filesystem::Observation,comparison:filesystem::Comparison,
}
fn assembly_frame_allowance(count:u64,frame_cap:u64,total_cap:u64,temporal:Option<&crate::video_interpolation::storage::Allowance>)->Result<u64>{
    match temporal{
        Some(v)=>Ok(v.output_frame_bytes.min(total_cap)),
        None=>count.checked_mul(frame_cap).map(|n|n.min(total_cap)).ok_or_else(||invalid("remaining assembly frame envelope overflow")),
    }
}
fn capacity(request:&Request,prepared:&crate::managed_experience::preparation::Prepared,spatial:&SpatialReview,
    temporal:Option<&crate::video_interpolation::storage::Allowance>,token:&CancellationToken)->Result<Capacity>{
    let upscale=spatial.native.disk().additional_disk_bound_bytes
        .checked_sub(spatial.remaining.verified_single_copy_credit_bytes)
        .ok_or_else(||invalid("verified single-copy credit exceeds fresh native allowance"))?;
    let frames=assembly_frame_allowance(spatial.geometry.frame_count,prepared.effective.maximum_output_frame_bytes,
        prepared.effective.maximum_total_frame_bytes,temporal)?;
    let cfg=&prepared.native_configuration.recipe.assembly;
    let assembly=crate::video_assembly::working_allowance(prepared.source.byte_count,frames,268_435_456,
        cfg.maximum_output_bytes,cfg.maximum_capture_bytes as u64)?;
    let future_temporal=temporal.map_or(0,|v|v.declared_child_additional_bytes);
    let(rife_directory,assembly_directory)=crate::music_video_recipe::remaining_storage::capacity_locations(&request.source_run_directory)?;
    let temporary=std::env::temp_dir().canonicalize().map_err(|_|invalid("validator temporary filesystem unavailable"))?;
    let minimum=prepared.effective.minimum_free_bytes;
    let mut locations=vec![
        filesystem::Placement{role:"remaining_upscale".into(),directory:spatial.run_directory.clone()},
        filesystem::Placement{role:"future_assembly".into(),directory:assembly_directory},
        filesystem::Placement{role:"native_validator_tmp".into(),directory:temporary}];
    let mut demands=vec![
        filesystem::Demand{role:"remaining_upscale".into(),additional_bytes:upscale,minimum_free_bytes:minimum},
        filesystem::Demand{role:"future_assembly".into(),additional_bytes:assembly,minimum_free_bytes:minimum},
        filesystem::Demand{role:"native_validator_tmp".into(),additional_bytes:crate::video_assembly::validator_storage_allowance(
            prepared.effective.maximum_source_bytes,prepared.effective.maximum_video_output_bytes)?,minimum_free_bytes:minimum}];
    if temporal.is_some(){
        locations.push(filesystem::Placement{role:"future_rife".into(),directory:rife_directory});
        demands.push(filesystem::Demand{role:"future_rife".into(),additional_bytes:future_temporal,minimum_free_bytes:minimum});
    }
    let observed=filesystem::observe(&locations,token)?;let comparison=observed.compare(&demands)?;
    let _=sum(sum(upscale,assembly)?,future_temporal)?;
    Ok(Capacity{upscale,assembly,temporal:future_temporal,observed,comparison})
}
pub fn observe(request:&Request,token:&CancellationToken)->Result<Report>{
    request.validate()?;check(token)?;let prepared=documents::load_current(&request.preparation,token)?;require_plain(&prepared.effective)?;
    if crate::managed_experience::cpu::selected(&prepared.effective).is_some(){return Err(invalid("NCNN report cannot adopt CPU resources"));}
    let review=spatial(request,&prepared,token)?;let cost=capacity(request,&prepared,&review,None,token)?;
    require_current(request,&prepared,&review,token)?;
    let NativeResources::Ncnn(native)=review.native else{return Err(invalid("NCNN resource identity changed"));};
    Ok(Report{schema:REPORT_SCHEMA.into(),preparation_receipt_sha256:request.preparation.receipt_sha256.clone(),
        configuration_sha256:prepared.configuration_sha256,source_intent_sha256:review.source_intent_sha256,
        remaining:review.remaining,native_resources:native,upscale_remaining_additional_allowance_bytes:cost.upscale,
        future_assembly_allowance_bytes:cost.assembly,capacity_observation:cost.observed.report().clone(),capacity_comparison:cost.comparison,
        credit_placement_basis:CREDIT_BASIS.into(),accepted_output_filesystem_identity_observed:false,
        arbitrary_repeated_failure_lifetime_bounded:false,processing_authorized:false,output_reuse_authorized:false,
        cleanup_authority:false,native_qualified:false})
}
pub fn observe_cpu(request:&Request,token:&CancellationToken)->Result<CpuReport>{
    request.validate()?;check(token)?;let prepared=documents::load_current(&request.preparation,token)?;require_plain(&prepared.effective)?;
    if crate::managed_experience::cpu::selected(&prepared.effective).is_none(){return Err(invalid("CPU report requires explicit CPU"));}
    let review=spatial(request,&prepared,token)?;let cost=capacity(request,&prepared,&review,None,token)?;
    require_current(request,&prepared,&review,token)?;
    let NativeResources::Cpu(native)=review.native else{return Err(invalid("CPU resource identity changed"));};
    Ok(CpuReport{schema:CPU_REPORT_SCHEMA.into(),preparation_receipt_sha256:request.preparation.receipt_sha256.clone(),
        configuration_sha256:prepared.configuration_sha256,source_intent_sha256:review.source_intent_sha256,
        remaining:review.remaining,native_resources:native,upscale_remaining_additional_allowance_bytes:cost.upscale,
        future_assembly_allowance_bytes:cost.assembly,capacity_observation:cost.observed.report().clone(),capacity_comparison:cost.comparison,
        credit_placement_basis:CREDIT_BASIS.into(),accepted_output_filesystem_identity_observed:false,
        arbitrary_repeated_failure_lifetime_bounded:false,processing_authorized:false,output_reuse_authorized:false,
        cleanup_authority:false,native_qualified:false})
}
#[derive(Debug,Serialize)]
pub struct TemporalReport{
    pub schema:String,pub preparation_receipt_sha256:String,pub configuration_sha256:String,pub source_intent_sha256:String,
    pub spatial_backend:String,pub remaining:remaining::Report,pub native_resources:NativeResources,
    pub temporal_configuration_sha256:String,pub temporal:crate::video_interpolation::storage::Allowance,
    pub upscale_remaining_additional_allowance_bytes:u64,pub future_rife_additional_allowance_bytes:u64,
    pub future_assembly_allowance_bytes:u64,pub temporal_checkpoint_credit_applied:bool,
    pub capacity_observation:filesystem::Report,pub capacity_comparison:filesystem::Comparison,
    pub credit_placement_basis:String,pub accepted_output_filesystem_identity_observed:bool,
    pub arbitrary_repeated_failure_lifetime_bounded:bool,pub processing_authorized:bool,pub output_reuse_authorized:bool,
    pub cleanup_authority:bool,pub native_qualified:bool,
}
fn temporal_components(cfg:&crate::video_interpolation::RifeConfiguration,token:&CancellationToken)
    ->Result<Vec<(String,PathBuf,String,u64)>>{
    Ok(crate::video_interpolation::runtime::observe_components(cfg,token)?.into_iter()
        .map(|c|(c.id,c.path,c.sha256,c.byte_count)).collect())
}
pub fn observe_temporal(request:&Request,token:&CancellationToken)->Result<TemporalReport>{
    request.validate()?;check(token)?;let prepared=documents::load_current(&request.preparation,token)?;
    let cfg=prepared.native_configuration.recipe.interpolation_run.as_ref()
        .filter(|_|prepared.effective.interpolation.is_some()).ok_or_else(||invalid("exact frozen RIFE selection required"))?;
    let review=spatial(request,&prepared,token)?;let components=temporal_components(cfg,token)?;
    let component_bytes=components.iter().try_fold(0u64,|n,c|sum(n,c.3))?;
    let width=review.geometry.width.checked_mul(u32::from(review.scale)).ok_or_else(||invalid("remaining RIFE width overflow"))?;
    let height=review.geometry.height.checked_mul(u32::from(review.scale)).ok_or_else(||invalid("remaining RIFE height overflow"))?;
    let frame=crate::video_interpolation::storage::png_frame_bound(width,height,cfg.settings.maximum_frame_bytes)?;
    let input=review.geometry.frame_count.checked_mul(frame.min(prepared.effective.maximum_output_frame_bytes))
        .ok_or_else(||invalid("remaining RIFE input bytes overflow"))?.min(prepared.effective.maximum_total_frame_bytes);
    let temporal=crate::video_interpolation::storage::declare(&crate::video_interpolation::storage::Declaration{
        schema:crate::video_interpolation::storage::SCHEMA.into(),host:cfg.host.clone(),preset:cfg.settings.preset,
        device_id:cfg.settings.device_id,width,height,source_frame_count:review.geometry.frame_count,
        maximum_frame_bytes:cfg.settings.maximum_frame_bytes,maximum_artifact_bytes:cfg.settings.maximum_artifact_bytes,
        input_frame_bytes:input,component_bytes,input_index_bytes:67_108_864,output_index_bytes:16_777_216,
        capture_bytes:cfg.settings.maximum_tool_output_bytes})?;
    let cost=capacity(request,&prepared,&review,Some(&temporal),token)?;
    require_current(request,&prepared,&review,token)?;
    if temporal_components(cfg,token)?!=components{return Err(invalid("frozen RIFE tool/model/runtime changed during remaining review"));}
    check(token)?;
    Ok(TemporalReport{schema:TEMPORAL_REPORT_SCHEMA.into(),preparation_receipt_sha256:request.preparation.receipt_sha256.clone(),
        configuration_sha256:prepared.configuration_sha256.clone(),source_intent_sha256:review.source_intent_sha256,
        spatial_backend:(if matches!(&review.native,NativeResources::Cpu(_)){"cpu_realesrgan"}else{"upscayl_vulkan"}).into(),
        remaining:review.remaining,native_resources:review.native,temporal_configuration_sha256:canonical_sha256(cfg)?,temporal,
        upscale_remaining_additional_allowance_bytes:cost.upscale,future_rife_additional_allowance_bytes:cost.temporal,
        future_assembly_allowance_bytes:cost.assembly,temporal_checkpoint_credit_applied:false,
        capacity_observation:cost.observed.report().clone(),capacity_comparison:cost.comparison,credit_placement_basis:CREDIT_BASIS.into(),
        accepted_output_filesystem_identity_observed:false,arbitrary_repeated_failure_lifetime_bounded:false,
        processing_authorized:false,output_reuse_authorized:false,cleanup_authority:false,native_qualified:false})
}
#[derive(Debug,Serialize)]
#[serde(untagged)]
pub enum SelectedReport{Ncnn(Report),Cpu(CpuReport),Temporal(TemporalReport)}
impl SelectedReport{
    pub fn summary(&self)->(u64,u64,u64){match self{
        Self::Ncnn(v)=>(v.remaining.verified.verified_accepted_pngs,v.upscale_remaining_additional_allowance_bytes,v.future_assembly_allowance_bytes),
        Self::Cpu(v)=>(v.remaining.verified.verified_accepted_pngs,v.upscale_remaining_additional_allowance_bytes,v.future_assembly_allowance_bytes),
        Self::Temporal(v)=>(v.remaining.verified.verified_accepted_pngs,v.upscale_remaining_additional_allowance_bytes,v.future_assembly_allowance_bytes),
    }}
}
pub fn observe_selected(request:&Request,token:&CancellationToken)->Result<SelectedReport>{
    request.validate()?;check(token)?;let prepared=documents::load_current(&request.preparation,token)?;
    if prepared.effective.interpolation.is_some(){observe_temporal(request,token).map(SelectedReport::Temporal)}
    else if crate::managed_experience::cpu::selected(&prepared.effective).is_some(){observe_cpu(request,token).map(SelectedReport::Cpu)}
    else{observe(request,token).map(SelectedReport::Ncnn)}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn invalid_locator_or_budget_cannot_create_a_credit(){
        let mut request=Request{schema:REQUEST_SCHEMA.into(),
            preparation:documents::Pin{directory:PathBuf::from("/missing/preparation"),receipt_sha256:"a".repeat(64)},
            source_run_directory:PathBuf::from("/missing/run"),checkpoint_observation_limits:Default::default()};
        request.preparation.receipt_sha256="not-a-marker".into();assert!(request.validate().is_err());
        request.preparation.receipt_sha256="a".repeat(64);
        request.checkpoint_observation_limits.maximum_read_bytes=0;assert!(request.validate().is_err());
    }
    #[test]fn cancelled_review_refuses_before_opening_a_packet(){
        let request=Request{schema:REQUEST_SCHEMA.into(),
            preparation:documents::Pin{directory:PathBuf::from("/missing/preparation"),receipt_sha256:"a".repeat(64)},
            source_run_directory:PathBuf::from("/missing/run"),checkpoint_observation_limits:Default::default()};
        let token=CancellationToken::default();token.cancel();
        assert_eq!(observe(&request,&token).unwrap_err().category(),ErrorCategory::Execution);
    }
}

#[cfg(test)]mod cpu_controls{
    use super::*;
    #[test]fn cpu_route_checks_cancellation_before_opening_any_selected_preparation(){
        let request=Request{schema:REQUEST_SCHEMA.into(),preparation:documents::Pin{directory:"/missing/preparation".into(),
            receipt_sha256:"a".repeat(64)},source_run_directory:"/missing/source-run".into(),checkpoint_observation_limits:Default::default()};
        let token=CancellationToken::default();token.cancel();
        assert_eq!(observe_cpu(&request,&token).unwrap_err().category(),ErrorCategory::Execution);
        assert_eq!(observe_selected(&request,&token).unwrap_err().category(),ErrorCategory::Execution);
    }
    #[test]fn selected_temporal_costs_cannot_disappear_from_spatial_remaining_review(){
        let mut selected=crate::managed_experience::ManagedMusicVideoConfiguration::default();
        require_plain(&selected).unwrap();
        selected.interpolation=Some(crate::managed_experience::ManagedRifeConfiguration{
            schema:crate::managed_experience::MANAGED_RIFE_SCHEMA.into(),tools:Default::default(),
            host:crate::video_interpolation::RifeHost{operating_system:std::env::consts::OS.into(),architecture:std::env::consts::ARCH.into(),
                total_memory_mib:16384,available_memory_mib:8192},device_id:-1,preset:crate::video_interpolation::RifePreset::Auto});
        assert!(require_plain(&selected).is_err());
    }
}

#[cfg(test)]mod temporal_controls{
    use super::*;
    #[test]fn future_assembly_uses_the_derived_count_and_never_mints_temporal_credit(){
        let d=crate::video_interpolation::storage::Declaration{schema:crate::video_interpolation::storage::SCHEMA.into(),
            host:crate::video_interpolation::RifeHost{operating_system:"linux".into(),architecture:"x86_64".into(),
                total_memory_mib:32768,available_memory_mib:16384},preset:crate::video_interpolation::RifePreset::Balanced,
            device_id:-1,width:16,height:16,source_frame_count:2,maximum_frame_bytes:1024,
            maximum_artifact_bytes:68_719_476_736,input_frame_bytes:2048,component_bytes:128,
            input_index_bytes:128,output_index_bytes:256,capture_bytes:65536};
        let temporal=crate::video_interpolation::storage::declare(&d).unwrap();
        assert_eq!(assembly_frame_allowance(2,1024,1_000_000,None).unwrap(),2048);
        assert_eq!(assembly_frame_allowance(2,1024,1_000_000,Some(&temporal)).unwrap(),4096);
        assert_eq!(assembly_frame_allowance(2,1024,3000,Some(&temporal)).unwrap(),3000);
        assert!(temporal.declared_child_additional_bytes>temporal.native_stage_allowance_bytes);
        assert!(!temporal.actual_clock_validated&&!temporal.native_qualified);
        assert!(assembly_frame_allowance(u64::MAX,2,1,None).is_err());
    }
    #[test]fn temporal_remaining_obeys_cancellation_before_preparation_or_model_access(){
        let request=Request{schema:REQUEST_SCHEMA.into(),preparation:documents::Pin{directory:"/missing/preparation".into(),
            receipt_sha256:"a".repeat(64)},source_run_directory:"/missing/run".into(),checkpoint_observation_limits:Default::default()};
        let token=CancellationToken::default();token.cancel();
        assert_eq!(observe_temporal(&request,&token).unwrap_err().category(),ErrorCategory::Execution);
    }
}
