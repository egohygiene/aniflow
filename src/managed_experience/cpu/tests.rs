//! Authored synthetic contract/effect controls; NOT RUN in this sprint.
use super::*;
use serde_json::json;
fn local_settings()->ManagedMusicVideoConfiguration {
    let mut cfg=ManagedMusicVideoConfiguration{output_scale:2,..Default::default()};
    cfg.spatial_backend=Some(Backend::CpuRealesrgan{tile_size:64,selection:Selection::Local{
        python:AudioToolPin{executable:"/runtime/bin/python3".into(),version:"3.11.11".into(),sha256:"a".repeat(64)},
        runtime:RuntimePin{root:"/runtime".into(),sha256:"b".repeat(64),byte_count:1,file_count:1,site_packages:"lib/python3.11/site-packages".into()},
        model:Model::RealesrganX2plus,weights:"/models/official.pth".into(),weights_sha256:"c".repeat(64)}});
    cfg
}
#[test]fn legacy_omission_and_explicit_backend_have_distinct_stable_meaning(){
    let legacy=ManagedMusicVideoConfiguration::default();
    assert!(serde_json::to_value(&legacy).unwrap().get("spatial_backend").is_none());
    assert!(selected(&legacy).is_none());
    let cfg=local_settings();cfg.validate().unwrap();assert_eq!(selected(&cfg).unwrap().0.model().scale(),2);
    assert_ne!(canonical_sha256(&legacy).unwrap(),canonical_sha256(&cfg).unwrap());
    let mixed=json!({"backend":"upscayl_vulkan","selection":{"source":"managed"}});
    assert!(serde_json::from_value::<Backend>(mixed).is_err());
}
#[test]fn cpu_rejects_conflicting_gpu_and_model_scale_settings_before_io(){
    let mutations:[fn(&mut ManagedMusicVideoConfiguration);5]=[
        |c:&mut ManagedMusicVideoConfiguration|c.output_scale=3,
        |c:&mut ManagedMusicVideoConfiguration|c.upscayl_gpu_id=1,
        |c:&mut ManagedMusicVideoConfiguration|c.upscayl_tile_size=64,
        |c:&mut ManagedMusicVideoConfiguration|c.tools.upscayl.model=Some("ncnn".into()),
        |c:&mut ManagedMusicVideoConfiguration|c.minimum_free_bytes=0,
    ];
    for mutate in mutations {
        let mut cfg=local_settings();mutate(&mut cfg);assert!(cfg.validate().is_err());
    }
    let mut raw=serde_json::to_value(local_settings()).unwrap();
    raw["spatial_backend"]["selection"]["model"]=json!({"realesrgan_x2plus":null});
    assert!(serde_json::from_value::<ManagedMusicVideoConfiguration>(raw).is_err());
}
#[cfg(unix)]
#[test]fn manual_cpu_and_optional_rife_preparation_do_not_launch_models_download_or_process_source(){
    for with_rife in [false,true]{
    use crate::toolchain::managed::{ManagedArtifact,ManagedControl};
    struct NoTransport;
    impl ManagedDownloader for NoTransport {
        fn download(&self,_:&ManagedArtifact,_:&Path,_:&ManagedControl)->Result<()> {panic!("manual CPU must not acquire anything")}
    }
    let (temporary,mut request)=super::super::preparation::tests::fixture();
    let root=temporary.path().canonicalize().unwrap();
    let prefix=root.join("python");std::fs::create_dir_all(prefix.join("bin")).unwrap();
    std::fs::create_dir_all(prefix.join("lib/python3.11/site-packages")).unwrap();
    let python=prefix.join("bin/python3");
    let marker=PathBuf::from(format!("{}.calls",python.display()));
    std::fs::write(&python,"#!/bin/sh\n: > \"$0.calls\"\nexit 77\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&python,std::fs::Permissions::from_mode(0o700)).unwrap();
    let weights=root.join("cpu.pth");std::fs::write(&weights,b"synthetic checkpoint; never loaded").unwrap();
    let runtime=crate::cpu_upscale::inspect_runtime(&prefix,"lib/python3.11/site-packages".into(),&CancellationToken::default()).unwrap();
    request.configuration.tools.upscayl=ManagedToolOptions::default();
    request.configuration.spatial_backend=Some(Backend::CpuRealesrgan{tile_size:64,selection:Selection::Local{
        python:AudioToolPin{executable:python.clone(),version:"3.11.11".into(),sha256:identity(&python,1048576).unwrap().0},
        runtime,model:Model::RealesrganX2plus,weights:weights.clone(),weights_sha256:identity(&weights,1048576).unwrap().0}});
    let rife_marker=root.join("rife.calls");
    if with_rife{
        let tool=root.join("rife");std::fs::write(&tool,"#!/bin/sh\n: > \"$0.calls\"\nexit 77\n").unwrap();
        std::fs::set_permissions(&tool,std::fs::Permissions::from_mode(0o700)).unwrap();
        let model=root.join("rife-v4.6");std::fs::create_dir(&model).unwrap();
        std::fs::write(model.join("flownet.param"),b"synthetic RIFE param; never loaded").unwrap();
        std::fs::write(model.join("flownet.bin"),b"synthetic RIFE weights; never loaded").unwrap();
        request.configuration.interpolation=Some(ManagedRifeConfiguration{
            schema:MANAGED_RIFE_SCHEMA.into(),host:crate::video_interpolation::RifeHost{
                operating_system:std::env::consts::OS.into(),architecture:std::env::consts::ARCH.into(),
                total_memory_mib:16384,available_memory_mib:8192},device_id:-1,preset:crate::video_interpolation::RifePreset::Auto,
            tools:ManagedOptions{offline:true,no_download:true,cache_directory:Some(root.join("rife-cache")),
                rife:ManagedToolOptions{executable:Some(tool),model_directory:Some(model),model:Some("rife-v4.6".into()),
                    version:Some("2022.10.29".into()),..Default::default()},..Default::default()}});
    }
    let dependencies=plan_source_dependencies(&managed::bundled_catalog().unwrap(),&request.configuration).unwrap();
    assert_eq!(dependencies.tools.len(),if with_rife{2}else{1});
    let source_before=std::fs::read(&request.source_video).unwrap();
    let prepared=super::super::preparation::prepare(&request,&managed::bundled_catalog().unwrap(),&NoTransport,&ManagedControl::default()).unwrap();
    assert!(prepared.cpu.is_some());assert!(prepared.upscayl.is_none());assert_eq!(prepared.rife.is_some(),with_rife);
    assert_eq!(prepared.native_configuration.recipe.interpolation_run.is_some(),with_rife);
    assert!(!prepared.media_processing_performed&&!prepared.native_qualified);
    assert!(matches!(&prepared.native_configuration.recipe.upscale,crate::music_video_recipe::MusicVideoUpscale::CpuRealesrgan{..}));
    assert!(!marker.exists()&&!rife_marker.exists());assert_eq!(source_before,std::fs::read(&request.source_video).unwrap());
    if let Some(settings)=&request.configuration.interpolation{
        let observed=observe_tool(&managed::bundled_catalog().unwrap(),&settings.tools,ManagedProvider::Rife,
            &CancellationToken::default()).unwrap();
        assert_eq!(observed.executable_sha256,prepared.rife.as_ref().unwrap().executable_sha256);
    }
    std::fs::write(weights,b"changed").unwrap();assert!(prepared.recheck(&CancellationToken::default()).is_err());
    assert!(!marker.exists()&&!rife_marker.exists());
    }
}

