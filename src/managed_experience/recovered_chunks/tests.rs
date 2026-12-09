//! Authored controls only; native model/accepted-carrier execution is NOT RUN.
//! Pure lowering constructs declared pins, never an accepted native token.
use super::*;
use super::super::{ManagedOptions, ResolvedManagedRuntimeFile};
use crate::toolchain::managed::{ManagedArtifact, ManagedCatalog};
use crate::video_interpolation::{RifeHost, RifePreset};
use std::sync::atomic::{AtomicUsize, Ordering};
fn request() -> Request {
    Request {
        schema: REQUEST_SCHEMA.into(),
        source: RecoveredBinding {carrier_directory:"/synthetic/carrier".into(),carrier_sha256:"a".repeat(64)},
        configuration: ManagedRifeConfiguration {
            schema:super::super::MANAGED_RIFE_SCHEMA.into(), tools:ManagedOptions::default(),
            host:RifeHost {operating_system:std::env::consts::OS.into(),
                architecture:std::env::consts::ARCH.into(), total_memory_mib:16384, available_memory_mib:8192},
            device_id:-1,preset:RifePreset::Conservative,
        },
        provider_executable:"/synthetic/aniflow".into(), output_frames_per_chunk:128,
    }
}
fn tool(managed:bool) -> ResolvedManagedTool {
    let root=PathBuf::from("/synthetic/rife-package");
    ResolvedManagedTool {
        executable:root.join("rife"),version:"2022.10.29".into(),
        model_id:"rife-v4.6".into(),model_scale:2,
        model_directory:root.join("rife-v4.6"),param_path:root.join("rife-v4.6/flownet.param"),
        weights_path:root.join("rife-v4.6/flownet.bin"),executable_sha256:"a".repeat(64),
        param_sha256:"b".repeat(64),weights_sha256:"c".repeat(64),param_bytes:16,weights_bytes:32,
        runtime_files:Vec::<ResolvedManagedRuntimeFile>::new(),
        installation_roots:if managed {vec![root]}else{vec![]},
        package_id:managed.then(||"synthetic-rife".into()),
        package_sha256:managed.then(||"d".repeat(64)),
        catalog_revision:managed.then(||"synthetic-catalog".into()),
    }
}
#[test]
fn closed_managed_chunk_request_refuses_unknown_paths_bounds_and_authority_flags() {
    let good=serde_json::to_value(request()).unwrap();
    Request::from_json_slice(&serde_json::to_vec(&good).unwrap()).unwrap();
    for mutation in 0..7 {
        let mut value=good.clone();
        match mutation {
            0=>value["accepted"]=serde_json::json!(true),
            1=>value["output_frames_per_chunk"]=serde_json::json!(3),
            2=>value["source"]["carrier_directory"]=serde_json::json!("relative/carrier"),
            3=>value["source"]["carrier_sha256"]=serde_json::json!("bad"),
            4=>value["provider_executable"]=serde_json::json!("/synthetic/../aniflow"),
            5=>value["configuration"]["host"]["operating_system"]=serde_json::json!("unsupported"),
            _=>value["configuration"]["extra"]=serde_json::json!(true),
        }
        assert!(Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
    }
}
#[test]
fn selected_lowering_keeps_source_chunk_provider_host_and_exact_package_pins() {
    let r=request();let t=tool(true);let before=serde_json::to_vec(&r).unwrap();
    let native=lower(&r,&t).unwrap();
    assert_eq!(native.schema,chunks::REQUEST_SCHEMA_V2);
    assert_eq!(native.base.source,r.source);
    assert_eq!(native.base.provider_executable,r.provider_executable);
    assert_eq!(native.output_frames_per_chunk,128);
    assert_eq!(native.base.configuration.host,r.configuration.host);
    assert_eq!(native.base.configuration.settings.tool.sha256,t.executable_sha256);
    assert_eq!(native.base.configuration.settings.model.param_sha256,t.param_sha256);
    let pin=native.base.configuration.settings.managed_runtime.as_ref().unwrap();
    assert_eq!(pin.package_id,"synthetic-rife");
    assert_eq!(pin.package_sha256,"d".repeat(64));
    assert_eq!(pin.installation_roots,t.installation_roots);
    assert!(pin.runtime_files.is_empty());
    assert_eq!(serde_json::to_vec(&r).unwrap(),before);
}
#[test]
fn manual_roles_keep_no_package_claim_and_unselected_upscayl_options_are_inert() {
    let mut r=request();let native=lower(&r,&tool(false)).unwrap();
    assert!(native.base.configuration.settings.managed_runtime.is_none());
    r.configuration.tools.upscayl.executable=Some("/missing/unselected-upscayl".into());
    r.configuration.tools.upscayl.model=Some("unused".into());
    assert_eq!(lower(&r,&tool(false)).unwrap(),native);
}
#[test]
fn changed_selected_native_pins_or_chunk_grouping_change_exact_request_identity() {
    let r=request();let t=tool(true);
    let original=canonical_sha256(&lower(&r,&t).unwrap()).unwrap();
    for mutation in 0..5 {
        let mut r=r.clone();let mut t=t.clone();
        match mutation {
            0=>r.output_frames_per_chunk=64,
            1=>r.source.carrier_sha256="f".repeat(64),
            2=>t.executable_sha256="f".repeat(64),
            3=>t.param_sha256="f".repeat(64),
            _=>t.catalog_revision=Some("new-catalog".into()),
        }
        assert_ne!(canonical_sha256(&lower(&r,&t).unwrap()).unwrap(),original);
    }
}
#[test]
fn full_duration_count_admission_reuses_native_chunk_bound_without_fabricating_a_plan() {
    assert_eq!(counts(5602,128).unwrap(),(11204,88));
    assert_eq!(counts(16384,256).unwrap(),(32768,128));
    for (frames,bound) in [(0,128),(16385,256),(50001,256),(u64::MAX,128),(6,3)] {
        assert!(counts(frames,bound).is_err());
    }
}
struct NoTransport(AtomicUsize);
impl ManagedDownloader for NoTransport {
    fn download(&self,_:&ManagedArtifact,_:&Path,_:&ManagedControl)->Result<()> {
        self.0.fetch_add(1,Ordering::SeqCst);
        Err(invalid("unexpected synthetic acquisition"))
    }
}
fn catalog()->ManagedCatalog {
    ManagedCatalog {schema:"aniflow.managed-catalog/v1".into(),revision:"synthetic".into(),packages:vec![]}
}
#[test]
fn cancellation_precedes_source_store_and_transport_work() {
    let temp=tempfile::tempdir().unwrap();let root=temp.path().canonicalize().unwrap();
    let cache=root.join("cache");let output=root.join("output");
    let mut r=request();r.configuration.tools.cache_directory=Some(cache.clone());
    let transport=NoTransport(AtomicUsize::new(0));
    let control=ManagedControl::default();control.cancellation.cancel();
    let error=run_with(&r,&output,&catalog(),&transport,&control,|_|{}).unwrap_err();
    assert_eq!(error.message(),"delivery preparation cancelled");
    assert_eq!(transport.0.load(Ordering::SeqCst),0);
    assert!(!cache.exists()&&!output.exists());
}
#[test]
fn unavailable_source_plan_and_occupied_run_never_create_cache_or_replace_existing_work() {
    let temp=tempfile::tempdir().unwrap();let root=temp.path().canonicalize().unwrap();
    let cache=root.join("cache");let output=root.join("output");
    let mut r=request();r.configuration.tools.cache_directory=Some(cache.clone());
    r.source.carrier_directory=root.join("missing-carrier");
    assert!(plan(&r,&catalog(),&CancellationToken::default()).is_err());
    assert!(!cache.exists());
    std::fs::create_dir(&output).unwrap();
    std::fs::write(output.join("retain"),b"original").unwrap();
    let transport=NoTransport(AtomicUsize::new(0));
    assert!(run_with(&r,&output,&catalog(),&transport,&ManagedControl::default(),|_|{}).is_err());
    assert_eq!(std::fs::read(output.join("retain")).unwrap(),b"original");
    assert!(!output.join("chunked-rife-intent.json").exists());
    assert_eq!(transport.0.load(Ordering::SeqCst),0);
    assert!(!cache.exists());
}

#[test]
fn published_object_and_enum_shapes_refuse_serde_sequence_or_map_coercions() {
    let original = serde_json::to_value(request()).unwrap();
    let root_sequence = serde_json::json!([
        original["schema"], original["source"], original["configuration"],
        original["provider_executable"], original["output_frames_per_chunk"]
    ]);
    assert!(Request::from_json_slice(&serde_json::to_vec(&root_sequence).unwrap()).is_err());
    for mutation in 0..9 {
        let mut value = original.clone();
        match mutation {
            0 => value["source"] = serde_json::json!([
                original["source"]["carrier_directory"], original["source"]["carrier_sha256"]
            ]),
            1 => value["configuration"] = serde_json::json!([
                original["configuration"]["schema"], original["configuration"]["tools"],
                original["configuration"]["host"], original["configuration"]["device_id"],
                original["configuration"]["preset"]
            ]),
            2 => value["configuration"]["tools"] = serde_json::json!([]),
            3 => value["configuration"]["host"] = serde_json::json!([
                std::env::consts::OS, std::env::consts::ARCH, 16384, 8192
            ]),
            4 => value["configuration"]["tools"]["rife"] = serde_json::json!([]),
            5 => value["configuration"]["tools"]["upscayl"] = serde_json::json!([]),
            6 => value["configuration"]["preset"] = serde_json::json!({"conservative": null}),
            7 => value["configuration"]["host"]["operating_system"] = serde_json::json!({"linux": null}),
            _ => value["configuration"]["host"]["architecture"] = serde_json::json!(["aarch64"]),
        }
        assert!(Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
    }
}
