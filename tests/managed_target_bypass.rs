//! Synthetic protocol/identity controls only; no real media/model/native qualification.
#![cfg(unix)]
#[path="support/read_only_source_fixture.rs"]mod source_fixture;
use source_fixture::{Fixture,Mode};
use aniflow::managed_experience::{ManagedMusicVideoConfiguration,ManagedOptions,ManagedToolOptions,preparation,preflight};
use aniflow::toolchain::managed::{ManagedCatalog,ManagedArtifact,ManagedDownloader,ManagedControl,MANAGED_CATALOG_SCHEMA};
use aniflow::upscale_target::{UpscaleTargetPolicy,UpscaleTargetMode};
use aniflow::{CancellationToken,Result};
use std::path::Path;
struct NoTransport;
impl ManagedDownloader for NoTransport{
    fn download(&self,_:&ManagedArtifact,_:&Path,_:&ManagedControl)->Result<()>{panic!("target bypass must not acquire a neural artifact")}
}
fn selected(fixture:&Fixture)->preparation::Request{
    use std::os::unix::fs::PermissionsExt;
    let source=fixture.request(Mode::Valid);
    let parent=fixture.source.parent().unwrap();
    let ffmpeg=parent.join("ffmpeg");
    std::fs::write(&ffmpeg,b"#!/bin/sh\n[ \"$#\" -eq 1 ] && [ \"$1\" = -version ] || exit 19\nprintf '%s\\n' 'ffmpeg version 8.0.1'\n").unwrap();
    std::fs::set_permissions(&ffmpeg,std::fs::Permissions::from_mode(0o700)).unwrap();
    preparation::Request{schema:preparation::REQUEST_SCHEMA.into(),source_video:fixture.source.clone(),allow_download:true,
        configuration:ManagedMusicVideoConfiguration{ffmpeg:Some(ffmpeg),ffprobe:Some(source.ffprobe.executable),
            source_selection:source.selection,upscale_target:Some(UpscaleTargetPolicy{
                schema:"aniflow.upscale-target-policy/v1".into(),width:16,height:16,
                mode:UpscaleTargetMode::Exact,force_reprocess:false}),
            tools:ManagedOptions{cache_directory:Some(parent.join("must-stay-absent")),
                upscayl:ManagedToolOptions{executable:Some(parent.join("missing-upscayl")),
                    version:Some("2.15.0".into()),model:Some("realesr-animevideov3".into()),
                    model_param:Some(parent.join("missing.param")),model_weights:Some(parent.join("missing.bin")),
                    ..Default::default()},..Default::default()},..Default::default()}}
}
fn empty()->ManagedCatalog{ManagedCatalog{schema:MANAGED_CATALOG_SCHEMA.into(),revision:"synthetic-empty".into(),packages:vec![]}}
#[test]fn planning_defers_target_geometry_without_opening_missing_neural_files(){
    let fixture=Fixture::new();let request=selected(&fixture);let before=fixture.inventory();
    let plan=preparation::plan(&request,&empty(),&CancellationToken::default()).unwrap();
    assert!(!plan.dependencies.ready&&!plan.media_probe_performed);assert!(plan.dependencies.tools.is_empty());
    assert_eq!(fixture.inventory(),before);
}
#[test]fn observed_bypass_preserves_source_and_never_fabricates_neural_pins_or_cache(){
    let fixture=Fixture::new();let request=selected(&fixture);let before=fixture.inventory();
    let prepared=preparation::prepare(&request,&empty(),&NoTransport,&ManagedControl::default()).unwrap();
    assert!(prepared.upscayl.is_none()&&prepared.target_bypass.is_some()&&prepared.retention_references.is_empty());
    assert!(matches!(prepared.native_configuration.recipe.upscale,aniflow::music_video_recipe::MusicVideoUpscale::TargetBypass{..}));
    assert!(!request.configuration.tools.cache_directory.as_ref().unwrap().exists());
    prepared.recheck(&CancellationToken::default()).unwrap();assert_eq!(fixture.inventory(),before);
    let output=fixture.source.parent().unwrap().join("packet");
    let report=preparation::documents::materialize(&prepared,&output,&CancellationToken::default()).unwrap();
    assert!(preparation::documents::observe(&report.artifact,&CancellationToken::default()).unwrap().target_bypass.is_some());
    let mut fake=prepared.clone();fake.target_bypass=None;assert!(fake.validate().is_err());
    std::fs::write(&fixture.source,b"changed source").unwrap();assert!(prepared.recheck(&CancellationToken::default()).is_err());
}
#[test]fn bypass_resource_review_never_looks_up_unneeded_neural_assets(){
    let fixture=Fixture::new();let selected=selected(&fixture);
    let request=preflight::Request{source_video:selected.source_video,configuration:selected.configuration,
        output_directory:fixture.source.parent().unwrap().join("future-run"),scan:Default::default()};
    let before=fixture.inventory();
    let report=preflight::cache::observe(&request,&empty(),&CancellationToken::default()).unwrap();
    assert!(report.managed_cache.as_ref().is_some_and(|cache|!cache.cache_selected));
    assert!(!report.native_policy.stages.iter().any(|stage|stage.role=="upscale_recovery"));
    assert_eq!(fixture.inventory(),before);
}
#[test]fn force_or_fractional_target_never_uses_a_bypass_to_hide_missing_dependencies(){
    let fixture=Fixture::new();let mut request=selected(&fixture);
    request.configuration.upscale_target.as_mut().unwrap().force_reprocess=true;
    assert!(preparation::prepare(&request,&empty(),&NoTransport,&ManagedControl::default()).is_err());
    request.configuration.upscale_target.as_mut().unwrap().force_reprocess=false;
    request.configuration.upscale_target.as_mut().unwrap().width=24;
    request.configuration.upscale_target.as_mut().unwrap().height=24;
    assert!(preparation::prepare(&request,&empty(),&NoTransport,&ManagedControl::default()).is_err());
}
