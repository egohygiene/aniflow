//! Side-effect-free source contract inventory, also retained in native archives.
//! This describes implemented interfaces; it never probes tools/models, grants
//! authority, asserts publication or qualifies a platform.
use serde::Serialize;

pub const RELEASE_CONTRACT_V1: &str = "aniflow.release-contract/v1";
#[derive(Debug, Clone, Serialize)]
pub struct Profile {
    pub id: &'static str,
    pub input: &'static str,
    pub output: &'static str,
    pub plan_argv: &'static [&'static str],
    pub run_argv: &'static [&'static str],
    pub status_argv: &'static [&'static str],
    pub resume_argv: &'static [&'static str],
    pub acceptance_argv: &'static [&'static str],
    pub requirements: &'static [&'static str],
    pub source_mutation: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct ContractSchema {
    pub name: &'static str,
    pub sha256: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct ReleaseContract {
    pub schema_version: &'static str,
    pub tool: &'static str,
    pub version: &'static str,
    pub machine_schema_version: u32,
    pub library_crate: &'static str,
    pub library_version: &'static str,
    pub inventory_scope: &'static str,
    pub profiles: Vec<Profile>,
    pub schemas: Vec<ContractSchema>,
    pub native_packaging_targets: &'static [&'static str],
    pub retained_platform_objectives: &'static [&'static str],
    pub qualification: &'static str,
    pub runtime_availability: &'static str,
}
fn processing_profile(id: &'static str, input: &'static str, output: &'static str) -> Profile {
    Profile {
        id,
        input,
        output,
        plan_argv: &[
            "--output",
            "json",
            "delivery",
            "audio-processing",
            "plan",
            "--request",
            "{configuration}",
        ],
        run_argv: &[
            "--output",
            "json",
            "delivery",
            "audio-processing",
            "run",
            "--request",
            "{configuration}",
            "--output-directory",
            "{output_parent}",
        ],
        status_argv: &[
            "--output",
            "json",
            "delivery",
            "audio-processing",
            "status",
            "--request",
            "{configuration}",
            "--run-directory",
            "{native_run}",
        ],
        resume_argv: &[
            "--output",
            "json",
            "delivery",
            "audio-processing",
            "resume",
            "--request",
            "{configuration}",
            "--run-directory",
            "{native_run}",
        ],
        acceptance_argv: &[
            "--output",
            "json",
            "delivery",
            "audio-processing",
            "status",
            "--request",
            "{configuration}",
            "--run-directory",
            "{native_run}",
        ],
        requirements: &[
            "exact current native source/QC/tool pins and explicit settings",
            "existing native acceptance and disjoint fresh outputs",
            "separate Flow adapter, meter/platform qualification and human review",
        ],
        source_mutation: false,
    }
}
/// No filesystem reads, native probes, model discovery or environment lookup.
#[must_use]
pub fn describe() -> ReleaseContract {
    use sha2::{Digest, Sha256};
    let schema = |name, bytes: &[u8]| ContractSchema {
        name,
        sha256: format!("{:x}", Sha256::digest(bytes)),
    };
    ReleaseContract {
        schema_version: RELEASE_CONTRACT_V1,
        tool: "aniflow",
        version: env!("CARGO_PKG_VERSION"),
        machine_schema_version: crate::MACHINE_SCHEMA_VERSION,
        library_crate: "aniflow",
        library_version: env!("CARGO_PKG_VERSION"),
        inventory_scope: "initial_flow_profiles; other native commands remain independently available",
        profiles: vec![
            Profile{
                id:"cpu-realesrgan-v1",input:"complete admitted original-clock RGB8 PNG set; exact local CPython prefix and PyTorch checkpoint",
                output:"independently decoded complete spatial PNG index; existing native v3 chunk acceptance",
                plan_argv:&["--output","json","video","cpu-upscale","plan","--request","{configuration}"],
                run_argv:&["--output","json","video","cpu-upscale","run","--request","{configuration}","--output-directory","{output_parent}"],
                resume_argv:&["--output","json","video","cpu-upscale","resume","--request","{configuration}","--run-directory","{native_run}"],
                status_argv:&["--output","json","video","cpu-upscale","status","--request","{configuration}","--run-directory","{native_run}"],
                acceptance_argv:&["--output","json","video","cpu-upscale","status","--request","{configuration}","--run-directory","{native_run}"],
                requirements:&["explicit CPU/FP32; no backend fallback or installation",
                    "sealed nonsymlink CPython 3.10–3.12 prefix; reviewed Real-ESRGAN helper 0.3.0, BasicSR 1.4.2, stable PyTorch >=2.6,<3",
                    "separately reviewed/licensed exact local RRDB checkpoint; native 2x general or 4x anime",
                    "current exact source/index/runtime/decoder/model bindings and bounded whole-chunk retries",
                    "actual host/ABI/RSS/performance/quality/offline and release qualification remain deferred",
                    "native CLI/library and explicit managed source selection; Flow adapter evidence and CPU-to-RIFE remain separate"],
                source_mutation:false,
            },
            Profile {
                id:"finishing-variants-v9",input:"current accepted clean master and explicit reviewed PNG-caption/share selections",
                output:"independently accepted private native variants; no publication approval",
                plan_argv:&["--output","json","video","variants","plan","--request","{configuration}"],
                run_argv:&["--output","json","video","variants","run","--request","{configuration}","--run-directory","{native_run}"],
                status_argv:&["--output","json","video","variants","status","--run-directory","{native_run}"],
                resume_argv:&["--output","json","video","variants","resume","--request","{configuration}","--run-directory","{native_run}"],
                acceptance_argv:&["--output","json","video","variants","status","--run-directory","{native_run}"],
                requirements:&["explicit coordinator v9/project v8","current genuine same-compositor preview/declaration","exact source/tool/asset/native/QC and strict final share cap","separate native/creative/release qualification"],source_mutation:false,
            },
            Profile {
                id:"managed-source-preparation-v1",input:"selected managed settings and source file identity",
                output:"private pinned ordinary native recipe; no media or native qualification",
                plan_argv:&["--output","json","video","prepare-source","plan","--request","{configuration}"],
                run_argv:&["--output","json","video","prepare-source","run","--request","{configuration}","--output-directory","{output_parent}"],
                status_argv:&["--output","json","video","prepare-source","status","--directory","{preparation}","--receipt-sha256","{receipt_sha256}"],
                resume_argv:&[],
                acceptance_argv:&["--output","json","video","prepare-source","status","--directory","{preparation}","--receipt-sha256","{receipt_sha256}"],
                requirements:&["explicit selected acquisition policy","exact current source/tool/model/native configuration pins","ordinary native source admission and separate qualification"],source_mutation:false,
            },
            Profile {
                id: "music-video-source-v1",
                input: "source video + aniflow.source-music-video-recipe/v1",
                output: "accepted master and delivery with original rational timeline",
                plan_argv: &[
                    "--output",
                    "json",
                    "video",
                    "music-video",
                    "--source-video",
                    "{source}",
                    "--configuration",
                    "{configuration}",
                    "--plan",
                ],
                run_argv: &[
                    "--output",
                    "json",
                    "video",
                    "music-video",
                    "--source-video",
                    "{source}",
                    "--configuration",
                    "{configuration}",
                    "--output-directory",
                    "{output_parent}",
                ],
                status_argv: &[
                    "--output",
                    "json",
                    "video",
                    "music-video-status",
                    "{native_run}",
                ],
                resume_argv: &[
                    "--output",
                    "json",
                    "video",
                    "music-video",
                    "--source-video",
                    "{source}",
                    "--configuration",
                    "{configuration}",
                    "--resume-run-directory",
                    "{native_run}",
                ],
                acceptance_argv: &["--output", "json", "video", "completion", "{native_run}"],
                requirements: &[
                    "exact external FFmpeg/FFprobe and recipe tool/model pins",
                    "explicit CPU branch uses its own pinned prefix/checkpoint and native complete-frame acceptance; no fallback",
                    "Unix native execution",
                    "fresh disjoint output parent",
                ],
                source_mutation: false,
            },
            Profile {
                id: "manual-timed-text-v1",
                input: "manually supplied timed lyrics (SRT or another supported timed format)",
                output: "explicit timed-text export",
                plan_argv: &[],
                run_argv: &[],
                status_argv: &[],
                resume_argv: &[],
                acceptance_argv: &[],
                requirements: &[
                    "explicit supplied timing and lyrics; no automatic recognition",
                    "use native timed-text/video lyrics contracts; not a Flow execution profile yet",
                ],
                source_mutation: false,
            },
            Profile {
                id: "accepted-final-video-v1",
                input: "accepted fixed-profile native run",
                output: "aniflow.final-video-handoff/v1",
                plan_argv: &[],
                run_argv: &[],
                status_argv: &[],
                resume_argv: &[],
                acceptance_argv: &["--output", "json", "video", "completion", "{native_run}"],
                requirements: &[
                    "fresh native domain acceptance; partial recipes cannot emit completion",
                ],
                source_mutation: false,
            },
            Profile {
                id: "audio-policy-check-v1",
                input: "exact final media + aniflow.audio-policy-check-request/v1",
                output: "aniflow.audio-policy-assessment/v1; numeric matching is not meter qualification or creative approval",
                plan_argv: &[
                    "--output",
                    "json",
                    "delivery",
                    "audio-policy",
                    "check",
                    "--request",
                    "{configuration}",
                ],
                run_argv: &[
                    "--output",
                    "json",
                    "delivery",
                    "audio-policy",
                    "check",
                    "--request",
                    "{configuration}",
                ],
                status_argv: &[
                    "--output",
                    "json",
                    "delivery",
                    "audio-policy",
                    "check",
                    "--request",
                    "{configuration}",
                ],
                resume_argv: &[
                    "--output",
                    "json",
                    "delivery",
                    "audio-policy",
                    "check",
                    "--request",
                    "{configuration}",
                ],
                acceptance_argv: &[
                    "--output",
                    "json",
                    "delivery",
                    "audio-policy",
                    "check",
                    "--request",
                    "{configuration}",
                ],
                requirements: &[
                    "current exact-final-file QC and selected policy",
                    "read-only current owner comparison; no tool/model processing or upload",
                    "separate meter/native qualification and human review",
                ],
                source_mutation: false,
            },
            processing_profile(
                "fixed-audio-gain-v1",
                "aniflow.audio-gain-request/v1",
                "accepted separate gain WAV; fresh QC required",
            ),
            processing_profile(
                "final-lossless-audio-qc-v1",
                "aniflow.resumable-final-audio-qc-request/v1",
                "fresh exact-final-lossless QC report; separate selected-policy check required",
            ),
            processing_profile(
                "final-video-audio-qc-v1",
                "aniflow.resumable-final-video-audio-qc-request/v1",
                "fresh exact-encoded-file QC report; separate selected-policy check required",
            ),
            processing_profile(
                "gain-video-v1",
                "aniflow.gain-video-request/v1",
                "accepted picture-copy/AAC candidate; fresh encoded QC required",
            ),
        ],
        schemas: vec![
            schema("managed-cpu-package-draft-request-v1",include_bytes!("../docs/contracts/managed-cpu-package-draft-request-v1.schema.json")),
            schema("managed-cpu-package-draft-v1",include_bytes!("../docs/contracts/managed-cpu-package-draft-v1.schema.json")),
            schema("cpu-resource-report-v1",include_bytes!("../docs/contracts/cpu-resource-report-v1.schema.json")),
            schema("managed-cpu-resume-resource-review-v1",include_bytes!("../docs/contracts/managed-cpu-resume-resource-review-v1.schema.json")),
            schema("cpu-storage-remaining-report-v1",include_bytes!("../docs/contracts/cpu-storage-remaining-report-v1.schema.json")),
            schema("rife-cpu-input-v1",include_bytes!("../docs/contracts/rife-cpu-input-v1.schema.json")),
            schema("rife-cpu-output-index-v1",include_bytes!("../docs/contracts/rife-cpu-output-index-v1.schema.json")),
            schema("rife-assembly-index-v3",include_bytes!("../docs/contracts/rife-assembly-index-v3.schema.json")),
            schema("video-assembly-operation-cpu-rife-v4",include_bytes!("../providers/video-assembly/operation-cpu-rife.schema.json")),
            schema("cpu-rife-configuration-v1",include_bytes!("../docs/contracts/cpu-rife-configuration-v1.schema.json")),
            schema("cpu-rife-configuration-managed-v1",include_bytes!("../docs/contracts/cpu-rife-configuration-managed-v1.schema.json")),
            schema("cpu-storage-preflight-request-v1",include_bytes!("../docs/contracts/cpu-storage-preflight-request-v1.schema.json")),
            schema("cpu-storage-preflight-report-v1",include_bytes!("../docs/contracts/cpu-storage-preflight-report-v1.schema.json")),
            schema("cpu-operator-preflight-request-v1",include_bytes!("../docs/contracts/cpu-operator-preflight-request-v1.schema.json")),
            schema("cpu-operator-preflight-report-v1",include_bytes!("../docs/contracts/cpu-operator-preflight-report-v1.schema.json")),
            schema("managed-cpu-selection-v1",include_bytes!("../docs/contracts/managed-cpu-selection-v1.schema.json")),
            schema("managed-cpu-resolved-v1",include_bytes!("../docs/contracts/managed-cpu-resolved-v1.schema.json")),
            schema("cpu-upscale-configuration-v1",include_bytes!("../docs/contracts/cpu-upscale-configuration-v1.schema.json")),
            schema("cpu-python-runtime-pin-v1",include_bytes!("../docs/contracts/cpu-python-runtime-pin-v1.schema.json")),
            schema("cpu-upscale-request-v1",include_bytes!("../docs/contracts/cpu-upscale-request-v1.schema.json")),
            schema("cpu-spatial-index-v1",include_bytes!("../docs/contracts/cpu-spatial-index-v1.schema.json")),
            schema("cpu-upscale-report-v1",include_bytes!("../docs/contracts/cpu-upscale-report-v1.schema.json")),
            schema("cpu-upscale-operation-v1",include_bytes!("../providers/cpu-realesrgan/operation.schema.json")),
            schema("ffmpeg-tool-bind-receipt-v1",include_bytes!("../docs/contracts/ffmpeg-tool-bind-receipt-v1.schema.json")),
            schema("ffmpeg-source-setup-plan-v2",include_bytes!("../docs/contracts/ffmpeg-source-setup-plan-v2.schema.json")),
            schema("ffmpeg-source-setup-receipt-v2",include_bytes!("../docs/contracts/ffmpeg-source-setup-receipt-v2.schema.json")),
            schema("finishing-variants-request-v8",include_bytes!("../docs/contracts/finishing-variants-request-v8.schema.json")),
            schema("finishing-variants-plan-v8",include_bytes!("../docs/contracts/finishing-variants-plan-v8.schema.json")),
            schema("finishing-coordinator-request-v9",include_bytes!("../docs/contracts/finishing-coordinator-request-v9.schema.json")),
            schema("finishing-coordinator-plan-v9",include_bytes!("../docs/contracts/finishing-coordinator-plan-v9.schema.json")),
            schema("finishing-coordinator-status-v9",include_bytes!("../docs/contracts/finishing-coordinator-status-v9.schema.json")),
            schema("finishing-from-export-request-v1",include_bytes!("../docs/contracts/finishing-from-export-request-v1.schema.json")),
            schema("finishing-from-export-plan-v1",include_bytes!("../docs/contracts/finishing-from-export-plan-v1.schema.json")),
            schema("finishing-from-export-receipt-v1",include_bytes!("../docs/contracts/finishing-from-export-receipt-v1.schema.json")),
            schema("share-video-request-v4",include_bytes!("../docs/contracts/share-video-request-v4.schema.json")),
            schema("share-video-intent-v4",include_bytes!("../docs/contracts/share-video-intent-v4.schema.json")),
            schema("share-video-operation-v4",include_bytes!("../docs/contracts/share-video-operation-v4.schema.json")),
            schema("share-video-report-v4",include_bytes!("../docs/contracts/share-video-report-v4.schema.json")),
            schema("share-video-status-v4",include_bytes!("../docs/contracts/share-video-status-v4.schema.json")),
            schema("managed-native-resource-policy-v1",include_bytes!("../docs/contracts/managed-native-resource-policy-v1.schema.json")),
            schema("managed-cache-demand-v1",include_bytes!("../docs/contracts/managed-cache-demand-v1.schema.json")),
            schema("upscale-target-geometry-v1",include_bytes!("../docs/contracts/upscale-target-geometry-v1.schema.json")),
            schema("managed-target-bypass-binding-v1",include_bytes!("../docs/contracts/managed-target-bypass-binding-v1.schema.json")),
            schema("music-video-target-bypass-mode-v1",include_bytes!("../providers/music-video-recipe/target-bypass.schema.json")),
            schema("managed-resume-resource-request-v1",include_bytes!("../docs/contracts/managed-resume-resource-request-v1.schema.json")),
            schema("managed-resume-resource-review-v1",include_bytes!("../docs/contracts/managed-resume-resource-review-v1.schema.json")),
            schema("managed-source-resource-review-v1",include_bytes!("../docs/contracts/managed-source-resource-review-v1.schema.json")),
            schema("upscayl-native-probe-request-v1",include_bytes!("../docs/contracts/upscayl-native-probe-request-v1.schema.json")),
            schema("upscayl-native-probe-plan-v1",include_bytes!("../docs/contracts/upscayl-native-probe-plan-v1.schema.json")),
            schema("upscayl-native-probe-report-v1",include_bytes!("../docs/contracts/upscayl-native-probe-report-v1.schema.json")),
            schema("ffmpeg-source-setup-plan-v1",include_bytes!("../docs/contracts/ffmpeg-source-setup-plan-v1.schema.json")),
            schema("ffmpeg-source-setup-receipt-v1",include_bytes!("../docs/contracts/ffmpeg-source-setup-receipt-v1.schema.json")),
            schema("read-only-source-compatibility-v1",include_bytes!("../docs/contracts/read-only-source-compatibility-v1.schema.json")),
            schema("managed-source-planning-advice-v1",include_bytes!("../docs/contracts/managed-source-planning-advice-v1.schema.json")),
            schema("managed-source-inspection-v1",include_bytes!("../docs/contracts/managed-source-inspection-v1.schema.json")),
            schema("managed-source-prerequisites-v1",include_bytes!("../docs/contracts/managed-source-prerequisites-v1.schema.json")),
            schema("master-finishing-request-v2",include_bytes!("../docs/contracts/master-finishing-request-v2.schema.json")),
            schema("master-finishing-intent-v2",include_bytes!("../docs/contracts/master-finishing-intent-v2.schema.json")),
            schema("master-finishing-operation-v2",include_bytes!("../docs/contracts/master-finishing-operation-v2.schema.json")),
            schema("master-finishing-report-v2",include_bytes!("../docs/contracts/master-finishing-report-v2.schema.json")),
            schema("master-finishing-observation-v2",include_bytes!("../docs/contracts/master-finishing-observation-v2.schema.json")),
            schema("creator-signing-request-v1",include_bytes!("../docs/contracts/creator-signing-request-v1.schema.json")),
            schema("creator-signing-result-v1",include_bytes!("../docs/contracts/creator-signing-result-v1.schema.json")),
            schema("managed-source-preparation-lifecycle-v1",include_bytes!("../docs/contracts/managed-source-preparation-lifecycle-v1.schema.json")),
            schema("managed-source-preparation-request-v1",include_bytes!("../docs/contracts/managed-source-preparation-request-v1.schema.json")),
            schema("managed-source-settings-v1",include_bytes!("../docs/contracts/managed-source-settings-v1.schema.json")),
            schema("managed-source-preparation-status-v1",include_bytes!("../docs/contracts/managed-source-preparation-status-v1.schema.json")),
            schema("managed-source-preparation-receipt-v1",include_bytes!("../docs/contracts/managed-source-preparation-receipt-v1.schema.json")),
            schema(
                "machine-envelope-v1",
                include_bytes!("../docs/contracts/machine-envelope-v1.schema.json"),
            ),
            schema(
                "final-video-handoff-v1",
                include_bytes!("../docs/contracts/final-video-handoff-v1.schema.json"),
            ),
            schema(
                "source-music-video-plan-v1",
                include_bytes!("../docs/contracts/source-music-video-plan-v1.schema.json"),
            ),
            schema(
                "source-music-video-outcome-v1",
                include_bytes!("../docs/contracts/source-music-video-outcome-v1.schema.json"),
            ),
            schema(
                "source-music-video-status-v1",
                include_bytes!("../docs/contracts/source-music-video-status-v1.schema.json"),
            ),
            schema(
                "audio-delivery-policy-v1",
                include_bytes!("../docs/contracts/audio-delivery-policy-v1.schema.json"),
            ),
            schema(
                "audio-policy-check-request-v1",
                include_bytes!("../docs/contracts/audio-policy-check-request-v1.schema.json"),
            ),
            schema(
                "audio-policy-assessment-v1",
                include_bytes!("../docs/contracts/audio-policy-assessment-v1.schema.json"),
            ),
            schema(
                "audio-processing-plan-v1",
                include_bytes!("../docs/contracts/audio-processing-plan-v1.schema.json"),
            ),
            schema(
                "audio-processing-handoff-v1",
                include_bytes!("../docs/contracts/audio-processing-handoff-v1.schema.json"),
            ),
            schema(
                "audio-gain-request-v1",
                include_bytes!("../docs/contracts/audio-gain-request-v1.schema.json"),
            ),
            schema(
                "gain-video-request-v1",
                include_bytes!("../docs/contracts/gain-video-request-v1.schema.json"),
            ),
        ],
        native_packaging_targets: &[
            "x86_64-unknown-linux-gnu",
            "aarch64-apple-darwin",
            "x86_64-apple-darwin",
        ],
        retained_platform_objectives: &["x86_64-pc-windows-msvc"],
        qualification: "not_established_by_contract_description",
        runtime_availability: "requires_separate_current_tool_model_and_native_evidence",
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn descriptor_is_deterministic_and_does_not_claim_a_qualified_release() {
        let first = serde_json::to_value(super::describe()).unwrap();
        assert_eq!(first, serde_json::to_value(super::describe()).unwrap());
        assert_eq!(
            first["qualification"],
            "not_established_by_contract_description"
        );
        assert_eq!(first["profiles"][0]["source_mutation"], false);
        assert!(
            first["retained_platform_objectives"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v == "x86_64-pc-windows-msvc")
        );
    }
}
