//! Authored CPU recipe boundary controls; execution remains deferred.
use super::*;
use serde_json::json;
fn config()->MusicVideoConfiguration {
    let ffmpeg=json!({"executable":"/tools/ffmpeg","version":"8.0.1","sha256":"a".repeat(64)});
    let import=json!({"schema":"aniflow.frame-import-configuration/v1","ffmpeg":ffmpeg});
    let cpu=json!({"schema":"aniflow.cpu-upscale-configuration/v1","import":import,
        "python":{"executable":"/runtime/bin/python3","version":"3.11.11","sha256":"b".repeat(64)},
        "runtime":{"root":"/runtime","sha256":"c".repeat(64),"byte_count":1,"file_count":1,"site_packages":"lib/python3.11/site-packages"},
        "model":"realesrgan_x2plus","weights":"/models/official.pth","weights_sha256":"d".repeat(64),
        "tile_size":64,"frames_per_chunk":2,"maximum_output_pixels":1000000,"maximum_output_frame_bytes":1048576,
        "maximum_working_bytes":68719476736_u64,"minimum_free_bytes":67108864,
        "chunk_timeout_milliseconds":60000,"maximum_capture_bytes":1048576});
    serde_json::from_value(json!({"schema":"aniflow.music-video-recipe/v1",
        "repair":{"mode":"disabled","reason":"No repair selected","import":import},
        "upscale":{"mode":"cpu_realesrgan","configuration":cpu},
        "assembly":{"schema":"aniflow.video-assembly-configuration/v1","ffmpeg":ffmpeg,
            "ffprobe":{"executable":"/tools/ffprobe","version":"8.0.1","sha256":"e".repeat(64)}}})).unwrap()
}
#[test]fn explicit_cpu_uses_its_own_pins_and_does_not_materialize_ncnn(){
    let config=config();config.validate().unwrap();
    let selected=settings(&config).unwrap();
    assert_eq!(selected.model.scale(),2);
    assert_eq!(selected.dimensions(2,2).unwrap(),(4,4));
    let value=serde_json::to_value(&config).unwrap();
    assert_eq!(value["upscale"]["mode"],"cpu_realesrgan");
    assert!(value["upscale"]["configuration"].get("upscayl").is_none());
    assert!(value["upscale"]["configuration"].get("model_param").is_none());
}
#[test]fn mismatched_importer_and_changed_runtime_are_distinct_operations(){
    let mut changed=config();
    let MusicVideoUpscale::CpuRealesrgan{configuration}=&mut changed.upscale else{unreachable!()};
    configuration.import.ffmpeg.sha256="f".repeat(64);
    assert!(changed.validate().is_err());
    let original=config();let mut changed=original.clone();
    let MusicVideoUpscale::CpuRealesrgan{configuration}=&mut changed.upscale else{unreachable!()};
    configuration.runtime.sha256="1".repeat(64);
    changed.validate().unwrap();
    assert_ne!(canonical_sha256(&original).unwrap(),canonical_sha256(&changed).unwrap());
}
#[test]fn native_model_geometry_cannot_be_relabeled_as_an_arbitrary_scale(){
    let mut changed=config();
    let MusicVideoUpscale::CpuRealesrgan{configuration}=&mut changed.upscale else{unreachable!()};
    configuration.maximum_output_pixels=3;
    assert!(configuration.dimensions(2,2).is_err());
    let mut value=serde_json::to_value(config()).unwrap();
    value["upscale"]["mode"]=json!("automatic_cpu_fallback");
    assert!(serde_json::from_value::<MusicVideoConfiguration>(value).is_err());
}

#[test]fn explicit_cpu_target_keeps_policy_identity_and_leaves_conditional_neural_files_unobserved(){
    let mut selected=config();
    let MusicVideoUpscale::CpuRealesrgan{configuration}=selected.upscale.clone()else{unreachable!()};
    let policy=crate::upscale_target::UpscaleTargetPolicy{schema:crate::upscale_target::UPSCALE_TARGET_POLICY_SCHEMA_V1.into(),
        width:64,height:32,mode:crate::upscale_target::UpscaleTargetMode::Exact,force_reprocess:false};
    selected.upscale=MusicVideoUpscale::CpuTargetResolution{policy:policy.clone(),configuration};
    selected.validate().unwrap();
    assert_eq!(serde_json::to_value(&selected).unwrap()["upscale"]["mode"],"cpu_target_resolution");
    assert!(components(&selected,&CancellationToken::default()).unwrap().is_empty());
    let before=canonical_sha256(&selected).unwrap();
    let MusicVideoUpscale::CpuTargetResolution{policy,..}=&mut selected.upscale else{unreachable!()};
    policy.width=128;policy.height=64;assert_ne!(before,canonical_sha256(&selected).unwrap());
    // Conditional CPU locations are intentionally absent; no neural lookup occurs.
}

#[test]fn cpu_recipe_only_admits_explicit_fresh_rife_and_keeps_clock_choice_in_identity(){
    let selected=config();let mut raw=serde_json::to_value(&selected).unwrap();
    raw["interpolation_run"]=serde_json::json!({
        "schema":"aniflow.rife-configuration/v1","enabled":true,
        "host":{"operating_system":"linux","architecture":"x86_64","total_memory_mib":16384,"available_memory_mib":8192},
        "settings":{"tool":{"executable":"/tools/rife","version":"2022.10.29","sha256":"f".repeat(64)},
            "model":{"directory":"/models/rife-v4.6","param_sha256":"a".repeat(64),"param_bytes":16,
                "bin_sha256":"b".repeat(64),"bin_bytes":32},"device_id":-1}});
    let fresh:MusicVideoConfiguration=serde_json::from_value(raw.clone()).unwrap();fresh.validate().unwrap();
    assert_ne!(canonical_sha256(&selected).unwrap(),canonical_sha256(&fresh).unwrap());
    raw["interpolation"]=serde_json::json!({"accepted_run":"/unrelated/original-rife","configuration":raw["interpolation_run"]});
    raw.as_object_mut().unwrap().remove("interpolation_run");
    assert!(serde_json::from_value::<MusicVideoConfiguration>(raw).unwrap().validate().is_err());
}
