//! Synthetic managed-store lifecycle controls; version-only Unix shims, no media/model/network.
#![cfg(unix)]
use super::*;
use crate::toolchain::managed::*;
use sha2::{Digest,Sha256};
use std::collections::BTreeMap;
fn sha(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
struct Downloads {files:BTreeMap<String,Vec<u8>>}
impl ManagedDownloader for Downloads {
    fn download(&self,artifact:&ManagedArtifact,destination:&Path,_:&ManagedControl)->Result<()> {
        std::fs::write(destination,&self.files[&artifact.id])
            .map_err(|_|invalid("synthetic transport write failed"))
    }
}
fn fixture()->(tempfile::TempDir,Prepared,ManagedCatalog,Downloads) {
    let (temporary,mut request)=super::super::tests::fixture();
    let mut files=BTreeMap::new();let mut artifacts=Vec::new();
    for (id,path,role,bytes) in [("exe","upscayl-bin",ManagedFileRole::Executable,b"synthetic executable".as_slice()),
        ("param","models/anime.param",ManagedFileRole::ModelParameter,b"synthetic model".as_slice()),
        ("weights","models/anime.bin",ManagedFileRole::ModelWeights,b"synthetic weights".as_slice()),
        ("license","LICENSE",ManagedFileRole::License,b"synthetic MIT license".as_slice())] {
        files.insert(id.into(),bytes.to_vec());
        artifacts.push(ManagedArtifact {id:id.into(),url:format!("https://github.com/example/releases/{id}"),
            sha256:sha(bytes),length:bytes.len() as u64,format:ManagedArtifactFormat::Raw,
            files:vec![ManagedFile {member:String::new(),path:path.into(),sha256:sha(bytes),
                length:bytes.len() as u64,role,executable:role==ManagedFileRole::Executable}]});
    }
    let catalog=ManagedCatalog {schema:MANAGED_CATALOG_SCHEMA.into(),revision:"fixture-v1".into(),
        packages:vec![ManagedPackage {id:"retained-anime-fixture".into(),provider:ManagedProvider::Upscayl,
            version:"1.0.0".into(),platform:ManagedPlatform::current(),backend:"vulkan".into(),cpu_profile:None,
            source_revision:"synthetic-source-only".into(),model_id:"realesr-animevideov3".into(),
            model_scale:4,executable:"upscayl-bin".into(),artifacts,
            licenses:vec![ManagedLicense {spdx:"MIT".into(),path:"LICENSE".into(),source_url:"https://github.com/example/source/LICENSE".into()}],
            notes:vec!["Synthetic fixture; no native/model qualification".into()]}]};
    request.configuration.tools.offline=false;request.configuration.tools.no_download=false;
    request.configuration.tools.upscayl=ManagedToolOptions {model:Some("realesr-animevideov3".into()),..ManagedToolOptions::default()};
    request.allow_download=true;let downloads=Downloads {files};
    let prepared=super::super::prepare(&request,&catalog,&downloads,&ManagedControl::default()).unwrap();
    (temporary,prepared,catalog,downloads)
}
#[test]
fn managed_current_report_requires_existing_exact_configuration_retention() {
    let (_root,prepared,_catalog,_downloads)=fixture();let result=observe(&prepared,&CancellationToken::default()).unwrap();
    assert_eq!(result.dependencies.len(),1);assert!(result.dependencies[0].current_retention_observed);
    assert_eq!(result.dependencies[0].ownership,"managed_retained_configuration");
    assert!(!result.acquisition_performed&&!result.cleanup_authority&&!result.native_qualified);
}
#[test]
fn explicit_reference_release_invalidates_the_prepared_packet_without_repair() {
    let (_root,prepared,_catalog,_downloads)=fixture();
    let store=ManagedStore::new(prepared.effective.tools.cache_directory.clone().unwrap()).unwrap();
    store.release_retention(prepared.upscayl.as_ref().unwrap().package_id.as_ref().unwrap(),&prepared.retention_references[0]).unwrap();
    assert!(prepared.recheck(&CancellationToken::default()).is_err());
}
#[test]
fn owned_license_or_other_package_member_corruption_is_not_ignored() {
    let (_root,prepared,_catalog,_downloads)=fixture();
    let store=ManagedStore::new(prepared.effective.tools.cache_directory.clone().unwrap()).unwrap();
    std::fs::write(store.package_root(prepared.upscayl.as_ref().unwrap().package_id.as_ref().unwrap()).unwrap().join("LICENSE"),b"changed license").unwrap();
    assert!(observe(&prepared,&CancellationToken::default()).is_err());
}
#[test]
fn newer_active_package_does_not_reselect_the_old_frozen_configuration() {
    let (_root,prepared,mut catalog,downloads)=fixture();
    let store=ManagedStore::new(prepared.effective.tools.cache_directory.clone().unwrap()).unwrap();
    let mut newer=catalog.packages[0].clone();newer.id="retained-anime-fixture-new".into();
    catalog.packages.push(newer);catalog.revision="fixture-v2".into();
    store.acquire(&catalog,"retained-anime-fixture-new",&downloads,&ManagedControl::default()).unwrap();
    store.activate(&catalog,"retained-anime-fixture-new").unwrap();
    let report=observe(&prepared,&CancellationToken::default()).unwrap();
    assert_eq!(report.dependencies[0].identity.as_ref().unwrap().package_id,"retained-anime-fixture");
}
#[test]
fn manual_dependencies_remain_external_and_receive_no_managed_cleanup_claim() {
    let (_root,prepared)=super::super::tests::prepared();
    let report=observe(&prepared,&CancellationToken::default()).unwrap();
    assert_eq!(report.dependencies[0].ownership,"manual_external");
    assert!(!report.dependencies[0].current_retention_observed);
    assert!(report.dependencies[0].identity.is_none()&&report.dependencies[0].retention_reference.is_none());
}
