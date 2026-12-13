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
fn sum(a:u64,b:u64)->Result<u64>{a.checked_add(b).ok_or_else(||invalid("remaining resource byte sum overflow"))}
pub fn observe(request:&Request,token:&CancellationToken)->Result<Report>{
    request.validate()?;check(token)?;
    let prepared=documents::load_current(&request.preparation,token)?;
    require_plain(&prepared.effective)?;
    let selected=crate::music_video_recipe::remaining_storage::select(&request.source_run_directory,
        &prepared.source.path,&prepared.native_configuration,token)?;
    let native=resources::observe(&selected.request,&selected.run_directory,token)?;
    let credit=remaining::observe(&selected.run_directory,&selected.request,
        request.checkpoint_observation_limits,token)?;
    let geometry=credit.observed_geometry().clone();
    let cfg=&selected.request.configuration;
    let output_cap=prepared.effective.maximum_video_output_bytes;
    let declaration=declared::Request{
        schema:declared::REQUEST_SCHEMA.into(),source:geometry.clone(),
        native_scale:cfg.model.native_scale,output_scale:cfg.output_scale,
        frames_per_checkpoint:u16::try_from(cfg.execution.frames_per_chunk().unwrap_or(1))
            .map_err(|_|invalid("remaining checkpoint partition is unsupported"))?,
        selected_component_bytes:native.disk.external_original_component_bytes,
        placement:declared::Placement{extracted:"recipe".into(),upscaled:"recipe".into(),assembly:"recipe".into(),components:"recipe".into()},
        filesystems:vec![declared::FilesystemDeclaration{id:"recipe".into(),available_bytes:None,
            reserve_bytes:cfg.minimum_free_bytes,other_existing_bytes:0}],
        existing_frame_claims:declared::ExistingFrameClaims{extracted_frames:0,extracted_bytes:0,upscaled_frames:0,upscaled_bytes:0},
        additional_allowances:declared::AdditionalAllowances{source_copy_bytes:0,master_bytes:output_cap,
            delivery_bytes:output_cap,mux_and_faststart_bytes:output_cap.checked_mul(2)
                .ok_or_else(||invalid("remaining output allowance overflow"))?,future_retained_failure_bytes:0},
        prerequisites:vec![],
    };
    let remaining=credit.remaining_estimate(&declaration)?;
    let(upscale_remaining,future_assembly,observed,comparison)=capacity(request,&prepared,
        &selected.run_directory,&geometry,&remaining,&native.disk,token)?;
    let final_selected=crate::music_video_recipe::remaining_storage::select(&request.source_run_directory,
        &prepared.source.path,&prepared.native_configuration,token)?;
    if final_selected.source_intent_sha256!=selected.source_intent_sha256
        ||final_selected.run_directory!=selected.run_directory
        ||canonical_sha256(&final_selected.request.configuration)?!=native.configuration_sha256{
        return Err(invalid("managed/native seam changed during remaining resource observation"));
    }
    if crate::status_v3(&selected.run_directory)?.manifest_sha256!=remaining.verified.manifest_sha256{
        return Err(invalid("accepted upscale manifest changed during capacity observation"));
    }
    documents::load_current(&request.preparation,token)?;check(token)?;
    let _aggregate=sum(upscale_remaining,future_assembly)?;
    Ok(Report{schema:REPORT_SCHEMA.into(),preparation_receipt_sha256:request.preparation.receipt_sha256.clone(),
        configuration_sha256:prepared.configuration_sha256,source_intent_sha256:selected.source_intent_sha256,
        remaining,native_resources:native,upscale_remaining_additional_allowance_bytes:upscale_remaining,
        future_assembly_allowance_bytes:future_assembly,capacity_observation:observed.report().clone(),
        capacity_comparison:comparison,
        credit_placement_basis:"conditional: accepted output copies must occupy their selected upscale-child filesystem; original remaining owner does not certify each accepted output device. Current role roots are observed, not a reservation.".into(),
        accepted_output_filesystem_identity_observed:false,arbitrary_repeated_failure_lifetime_bounded:false,
        processing_authorized:false,output_reuse_authorized:false,cleanup_authority:false,native_qualified:false})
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

fn require_plain(configuration:&crate::managed_experience::ManagedMusicVideoConfiguration)->Result<()>{
    if configuration.interpolation.is_some(){return Err(invalid("remaining resource review does not yet represent selected RIFE costs; no temporal costs are omitted"));}
    Ok(())
}
fn capacity(request:&Request,prepared:&crate::managed_experience::preparation::Prepared,
    run_directory:&std::path::Path,geometry:&declared::Geometry,remaining:&remaining::Report,
    native_disk:&resources::RecoveryDiskBudget,token:&CancellationToken)
    ->Result<(u64,u64,filesystem::Observation,filesystem::Comparison)>{
    let output_cap=prepared.effective.maximum_video_output_bytes;
    // Credit only the owner-verified single-copy amount. Existing allocated PNGs
    // are already reflected in free space and are not subtracted a second time.
    let upscale_remaining=native_disk.additional_disk_bound_bytes.checked_sub(remaining.verified_single_copy_credit_bytes)
        .ok_or_else(||invalid("verified single-copy credit exceeds native fresh allowance"))?;
    let assembly=&prepared.native_configuration.recipe.assembly;
    let frame_bytes=geometry.frame_count.checked_mul(prepared.effective.maximum_output_frame_bytes)
        .ok_or_else(||invalid("remaining assembly frame envelope overflow"))?
        .min(prepared.effective.maximum_total_frame_bytes);
    let future_assembly=crate::video_assembly::working_allowance(prepared.source.byte_count,frame_bytes,
        268_435_456,assembly.maximum_output_bytes,assembly.maximum_capture_bytes as u64)?;
    let temporary=std::env::temp_dir().canonicalize().map_err(|_|invalid("validator temporary filesystem unavailable"))?;
    let locations=vec![
        filesystem::Placement{role:"remaining_upscale".into(),directory:run_directory.to_path_buf()},
        filesystem::Placement{role:"future_assembly".into(),directory:request.source_run_directory.clone()},
        filesystem::Placement{role:"native_validator_tmp".into(),directory:temporary},
    ];
    let observed=filesystem::observe(&locations,token)?;
    let minimum=prepared.effective.minimum_free_bytes;
    let comparison=observed.compare(&[
        filesystem::Demand{role:"remaining_upscale".into(),additional_bytes:upscale_remaining,minimum_free_bytes:minimum},
        filesystem::Demand{role:"future_assembly".into(),additional_bytes:future_assembly,minimum_free_bytes:minimum},
        filesystem::Demand{role:"native_validator_tmp".into(),
            additional_bytes:crate::video_assembly::validator_storage_allowance(
                prepared.effective.maximum_source_bytes,output_cap)?,minimum_free_bytes:minimum},
    ])?;
    Ok((upscale_remaining,future_assembly,observed,comparison))
}


pub fn observe_cpu(request:&Request,token:&CancellationToken)->Result<CpuReport>{
    request.validate()?;check(token)?;
    let prepared=documents::load_current(&request.preparation,token)?;require_plain(&prepared.effective)?;
    let selected=crate::music_video_recipe::remaining_storage::select_cpu(&request.source_run_directory,
        &prepared.source.path,&prepared.native_configuration,token)?;
    let native=crate::cpu_upscale::resources::observe(&selected.request,&selected.run_directory,token)?;
    let credit=crate::cpu_upscale::remaining::observe(&selected.run_directory,&selected.request,
        request.checkpoint_observation_limits,token)?;
    let geometry=credit.observed_geometry().clone();let cfg=&selected.request.settings;
    let output_cap=prepared.effective.maximum_video_output_bytes;
    let declaration=declared::Request{schema:declared::CPU_REQUEST_SCHEMA.into(),source:geometry.clone(),
        native_scale:cfg.model.scale() as u8,output_scale:cfg.model.scale() as u8,frames_per_checkpoint:cfg.frames_per_chunk,
        selected_component_bytes:native.disk.external_original_component_bytes,
        placement:declared::Placement{extracted:"recipe".into(),upscaled:"recipe".into(),assembly:"recipe".into(),components:"recipe".into()},
        filesystems:vec![declared::FilesystemDeclaration{id:"recipe".into(),available_bytes:None,
            reserve_bytes:cfg.minimum_free_bytes,other_existing_bytes:0}],
        existing_frame_claims:declared::ExistingFrameClaims{extracted_frames:0,extracted_bytes:0,upscaled_frames:0,upscaled_bytes:0},
        additional_allowances:declared::AdditionalAllowances{source_copy_bytes:0,master_bytes:output_cap,
            delivery_bytes:output_cap,mux_and_faststart_bytes:output_cap.checked_mul(2).ok_or_else(||invalid("CPU remaining output overflow"))?,
            future_retained_failure_bytes:0},prerequisites:vec![]};
    let remaining=credit.remaining_estimate(&declaration)?;
    let(upscale_remaining,future_assembly,observed,comparison)=capacity(request,&prepared,&selected.run_directory,
        &geometry,&remaining,&native.disk,token)?;
    let final_selected=crate::music_video_recipe::remaining_storage::select_cpu(&request.source_run_directory,
        &prepared.source.path,&prepared.native_configuration,token)?;
    if final_selected.source_intent_sha256!=selected.source_intent_sha256||final_selected.run_directory!=selected.run_directory
        ||canonical_sha256(&final_selected.request.settings)?!=native.configuration_sha256
        ||crate::status_v3(&selected.run_directory)?.manifest_sha256!=remaining.verified.manifest_sha256{
        return Err(invalid("CPU managed/native source, configuration or accepted manifest changed during capacity observation"));
    }
    documents::load_current(&request.preparation,token)?;check(token)?;
    let _aggregate=sum(upscale_remaining,future_assembly)?;
    Ok(CpuReport{schema:CPU_REPORT_SCHEMA.into(),preparation_receipt_sha256:request.preparation.receipt_sha256.clone(),
        configuration_sha256:prepared.configuration_sha256,source_intent_sha256:selected.source_intent_sha256,
        remaining,native_resources:native,upscale_remaining_additional_allowance_bytes:upscale_remaining,
        future_assembly_allowance_bytes:future_assembly,capacity_observation:observed.report().clone(),
        capacity_comparison:comparison,
        credit_placement_basis:"conditional: accepted output copies must occupy their selected upscale-child filesystem; original remaining owner does not certify each accepted output device. Current role roots are observed, not a reservation.".into(),
        accepted_output_filesystem_identity_observed:false,arbitrary_repeated_failure_lifetime_bounded:false,
        processing_authorized:false,output_reuse_authorized:false,cleanup_authority:false,native_qualified:false})
}
#[derive(Debug,Serialize)]
#[serde(untagged)]
pub enum SelectedReport{Ncnn(Report),Cpu(CpuReport)}
impl SelectedReport{
    pub fn summary(&self)->(u64,u64,u64){match self{
        Self::Ncnn(v)=>(v.remaining.verified.verified_accepted_pngs,v.upscale_remaining_additional_allowance_bytes,v.future_assembly_allowance_bytes),
        Self::Cpu(v)=>(v.remaining.verified.verified_accepted_pngs,v.upscale_remaining_additional_allowance_bytes,v.future_assembly_allowance_bytes),
    }}
}
pub fn observe_selected(request:&Request,token:&CancellationToken)->Result<SelectedReport>{
    request.validate()?;check(token)?;
    let prepared=documents::load_current(&request.preparation,token)?;
    if crate::managed_experience::cpu::selected(&prepared.effective).is_some(){
        observe_cpu(request,token).map(SelectedReport::Cpu)
    }else{observe(request,token).map(SelectedReport::Ncnn)}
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
