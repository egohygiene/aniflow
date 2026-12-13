//! Join store-owned fresh logical demand to the existing filesystem observer.
use super::*;
use crate::toolchain::managed::{ManagedStorageAllowance,ManagedStore};
use crate::upscayl_recovery::storage_preflight::filesystem;
#[derive(Debug,Clone,Serialize)]
pub struct Review {
    pub schema:String,pub cache_selected:bool,pub cache_directory:PathBuf,
    pub package:Option<ManagedStorageAllowance>,
    pub settings_permit_transport:bool,pub preparation_approval_required:bool,
    pub same_filesystem_install_observed:Option<bool>,
    pub acquisition_performed:bool,pub cleanup_authority:bool,pub reservation:bool,
}
pub(crate) fn selection(configuration:&ManagedMusicVideoConfiguration,catalog:&ManagedCatalog,
    token:&CancellationToken,bypass:bool)->Result<Review>{
    check(token)?;
    if bypass{return Ok(Review{schema:"aniflow.managed-cache-demand/v1".into(),cache_selected:false,
        cache_directory:match &configuration.tools.cache_directory{Some(path)=>super::super::resolve::absolute(path.clone())?,None=>super::super::default_cache_directory()?},
        package:None,settings_permit_transport:!configuration.tools.offline&&!configuration.tools.no_download,
        preparation_approval_required:true,same_filesystem_install_observed:None,acquisition_performed:false,cleanup_authority:false,reservation:false});}
    let cpu_catalog=crate::managed_experience::cpu::catalog(configuration,token)?;
    let catalog=cpu_catalog.as_ref().unwrap_or(catalog);
    let planned=super::spatial_dependencies(configuration,catalog,token)?;
    if planned.tools.len()!=1{return Err(configuration_error("cache review requires one plain spatial selection"));}
    let tool=&planned.tools[0];
    let package=if tool.acquisition.is_some(){
        Some(ManagedStore::new(&planned.cache_directory)?.storage_allowance(catalog,&tool.package_id,
            planned.offline||planned.no_download)?)
    }else{None};
    check(token)?;
    Ok(Review{schema:"aniflow.managed-cache-demand/v1".into(),cache_selected:package.is_some(),
        cache_directory:planned.cache_directory,package,
        settings_permit_transport:!planned.offline&&!planned.no_download,preparation_approval_required:true,
        same_filesystem_install_observed:None,acquisition_performed:false,cleanup_authority:false,reservation:false})
}
fn configuration_error(message:&str)->Error{Error::new(ErrorCategory::Configuration,message)}
pub(crate) fn placements(review:&Review,minimum:u64)->(Vec<filesystem::Placement>,Vec<filesystem::Demand>){
    placements_named(review,minimum,"managed_cache")
}
pub(super) fn placements_named(review:&Review,minimum:u64,prefix:&str)->(Vec<filesystem::Placement>,Vec<filesystem::Demand>){
    let Some(package)=&review.package else{return(vec![],vec![]);};
    let mut locations=vec![];let mut demands=vec![];
    for (role,suffix,bytes) in [
        ("root","",package.additional_root_metadata_bytes),
        ("archives","archives",package.additional_archive_bytes),
        ("staging","staging",package.additional_staging_bytes),
        ("versions","versions",package.additional_version_bytes),
    ] {
        locations.push(filesystem::Placement{role:format!("{prefix}_{role}"),directory:review.cache_directory.join(suffix)});
        demands.push(filesystem::Demand{role:format!("{prefix}_{role}"),additional_bytes:bytes,minimum_free_bytes:minimum});
    }
    (locations,demands)
}
pub(super) fn assess_observed(cache:&mut Review,observed:&filesystem::Report,prefix:&str)->(bool,Vec<advice::Finding>){
    let mut findings=vec![];
    let Some(package)=&cache.package else{return(true,findings);};
    let selected_prefix=format!("{prefix}_");
    let ids:Vec<_>=observed.placements.iter().filter(|p|p.role.starts_with(&selected_prefix))
        .map(|p|p.filesystem_id.as_deref()).collect();
    let complete=ids.len()==4&&ids.iter().all(Option::is_some);
    let same=complete&&ids.windows(2).all(|p|p[0]==p[1]);
    cache.same_filesystem_install_observed=complete.then_some(same);
    if package.acquisition_blocked{
        findings.push(advice::Finding{code:"managed_acquisition_blocked".into(),severity:advice::Severity::Blocker,
            message:"Selected package requires unavailable offline artifacts or explicit corrupt-store repair; space does not grant acquisition authority.".into(),
            next_action:"Preserve offline/no-download and originals; select verified/manual assets or separately approved acquisition/repair.".into()});
    }
    if package.requires_same_filesystem_rename&&complete&&!same{
        findings.push(advice::Finding{code:"managed_cross_filesystem_install".into(),severity:advice::Severity::Blocker,
            message:"Selected cache root/archive/staging/version paths span devices; the installer requires same-filesystem renames.".into(),
            next_action:"Select a compatible cache filesystem explicitly; do not adopt partial package trees.".into()});
    }
    (complete,findings)
}
/// Explicit source scan, cache selection and grouped current capacity snapshots.
/// Original observe() remains unchanged unless the caller opts into this join.
pub fn observe(request:&Request,catalog:&ManagedCatalog,token:&CancellationToken)->Result<native_policy::Report>{
    let mut report=native_policy::observe(request,catalog,token)?;
    if request.configuration.upscale_target.is_some()&&report.inspection.storage.selected.target_geometry.is_none(){
        report.diagnostics.push("Managed cache demand is unresolved until source target geometry is observed; no neural role was looked up.".into());
        return Ok(report);
    }
    let bypass=report.inspection.storage.selected.target_geometry.as_ref().is_some_and(|target|target.output_scale.is_none());
    let mut cache=selection(&request.configuration,catalog,token,bypass)?;
    let Some(workspace)=report.native_policy.workspace_declared_allowance_bytes else{
        report.diagnostics.push("Cache selection is recorded, but source/partition demand is unavailable; no combined capacity conclusion.".into());
        report.managed_cache=Some(cache);return Ok(report);
    };
    let temporary=std::env::temp_dir().canonicalize()
        .map_err(|_|configuration_error("native validator temporary filesystem unavailable"))?;
    let mut locations=vec![
        filesystem::Placement{role:"recipe_workspace".into(),directory:super::super::resolve::absolute(request.output_directory.clone())?},
        filesystem::Placement{role:"native_validator_tmp".into(),directory:temporary},
    ];
    let minimum=request.configuration.minimum_free_bytes;
    let mut demands=vec![
        filesystem::Demand{role:"recipe_workspace".into(),additional_bytes:workspace,minimum_free_bytes:minimum},
        filesystem::Demand{role:"native_validator_tmp".into(),additional_bytes:report.native_policy.validator_temporary_allowance_bytes,minimum_free_bytes:minimum},
    ];
    let (cache_locations,cache_demands)=placements(&cache,minimum);
    locations.extend(cache_locations);demands.extend(cache_demands);
    let observed=filesystem::observe(&locations,token)?;
    let comparison=observed.compare(&demands)?;
    let (complete,findings)=assess_observed(&mut cache,observed.report(),"managed_cache");
    report.native_policy.cache_capacity_compared=complete;report.native_policy.findings.extend(findings);
    report.capacity_observation=Some(observed.report().clone());
    report.capacity_comparison=Some(comparison);report.managed_cache=Some(cache);
    check(token)?;Ok(report)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn cache_roles_preserve_rename_and_occupied_space_semantics(){
        let package=ManagedStorageAllowance{schema:"aniflow.managed-install-storage-allowance/v1".into(),
            package_id:"synthetic".into(),package_sha256:"a".repeat(64),
            state:ManagedPlanState::Cached,network_bytes:0,installed_declared_bytes:100,
            additional_archive_bytes:0,additional_staging_bytes:200,additional_version_bytes:0,
            additional_root_metadata_bytes:50,acquisition_blocked:false,requires_same_filesystem_rename:true,
            existing_occupancy_subtracted:false,allocated_blocks_measured:false};
        let review=Review{schema:"aniflow.managed-cache-demand/v1".into(),cache_selected:true,
            cache_directory:PathBuf::from("/missing-cache"),package:Some(package),settings_permit_transport:false,
            preparation_approval_required:true,same_filesystem_install_observed:None,
            acquisition_performed:false,cleanup_authority:false,reservation:false};
        let (locations,demands)=placements(&review,42);
        assert_eq!(locations.len(),4);assert_eq!(demands.iter().map(|d|d.additional_bytes).sum::<u64>(),250);
        assert!(demands.iter().all(|d|d.minimum_free_bytes==42));
        assert!(locations.iter().all(|p|p.directory.starts_with("/missing-cache")));
    }
}
