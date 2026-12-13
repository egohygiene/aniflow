//! Authored contract/refusal controls; execution is deferred to the final sweep.
use super::*;
use serde_json::json;
fn settings()->Configuration {
    serde_json::from_value(json!({
        "schema":CONFIGURATION,"import":{"schema":"aniflow.frame-import-configuration/v1",
            "ffmpeg":{"executable":"/tools/ffmpeg","version":"8.0.1","sha256":"a".repeat(64)}},
        "python":{"executable":"/runtime/bin/python3","version":"3.11.11","sha256":"b".repeat(64)},
        "runtime":{"root":"/runtime","sha256":"c".repeat(64),"byte_count":100,"file_count":2,
            "site_packages":"lib/python3.11/site-packages"},
        "model":"realesrgan_x2plus","weights":"/models/official.pth","weights_sha256":"d".repeat(64),
        "tile_size":64,"frames_per_chunk":2,"maximum_output_pixels":1000000,
        "maximum_output_frame_bytes":1048576,"maximum_working_bytes":68719476736_u64,
        "minimum_free_bytes":67108864,"chunk_timeout_milliseconds":60000,"maximum_capture_bytes":1048576
    })).unwrap()
}
fn operation()->Operation {
    Operation{schema:OPERATION.into(),settings:settings(),
        source:Source{source_sha256:"e".repeat(64),source_bytes:4,index_sha256:"f".repeat(64),
            index_bytes:1024,width:32,height:16,frame_count:3},
        work:Work::Chunk{ordinal:1,frames:vec![crate::video_interpolation::RifeFrame{
            ordinal:2,filename:"000002.png".into(),sha256:"1".repeat(64)}]}}
}
#[test] fn selected_model_alone_fixes_scale_and_model_changes_invalidate_configuration() {
    let mut c=settings();assert_eq!(c.dimensions(32,16).unwrap(),(64,32));
    let a=crate::provider::canonical_sha256(&Operation{settings:c.clone(),..operation()}).unwrap();
    c.model=Model::RealesrganX4plusAnime6b;
    assert_eq!(c.dimensions(32,16).unwrap(),(128,64));
    assert_ne!(a,crate::provider::canonical_sha256(&Operation{settings:c,..operation()}).unwrap());
}
#[test] fn wrong_partition_duplicate_name_unknown_runtime_and_gpu_switch_are_refused() {
    let mut op=operation();op.validate().unwrap();
    if let Work::Chunk{frames,..}=&mut op.work {frames[0].ordinal=1;}
    assert!(op.validate().is_err());
    let mut v=serde_json::to_value(settings()).unwrap();v["gpu"]=json!(true);
    assert!(serde_json::from_value::<Configuration>(v).is_err());
    for (field,value) in [("tile_size",json!(0)),("frames_per_chunk",json!(1)),("maximum_output_pixels",json!(1))] {
        let mut v=serde_json::to_value(settings()).unwrap();v[field]=value;
        let c:Configuration=serde_json::from_value(v).unwrap();
        assert!(c.dimensions(32,16).is_err());
    }
    let mut c=settings();c.python.executable="/different-prefix/bin/python3".into();
    assert!(c.validate().is_err());
    let mut c=settings();c.runtime.site_packages="../outside/site-packages".into();
    assert!(c.validate().is_err());
}
#[test] fn native_topology_uses_original_clock_and_has_no_automatic_fallback_choice() {
    let op=operation();let manifest=op.manifest().unwrap();
    let value=serde_json::to_value(manifest).unwrap();
    assert_eq!(value["capabilities"][0]["requirements"]["compute"]["gpu"],"forbidden");
    assert_eq!(value["capabilities"][0]["requirements"]["compute"]["network"],"forbidden");
    let values=op.configuration().unwrap();
    let mut changed=op.clone();changed.settings.runtime.sha256="2".repeat(64);
    assert_ne!(values.effective_configuration_sha256,changed.configuration().unwrap().effective_configuration_sha256);
    changed=op.clone();changed.settings.weights_sha256="3".repeat(64);
    assert_ne!(values.effective_configuration_sha256,changed.configuration().unwrap().effective_configuration_sha256);
}
#[test] fn cancelled_prefix_inspection_refuses_before_any_native_process() {
    let token=CancellationToken::default();token.cancel();
    let c=settings();
    assert!(components(&c,&token).is_err());
}
#[test] fn source_clock_mapping_cannot_drop_reorder_or_change_profile() {
    use crate::temporal::{self,StreamSelection};
    use crate::video_interpolation::{RifeFrame,RifeFrameIndex,RIFE_FRAME_INDEX_SCHEMA_V1};
    let temporal=temporal::from_probe_documents(&"e".repeat(64),4,&StreamSelection::default(),
        &json!({"streams":[{"index":0,"codec_type":"video","codec_name":"h264","time_base":"1/24",
            "start_pts":0,"duration_ts":3,"r_frame_rate":"24/1","avg_frame_rate":"24/1",
            "width":1,"height":1,"pix_fmt":"yuv420p","disposition":{"attached_pic":0}}]}),
        &[(0,json!({"frames":(0..3).map(|i|json!({"stream_index":0,"pts":i,"pkt_dts":i,"pkt_duration":1,"key_frame":if i==0 {1}else{0}})).collect::<Vec<_>>()}),
            json!({"packets":(0..3).map(|i|json!({"stream_index":0,"pts":i,"dts":i,"duration":1})).collect::<Vec<_>>()}))]).unwrap();
    let frames:Vec<_>=(0..3).map(|i|RifeFrame{ordinal:i,filename:format!("{i:06}.png"),sha256:"4".repeat(64)}).collect();
    let index=RifeFrameIndex{schema:RIFE_FRAME_INDEX_SCHEMA_V1.into(),temporal_inspection:temporal,width:1,height:1,
        frame_profile:"rgb8_sdr_bt709_square_unrotated".into(),frames:frames.clone(),cut_before_ordinals:vec![2]};
    let spatial=SpatialIndex{schema:OUTPUT_INDEX.into(),source_index:index.clone(),model:Model::RealesrganX2plus,
        output_width:2,output_height:2,output_profile:index.frame_profile.clone(),frames};
    spatial.validate().unwrap();
    assert_eq!(spatial.source_index,index);
    let mut bad=spatial.clone();bad.frames.swap(0,1);assert!(bad.validate().is_err());
    let mut bad=spatial.clone();bad.frames.pop();assert!(bad.validate().is_err());
    let mut bad=spatial.clone();bad.output_width=4;assert!(bad.validate().is_err());
    let mut bad=spatial;bad.output_profile="rgba".into();assert!(bad.validate().is_err());
}

