//! Synthetic managed selection/protocol controls, not native/GPU qualification.
#![cfg(unix)]
#[path = "support/read_only_source_fixture.rs"]
mod source_fixture;

use aniflow::managed_experience::{
    ManagedMusicVideoConfiguration, ManagedOptions, ManagedToolOptions,
    preflight::{self, Request, ScanOptions},
};
use aniflow::toolchain::managed::*;
use aniflow::upscayl_recovery::operator_preflight::ObservationStatus;
use aniflow::{CancellationToken, ErrorCategory};
use sha2::{Digest, Sha256};
use source_fixture::{Fixture, Mode};
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::Command;

fn catalog() -> ManagedCatalog {
    let artifacts = [
        ("exe", "upscayl-bin", ManagedFileRole::Executable, b"synthetic executable".as_slice()),
        ("param", "anime.param", ManagedFileRole::ModelParameter, b"synthetic parameter".as_slice()),
        ("weights", "anime.bin", ManagedFileRole::ModelWeights, b"synthetic weights".as_slice()),
        ("license", "LICENSE", ManagedFileRole::License, b"synthetic license".as_slice()),
    ].into_iter().map(|(id, path, role, bytes)| {
        let sha256 = format!("{:x}", Sha256::digest(bytes));
        ManagedArtifact {
            id: id.into(), url: format!("https://github.com/example/releases/{id}"),
            sha256: sha256.clone(), length: bytes.len() as u64,
            format: ManagedArtifactFormat::Raw,
            files: vec![ManagedFile {
                member: String::new(), path: path.into(), sha256, length: bytes.len() as u64,
                role, executable: role == ManagedFileRole::Executable,
            }],
        }
    }).collect();
    ManagedCatalog {
        schema: MANAGED_CATALOG_SCHEMA.into(), revision: "preflight-fixture-v1".into(),
        packages: vec![ManagedPackage {
            id: "upscayl-fixture-anime".into(), provider: ManagedProvider::Upscayl,
            version: "1.0.0".into(), platform: ManagedPlatform::current(),
            backend: "vulkan".into(), cpu_profile: None, source_revision: "synthetic-source-only".into(),
            model_id: "anime".into(), model_scale: 4, executable: "upscayl-bin".into(),
            artifacts, licenses: vec![ManagedLicense {
                spdx: "MIT".into(), path: "LICENSE".into(),
                source_url: "https://github.com/example/source/LICENSE".into(),
            }], notes: vec!["Synthetic protocol fixture only".into()],
        }],
    }
}
fn write_executable(path: &Path) {
    fs::write(path, b"not a provider; this file must never be launched").unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}
fn request(fixture: &Fixture, mode: Mode) -> Request {
    let source = fixture.request(mode);
    let root = fixture.source.parent().unwrap();
    Request {
        source_video: source.source_video, output_directory: root.join("future-output"),
        configuration: ManagedMusicVideoConfiguration {
            ffprobe: Some(source.ffprobe.executable), source_selection: source.selection,
            output_scale: 2,
            tools: ManagedOptions {
                cache_directory: Some(root.join("missing-cache")),
                upscayl: ManagedToolOptions { model: Some("anime".into()), ..Default::default() },
                ..Default::default()
            },
            ..Default::default()
        },
        scan: ScanOptions::default(),
    }
}
fn make_manual(request: &mut Request, fixture: &Fixture) {
    let root = fixture.source.parent().unwrap();
    let exe = root.join("manual-provider");
    let param = root.join("custom.param");
    let weights = root.join("custom.bin");
    write_executable(&exe);
    fs::write(&param, b"synthetic parameter").unwrap();
    fs::write(&weights, b"synthetic weights").unwrap();
    request.configuration.tools.upscayl = ManagedToolOptions {
        executable: Some(exe), version: Some("2.15.0".into()), model: Some("custom".into()),
        model_param: Some(param), model_weights: Some(weights), ..Default::default()
    };
}
fn empty_catalog() -> ManagedCatalog {
    ManagedCatalog { packages: vec![], ..catalog() }
}

