//! Explicit bounded request for the remaining estimate. File paths are inputs,
//! never report fields. Configuration loading uses the existing owner's format.
use super::*;
use crate::provider::decode_json;
use crate::provider_runtime::{ProviderExecutionBounds, ProviderExecutionLimits};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::{Component, PathBuf};
use std::time::Duration;

pub const REQUEST_SCHEMA: &str = "aniflow.upscayl-storage-remaining-request/v1";
pub const MAXIMUM_REQUEST_BYTES: usize = 131_072;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub run_directory: PathBuf,
    pub source_video: PathBuf,
    pub frames_directory: PathBuf,
    pub frame_index: PathBuf,
    pub configuration_file: PathBuf,
    pub provider_executable: PathBuf,
    pub execution_bounds: ProviderExecutionBounds,
    pub estimate: declared::Request,
    pub checkpoint_observation_limits: Limits,
}
fn invalid() -> Error { refusal(ErrorCategory::Configuration, "invalid bounded remaining storage request") }
fn path_supported(path: &Path) -> bool {
    path.is_absolute() && path.to_str().is_some_and(|s| s.len() <= 4096
        && !s.chars().any(char::is_control))
        && path.components().all(|c| matches!(c, Component::RootDir | Component::Prefix(_) | Component::Normal(_)))
}
fn read_bounded(path: &Path, maximum: usize) -> Result<Vec<u8>> {
    let file=crate::audio_inspection::process::open_regular(path).map_err(|_| invalid())?;
    let metadata=file.metadata().map_err(|_| invalid())?;
    if metadata.len()>maximum as u64 {return Err(invalid());}
    let mut bytes=Vec::new();
    file.take(maximum as u64+1).read_to_end(&mut bytes).map_err(|_| invalid())?;
    if bytes.len()>maximum {return Err(invalid());}
    Ok(bytes)
}
impl Request {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        Self::from_json_slice(&read_bounded(path.as_ref(),MAXIMUM_REQUEST_BYTES)?)
    }
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len()>MAXIMUM_REQUEST_BYTES {return Err(invalid());}
        let shape:serde_json::Value=decode_json(bytes,"remaining storage request").map_err(|_| invalid())?;
        if !shape.is_object() || !shape.get("execution_bounds").is_some_and(serde_json::Value::is_object)
            || !shape.get("checkpoint_observation_limits").is_some_and(serde_json::Value::is_object) {
            return Err(invalid());
        }
        let nested=shape.get("estimate").ok_or_else(invalid)?;
        // Preserve the existing declared owner's object/string-enum/explicit
        // nullable requirements. Decode original bytes into Self as well so
        // nested duplicate keys cannot be erased by the shape projection.
        let estimate_bytes=serde_json::to_vec(nested).map_err(|_| invalid())?;
        declared::Request::from_json_slice(&estimate_bytes).map_err(|_| invalid())?;
        let request:Self=decode_json(bytes,"remaining storage request").map_err(|_| invalid())?;
        request.validate()?;
        Ok(request)
    }
    pub fn validate(&self) -> Result<()> {
        if self.schema != REQUEST_SCHEMA || [
            &self.run_directory,&self.source_video,&self.frames_directory,&self.frame_index,
            &self.configuration_file,&self.provider_executable
        ].iter().any(|path| !path_supported(path)) {return Err(invalid());}
        self.checkpoint_observation_limits.validate().map_err(|_| invalid())?;
        self.execution_limits().validate().map_err(|_| invalid())?;
        self.estimate.validate().map_err(|_| invalid())?;
        let c=&self.estimate.existing_frame_claims;
        if c.extracted_frames !=0 || c.extracted_bytes !=0 || c.upscaled_frames !=0 || c.upscaled_bytes !=0 {
            return Err(invalid());
        }
        Ok(())
    }
    fn execution_limits(&self) -> ProviderExecutionLimits {
        let b=self.execution_bounds;
        ProviderExecutionLimits { timeout:Duration::from_millis(b.timeout_milliseconds),
            termination_grace_period:Duration::from_millis(b.termination_grace_milliseconds),
            maximum_stdout_bytes:b.maximum_stdout_bytes,maximum_stderr_bytes:b.maximum_stderr_bytes,
            maximum_artifact_files:b.maximum_artifact_files,maximum_artifact_bytes:b.maximum_artifact_bytes }
    }
    pub fn observe(&self, cancellation: &CancellationToken) -> Result<Report> {
        self.validate()?;
        super::super::check_cancelled(cancellation)?;
        let bytes=read_bounded(&self.configuration_file,65_536)?;
        let configuration=super::super::UpscaylRecoveryConfiguration::from_json_slice(&bytes)
            .map_err(|_| invalid())?;
        let mut current=UpscaylRecoveryRequest::new(&self.source_video,&self.frames_directory,
            &self.frame_index,configuration,&self.provider_executable);
        current.execution_limits=self.execution_limits();
        super::observe(&self.run_directory,&current,self.checkpoint_observation_limits,cancellation)?
            .remaining_estimate(&self.estimate)
    }
}