#[test]fn target_planning_does_not_read_cpu_prefix_or_catalog_and_factor_changes_refuse(){
    let mut cfg=local_settings();
    cfg.upscale_target=Some(crate::upscale_target::UpscaleTargetPolicy{
        schema:crate::upscale_target::UPSCALE_TARGET_POLICY_SCHEMA_V1.into(),width:64,height:32,
        mode:crate::upscale_target::UpscaleTargetMode::Exact,force_reprocess:false});
    cfg.validate().unwrap();
    let before=canonical_sha256(&cfg).unwrap();
    let planned=plan(&cfg,&CancellationToken::default()).unwrap();
    assert!(!planned.ready);assert!(planned.tools.iter().all(|t|t.acquisition.is_none()));
    assert!(planned.tools[0].notes.iter().any(|n|n.contains("no CPU runtime/catalog/checkpoint")));
    let matching=crate::upscale_target::decide_geometry(32,16,cfg.upscale_target.as_ref()).unwrap();
    require_target_scale(&cfg,&matching).unwrap();
    let wrong=crate::upscale_target::GeometryDecision{output_scale:Some(4),..matching};
    assert!(require_target_scale(&cfg,&wrong).is_err());
    assert_eq!(canonical_sha256(&cfg).unwrap(),before);
    cfg.spatial_backend=Some(Backend::CpuRealesrgan{tile_size:64,selection:Selection::Managed{
        catalog:"/absent/catalog.json".into(),catalog_sha256:"a".repeat(64),package_id:"absent-package".into(),
        package_sha256:"b".repeat(64),model:Model::RealesrganX2plus}});
    assert!(plan(&cfg,&CancellationToken::default()).is_ok());
}