#[test]
fn cold_managed_selection_estimates_without_creating_cache_or_run() {
    let fixture = Fixture::new();
    let selected = request(&fixture, Mode::Valid);
    let before = fixture.inventory();
    let configuration_before = serde_json::to_vec(&selected.configuration).unwrap();
    let report = preflight::observe(&selected, &catalog(), &CancellationToken::default()).unwrap();
    assert_eq!(report.operator.observation_status, ObservationStatus::Observed);
    assert!(report.selected.roles.iter().all(|role| role.origin == "managed" && !role.observed_present));
    assert_eq!(report.selected.native_scale_basis, "catalog_declaration");
    assert_eq!(report.selected.requested_output_scale, 2);
    assert!(report.selected.acquisition.as_ref().unwrap().planned_network_bytes > 0);
    assert_eq!(report.operator.declared_estimate.as_ref().unwrap().input_basis, "declared_not_inspected");
    assert!(!report.acquisition_performed && !report.application_outputs_created);
    assert!(!report.processing_authorized && !report.selected_processing_compatibility_established);
    assert!(!report.native_qualified && !report.allowance_basis.measured_full_peak);
    assert!(!report.allowance_basis.cache_acquisition_compared_with_workspace_free_space);
    assert_eq!(serde_json::to_vec(&selected.configuration).unwrap(), configuration_before);
    assert_eq!(fixture.inventory(), before);
    assert!(!selected.output_directory.exists());
    assert!(!selected.configuration.tools.cache_directory.as_ref().unwrap().exists());
}

#[test]
fn explicit_executable_keeps_its_version_when_models_are_managed() {
    let fixture = Fixture::new();
    let mut selected = request(&fixture, Mode::Valid);
    let exe = fixture.source.parent().unwrap().join("manual-provider");
    write_executable(&exe);
    selected.configuration.tools.upscayl.executable = Some(exe);
    selected.configuration.tools.upscayl.version = Some("2.15.0".into());
    let before = fixture.inventory();
    let report = preflight::observe(&selected, &catalog(), &CancellationToken::default()).unwrap();
    assert_eq!(report.selected.version, "2.15.0");
    assert!(report.selected.roles.iter().any(|role| role.role == "executable" && role.origin == "explicit"));
    assert!(report.selected.roles.iter().any(|role| role.role == "model_weights" && role.origin == "managed"));
    assert!(report.allowance_basis.observed_explicit_role_bytes > 0);
    assert!(report.allowance_basis.catalog_declared_closure_bytes > 0);
    assert_eq!(fixture.inventory(), before);
}

#[test]
fn fully_manual_empty_catalog_uses_a_declared_profile_not_a_model_scale_observation() {
    let fixture = Fixture::new();
    let mut selected = request(&fixture, Mode::ValidAudio);
    make_manual(&mut selected, &fixture);
    let before = fixture.inventory();
    let report = preflight::observe(&selected, &empty_catalog(), &CancellationToken::default()).unwrap();
    assert!(report.selected.package_id.is_empty() && report.selected.acquisition.is_none());
    assert_eq!(report.selected.native_scale_basis, "current_manual_provider_profile_assumption");
    assert_eq!(report.allowance_basis.catalog_declared_closure_bytes, 0);
    let source = report.operator.source_observation.as_ref().unwrap();
    assert_eq!((source.frame_rate_numerator, source.frame_rate_denominator), (24000, 1001));
    assert_eq!(source.selected_audio_stream, Some(8));
    assert!(!report.selected_processing_compatibility_established);
    let serialized = serde_json::to_string(&report).unwrap();
    for private in [
        fixture.source.parent().unwrap().to_str().unwrap(),
        "source words", "fake-ffprobe", "manual-provider", "custom.param",
    ] { assert!(!serialized.contains(private)); }
    assert_eq!(fixture.inventory(), before);
}

