//! All selected cache roots share the existing installer/descriptor-bound capacity owners.
use super::*;
use crate::toolchain::managed::ManagedStore;
use super::super::cache as spatial_cache;
#[derive(Debug,Clone,Serialize)]
pub struct CacheRole{pub role:String,pub review:spatial_cache::Review}
#[derive(Debug,Clone,Serialize)]
pub struct CacheSet{
    pub schema:String,pub caches:Vec<CacheRole>,pub selections_reobserved:bool,
    pub existing_occupancy_subtracted:bool,pub allocated_blocks_measured:bool,
    pub acquisition_performed:bool,pub cleanup_authority:bool,pub reservation:bool,
}
fn selected(settings:&ManagedMusicVideoConfiguration,catalog:&ManagedCatalog,token:&CancellationToken,bypass:bool)->Result<CacheSet>{
    let spatial=spatial_cache::selection(settings,catalog,token,bypass)?;
    let rife=settings.interpolation.as_ref().ok_or_else(||fail("selected temporal cache requires RIFE"))?;
    let planned=dependency(rife,catalog,token)?.plan;
    let tool=planned.tools.first().filter(|_|planned.tools.len()==1).ok_or_else(||fail("selected RIFE package missing"))?;
    let package=if tool.acquisition.is_some(){
        Some(ManagedStore::new(&planned.cache_directory)?.storage_allowance(catalog,&tool.package_id,planned.offline||planned.no_download)?)
    }else{None};
    let temporal=spatial_cache::Review{schema:"aniflow.managed-cache-demand/v1".into(),cache_selected:package.is_some(),
        cache_directory:planned.cache_directory,package,settings_permit_transport:!planned.offline&&!planned.no_download,
        preparation_approval_required:true,same_filesystem_install_observed:None,acquisition_performed:false,cleanup_authority:false,reservation:false};
    check(token)?;
    Ok(CacheSet{schema:"aniflow.managed-temporal-cache-demand/v1".into(),
        caches:vec![CacheRole{role:"spatial".into(),review:spatial},CacheRole{role:"temporal".into(),review:temporal}],
        selections_reobserved:false,existing_occupancy_subtracted:false,allocated_blocks_measured:false,
        acquisition_performed:false,cleanup_authority:false,reservation:false})
}
pub fn observe(request:&Request,catalog:&ManagedCatalog,token:&CancellationToken)->Result<Report>{
    let mut report=super::observe(request,catalog,token)?;
    if request.configuration.upscale_target.is_some()&&report.spatial.inspection.storage.selected.target_geometry.is_none(){
        report.findings.push(note("temporal_cache_target_pending",advice::Severity::Warning,
            "Source target geometry remains pending; spatial cache need cannot be selected.".into()));
        return Ok(report);
    }
    let bypass=report.spatial.inspection.storage.selected.target_geometry.as_ref().is_some_and(|d|d.output_scale.is_none());
    let mut selected=selected(&request.configuration,catalog,token,bypass)?;
    let before=canonical_sha256(&selected)?;
    let Some(workspace)=report.temporal.workspace_declared_allowance_bytes else{
        report.managed_caches=Some(selected);return Ok(report);};
    let temporary=std::env::temp_dir().canonicalize().map_err(|_|fail("validator temporary filesystem unavailable"))?;
    let minimum=request.configuration.minimum_free_bytes;
    let mut locations=vec![
        filesystem::Placement{role:"recipe_workspace".into(),directory:super::super::super::resolve::absolute(request.output_directory.clone())?},
        filesystem::Placement{role:"native_validator_tmp".into(),directory:temporary}];
    let mut demands=vec![
        filesystem::Demand{role:"recipe_workspace".into(),additional_bytes:workspace,minimum_free_bytes:minimum},
        filesystem::Demand{role:"native_validator_tmp".into(),additional_bytes:report.spatial.native_policy.validator_temporary_allowance_bytes,
            minimum_free_bytes:minimum}];
    for role in &selected.caches{
        let prefix=format!("{}_cache",role.role);
        let(paths,costs)=spatial_cache::placements_named(&role.review,minimum,&prefix);locations.extend(paths);demands.extend(costs);
    }
    let observed=filesystem::observe_extended(&locations,token)?;
    let comparison=observed.compare(&demands)?;
    let mut complete=true;
    for role in &mut selected.caches{
        let(present,findings)=spatial_cache::assess_observed(&mut role.review,observed.report(),&format!("{}_cache",role.role));
        complete&=present;report.findings.extend(findings);
    }
    if canonical_sha256(&self::selected(&request.configuration,catalog,token,bypass)?)?!=before{
        return Err(fail("selected spatial/temporal cache demand changed during observation"));
    }
    selected.selections_reobserved=true;
    report.capacity_observation=Some(observed.report().clone());report.capacity_comparison=Some(comparison);
    report.managed_cache_composition_complete=complete;report.managed_caches=Some(selected);check(token)?;Ok(report)
}
#[cfg(test)]mod controls{
    use super::*;
    #[test]fn same_installer_owner_projects_separate_cache_roles_without_subtracting_occupancy(){
        let package=crate::toolchain::managed::ManagedStorageAllowance{schema:"aniflow.managed-install-storage-allowance/v1".into(),
            package_id:"synthetic".into(),package_sha256:"a".repeat(64),state:crate::toolchain::managed::ManagedPlanState::Cached,
            network_bytes:0,installed_declared_bytes:100,additional_archive_bytes:0,additional_staging_bytes:200,
            additional_version_bytes:0,additional_root_metadata_bytes:50,acquisition_blocked:false,
            requires_same_filesystem_rename:true,existing_occupancy_subtracted:false,allocated_blocks_measured:false};
        let review=spatial_cache::Review{schema:"aniflow.managed-cache-demand/v1".into(),cache_selected:true,
            cache_directory:"/missing-selected-cache".into(),package:Some(package),settings_permit_transport:false,
            preparation_approval_required:true,same_filesystem_install_observed:None,acquisition_performed:false,
            cleanup_authority:false,reservation:false};
        let(a,cost_a)=spatial_cache::placements_named(&review,42,"spatial_cache");
        let(b,cost_b)=spatial_cache::placements_named(&review,42,"temporal_cache");
        assert_eq!(a.len()+b.len(),8);assert!(a.iter().all(|p|p.role.starts_with("spatial_cache_")));
        assert!(b.iter().all(|p|p.role.starts_with("temporal_cache_")));
        assert_eq!(cost_a.iter().chain(&cost_b).map(|d|d.additional_bytes).sum::<u64>(),500);
        assert!(cost_a.iter().chain(&cost_b).all(|d|d.minimum_free_bytes==42));
    }
}