#[test]fn cpu_target_obeys_native_scale_and_never_changes_model_or_creates_runtime_files(){
    use crate::upscale_target::{UpscaleTargetPolicy,UpscaleTargetMode,UpscaleTargetStatus,UPSCALE_TARGET_POLICY_SCHEMA_V1};
    let c=settings();let before=crate::provider::canonical_sha256(&c).unwrap();
    let p=UpscaleTargetPolicy{schema:UPSCALE_TARGET_POLICY_SCHEMA_V1.into(),width:64,height:32,
        mode:UpscaleTargetMode::Exact,force_reprocess:false};
    assert_eq!(target::geometry(&c,32,16,&p).unwrap().output_scale,Some(2));
    assert_eq!(target::geometry(&c,64,32,&p).unwrap().status,UpscaleTargetStatus::AlreadyTarget);
    assert_eq!(target::geometry(&c,128,64,&p).unwrap().status,UpscaleTargetStatus::AboveTarget);
    let mut forced=p.clone();forced.force_reprocess=true;assert!(target::geometry(&c,64,32,&forced).is_err());
    let mut wrong=p.clone();wrong.width=96;wrong.height=48;assert!(target::geometry(&c,32,16,&wrong).is_err());
    let mut four=c.clone();four.model=Model::RealesrganX4plusAnime6b;
    assert!(target::geometry(&four,32,16,&p).is_err());
    let mut minimum=p.clone();minimum.mode=UpscaleTargetMode::Minimum;
    assert!(target::geometry(&four,32,16,&minimum).is_err());
    let mut aspect=p;aspect.height=31;assert!(target::geometry(&c,32,16,&aspect).is_err());
    assert_eq!(crate::provider::canonical_sha256(&c).unwrap(),before);
    // All selected executable/model paths are absent; this arithmetic performs no lookup.
}

#[test]fn cancelled_cpu_remaining_observation_creates_no_workspace_and_reads_no_missing_runtime(){
    let directory=tempfile::tempdir().unwrap();let root=directory.path().canonicalize().unwrap();
    let request=Request{schema:REQUEST.into(),source_video:root.join("absent.mp4"),frames_directory:root.join("absent-frames"),
        frame_index:root.join("absent-index.json"),settings:settings(),provider_executable:root.join("absent-provider")};
    let token=CancellationToken::default();token.cancel();
    assert!(remaining::observe(root.join("absent-run"),&request,remaining::Limits::default(),&token).is_err());
    assert_eq!(std::fs::read_dir(&root).unwrap().count(),0);
}

#[test]fn cancelled_cpu_resources_do_not_open_missing_source_prefix_or_output(){
    let directory=tempfile::tempdir().unwrap();let root=directory.path().canonicalize().unwrap();
    let request=Request{schema:REQUEST.into(),source_video:root.join("absent.mp4"),frames_directory:root.join("absent-frames"),
        frame_index:root.join("absent-index.json"),settings:settings(),provider_executable:root.join("absent-provider")};
    let token=CancellationToken::default();token.cancel();
    assert!(resources::observe(&request,&root.join("absent-output"),&token).is_err());
    assert_eq!(std::fs::read_dir(&root).unwrap().count(),0);
}