#[test]
fn explicit_invalid_paths_are_failures_without_fallback_or_private_echo() {
    for role in ["probe", "ffmpeg", "provider", "parameter"] {
        let fixture = Fixture::new();
        let mut selected = request(&fixture, Mode::Valid);
        make_manual(&mut selected, &fixture);
        let bad = fixture.source.parent().unwrap().join("private-missing-path-sentinel");
        match role {
            "probe" => selected.configuration.ffprobe = Some(bad),
            "ffmpeg" => selected.configuration.ffmpeg = Some(bad),
            "provider" => selected.configuration.tools.upscayl.executable = Some(bad),
            _ => selected.configuration.tools.upscayl.model_param = Some(bad),
        }
        let before = fixture.inventory();
        let error = preflight::observe(&selected, &empty_catalog(), &CancellationToken::default()).unwrap_err();
        assert_eq!(error.category(), ErrorCategory::Configuration);
        assert!(!error.to_string().contains("private-missing-path-sentinel"));
        assert_eq!(fixture.inventory(), before);
    }
}

#[test]
fn explicit_probe_alias_is_pinned_to_canonical_target_without_modifying_either() {
    let fixture = Fixture::new();
    let mut selected = request(&fixture, Mode::Valid);
    let alias = fixture.source.parent().unwrap().join("ffprobe-alias");
    std::os::unix::fs::symlink(&fixture.probe, &alias).unwrap();
    selected.configuration.ffprobe = Some(alias.clone());
    let before = fixture.inventory();
    let report = preflight::observe(&selected, &catalog(), &CancellationToken::default()).unwrap();
    assert_eq!(report.operator.observation_status, ObservationStatus::Observed);
    assert!(fs::symlink_metadata(&alias).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_link(alias).unwrap(), fixture.probe);
    assert_eq!(fixture.inventory(), before);
}

#[test]
fn independent_scan_bounds_cancellation_and_known_output_pixel_refusal_are_errors() {
    let fixture = Fixture::new();
    let selected = request(&fixture, Mode::Valid);
    let before = fixture.inventory();
    for scan in [
        ScanOptions { maximum_elapsed_milliseconds: 0, ..ScanOptions::default() },
        ScanOptions { maximum_capture_bytes: 8191, ..ScanOptions::default() },
        ScanOptions { maximum_capture_bytes: 268_435_457, ..ScanOptions::default() },
    ] {
        let mut invalid = selected.clone();
        invalid.scan = scan;
        assert_eq!(preflight::observe(&invalid, &catalog(), &CancellationToken::default()).unwrap_err().category(), ErrorCategory::Configuration);
    }
    let mut too_small = selected.clone();
    too_small.configuration.maximum_output_pixels = 300; // source256 fits; requested2x1024 does not.
    assert_eq!(preflight::observe(&too_small, &catalog(), &CancellationToken::default()).unwrap_err().category(), ErrorCategory::Configuration);
    let token = CancellationToken::default();
    token.cancel();
    assert_eq!(preflight::observe(&selected, &catalog(), &token).unwrap_err().category(), ErrorCategory::Execution);
    assert_eq!(fixture.inventory(), before);
}

#[test]
fn selected_interpolation_is_refused_before_any_processing_or_dependency_acquisition() {
    use aniflow::managed_experience::{ManagedRifeConfiguration, MANAGED_RIFE_SCHEMA};
    use aniflow::video_interpolation::{RifeHost, RifePreset};
    let fixture = Fixture::new();
    let mut selected = request(&fixture, Mode::Valid);
    selected.configuration.interpolation = Some(ManagedRifeConfiguration {
        schema: MANAGED_RIFE_SCHEMA.into(), tools: ManagedOptions::default(),
        host: RifeHost {
            operating_system: std::env::consts::OS.into(), architecture: std::env::consts::ARCH.into(),
            total_memory_mib: 8192, available_memory_mib: 4096,
        }, device_id: -1, preset: RifePreset::Auto,
    });
    let before = fixture.inventory();
    assert_eq!(preflight::observe(&selected, &catalog(), &CancellationToken::default()).unwrap_err().category(), ErrorCategory::Configuration);
    assert_eq!(fixture.inventory(), before);
}

