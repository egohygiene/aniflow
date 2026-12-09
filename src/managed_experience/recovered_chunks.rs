//! Selected managed dependency bridge for the existing recovered RIFE chunks.
//! Planning never resolves/acquires packages. Native v3 retains every chunk.
use super::{ManagedExperiencePlan, ManagedRifeConfiguration, ResolvedManagedTool};
use crate::destination::{cancelled, invalid, local};
use crate::provider::{canonical_json_bytes, canonical_sha256, decode_json, require_sha256};
use crate::toolchain::managed::{self, ManagedCatalog, ManagedControl, ManagedDownloader,
    ManagedProvider};
use crate::video_interpolation::{chunks, recovered::{RecoveredBinding, RecoveredInput,
    RecoveredRifeRequest}, RIFE_MAXIMUM_FRAMES};
use crate::{CancellationToken, Result};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

pub const REQUEST_SCHEMA: &str = "aniflow.managed-recovered-rife-chunks-request/v1";
pub const PLAN_SCHEMA: &str = "aniflow.managed-recovered-rife-chunks-plan/v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub source: RecoveredBinding,
    pub configuration: ManagedRifeConfiguration,
    pub provider_executable: PathBuf,
    pub output_frames_per_chunk: u64,
}
fn normalized(path: &Path) -> bool {
    path.is_absolute() && path.to_str().is_some_and(|text| text.len() <= 4096 && !text.chars().any(char::is_control)
        && !text.split('/').any(|value| matches!(value, "." | "..")))
        && !path.components().any(|part| matches!(part, Component::CurDir | Component::ParentDir))
}
impl Request {
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 65_536 { return Err(invalid("managed recovered RIFE request exceeds 64 KiB")); }
        // Serde structs can accept positional sequences and unit enums can
        // accept maps. Admit only the published object/string wire shapes.
        let shape: serde_json::Value = decode_json(bytes, "managed recovered RIFE chunks shape")?;
        let root = shape.as_object().ok_or_else(|| invalid("managed recovered RIFE request must be an object"))?;
        let object = |value: Option<&serde_json::Value>| value.is_some_and(serde_json::Value::is_object);
        if !object(root.get("source")) || !object(root.get("configuration")) {
            return Err(invalid("managed recovered RIFE source/configuration must be objects"));
        }
        let configuration = &shape["configuration"];
        if !object(configuration.get("host"))
            || configuration.get("tools").is_some_and(|value| !value.is_object())
            || configuration.get("preset").is_some_and(|value| !value.is_string())
            || configuration["host"].get("operating_system").is_some_and(|value| !value.is_string())
            || configuration["host"].get("architecture").is_some_and(|value| !value.is_string())
        {
            return Err(invalid("managed recovered RIFE configuration requires object records and string enums"));
        }
        if let Some(tools) = configuration.get("tools") {
            if ["rife", "upscayl"].iter().any(|role|
                tools.get(*role).is_some_and(|value| !value.is_object()))
            {
                return Err(invalid("managed recovered RIFE role options must be objects"));
            }
        }
        let value: Self = decode_json(bytes, "managed recovered RIFE chunks request")?;
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> Result<()> {
        self.configuration.validate()?;
        require_sha256(&self.source.carrier_sha256, "managed recovered RIFE carrier")?;
        if self.schema != REQUEST_SCHEMA || !normalized(&self.source.carrier_directory)
            || !normalized(&self.provider_executable)
            || !(2..=256).contains(&self.output_frames_per_chunk)
            || self.output_frames_per_chunk % 2 != 0
            || canonical_json_bytes(self)?.len() > 65_536
        { return Err(invalid("managed recovered RIFE needs exact source/provider paths and an even 2..256 chunk bound")); }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema: String,
    pub request: Request,
    pub request_sha256: String,
    pub source_frame_count: u64,
    pub expected_output_frame_count: u64,
    pub selected_chunk_count: u64,
    pub output_width: u32,
    pub output_height: u32,
    pub provider_sha256: String,
    pub provider_bytes: u64,
    pub dependencies: ManagedExperiencePlan,
    pub native_plan_pending: bool,
    pub native_qualification: String,
    pub ordered_effects: Vec<String>,
}
fn provider_pin(path: &Path) -> Result<(String, u64)> {
    let pin = super::resolve::hash_file(path, true)?;
    if pin.1 > 134_217_728 || crate::frame_io::identity(path, 134_217_728)? != pin {
        return Err(invalid("managed recovered RIFE provider exceeds the native bound or changed"));
    }
    Ok(pin)
}
fn protected(request: &Request, input: &RecoveredInput) -> Vec<PathBuf> {
    let mut paths = vec![request.source.carrier_directory.clone(),
        input.carrier.frames_directory.clone(), request.provider_executable.clone(),
        input.carrier.selection.request.source_video.clone(),
        input.carrier.selection.request.source_index.clone()];
    paths.extend(input.carrier.selection.origins.iter().map(|value| value.run_directory.clone()));
    paths
}
fn counts(source_count: u64, bound: u64) -> Result<(u64, u64)> {
    let output = source_count.checked_mul(2)
        .filter(|count| *count <= RIFE_MAXIMUM_FRAMES)
        .ok_or_else(|| invalid("managed RIFE exceeds the existing full derived-frame domain"))?;
    let chunks = chunks::ranges(output, bound)?.len() as u64;
    Ok((output, chunks))
}
fn describe(request: &Request, input: &RecoveredInput, dependencies: ManagedExperiencePlan,
    provider: (String, u64)) -> Result<Plan>
{
    let source_count = input.carrier.selection.source_index.frames.len() as u64;
    let (output_count, count) = counts(source_count, request.output_frames_per_chunk)?;
    Ok(Plan {
        schema: PLAN_SCHEMA.into(), request: request.clone(),
        request_sha256: canonical_sha256(request)?, source_frame_count: source_count,
        expected_output_frame_count: output_count, selected_chunk_count: count,
        output_width: input.carrier.selection.request.output_width,
        output_height: input.carrier.selection.request.output_height,
        provider_sha256: provider.0, provider_bytes: provider.1, dependencies,
        native_plan_pending: true,
        native_qualification: "not_established; source/dependency observations do not grant native admission, model fidelity or creative review".into(),
        ordered_effects: vec![
            "reobserve exact current recovered carrier and native origin evidence".into(),
            "acquire only selected missing verified RIFE roles when selected run permits it".into(),
            "freeze exact native v2 request and conservatively retain its managed package".into(),
            "delegate chunks, collection, resume and assembly handoff to existing native owners".into(),
        ],
    })
}
/// Read-only: exact source/provider observations and package availability only.
/// Even a ready dependency report does not call resolve_tool or install a cache.
pub fn plan(request: &Request, catalog: &ManagedCatalog, token: &CancellationToken) -> Result<Plan> {
    request.validate()?; cancelled(token)?;
    let input = RecoveredInput::observe(&request.source, token)?;
    let provider = provider_pin(&request.provider_executable)?;
    let paths = protected(request, &input);
    super::guard_cache_separation(&request.configuration.tools, &paths)?;
    let dependencies = super::plan_experience(catalog, &request.configuration.tools, false, true)?;
    let report = describe(request, &input, dependencies, provider.clone())?;
    if RecoveredInput::observe(&request.source, token)? != input
        || provider_pin(&request.provider_executable)? != provider
    { return Err(invalid("managed recovered RIFE source/provider changed during selection planning")); }
    cancelled(token)?; local::bytes(&report)?;
    Ok(report)
}
fn lower(request: &Request, tool: &ResolvedManagedTool) -> Result<chunks::Request> {
    let configuration = super::build_rife(&request.configuration, tool)?;
    let native = chunks::Request {
        schema: chunks::REQUEST_SCHEMA_V2.into(),
        base: RecoveredRifeRequest {
            schema: "aniflow.recovered-rife-request/v1".into(), source: request.source.clone(),
            configuration, provider_executable: request.provider_executable.clone(),
        },
        output_frames_per_chunk: request.output_frames_per_chunk,
    };
    native.validate()?;
    Ok(native)
}
/// Selected acquisition followed by the unchanged native chunk owner. Retained
/// intent contains the exact native pins; resume never uses this managed input.
pub fn run_with<F: FnMut(&crate::PipelineV3RunProgress)>(
    request: &Request, root: &Path, catalog: &ManagedCatalog, downloader: &dyn ManagedDownloader,
    control: &ManagedControl, progress: F,
) -> Result<chunks::Status> {
    request.validate()?; cancelled(&control.cancellation)?;
    local::parent(root)?;
    let before = RecoveredInput::observe(&request.source, &control.cancellation)?;
    let provider = provider_pin(&request.provider_executable)?;
    let mut paths = protected(request, &before); paths.push(root.to_path_buf());
    super::guard_cache_separation(&request.configuration.tools, &paths)?;
    // Reuse pure source/count admission before any acquisition.
    let dependencies = super::plan_experience(catalog, &request.configuration.tools, false, true)?;
    describe(request, &before, dependencies, provider.clone())?;
    let tool = super::resolve_tool(catalog, &request.configuration.tools,
        ManagedProvider::Rife, downloader, control)?;
    cancelled(&control.cancellation)?;
    let native = lower(request, &tool)?;
    if let Some(runtime) = &native.base.configuration.settings.managed_runtime {
        runtime.require_output_disjoint(root)?;
    }
    if RecoveredInput::observe(&request.source, &control.cancellation)? != before
        || provider_pin(&request.provider_executable)? != provider
    { return Err(invalid("managed recovered RIFE source/provider changed before native execution")); }
    // Retention is package lifetime protection, not media acceptance or a
    // completed native run. A subsequent failure leaves its reference intact.
    super::retain_native_configuration(&request.configuration.tools, &tool,
        &canonical_json_bytes(&native)?)?;
    chunks::run(&native, root, &control.cancellation, progress)
}
pub fn run<F: FnMut(&crate::PipelineV3RunProgress)>(
    request: &Request, root: &Path, control: &ManagedControl, progress: F,
) -> Result<chunks::Status> {
    run_with(request, root, &managed::bundled_catalog()?, &managed::HttpsDownloader,
        control, progress)
}

#[cfg(test)]
mod tests;
