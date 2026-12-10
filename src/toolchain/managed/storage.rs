//! Read-only logical install demand owned beside the actual rename-based store.
use super::*;
use serde::Serialize;
#[derive(Debug,Clone,Serialize)]
pub struct ManagedStorageAllowance {
    pub schema:String,pub package_id:String,pub package_sha256:String,
    pub state:ManagedPlanState,pub network_bytes:u64,pub installed_declared_bytes:u64,
    pub additional_archive_bytes:u64,pub additional_staging_bytes:u64,
    pub additional_version_bytes:u64,pub additional_root_metadata_bytes:u64,
    pub acquisition_blocked:bool,pub requires_same_filesystem_rename:bool,
    pub existing_occupancy_subtracted:bool,pub allocated_blocks_measured:bool,
}
impl ManagedStore {
    /// No directory creation, acquisition, repair, cleanup or reservation. Cached
    /// archives and installed bytes already affect the filesystem's free sample.
    pub fn storage_allowance(&self,catalog:&ManagedCatalog,id:&str,offline:bool)->crate::Result<ManagedStorageAllowance>{
        let selected=self.plan(catalog,id,offline)?;
        let ready=matches!(&selected.state,ManagedPlanState::Ready);
        let add=|a:u64,b:u64|a.checked_add(b).ok_or_else(||dependency("managed install allowance overflow"));
        // install_locked extracts one package closure in staging, writes its
        // bounded receipt and renames it into versions. It never copies that
        // complete tree a second time. Archive.partial is renamed into archives.
        let receipt=8_388_608;
        let staging=if ready{0}else{add(selected.installed_bytes,receipt)?};
        let root_metadata=if ready{0}else{16_777_216+32_768};
        let blocked=matches!(&selected.state,ManagedPlanState::Corrupt)
            ||(offline&&selected.network_bytes>0);
        Ok(ManagedStorageAllowance {
            schema:"aniflow.managed-install-storage-allowance/v1".into(),
            package_id:selected.package_id,package_sha256:selected.package_sha256,
            state:selected.state,network_bytes:selected.network_bytes,
            installed_declared_bytes:selected.installed_bytes,
            additional_archive_bytes:if ready{0}else{selected.network_bytes},
            additional_staging_bytes:staging,additional_version_bytes:0,
            additional_root_metadata_bytes:root_metadata,acquisition_blocked:blocked,
            requires_same_filesystem_rename:!ready,
            existing_occupancy_subtracted:false,allocated_blocks_measured:false,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn absent_store_review_never_creates_or_adopts_it(){
        let root=tempfile::tempdir().unwrap();
        let cache=root.path().canonicalize().unwrap().join("absent-cache");
        let catalog=bundled_catalog().unwrap();
        let Some(package)=catalog.packages.first() else{panic!("synthetic review needs one declared package")};
        let selected=ManagedStore::new(&cache).unwrap().storage_allowance(&catalog,&package.id,true).unwrap();
        assert!(!cache.exists());assert!(selected.acquisition_blocked);
        assert_eq!(selected.additional_version_bytes,0);
        assert_eq!(selected.additional_archive_bytes,selected.network_bytes);
        assert_eq!(selected.additional_staging_bytes,selected.installed_declared_bytes+8_388_608);
        assert!(!selected.existing_occupancy_subtracted);
    }
}
