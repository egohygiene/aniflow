//! Explicit tiny synthetic inference through the existing Upscayl/native owners.
//! Never acquires dependencies or processes source media. Success is scoped only
//! to these pinned bytes, device/settings and 16x16 test; it is not video approval.
use super::UpscaylRecoveryConfiguration;
use super::provider::{ComponentObservations, inference_arguments, make_executable, verify_private_membership, write_new};
use crate::audio_inspection::process::{GroupPolicy, run_tool_isolated_with_limits_guarded};
use crate::frame_io::{copy_pinned_with_reserve, ensure_canonical_directory, identity, inspect_png, require_absent};
use crate::provider::{canonical_json_bytes, canonical_sha256};
use crate::{CancellationToken, Error, ErrorCategory, Result};
use serde::{Deserialize, Serialize};
use std::path::{Component, PathBuf};
use std::time::Instant;

pub const REQUEST_SCHEMA: &str = "aniflow.upscayl-native-probe-request/v1";
pub const PLAN_SCHEMA: &str = "aniflow.upscayl-native-probe-plan/v1";
pub const REPORT_SCHEMA: &str = "aniflow.upscayl-native-probe-report/v1";
const PIXELS: u32 = 16;
const PNG_CAP: u64 = 8_388_608;
const WORK_CAP: u64 = 2_147_483_648;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub configuration: UpscaylRecoveryConfiguration,
    pub output_directory: PathBuf,
    pub timeout_milliseconds: u64,
}
impl Request {
    pub fn validate(&self) -> Result<()> {
        self.configuration.validate()?;
        let directory = &self.output_directory;
        if self.schema != REQUEST_SCHEMA || !(1..=300_000).contains(&self.timeout_milliseconds)
            || !directory.is_absolute()
            || directory.components().any(|part| matches!(part, Component::CurDir | Component::ParentDir))
            || !directory.to_str().is_some_and(|value| value.len() <= 4096
                && !value.chars().any(char::is_control)
                && !value.split(['/', '\\']).any(|part| matches!(part, "." | ".."))) {
            return Err(invalid("native probe requires bounded settings/deadline and a fresh normalized absolute output"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct Plan {
    pub schema: String, pub configuration_sha256: String,
    pub operating_system: String, pub architecture: String,
    pub observed_macos_product_version: Option<String>,
    pub selected_gpu_id: u32, pub selected_tile_size: u32,
    pub input_width: u32, pub input_height: u32,
    pub output_width: u32, pub output_height: u32,
    pub component_bytes_observed: u64, pub declared_working_allowance_bytes: u64,
    pub maximum_probe_working_bytes: u64, pub minimum_free_bytes: u64,
    pub workspace_capacity_observed: bool, pub workspace_planning_fits: bool,
    pub maximum_elapsed_milliseconds: u64,
    pub source_media_used: bool, pub acquisition_performed: bool,
    pub native_process_started: bool, pub gpu_hardware_identity_observed: bool,
    pub native_qualified: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub schema: String, pub plan: Plan, pub directory: PathBuf,
    pub input_png_sha256: String, pub output_png_sha256: String,
    pub output_png_byte_count: u64,
    pub input_decoded_rgb24_sha256: String, pub output_decoded_rgb24_sha256: String,
    pub processor_elapsed_milliseconds: u64,
    pub probe_completed: bool, pub native_process_started: bool, pub source_media_used: bool,
    pub native_qualified: bool, pub production_processing_authorized: bool,
}
fn invalid(message: &str) -> Error { Error::new(ErrorCategory::Configuration, message) }
fn stopped(started: Instant, request: &Request, token: &CancellationToken) -> Result<u64> {
    if token.is_cancelled() {
        return Err(Error::new(ErrorCategory::Execution, "native Upscayl probe cancelled; retain its workspace"));
    }
    request.timeout_milliseconds.checked_sub(started.elapsed().as_millis() as u64)
        .filter(|remaining| *remaining > 0)
        .ok_or_else(|| Error::new(ErrorCategory::Execution, "native Upscayl probe deadline exhausted"))
}
/// File/storage observations only; no shader/model/tool invocation or acquisition.
pub fn plan(request: &Request, token: &CancellationToken) -> Result<Plan> {
    request.validate()?;
    let started = Instant::now(); stopped(started, request, token)?;
    super::runtime::require_output_disjoint(&request.configuration, &request.output_directory)?;
    let parent = request.output_directory.parent().ok_or_else(|| invalid("native probe parent required"))?;
    ensure_canonical_directory(parent)?; require_absent(&request.output_directory)?;
    let components = ComponentObservations::observe(&request.configuration)?;
    let component_bytes = components.bytes()?;
    let working = component_bytes.checked_add(2 * PNG_CAP + 1_048_576)
        .filter(|bytes| *bytes <= WORK_CAP && *bytes <= request.configuration.maximum_working_bytes)
        .ok_or_else(|| invalid("native probe component/scratch allowance exceeds its finite working limit"))?;
    use super::storage_preflight::filesystem::{self, Placement, Demand};
    let observed = filesystem::observe(&[Placement { role: "native_probe".into(), directory: parent.to_path_buf() }], token)?;
    let compared = observed.compare(&[Demand { role: "native_probe".into(), additional_bytes: working,
        minimum_free_bytes: request.configuration.minimum_free_bytes }])?;
    let complete = observed.report().all_placements_observed;
    let fits = complete && compared.filesystems.iter().all(|filesystem| filesystem.planning_fits);
    stopped(started, request, token)?;
    Ok(Plan {
        schema: PLAN_SCHEMA.into(), configuration_sha256: canonical_sha256(&request.configuration)?,
        operating_system: std::env::consts::OS.into(), architecture: std::env::consts::ARCH.into(),
        observed_macos_product_version: if cfg!(target_os = "macos") {
            Some(crate::managed_experience::macos_product_version()?)
        } else { None },
        selected_gpu_id: request.configuration.gpu_id, selected_tile_size: request.configuration.tile_size,
        input_width: PIXELS, input_height: PIXELS,
        output_width: PIXELS * u32::from(request.configuration.output_scale),
        output_height: PIXELS * u32::from(request.configuration.output_scale),
        component_bytes_observed: component_bytes, declared_working_allowance_bytes: working,
        maximum_probe_working_bytes: WORK_CAP, minimum_free_bytes: request.configuration.minimum_free_bytes,
        workspace_capacity_observed: complete, workspace_planning_fits: fits,
        maximum_elapsed_milliseconds: request.timeout_milliseconds,
        source_media_used: false, acquisition_performed: false, native_process_started: false,
        gpu_hardware_identity_observed: false, native_qualified: false,
    })
}
/// Select the exact already-frozen spatial config; disabled upscale refuses.
pub fn from_source_configuration(source: &crate::music_video_recipe::SourceMusicVideoConfiguration) -> Result<UpscaylRecoveryConfiguration> {
    source.validate()?;
    match &source.recipe.upscale {
        crate::music_video_recipe::MusicVideoUpscale::Upscayl { configuration }
        | crate::music_video_recipe::MusicVideoUpscale::TargetResolution { configuration, .. } => Ok(configuration.clone()),
        _ => Err(invalid("selected source recipe has no Upscayl configuration to probe")),
    }
}
fn pattern() -> Result<Vec<u8>> {
    let mut pixels = Vec::new();
    for y in 0..PIXELS { for x in 0..PIXELS {
        pixels.extend_from_slice(&[(x * 17) as u8, (y * 17) as u8, ((x ^ y) * 17) as u8]);
    }}
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, PIXELS, PIXELS);
        encoder.set_color(png::ColorType::Rgb); encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|_| invalid("synthetic PNG header failed"))?;
        writer.write_image_data(&pixels).map_err(|_| invalid("synthetic PNG encoding failed"))?;
    }
    Ok(bytes)
}
/// Explicit inference, new workspace and copied pinned components. No source-video
/// extraction, model acquisition, automatic CPU/model fallback or run acceptance.
pub fn run(request: &Request, token: &CancellationToken) -> Result<Report> {
    request.validate()?;
    let started = Instant::now(); stopped(started, request, token)?;
    let selected = plan(request, token)?;
    if !selected.workspace_planning_fits {
        return Err(invalid("native probe storage unavailable or below its declared allowance plus reserve"));
    }
    let config = &request.configuration;
    let components = ComponentObservations::observe(config)?;
    let root = &request.output_directory;
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)] {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(0o700);
    }
    builder.create(root).map_err(|_| invalid("fresh native probe output required"))?;
    ensure_canonical_directory(root)?;
    let attempt: Result<Report> = (|| {
        stopped(started, request, token)?;
        let (param_name, weights_name) = config.model_filenames()?;
        let models = root.join("models"); std::fs::create_dir(&models)
            .map_err(|_| invalid("fresh native probe model directory required"))?;
        let mut processor = config.upscayl.clone(); processor.executable = root.join("processor");
        let mut decoder = config.import.ffmpeg.clone(); decoder.executable = root.join("ffmpeg");
        for (original, copy, observed, maximum) in [
            (&config.upscayl.executable, processor.executable.clone(), &components.processor, super::MAXIMUM_TOOL_BYTES),
            (&config.import.ffmpeg.executable, decoder.executable.clone(), &components.decoder, super::MAXIMUM_TOOL_BYTES),
            (&config.model.param.path, models.join(&param_name), &components.param, super::MAXIMUM_MODEL_BYTES),
            (&config.model.weights.path, models.join(&weights_name), &components.weights, super::MAXIMUM_MODEL_BYTES),
        ] {
            stopped(started, request, token)?;
            copy_pinned_with_reserve(original, &copy, observed, maximum, token, config.minimum_free_bytes)?;
        }
        if let Some(runtime) = &config.managed_runtime { runtime.stage_with_reserve(root, token, config.minimum_free_bytes)?; }
        make_executable(&processor.executable)?; make_executable(&decoder.executable)?;
        let input = root.join("input.png"); let output = root.join("output.png");
        write_new(&input, &pattern()?)?;
        let input_identity = inspect_png(&input, PIXELS, PIXELS, PNG_CAP)?;
        let mut limits = config.import.tool_limits();
        limits.tool_timeout_milliseconds = stopped(started, request, token)?;
        limits.maximum_tool_output_bytes = 65_536;
        crate::frame_decode::verify_version(&decoder, &limits, token, root)?;
        limits.tool_timeout_milliseconds = stopped(started, request, token)?;
        let input_decoded = crate::frame_decode::decode(&decoder, &limits, token, root, &input, PIXELS, PIXELS)?;
        let guard = crate::cache_v3::storage_guard::StorageGuard::new(root, config.minimum_free_bytes)?;
        let arguments = inference_arguments(config, "input.png", "output.png");
        let processor_started = Instant::now();
        run_tool_isolated_with_limits_guarded(&processor, "upscayl", &arguments, &limits, token,
            GroupPolicy::Own, Some(root), stopped(started, request, token)?, 65_536, &|| guard.poll())
            .map_err(|failure| failure.map_tool(|diagnostic| Error::new(ErrorCategory::Execution,
                format!("native probe failed ({:?}); check selected GPU {}, Vulkan/MoltenVK runtime, model/tool compatibility and retained workspace; cause is not proven and no fallback was attempted",
                    diagnostic.code, config.gpu_id))))?;
        let processor_elapsed_milliseconds = processor_started.elapsed().as_millis() as u64;
        guard.check()?; stopped(started, request, token)?;
        let result = inspect_png(&output, selected.output_width, selected.output_height, PNG_CAP)?;
        limits.tool_timeout_milliseconds = stopped(started, request, token)?;
        let output_decoded = crate::frame_decode::decode(&decoder, &limits, token, root, &output,
            selected.output_width, selected.output_height)?;
        if inspect_png(&output, selected.output_width, selected.output_height, PNG_CAP)? != result
            || identity(&input, PNG_CAP)? != input_identity {
            return Err(invalid("native probe input/output changed during decoding"));
        }
        verify_private_membership(root, &param_name, &weights_name, config)?;
        components.verify(config)?;
        for (copy, expected, maximum) in [
            (&processor.executable, &components.processor, super::MAXIMUM_TOOL_BYTES),
            (&decoder.executable, &components.decoder, super::MAXIMUM_TOOL_BYTES),
        ] {
            if identity(copy, maximum)? != *expected { return Err(invalid("native probe copied tool changed")); }
        }
        if identity(&models.join(&param_name), super::MAXIMUM_MODEL_BYTES)? != components.param
            || identity(&models.join(&weights_name), super::MAXIMUM_MODEL_BYTES)? != components.weights {
            return Err(invalid("native probe copied model changed"));
        }
        stopped(started, request, token)?;
        let report = Report {
            schema: REPORT_SCHEMA.into(), plan: selected, directory: root.clone(),
            input_png_sha256: input_identity.0, output_png_sha256: result.0, output_png_byte_count: result.1,
            input_decoded_rgb24_sha256: input_decoded, output_decoded_rgb24_sha256: output_decoded,
            processor_elapsed_milliseconds, probe_completed: true, native_process_started: true, source_media_used: false,
            native_qualified: false, production_processing_authorized: false,
        };
        let bytes = canonical_json_bytes(&report)?;
        if bytes.len() > 65_536 { return Err(invalid("native probe report exceeds64KiB")); }
        write_new(&root.join("report.json"), &bytes)?;
        Ok(report)
    })();
    if let Err(error) = &attempt {
        let failure = serde_json::json!({"schema":"aniflow.upscayl-native-probe-failure/v1",
            "configuration_sha256":canonical_sha256(config)?,"selected_gpu_id":config.gpu_id,
            "category":error.category(),"detail":error.message().chars().take(2048).collect::<String>(),
            "probe_completed":false,"native_qualified":false,"cause":"unproven"});
        let _ = write_new(&root.join("failure.json"), &canonical_json_bytes(&failure)?);
    }
    attempt
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn synthetic_pattern_is_a_bounded_rgb_png_and_uses_no_input_media() {
        let bytes = pattern().unwrap();
        let reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
        assert_eq!(reader.info().width, 16); assert_eq!(reader.info().height, 16);
        assert_eq!(reader.info().color_type, png::ColorType::Rgb);
    }
    #[test]
    fn cancelled_probe_does_not_observe_tools_or_create_a_directory() {
        let configuration: UpscaylRecoveryConfiguration = serde_json::from_value(serde_json::json!({
            "schema":"aniflow.upscayl-recovery-configuration/v1",
            "import":{"schema":"aniflow.frame-import-configuration/v1",
                "ffmpeg":{"executable":"/missing/ffmpeg","version":"8.0.1","sha256":"a".repeat(64)}},
            "upscayl":{"executable":"/missing/upscayl","version":"2.15.0","sha256":"b".repeat(64)},
            "model":{"name":"realesr-animevideov3","native_scale":4,
                "param":{"path":"/missing/anime.param","sha256":"c".repeat(64)},
                "weights":{"path":"/missing/anime.bin","sha256":"d".repeat(64)}},"output_scale":2
        })).unwrap();
        let root = tempfile::tempdir().unwrap();
        let output = root.path().canonicalize().unwrap().join("probe");
        let request = Request {schema:REQUEST_SCHEMA.into(),configuration,output_directory:output.clone(),timeout_milliseconds:120_000};
        let token = CancellationToken::default(); token.cancel();
        assert!(run(&request, &token).is_err()); assert!(!output.exists());
    }
}