fn command(fixture: &Fixture, selected: &Request) -> Command {
    let path = fixture.source.parent().unwrap().join("managed.json");
    fs::write(&path, serde_json::to_vec(&selected.configuration).unwrap()).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_aniflow"));
    command.current_dir(fixture.root.path()).env_clear().env("PATH", "")
        .env("HOME", "/private-home-configuration-canary")
        .env("FFREPORT", "file=private-report-canary.log")
        .args(["--output", "json", "video", "music-video", "--storage-preflight", "--configuration"])
        .arg(path).arg("--source-video").arg(&selected.source_video)
        .arg("--output-directory").arg(&selected.output_directory);
    command
}

#[test]
fn normal_console_accepts_existing_configuration_and_overrides_without_a_new_request_file() {
    let fixture = Fixture::new();
    let mut selected = request(&fixture, Mode::Valid);
    make_manual(&mut selected, &fixture);
    selected.configuration.output_scale = 4;
    let mut command = command(&fixture, &selected);
    command.args(["--output-scale", "2", "--frames-per-chunk", "2"]);
    let before = fixture.inventory();
    let output = command.output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(output.stderr.is_empty());
    assert!(output.stdout.len() < 65_536);
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["command"], "video_music_video");
    let report = &value["result"];
    assert_eq!(report["schema"], preflight::REPORT_SCHEMA);
    assert_eq!(report["operator"]["observation_status"], "observed");
    assert_eq!(report["selected"]["requested_output_scale"], 2);
    assert_eq!(report["selected"]["frames_per_checkpoint"], 2);
    assert_eq!(report["processing_authorized"], false);
    let text = String::from_utf8(output.stdout).unwrap();
    for private in [
        fixture.source.parent().unwrap().to_str().unwrap(), "source words", "fake-ffprobe",
        "private-home-configuration-canary", "private-report-canary",
    ] { assert!(!text.contains(private)); }
    assert_eq!(fixture.inventory(), before);
    assert!(!selected.output_directory.exists());
}

#[test]
fn absent_path_probe_is_unavailable_before_nonexistent_source_and_never_downloads() {
    let fixture = Fixture::new();
    let mut selected = request(&fixture, Mode::Valid);
    make_manual(&mut selected, &fixture);
    selected.configuration.ffprobe = None;
    selected.source_video = fixture.source.parent().unwrap().join("nonexistent-source.mp4");
    let mut command = command(&fixture, &selected);
    let before = fixture.inventory();
    let output = command.output().unwrap();
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["result"]["operator"]["observation_status"], "unavailable");
    assert_eq!(value["result"]["operator"]["source_observation_attempted"], false);
    assert!(value["result"]["operator"]["declared_estimate"].is_null());
    assert_eq!(value["result"]["acquisition_performed"], false);
    assert_eq!(fixture.inventory(), before);
}

#[test]
fn console_bad_explicit_probe_and_native_configuration_remain_errors() {
    let fixture = Fixture::new();
    let mut selected = request(&fixture, Mode::Valid);
    make_manual(&mut selected, &fixture);
    selected.configuration.ffprobe = Some(fixture.source.parent().unwrap().join("private-bad-probe"));
    let mut command = command(&fixture, &selected);
    let before = fixture.inventory();
    let output = command.output().unwrap();
    assert_eq!(output.status.code(), Some(i32::from(ErrorCategory::Configuration.exit_code())));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("private-bad-probe"));
    assert_eq!(fixture.inventory(), before);
    let path = fixture.source.parent().unwrap().join("native.json");
    fs::write(&path, br#"{"schema":"aniflow.source-music-video-recipe/v1"}"#).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_aniflow"))
        .current_dir(fixture.root.path()).env_clear()
        .args(["--output", "json", "video", "music-video", "--storage-preflight", "--configuration"])
        .arg(path).arg("--source-video").arg(&fixture.source)
        .arg("--output-directory").arg(&selected.output_directory)
        .output().unwrap();
    assert_eq!(output.status.code(), Some(i32::from(ErrorCategory::Configuration.exit_code())));
}

