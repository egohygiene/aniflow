//! Synthetic layout/ZIP/protocol controls; no real runtime/model or install qualification.
use super::*;
#[cfg(unix)]
fn fixture()->(tempfile::TempDir,Request){
    use std::os::unix::fs::PermissionsExt;
    let root=tempfile::tempdir().unwrap();let directory=root.path().canonicalize().unwrap();
    let layout=directory.join("layout");std::fs::create_dir_all(layout.join("python/bin")).unwrap();
    std::fs::create_dir_all(layout.join("python/lib/python3.11/site-packages/realesrgan")).unwrap();
    std::fs::create_dir_all(layout.join("models")).unwrap();
    std::fs::write(layout.join("python/bin/python3"),b"#!/bin/sh\n: > \"$0.launched\"\nexit 77\n").unwrap();
    std::fs::set_permissions(layout.join("python/bin/python3"),std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(layout.join("python/lib/python3.11/site-packages/realesrgan/__init__.py"),b"").unwrap();
    std::fs::write(layout.join("models/model.pth"),b"synthetic checkpoint; never loaded").unwrap();
    std::fs::write(layout.join("LICENSE"),b"Synthetic fixture notice; no redistribution approval").unwrap();
    let request=Request{schema:REQUEST_SCHEMA.into(),layout_root:layout,archive_file:directory.join("archive.zip"),
        metadata:Metadata{id:"synthetic-cpu".into(),version:"0.0.0-fixture".into(),
            platform:ManagedPlatform{os:"linux".into(),arch:"x86_64".into()},source_revision:"synthetic-only".into(),
            model_id:"realesrgan_x2plus".into(),model_scale:2,executable:"python/bin/python3".into(),weights:"models/model.pth".into(),
            cpu_profile:ManagedCpuLayout{prefix:"python".into(),site_packages:"lib/python3.11/site-packages".into(),
                python_version:"3.11.11".into(),minimum_macos_major:None},
            licenses:vec![ManagedLicense{spdx:"BSD-3-Clause".into(),path:"LICENSE".into(),
                source_url:"https://github.com/example/cpu/blob/fixture/LICENSE".into()}],notices:vec![],
            notes:vec!["Synthetic bytes, not an installed or qualified runtime".into()],
            artifact_id:"synthetic-zip".into(),artifact_url:"https://github.com/example/cpu/releases/download/fixture/cpu.zip".into(),
            archive_prefix:None,catalog_revision:"synthetic-fixture".into()},observation_limits:limits()};
    write_zip(&request,false);(root,request)
}
#[cfg(unix)]
fn write_zip(request:&Request,extra:bool){
    use std::io::Write;
    let mut zip=zip::ZipWriter::new(std::fs::File::create(&request.archive_file).unwrap());
    for name in ["LICENSE","models/model.pth","python/bin/python3","python/lib/python3.11/site-packages/realesrgan/__init__.py"]{
        let mode=if name=="python/bin/python3"{0o755}else{0o644};
        zip.start_file(name,zip::write::SimpleFileOptions::default().unix_permissions(mode)).unwrap();
        zip.write_all(&std::fs::read(request.layout_root.join(name)).unwrap()).unwrap();
    }
    if extra{zip.start_file("unselected.txt",zip::write::SimpleFileOptions::default()).unwrap();zip.write_all(b"extra").unwrap();}
    zip.finish().unwrap();
}
#[cfg(unix)]
#[test]fn exact_real_synthetic_zip_drafts_byte_pins_without_launch_install_or_qualification(){
    let(root,request)=fixture();let before=std::fs::read(&request.archive_file).unwrap();
    let report=observe(&request,&CancellationToken::default()).unwrap();
    assert!(report.archive_members_verified&&report.layout_files_stable_observed);
    assert!(!report.native_qualified&&!report.publisher_authenticated&&!report.license_coverage_approved
        &&!report.installation_performed&&!report.publication_performed&&!report.relocation_qualified);
    let catalog:ManagedCatalog=serde_json::from_str(&report.catalog_json).unwrap();catalog.validate().unwrap();
    let runtime=catalog.packages[0].files().find(|file|file.length==0).unwrap();
    assert_eq!(runtime.role,ManagedFileRole::Runtime);
    assert_eq!(before,std::fs::read(&request.archive_file).unwrap());
    assert!(!request.layout_root.join("python/bin/python3.launched").exists());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(),2);
    use sha2::{Digest,Sha256};
    assert_eq!(report.catalog_sha256,format!("{:x}",Sha256::digest(report.catalog_json.as_bytes())));
    let mut invalid=catalog.packages[0].clone();
    invalid.artifacts[0].files.iter_mut().find(|file|file.role==ManagedFileRole::Executable).unwrap().length=0;
    assert!(invalid.validate().is_err());
}
#[cfg(unix)]
#[test]fn extra_archive_members_symlink_layout_and_cancellation_refuse_without_any_output(){
    let(root,request)=fixture();write_zip(&request,true);
    assert!(observe(&request,&CancellationToken::default()).is_err());assert_eq!(std::fs::read_dir(root.path()).unwrap().count(),2);
    write_zip(&request,false);let token=CancellationToken::default();token.cancel();
    assert!(observe(&request,&token).is_err());
    std::os::unix::fs::symlink("model.pth",request.layout_root.join("models/alias.pth")).unwrap();
    assert!(observe(&request,&CancellationToken::default()).is_err());
    assert!(!request.layout_root.join("python/bin/python3.launched").exists());
}
#[cfg(unix)]
#[test]fn strict_request_and_resource_controls_cannot_be_replaced_by_sequence_aliases_or_zero_budget(){
    let(_root,request)=fixture();let original=serde_json::to_value(&request).unwrap();
    Request::from_json_slice(&serde_json::to_vec(&original).unwrap()).unwrap();
    let mut bad=original.clone();bad["metadata"]["cpu_profile"]=serde_json::json!(["python","lib/python3.11/site-packages","3.11.11",null]);
    assert!(Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    let mut bad=original;bad["observation_limits"]["maximum_read_bytes"]=serde_json::json!(0);
    assert!(Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
}

#[cfg(unix)]
#[test]
fn prepared_catalog_preserves_exact_digest_and_refuses_existing_or_overlapping_packet(){
    let(root,request)=fixture();
    let packet=root.path().canonicalize().unwrap().join("packet");
    let token=CancellationToken::default();
    let prepared=prepare(&request,&packet,&token).unwrap();
    let catalog=super::super::read_catalog(&prepared.catalog_file,&prepared.catalog_sha256,&token).unwrap();
    assert_eq!(catalog.packages[0].id,request.metadata.id);
    assert!(!prepared.installation_performed&&!prepared.native_qualified);
    assert!(packet.join("receipt.json").is_file());
    assert!(prepare(&request,&packet,&token).is_err());
    assert!(prepare(&request,&request.layout_root.join("packet"),&token).is_err());
    assert!(!request.layout_root.join("python/bin/python3.launched").exists());
}
#[cfg(unix)]
#[test]
fn local_cpu_install_uses_supplied_bytes_without_network_execution_or_activation(){
    let(root,mut request)=fixture();
    request.metadata.platform=ManagedPlatform::current();
    if request.metadata.platform.os=="macos"{request.metadata.cpu_profile.minimum_macos_major=Some(11);}
    let source_before=std::fs::read(&request.archive_file).unwrap();
    let package_store=ManagedStore::new(root.path().canonicalize().unwrap().join("cache")).unwrap();
    let control=ManagedControl {offline:true,..Default::default()};
    let installed=install_local(&request,&package_store,&control).unwrap();
    assert_eq!(installed.receipt.package.id,request.metadata.id);
    assert_eq!(std::fs::read(&request.archive_file).unwrap(),source_before);
    assert!(!request.layout_root.join("python/bin/python3.launched").exists());
    assert!(!installed.executable().with_extension("launched").exists());
    assert!(package_store.references().unwrap().active.is_empty());
    assert_eq!(install_local(&request,&package_store,&control).unwrap().receipt,installed.receipt);
}
#[cfg(unix)]
#[test]
fn corrupt_supplied_archive_or_overlapping_store_refuses_before_store_creation(){
    let(root,request)=fixture();
    let cache=root.path().canonicalize().unwrap().join("untouched-cache");
    let package_store=ManagedStore::new(&cache).unwrap();
    std::fs::write(&request.archive_file,b"not the declared ZIP").unwrap();
    assert!(install_local(&request,&package_store,&ManagedControl::default()).is_err());
    assert!(!cache.exists());
    let overlapping=ManagedStore::new(request.layout_root.join("cache")).unwrap();
    assert!(install_local(&request,&overlapping,&ManagedControl::default()).is_err());
}
