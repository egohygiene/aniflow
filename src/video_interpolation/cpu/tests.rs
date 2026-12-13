//! Authored synthetic CPU/RIFE controls; no native inference or acceptance claimed.
use super::*;
fn fixture()->(tempfile::TempDir,RifeConfiguration,crate::cpu_upscale::SpatialIndex){
    let(root,request)=super::super::provider::runtime_fixture();
    let original=super::super::provider::read_index(&request.frame_index).unwrap().0;
    let mut frames=original.frames.clone();for frame in &mut frames{frame.sha256="e".repeat(64);}
    let index=crate::cpu_upscale::SpatialIndex{schema:crate::cpu_upscale::OUTPUT_INDEX.into(),
        output_width:original.width*2,output_height:original.height*2,output_profile:original.frame_profile.clone(),
        source_index:original,model:crate::cpu_upscale::Model::RealesrganX2plus,frames};
    (root,request.configuration,index)
}
fn output(cfg:&RifeConfiguration,index:&crate::cpu_upscale::SpatialIndex)->RifeOutputIndex{
    let plan=plan(cfg,index).unwrap();let mut frames=super::super::provider::output_frame_template(&plan).unwrap();
    for frame in &mut frames{frame.sha256=if frame.origin==RifeFrameOrigin::InterpolatedMidpoint{"f".repeat(64)}
        else{index.frames[frame.source_left_ordinal as usize].sha256.clone()};}
    RifeOutputIndex{schema:OUTPUT_SCHEMA.into(),plan,frames}
}
#[test]fn cpu_rife_preserves_original_clock_and_pins_real_spatial_geometry(){
    let(_root,cfg,index)=fixture();let before=index.clone();
    let result=plan(&cfg,&index).unwrap();let original=super::super::plan(&cfg,&index.source_index).unwrap();
    assert_eq!(result.source_sha256,original.source_sha256);assert_eq!(result.duration,original.duration);
    assert_eq!(result.output_frame_rate,original.output_frame_rate);
    assert_eq!(result.frame_index_sha256,canonical_sha256(&index).unwrap());assert_eq!(index,before);
    assert_ne!(result.frame_index_sha256,original.frame_index_sha256);
    assert!(!result.native_qualified);
}
#[test]fn cpu_held_frames_cannot_be_original_pngs_or_relabelled_ncnn_outputs(){
    let(_root,cfg,index)=fixture();let mut result=output(&cfg,&index);
    validate_output(&result,&cfg,&index).unwrap();
    result.frames[0].sha256=index.source_index.frames[0].sha256.clone();
    assert!(validate_output(&result,&cfg,&index).is_err());
    let mut result=output(&cfg,&index);result.schema=super::super::spatial::OUTPUT_SCHEMA.into();
    assert!(validate_output(&result,&cfg,&index).is_err());
    let mut bad=index.clone();bad.output_width+=1;assert!(plan(&cfg,&bad).is_err());
}
#[test]fn cpu_wrapper_names_its_own_provider_and_never_ncnn_input_type(){
    let(_root,cfg,_index)=fixture();
    let wrapper=Wrapper{schema:"aniflow.cpu-rife-configuration/v1".into(),configuration:cfg,
        spatial:SpatialBinding{run_directory:"/synthetic/cpu".into(),manifest_sha256:"a".repeat(64),index_sha256:"b".repeat(64)}};
    let value=serde_json::to_value(wrapper.manifest().unwrap()).unwrap();
    assert_eq!(value["provider"]["id"],PROVIDER_ID);
    assert_eq!(value["capabilities"][0]["inputs"][1]["artifact_type"],crate::cpu_upscale::INDEX_TYPE);
    assert_eq!(value["capabilities"][0]["outputs"][1]["artifact_type"],OUTPUT_TYPE);
}
#[test]fn loose_cpu_index_cannot_supply_native_authority_and_observation_does_not_write(){
    let root=tempfile::tempdir().unwrap();let path=root.path().canonicalize().unwrap();
    std::fs::write(path.join("index.json"),b"{}").unwrap();let before=std::fs::read(path.join("index.json")).unwrap();
    assert!(observe_cpu(&path).is_err());assert_eq!(std::fs::read_dir(&path).unwrap().count(),1);
    assert_eq!(std::fs::read(path.join("index.json")).unwrap(),before);
}

#[test]fn cpu_assembly_carrier_retains_both_geometries_and_refuses_version_or_authority_substitution(){
    let(_root,cfg,index)=fixture();let result=output(&cfg,&index);
    let carrier=crate::video_assembly::rife::RifeAssemblyIndex{
        schema:crate::video_assembly::rife::RIFE_ASSEMBLY_INDEX_SCHEMA_V3.into(),accepted_run:"/synthetic/rife".into(),
        accepted_manifest_sha256:"a".repeat(64),source_index_sha256:"b".repeat(64),configuration:cfg,
        source_index:index.source_index.clone(),output_index:result,spatial_input:None,recovered_input:None,
        cpu_input:Some(CpuInput{binding:SpatialBinding{run_directory:"/synthetic/cpu".into(),
            manifest_sha256:"c".repeat(64),index_sha256:"b".repeat(64)},index:index.clone()})};
    carrier.clock().unwrap().validate_source(&index.source_index.temporal_inspection).unwrap();
    assert_eq!(carrier.dimensions(),(index.output_width,index.output_height));
    assert_eq!(carrier.source_index.width,index.source_index.width);
    assert!(carrier.validate_binding().is_err());
    let mut changed=carrier;changed.schema=crate::video_assembly::rife::RIFE_ASSEMBLY_INDEX_SCHEMA_V1.into();
    assert!(changed.clock().is_err());
}
