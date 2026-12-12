use crate::audio_inspection::AudioToolPin;
use crate::frame_import::FrameImportConfiguration;
use crate::video_interpolation::{RifeFrame, RifeFrameIndex};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const REQUEST: &str = "aniflow.cpu-upscale-request/v1";
pub const CONFIGURATION: &str = "aniflow.cpu-upscale-configuration/v1";
pub const OPERATION: &str = "aniflow.cpu-upscale-operation/v1";
pub const REPORT: &str = "aniflow.cpu-upscale-report/v1";
pub const OUTPUT_INDEX: &str = "aniflow.cpu-spatial-index/v1";
pub const PROVIDER: &str = "org.egohygiene.aniflow.cpu-realesrgan";
pub const CHUNK: &str = "aniflow/cpu-realesrgan-chunk";
pub const COLLECT: &str = "aniflow/cpu-realesrgan-collect";
pub const FRAMES_TYPE: &str = "application/vnd.aniflow.cpu-spatial-frames";
pub const REPORT_TYPE: &str = "application/vnd.aniflow.cpu-upscale-report+json";
pub const INDEX_TYPE: &str = "application/vnd.aniflow.cpu-spatial-index+json";
pub const MAX_DOCUMENT: u64 = 67_108_864;
pub const HELPER_BLOB: &str = "67e5232d61e93807f22b052499a733cd348a61a0";

/// Official PyTorch RRDB checkpoints only. NCNN .bin/.param are not convertible
/// by declaration and no arbitrary architecture, download or output rescale exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Model { RealesrganX2plus, RealesrganX4plusAnime6b }
impl Model {
    pub fn scale(self) -> u32 { match self { Self::RealesrganX2plus=>2, Self::RealesrganX4plusAnime6b=>4 } }
    pub fn blocks(self) -> u32 { match self { Self::RealesrganX2plus=>23, Self::RealesrganX4plusAnime6b=>6 } }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuntimePin {
    pub root: PathBuf,
    pub sha256: String,
    pub byte_count: u64,
    pub file_count: u64,
    /// Relative directory under this exact nonsymlink CPython prefix.
    pub site_packages: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Configuration {
    pub schema: String,
    pub import: FrameImportConfiguration,
    pub python: AudioToolPin,
    pub runtime: RuntimePin,
    pub model: Model,
    pub weights: PathBuf,
    pub weights_sha256: String,
    pub tile_size: u32,
    pub frames_per_chunk: u16,
    pub maximum_output_pixels: u64,
    pub maximum_output_frame_bytes: u64,
    pub maximum_working_bytes: u64,
    pub minimum_free_bytes: u64,
    pub chunk_timeout_milliseconds: u64,
    pub maximum_capture_bytes: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub source_video: PathBuf,
    pub frames_directory: PathBuf,
    pub frame_index: PathBuf,
    pub settings: Configuration,
    pub provider_executable: PathBuf,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub source_sha256: String,
    pub source_bytes: u64,
    pub index_sha256: String,
    pub index_bytes: u64,
    pub width: u32,
    pub height: u32,
    pub frame_count: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Work {
    Chunk { ordinal: u64, frames: Vec<RifeFrame> },
    Collect,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    pub schema: String,
    pub settings: Configuration,
    pub source: Source,
    pub work: Work,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrameObservation {
    pub ordinal: u64,
    pub filename: String,
    pub input_sha256: String,
    pub input_decoded_rgb24_sha256: String,
    pub output_sha256: String,
    pub output_bytes: u64,
    pub decoded_rgb24_sha256: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema: String,
    pub operation: Operation,
    pub stage_id: String,
    pub provider_lock_sha256: String,
    pub configuration_sha256: String,
    pub worker_sha256: String,
    pub helper_git_blob: String,
    pub frames: Vec<FrameObservation>,
    /// Contemporary algorithm invocation; not perceptual or host qualification.
    pub backend_qualified: bool,
    pub creative_approved: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialIndex {
    pub schema: String,
    pub source_index: RifeFrameIndex,
    pub model: Model,
    pub output_width: u32,
    pub output_height: u32,
    pub output_profile: String,
    pub frames: Vec<RifeFrame>,
}