#[test]
fn planning_advice_explains_small_video_cap_without_changing_settings_or_writing() {
    let fixture = Fixture::new();
    let mut selected = request(&fixture, Mode::Valid);
    selected.configuration.maximum_video_output_bytes = 1024;
    let storage = preflight::observe(&selected, &catalog(), &CancellationToken::default()).unwrap();
    let before = fixture.inventory();
    let settings_before = serde_json::to_vec(&selected.configuration).unwrap();
    let advice = preflight::advice::assess(&selected.configuration, &storage).unwrap();
    assert!(advice.source_observed);
    assert!(advice.findings.iter().any(|finding| finding.code == "video_limit_below_raw_reference"));
    assert!(!advice.geometry.unwrap().actual_encoded_size_measured);
    assert!(!advice.configuration_changed && !advice.processing_authorized && !advice.output_reuse_authorized);
    assert_eq!(settings_before, serde_json::to_vec(&selected.configuration).unwrap());
    assert_eq!(before, fixture.inventory());
}

#[test]
fn planning_advice_refuses_a_configuration_changed_after_observation() {
    let fixture = Fixture::new();
    let selected = request(&fixture, Mode::Valid);
    let storage = preflight::observe(&selected, &catalog(), &CancellationToken::default()).unwrap();
    let mut changed = selected.configuration;
    changed.maximum_video_output_bytes *= 2;
    assert!(preflight::advice::assess(&changed, &storage).is_err());
}

#[test]
fn combined_inspection_keeps_storage_v1_and_never_claims_native_admission() {
    let fixture = Fixture::new();
    let selected = request(&fixture, Mode::Valid);
    let report = preflight::advice::observe(&selected, &catalog(), &CancellationToken::default()).unwrap();
    assert_eq!(report.schema, preflight::advice::REPORT_SCHEMA);
    assert_eq!(report.storage.schema, preflight::REPORT_SCHEMA);
    assert!(!report.storage.processing_authorized && !report.storage.native_qualified);
    assert!(!report.advice.native_qualified);
    assert!(report.advice.findings.iter().any(|finding| finding.code == "source_admission_pending"));
    assert!(report.advice.findings.iter().any(|finding| finding.code == "native_gpu_and_codec_checks_pending"));
}

#[test]
fn native_resource_review_catches_work_policy_refusal_before_png_extraction() {
    let fixture=Fixture::new();
    let mut selected=request(&fixture,Mode::Valid);
    selected.configuration.maximum_working_bytes=1_048_576;
    let before=fixture.inventory();
    let report=preflight::native_policy::observe(&selected,&catalog(),&CancellationToken::default()).unwrap();
    assert!(report.native_policy.findings.iter().any(|finding|
        finding.code=="native_working_limit_impossible"));
    assert!(!report.processing_authorized&&!report.output_reuse_authorized&&!report.configuration_changed);
    assert!(!report.native_policy.observed_native_peak);
    assert_eq!(before,fixture.inventory());
}
#[test]
fn native_resource_policy_refuses_configuration_drift_after_inspection() {
    let fixture=Fixture::new();let selected=request(&fixture,Mode::Valid);
    let inspected=preflight::advice::observe(&selected,&catalog(),&CancellationToken::default()).unwrap();
    let mut changed=selected.configuration;changed.maximum_video_output_bytes*=2;
    assert!(preflight::native_policy::assess(&changed,&inspected).is_err());
}
#[test]
fn native_resource_review_keeps_temporary_volume_and_reuse_scope_explicit() {
    let fixture=Fixture::new();let selected=request(&fixture,Mode::Valid);
    let report=preflight::native_policy::observe(&selected,&catalog(),&CancellationToken::default()).unwrap();
    assert_eq!(report.native_policy.stages.len(),3);
    assert!(report.native_policy.validator_temporary_allowance_bytes>0);
    assert!(!report.native_policy.cache_capacity_compared&&!report.native_policy.future_repeated_failure_bytes_bounded);
    if let Some(capacity)=&report.capacity_comparison {
        let roles=capacity.filesystems.iter().flat_map(|filesystem|filesystem.roles.iter()).collect::<Vec<_>>();
        assert!(roles.iter().any(|role|role.as_str()=="native_validator_tmp")
            ||capacity.unavailable_roles.iter().any(|role|role=="native_validator_tmp"));
        assert!(!capacity.processing_authorized);
    }
}

#[test]
fn explicit_cache_join_samples_each_store_role_without_writes_or_double_occupancy(){
    let fixture=Fixture::new();let selected=request(&fixture,Mode::Valid);
    let before=fixture.inventory();
    let report=preflight::cache::observe(&selected,&catalog(),&CancellationToken::default()).unwrap();
    let cache=report.managed_cache.as_ref().unwrap();
    assert!(cache.cache_selected);assert!(!cache.acquisition_performed&&!cache.cleanup_authority);
    assert!(report.native_policy.cache_capacity_compared);
    assert_eq!(cache.same_filesystem_install_observed,Some(true));
    let comparison=report.capacity_comparison.as_ref().unwrap();
    let role_count:usize=comparison.filesystems.iter().map(|fs|fs.roles.len()).sum();
    assert_eq!(role_count,6);
    assert!(comparison.filesystems.iter().any(|fs|fs.roles.contains(&"managed_cache_staging".into())));
    assert!(!cache.package.as_ref().unwrap().existing_occupancy_subtracted);
    assert_eq!(fixture.inventory(),before);
    assert!(!selected.configuration.tools.cache_directory.as_ref().unwrap().exists());
}
#[test]
fn offline_missing_cache_demand_is_a_blocker_without_acquisition(){
    let fixture=Fixture::new();let mut selected=request(&fixture,Mode::Valid);
    selected.configuration.tools.offline=true;
    let report=preflight::cache::observe(&selected,&catalog(),&CancellationToken::default()).unwrap();
    assert!(report.managed_cache.as_ref().unwrap().package.as_ref().unwrap().acquisition_blocked);
    assert!(report.native_policy.findings.iter().any(|finding|finding.code=="managed_acquisition_blocked"));
    assert!(!selected.configuration.tools.cache_directory.as_ref().unwrap().exists());
}

#[test]
fn managed_target_preflight_uses_selected_dimensions_and_preserves_bypass_cost_scope(){
    use aniflow::upscale_target::{UpscaleTargetPolicy,UpscaleTargetMode};
    let fixture=Fixture::new();let mut selected=request(&fixture,Mode::Valid);
    let source=preflight::observe(&selected,&catalog(),&CancellationToken::default()).unwrap()
        .operator.source_observation.unwrap();
    selected.configuration.upscale_target=Some(UpscaleTargetPolicy{schema:"aniflow.upscale-target-policy/v1".into(),
        width:source.width*3,height:source.height*3,mode:UpscaleTargetMode::Exact,force_reprocess:false});
    let report=preflight::advice::observe(&selected,&catalog(),&CancellationToken::default()).unwrap();
    assert_eq!(report.storage.selected.target_geometry.as_ref().unwrap().output_scale,Some(3));
    assert_eq!(report.advice.geometry.unwrap().requested_width,source.width*3);
    selected.configuration.upscale_target.as_mut().unwrap().width=source.width;
    selected.configuration.upscale_target.as_mut().unwrap().height=source.height;
    let report=preflight::native_policy::observe(&selected,&catalog(),&CancellationToken::default()).unwrap();
    assert!(report.inspection.storage.operator.declared_estimate.is_none());
    assert!(!report.native_policy.stages.iter().any(|stage|stage.role=="upscale_recovery"));
    assert!(report.native_policy.stages.iter().any(|stage|stage.role=="assembly"));
    assert!(!selected.output_directory.exists());
}
