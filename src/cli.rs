mod diagnostics;
mod root_help;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use aniflow::audio_alignment::{
    self, AlignmentConfiguration, AlignmentRequest, AudioAlignmentFailure, AudioAlignmentPreflight,
};
use aniflow::audio_inspection::{
    self, AudioInspectionConfiguration, AudioInspectionFailure, AudioInspectionPreflight,
    AudioInspectionRequest,
};
use aniflow::audio_midi::{
    self, AudioMidiFailure, AudioMidiPreflight, MidiConfiguration, MidiRequest,
};
use aniflow::audio_musical::{self, MusicalAnalysisConfiguration, MusicalAnalysisRequest};
use aniflow::audio_signal::{
    self, NativeSignalAnalysisConfiguration, SignalAnalysisConfiguration, SignalAnalysisRequest,
};
use aniflow::audio_transcription::{
    self, AudioTranscriptionFailure, AudioTranscriptionPreflight, TranscriptionConfiguration,
    TranscriptionRequest,
};
use aniflow::temporal::StreamSelection;
use aniflow::timed_text::{
    self, ConversionLoss, ConversionLossKind, ConversionOptions, TimedTextFormat,
};
use aniflow::toolchain::{
    self, AudioInspectionRegistrationRequest, MediaSetupPreparation, MediaSetupRequest,
    ToolchainInventory, ToolchainProbeConfiguration, ToolchainProbeReport, ToolchainProfile,
    ToolchainRegistrationPreparation, ToolchainReport,
};
use aniflow::{
    CommandName, DoctorReport, Error, ErrorCategory, HostResources, MachineEnvelope,
    MediaInspection, PIPELINE_V3_RUN_RECOVERY_SCHEMA_V1, PipelineInputBinding, PipelinePlan,
    PipelinePlanningContext, PipelinePlanningFailure, PipelineV3Plan, PipelineV3ProgressState,
    PipelineV3ResumeRequest, PipelineV3RunManifest, PipelineV3RunOutcome, PipelineV3RunProgress,
    PipelineV3RunRecovery, PipelineV3RunRequest, PipelineV3StageState, PipelineV3Workspace,
    ProgressState, ProviderExecutionLimits, ProviderRegistrationDocument, ProviderRegistry,
    ReconstructionReport, Result, RunOperation, RunOutcome, RunProgress, RunRequest, RunStatus,
    SegmentMode, SegmentOutcome, SegmentPlan, SegmentProgress, SegmentRequest, SideEffect,
    ToolchainPreflightConfiguration,
};
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::Serialize;
use serde_json::Value;

mod amv_advisory;
mod audio_export;
mod audio_gain;
mod audio_policy;
mod audio_processing;
mod audio_publishing;
mod captions;
mod deflicker;
mod delivery;
mod creator_signature;
mod invisible_watermark_lab;
mod final_audio_qc;
mod final_lossless_qc;
mod finishing;
mod watermark;
mod master_finishing;
mod source_video_import;
mod frame_review;
mod gain_video;
mod historical_import;
mod managed;
mod managed_preflight;
mod managed_commands;
mod source_preparation;
mod cpu_upscale;
mod metadata_remux;
mod publishing;
mod recovered;
mod recovered_recipe_v2;
mod recovered_rife;
mod recovery;
mod storage_preflight;
mod storage_remaining;
mod operator_preflight;
mod release_stages;
mod rife;
mod rife_chunks;
mod rife_movie;
mod spatial_carrier;
mod video_export;
mod share;
mod variants;
mod media_bundle;
mod video_lyrics;

#[derive(Debug, Parser)]
#[command(
    name = "aniflow",
    version,
    about = "Define the pipeline once. Transform every frame. Rebuild the experience."
)]
pub struct Cli {
    /// Select human presentation or the versioned JSON contract.
    #[arg(long, global = true, value_enum, default_value_t = OutputFormat::Human)]
    output: OutputFormat,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum OutputFormat {
    Human,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum SegmentModeArgument {
    StreamCopy,
    TranscodeH264Aac,
}

#[derive(Debug, Clone, Args)]
struct StreamArguments {
    /// Input-global moving-video index; required when more than one is present.
    #[arg(long)]
    video_stream: Option<u32>,
    /// Input-global audio index; required when more than one is present.
    #[arg(long, conflicts_with = "no_audio")]
    audio_stream: Option<u32>,
    /// Select no audio; acknowledge omitted audio indices with --discard-stream.
    #[arg(long)]
    no_audio: bool,
    /// Explicitly acknowledge an unselected input-global stream (repeat or comma-separate).
    #[arg(long = "discard-stream", value_delimiter = ',')]
    discard_streams: Vec<u32>,
}

impl From<StreamArguments> for StreamSelection {
    fn from(arguments: StreamArguments) -> Self {
        Self {
            video_stream: arguments.video_stream,
            audio_stream: arguments.audio_stream,
            no_audio: arguments.no_audio,
            discard_streams: arguments.discard_streams,
            audio_extent: None,
        }
    }
}

#[derive(Debug, Subcommand)]
enum TemporalCommands {
    /// Inspect exact source clocks and processing refusals without creating a run.
    Inspect {
        input: PathBuf,
        #[command(flatten)]
        streams: StreamArguments,
    },
}

#[derive(Debug, Subcommand)]
enum VideoCommands {
    /// Explicit native CPU/FP32 chunks using a caller-pinned local runtime and model.
    CpuUpscale { #[command(subcommand)] command:cpu_upscale::Commands },
    /// Freeze selected managed source dependencies/configuration without processing video.
    PrepareSource { #[command(subcommand)] command:source_preparation::Commands },
    /// Copy explicitly selected accepted finishing variants into a fresh local bundle.
    Bundle { #[command(subcommand)] command:media_bundle::BundleCommands },
    /// Coordinate only the explicitly selected native finishing descendants.
    Variants {
        #[command(subcommand)]
        command: variants::VariantsCommands,
    },
    /// Encode a separate complete sharing copy below an exclusive decimal byte cap.
    Share {
        #[command(subcommand)]
        command:share::ShareCommands,
    },
    /// Calculate a declared storage allowance without media, models or state writes.
    UpscaleStorageEstimate(storage_preflight::StorageEstimateArguments),
    /// Estimate remaining storage from current same-run layered acceptance.
    UpscaleStorageRemaining(storage_remaining::RemainingArguments),
    /// Explicit bounded source/storage observations before extraction or acquisition.
    UpscaleStoragePreflight(operator_preflight::StoragePreflightArguments),
    /// Reobserve exact recorded frame/chunk state and conditional measured work.
    UpscaleRecovery {
        #[command(subcommand)]
        command: recovery::RecoveryCommands,
    },
    Stages {
        #[command(subcommand)]
        command: release_stages::StageCommands,
    },
    Advisory {
        #[command(subcommand)]
        command: amv_advisory::AdvisoryCommands,
    },
    Deflicker {
        #[command(subcommand)]
        command: deflicker::DeflickerCommands,
    },
    Recovered {
        #[command(subcommand)]
        command: recovered::RecoveredCommands,
    },
    SpatialCarrier {
        #[command(subcommand)]
        command: spatial_carrier::SpatialCarrierCommands,
    },
    /// Admit an ordinary MP4 to a retained FFV1 master without extraction/upscaling.
    ImportSource {
        #[command(subcommand)]
        command: source_video_import::ImportCommands,
    },
    /// Explicit full-duration restoration/color over a retained clean master.
    MasterFinish {
        #[command(subcommand)]
        command: master_finishing::MasterFinishingCommands,
    },
    /// Selected visible creator text over one accepted clean master.
    Watermark {
        #[command(subcommand)]
        command: watermark::WatermarkCommands,
    },
    /// Fixed caption preview/review/delivery and optional final metadata remux.
    Finishing {
        #[command(subcommand)]
        command: finishing::FinishingCommands,
    },
    HistoricalImport {
        #[command(subcommand)]
        command: historical_import::HistoricalImportCommands,
    },
    /// Actual reviewed-SRT previews and explicitly declared caption candidates.
    Captions {
        #[command(subcommand)]
        command: captions::CaptionCommands,
    },
    /// Plan/run/resume/status for the fixed serial indexed-frame RIFE profile.
    Rife {
        #[command(subcommand)]
        command: rife::RifeCommands,
    },
    /// Inspect or record an explicit prepared-frame review for either recipe entry.
    FrameReview {
        #[command(subcommand)]
        command: frame_review::FrameReviewCommands,
    },
    /// Plan/run/resume a separate metadata-only stream-copy candidate.
    MetadataRemux {
        #[command(subcommand)]
        command: metadata_remux::RemuxCommands,
    },
    /// Import, review and export explicitly supplied timed lyrics; no recognition.
    Lyrics {
        #[command(subcommand)]
        command: video_lyrics::LyricsCommands,
    },
    /// Read accepted final-video evidence; never invoke downstream packaging.
    Completion {
        run_directory: PathBuf,
        /// Omit local paths and private lineage/report evidence from the view.
        #[arg(long)]
        public_summary: bool,
    },
    /// Extract source-bound indexed PNGs for the existing repair/upscale recipe.
    ExtractFrames {
        #[arg(long)]
        source_video: PathBuf,
        #[arg(long)]
        configuration: PathBuf,
        /// Parent for a fresh isolated run, separate from source and tool files.
        #[arg(long, required_unless_present_any = ["plan", "resume_run_directory"], conflicts_with_all = ["plan", "resume_run_directory"])]
        output_directory: Option<PathBuf>,
        /// Resume this exact extraction after freshly checking source and tool pins.
        #[arg(long, conflicts_with = "plan")]
        resume_run_directory: Option<PathBuf>,
        /// Bind source and settings without probing media or creating a run.
        #[arg(long)]
        plan: bool,
    },
    /// Extract source frames or use indexed frames, then apply the configured recipe.
    MusicVideo {
        #[arg(long)]
        source_video: PathBuf,
        /// Required with --frame-index and --configuration for an indexed recipe.
        #[arg(long, requires_all = ["frame_index", "configuration"])]
        frames_directory: Option<PathBuf>,
        /// Required with --frames-directory for an indexed recipe; omit for a source recipe.
        #[arg(long, requires = "frames_directory")]
        frame_index: Option<PathBuf>,
        /// Reuse these accepted Upscayl output ports with indexed input.
        #[arg(long, requires_all = ["frames_directory", "frame_index"])]
        prior_upscale_run_directory: Option<PathBuf>,
        /// Optional closed configuration. Omit for managed source Upscayl defaults.
        #[arg(long)]
        configuration: Option<PathBuf>,
        #[command(flatten)]
        managed: managed::ManagedSourceArguments,
        /// Parent for a fresh isolated recipe, separate from source files.
        #[arg(long, required_unless_present_any = ["plan", "resume_run_directory"], conflicts_with_all = ["plan", "resume_run_directory"])]
        output_directory: Option<PathBuf>,
        /// Resume this exact recipe using its existing child runs.
        #[arg(long, conflicts_with = "plan")]
        resume_run_directory: Option<PathBuf>,
        /// Observe source/storage before acquisition or processing; needs --output-directory.
        #[arg(long, requires = "output_directory", conflicts_with_all = ["plan", "resume_run_directory", "frames_directory", "frame_index", "prior_upscale_run_directory"])]
        storage_preflight: bool,
        /// Cooperative whole source/storage observation deadline; default 120000 ms.
        #[arg(long, requires = "storage_preflight")]
        preflight_timeout_milliseconds: Option<u64>,
        /// Aggregate source-observer stdout/stderr budget; default 67108864 bytes.
        #[arg(long, requires = "storage_preflight")]
        preflight_capture_bytes: Option<u64>,
        /// Preview selected steps and explicit deferred plans without launching tools.
        #[arg(long)]
        plan: bool,
    },
    /// Inspect a recipe and its child-run evidence without launching tools.
    MusicVideoStatus { run_directory: PathBuf },
    /// Assemble verified indexed frames into a lossless master and H.264 delivery.
    AssembleFrames {
        #[arg(long)]
        source_video: PathBuf,
        #[arg(long)]
        frames_directory: PathBuf,
        #[arg(long)]
        frame_index: PathBuf,
        #[arg(long)]
        configuration: PathBuf,
        /// Parent for a fresh run, separate from all source and frame files.
        #[arg(long, required_unless_present_any = ["plan", "resume_run_directory"], conflicts_with_all = ["plan", "resume_run_directory"])]
        output_directory: Option<PathBuf>,
        /// Resume this exact run after freshly checking all source and tool pins.
        #[arg(long, conflicts_with = "plan")]
        resume_run_directory: Option<PathBuf>,
        /// Resolve both stages and bounds without launching tools or creating a run.
        #[arg(long)]
        plan: bool,
    },
    /// Upscale a bounded indexed frame set with run-local per-frame recovery.
    UpscaleFrames {
        #[arg(long)]
        source_video: PathBuf,
        #[arg(long)]
        frames_directory: PathBuf,
        #[arg(long)]
        frame_index: PathBuf,
        #[arg(long)]
        configuration: PathBuf,
        /// Parent for a fresh run, separate from all source/model files.
        #[arg(long, required_unless_present_any = ["plan", "resume_run_directory"], conflicts_with_all = ["plan", "resume_run_directory"])]
        output_directory: Option<PathBuf>,
        /// Resume this exact run after freshly checking all source and tool pins.
        #[arg(long, conflicts_with = "plan")]
        resume_run_directory: Option<PathBuf>,
        /// Resolve exact frame stages and resource admission without tool execution.
        #[arg(long)]
        plan: bool,
    },
    /// Upscale one bounded excerpt into separate preview PNGs on its original frame grid.
    UpscalePreview {
        #[arg(long)]
        source_video: PathBuf,
        #[arg(long)]
        frames_directory: PathBuf,
        #[arg(long)]
        frame_index: PathBuf,
        #[arg(long)]
        configuration: PathBuf,
        /// One inclusive one-based FIRST:LAST interval, at most 256 frames and 10 seconds.
        #[arg(long, value_name = "FIRST:LAST")]
        range: aniflow::frame_selection::InclusiveFrameRange,
        /// Parent for a separate preview run, outside all source/model files.
        #[arg(long, required_unless_present_any = ["plan", "resume_run_directory"], conflicts_with_all = ["plan", "resume_run_directory"])]
        output_directory: Option<PathBuf>,
        /// Resume this exact excerpt with the same target, settings and original frame range.
        #[arg(long, conflicts_with = "plan")]
        resume_run_directory: Option<PathBuf>,
        /// Resolve excerpt identities, original timing and bounds without launching tools.
        #[arg(long)]
        plan: bool,
    },
    /// Import a complete PNG workspace, then repair explicit ranges with a selected profile.
    RepairFrames {
        #[arg(long)]
        source_video: PathBuf,
        #[arg(long)]
        frames_directory: PathBuf,
        #[arg(long)]
        frame_index: PathBuf,
        #[arg(long)]
        configuration: PathBuf,
        /// Inclusive one-based FIRST:LAST positions, not filename numbers (repeatable).
        #[arg(long = "range", value_name = "FIRST:LAST", required = true)]
        ranges: Vec<String>,
        /// Parent for a new isolated run, never an existing frame workspace.
        #[arg(long, required_unless_present_any = ["plan", "resume_run_directory"], conflicts_with_all = ["plan", "resume_run_directory"])]
        output_directory: Option<PathBuf>,
        /// Resume the exact named allenk run; generic repair remains fresh-run only.
        #[arg(long, conflicts_with = "plan")]
        resume_run_directory: Option<PathBuf>,
        /// Resolve both stages and bounds without launching tools or creating a run.
        #[arg(long)]
        plan: bool,
    },
    /// Import a complete declared PNG workspace into a new immutable run stage.
    ImportFrames {
        #[arg(long)]
        source_video: PathBuf,
        #[arg(long)]
        frames_directory: PathBuf,
        #[arg(long)]
        frame_index: PathBuf,
        #[arg(long)]
        configuration: PathBuf,
        /// Parent for a new isolated run, never an existing frame workspace.
        #[arg(long, required_unless_present = "plan")]
        output_directory: Option<PathBuf>,
        /// Resolve identities and bounds without launching FFmpeg or creating a run.
        #[arg(long)]
        plan: bool,
    },
    /// Preview inclusive one-based frame ranges from an existing index; never edits frames.
    FrameSelectionPlan {
        /// Existing aniflow.rife-frame-index/v1 JSON; no RIFE tool/configuration is needed.
        #[arg(long)]
        frame_index: PathBuf,
        /// Inclusive one-based FIRST:LAST positions, not filename numbers (repeatable).
        #[arg(long = "range", value_name = "FIRST:LAST", required = true)]
        ranges: Vec<String>,
    },
    /// Plan serial RIFE interpolation from explicit frame evidence; never launches tools.
    InterpolationPlan {
        #[arg(long)]
        configuration: PathBuf,
        #[arg(long)]
        frame_index: PathBuf,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum SideEffectArgument {
    FilesystemRead,
    FilesystemWrite,
    EnvironmentRead,
    Subprocess,
    Network,
    Ai,
    Gpu,
    Publish,
}

#[derive(Debug, Clone, Copy, Args)]
struct ProviderLimitArguments {
    /// Maximum provider runtime before termination.
    #[arg(long, default_value_t = 21_600)]
    provider_timeout_seconds: u64,
    /// Grace period between provider termination and forced termination.
    #[arg(long, default_value_t = 2_000)]
    provider_termination_grace_milliseconds: u64,
    /// Maximum captured provider stdout bytes.
    #[arg(long, default_value_t = 67_108_864)]
    maximum_stdout_bytes: u64,
    /// Maximum captured provider stderr bytes.
    #[arg(long, default_value_t = 67_108_864)]
    maximum_stderr_bytes: u64,
    /// Maximum files accepted across provider artifacts.
    #[arg(long, default_value_t = 1_000_000)]
    maximum_artifact_files: u64,
    /// Maximum bytes accepted across provider artifacts.
    #[arg(long, default_value_t = 1_099_511_627_776)]
    maximum_artifact_bytes: u64,
}

#[derive(Debug, Clone, Copy, Args)]
struct AudioLimitArguments {
    #[arg(long, default_value_t = 600)]
    provider_timeout_seconds: u64,
    #[arg(long, default_value_t = 2_000)]
    provider_termination_grace_milliseconds: u64,
    #[arg(long, default_value_t = 1_048_576)]
    maximum_stdout_bytes: u64,
    #[arg(long, default_value_t = 1_048_576)]
    maximum_stderr_bytes: u64,
    #[arg(long)]
    maximum_artifact_files: Option<u64>,
    /// Maximum bytes including temporary staging; defaults to the selected audio profile.
    #[arg(long)]
    maximum_artifact_bytes: Option<u64>,
}

impl From<AudioLimitArguments> for ProviderExecutionLimits {
    fn from(arguments: AudioLimitArguments) -> Self {
        ProviderLimitArguments {
            provider_timeout_seconds: arguments.provider_timeout_seconds,
            provider_termination_grace_milliseconds: arguments
                .provider_termination_grace_milliseconds,
            maximum_stdout_bytes: arguments.maximum_stdout_bytes,
            maximum_stderr_bytes: arguments.maximum_stderr_bytes,
            maximum_artifact_files: arguments.maximum_artifact_files.unwrap_or(8),
            maximum_artifact_bytes: arguments.maximum_artifact_bytes.unwrap_or(288_358_400),
        }
        .into()
    }
}

impl AudioLimitArguments {
    fn midi(self) -> ProviderExecutionLimits {
        let mut limits: ProviderExecutionLimits = self.into();
        let defaults = audio_midi::default_execution_limits();
        limits.maximum_artifact_bytes = self
            .maximum_artifact_bytes
            .unwrap_or(defaults.maximum_artifact_bytes);
        limits.maximum_artifact_files = self
            .maximum_artifact_files
            .unwrap_or(defaults.maximum_artifact_files);
        limits
    }

    fn alignment(self) -> ProviderExecutionLimits {
        let mut limits: ProviderExecutionLimits = self.into();
        limits.maximum_artifact_bytes = self
            .maximum_artifact_bytes
            .unwrap_or_else(|| audio_alignment::default_execution_limits().maximum_artifact_bytes);
        limits.maximum_artifact_files = self
            .maximum_artifact_files
            .unwrap_or_else(|| audio_alignment::default_execution_limits().maximum_artifact_files);
        limits
    }

    fn transcription(self) -> ProviderExecutionLimits {
        let mut limits: ProviderExecutionLimits = self.into();
        limits.maximum_artifact_bytes = self.maximum_artifact_bytes.unwrap_or_else(|| {
            audio_transcription::default_execution_limits().maximum_artifact_bytes
        });
        limits
    }
}

impl From<ProviderLimitArguments> for ProviderExecutionLimits {
    fn from(arguments: ProviderLimitArguments) -> Self {
        Self {
            timeout: Duration::from_secs(arguments.provider_timeout_seconds),
            termination_grace_period: Duration::from_millis(
                arguments.provider_termination_grace_milliseconds,
            ),
            maximum_stdout_bytes: arguments.maximum_stdout_bytes,
            maximum_stderr_bytes: arguments.maximum_stderr_bytes,
            maximum_artifact_files: arguments.maximum_artifact_files,
            maximum_artifact_bytes: arguments.maximum_artifact_bytes,
        }
    }
}

impl From<SideEffectArgument> for SideEffect {
    fn from(value: SideEffectArgument) -> Self {
        match value {
            SideEffectArgument::FilesystemRead => Self::FilesystemRead,
            SideEffectArgument::FilesystemWrite => Self::FilesystemWrite,
            SideEffectArgument::EnvironmentRead => Self::EnvironmentRead,
            SideEffectArgument::Subprocess => Self::Subprocess,
            SideEffectArgument::Network => Self::Network,
            SideEffectArgument::Ai => Self::Ai,
            SideEffectArgument::Gpu => Self::Gpu,
            SideEffectArgument::Publish => Self::Publish,
        }
    }
}

fn parse_pipeline_input_binding(value: &str) -> std::result::Result<PipelineInputBinding, String> {
    let (artifact_id, path) = value
        .split_once('=')
        .ok_or_else(|| "expected ARTIFACT_ID=PATH".to_owned())?;
    if artifact_id.is_empty() {
        return Err("artifact id cannot be empty".to_owned());
    }
    if path.is_empty() {
        return Err("input path cannot be empty".to_owned());
    }
    Ok(PipelineInputBinding::new(artifact_id, path))
}

impl From<SegmentModeArgument> for SegmentMode {
    fn from(value: SegmentModeArgument) -> Self {
        match value {
            SegmentModeArgument::StreamCopy => Self::StreamCopy,
            SegmentModeArgument::TranscodeH264Aac => Self::TranscodeH264Aac,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Presentation {
    Human,
    Machine,
    LegacyInspectJson,
}

type CommandResult<T> = std::result::Result<T, CommandFailure>;

#[derive(Debug)]
struct CommandFailure {
    error: Error,
    planning: Option<Box<PipelinePlanningFailure>>,
    pipeline_v3_recovery: Option<Box<PipelineV3RunRecovery>>,
    music_video_recovery: Option<Box<aniflow::music_video_recipe::MusicVideoRecovery>>,
    audio_preflight: Option<Box<AudioInspectionPreflight>>,
    transcription_preflight: Option<Box<AudioTranscriptionPreflight>>,
    alignment_preflight: Option<Box<AudioAlignmentPreflight>>,
    midi_preflight: Option<Box<AudioMidiPreflight>>,
    timed_text_losses: Option<Vec<ConversionLoss>>,
    toolchain_report: Option<Box<ToolchainReport>>,
    toolchain_probe_report: Option<Box<ToolchainProbeReport>>,
    toolchain_registration_preparation: Option<Box<ToolchainRegistrationPreparation>>,
    media_setup_preparation: Option<Box<MediaSetupPreparation>>,
}

impl From<Error> for CommandFailure {
    fn from(error: Error) -> Self {
        Self {
            error,
            planning: None,
            pipeline_v3_recovery: None,
            music_video_recovery: None,
            audio_preflight: None,
            transcription_preflight: None,
            alignment_preflight: None,
            midi_preflight: None,
            timed_text_losses: None,
            toolchain_report: None,
            toolchain_probe_report: None,
            toolchain_registration_preparation: None,
            media_setup_preparation: None,
        }
    }
}

impl From<PipelinePlanningFailure> for CommandFailure {
    fn from(planning: PipelinePlanningFailure) -> Self {
        Self {
            error: Error::new(planning.category(), planning.message.clone()),
            planning: Some(Box::new(planning)),
            pipeline_v3_recovery: None,
            music_video_recovery: None,
            audio_preflight: None,
            transcription_preflight: None,
            alignment_preflight: None,
            midi_preflight: None,
            timed_text_losses: None,
            toolchain_report: None,
            toolchain_probe_report: None,
            toolchain_registration_preparation: None,
            media_setup_preparation: None,
        }
    }
}

impl CommandFailure {
    fn music_video(error: Error, run_directory: Option<PathBuf>) -> Self {
        let mut failure = Self::from(error);
        failure.music_video_recovery = run_directory.map(|run_directory| {
            Box::new(aniflow::music_video_recipe::MusicVideoRecovery {
                schema: aniflow::music_video_recipe::MUSIC_VIDEO_RECOVERY_SCHEMA_V1.to_owned(),
                run_directory,
            })
        });
        failure
    }

    fn pipeline_v3(error: Error, run_directory: Option<PathBuf>) -> Self {
        Self {
            error,
            planning: None,
            pipeline_v3_recovery: run_directory.map(pipeline_v3_recovery).map(Box::new),
            music_video_recovery: None,
            audio_preflight: None,
            transcription_preflight: None,
            alignment_preflight: None,
            midi_preflight: None,
            timed_text_losses: None,
            toolchain_report: None,
            toolchain_probe_report: None,
            toolchain_registration_preparation: None,
            media_setup_preparation: None,
        }
    }
}

impl From<AudioInspectionFailure> for CommandFailure {
    fn from(failure: AudioInspectionFailure) -> Self {
        Self {
            error: failure.error,
            planning: failure.planning,
            pipeline_v3_recovery: None,
            music_video_recovery: None,
            audio_preflight: failure.preflight,
            transcription_preflight: None,
            alignment_preflight: None,
            midi_preflight: None,
            timed_text_losses: None,
            toolchain_report: None,
            toolchain_probe_report: None,
            toolchain_registration_preparation: None,
            media_setup_preparation: None,
        }
    }
}

impl From<AudioTranscriptionFailure> for CommandFailure {
    fn from(failure: AudioTranscriptionFailure) -> Self {
        Self {
            error: failure.error,
            planning: failure.planning,
            pipeline_v3_recovery: None,
            music_video_recovery: None,
            audio_preflight: failure.inspection_preflight,
            transcription_preflight: failure.preflight,
            alignment_preflight: None,
            midi_preflight: None,
            timed_text_losses: None,
            toolchain_report: None,
            toolchain_probe_report: None,
            toolchain_registration_preparation: None,
            media_setup_preparation: None,
        }
    }
}

impl From<AudioAlignmentFailure> for CommandFailure {
    fn from(failure: AudioAlignmentFailure) -> Self {
        Self {
            error: failure.error,
            planning: failure.planning,
            pipeline_v3_recovery: None,
            music_video_recovery: None,
            audio_preflight: failure.inspection_preflight,
            transcription_preflight: None,
            alignment_preflight: failure.preflight,
            midi_preflight: None,
            timed_text_losses: None,
            toolchain_report: None,
            toolchain_probe_report: None,
            toolchain_registration_preparation: None,
            media_setup_preparation: None,
        }
    }
}

impl From<AudioMidiFailure> for CommandFailure {
    fn from(failure: AudioMidiFailure) -> Self {
        Self {
            error: failure.error,
            planning: failure.planning,
            pipeline_v3_recovery: None,
            music_video_recovery: None,
            audio_preflight: failure.inspection_preflight,
            transcription_preflight: None,
            alignment_preflight: None,
            midi_preflight: failure.preflight,
            timed_text_losses: None,
            toolchain_report: None,
            toolchain_probe_report: None,
            toolchain_registration_preparation: None,
            media_setup_preparation: None,
        }
    }
}

impl From<timed_text::ConversionFailure> for CommandFailure {
    fn from(failure: timed_text::ConversionFailure) -> Self {
        Self {
            error: failure.error,
            planning: None,
            pipeline_v3_recovery: None,
            music_video_recovery: None,
            audio_preflight: None,
            transcription_preflight: None,
            alignment_preflight: None,
            midi_preflight: None,
            timed_text_losses: Some(failure.losses),
            toolchain_report: None,
            toolchain_probe_report: None,
            toolchain_registration_preparation: None,
            media_setup_preparation: None,
        }
    }
}

#[derive(Debug, Subcommand)]
enum TimedTextCommands {
    /// List the bounded read/write subsets supported by this version.
    Formats,
    /// Convert synthetic or explicitly selected text into a new output package.
    Convert {
        /// Source text or normalized JSON document; never modified.
        #[arg(long)]
        input: PathBuf,
        /// Source format: plain, lrc, srt, webvtt, ttml, or json.
        #[arg(long)]
        from: String,
        /// Target format: plain, lrc, srt, webvtt, ttml, or json.
        #[arg(long)]
        to: String,
        /// Exact new directory to create; existing paths are refused.
        #[arg(long)]
        output_directory: PathBuf,
        /// Bounded import-context JSON with explicit provenance and optional audio binding.
        #[arg(long)]
        context: Option<PathBuf>,
        /// Explicit allowed loss kinds, comma-separated or repeated (snake_case).
        #[arg(long, value_delimiter = ',')]
        allow_loss: Vec<String>,
    },
}

#[derive(Debug, Clone, Args)]
struct ToolchainArguments {
    /// Explicit toolchain profile JSON; never installs or executes its tools.
    #[arg(long)]
    profile: PathBuf,
    /// Explicit inventory JSON with caller-supplied local tool facts.
    #[arg(long)]
    inventory: PathBuf,
    /// Select a capability ID (repeatable); omitted selection uses the core profile.
    #[arg(long = "capability", value_name = "ID")]
    capabilities: Vec<String>,
}

#[derive(Debug, Subcommand)]
enum ToolchainCommands {
    /// Manage verified, self-contained external tools and models.
    Managed(managed_commands::ManagedCommandArguments),
    /// Write selected ready inert configurations to a new private local package.
    PackageWorkflow {
        #[arg(long)]
        configuration: PathBuf,
        #[arg(long)]
        output_directory: PathBuf,
    },
    /// Verify exact retained package bytes; optionally compare current dependencies.
    InspectWorkflowBundle {
        #[arg(long)]
        directory: PathBuf,
        #[arg(long)]
        manifest_sha256: String,
        #[arg(long)]
        reobserve_dependencies: bool,
    },
    /// Prepare all explicitly selected workflow roles without media/process/install work.
    PrepareWorkflow {
        #[arg(long)]
        configuration: PathBuf,
    },
    /// Inspect selected core extraction/assembly prerequisites without media or execution.
    PrepareCore {
        #[arg(long)]
        configuration: PathBuf,
    },
    /// Inspect all explicitly selected publishing prerequisites without launching tools.
    PreparePublishing {
        #[arg(long)]
        configuration: PathBuf,
    },
    /// Prepare a selected repair or upscale configuration without applying it.
    PrepareMedia {
        /// Closed setup request with explicit profile, inventory and dependency mappings.
        #[arg(long)]
        configuration: PathBuf,
    },
    /// Prepare reviewable native audio registration documents without applying them.
    PrepareRegistration {
        /// Closed setup request with explicit tool mappings, adapter identity and source declaration.
        #[arg(long)]
        configuration: PathBuf,
    },
    /// Execute explicit bounded tool probes without writing inventory or registering providers.
    Probe {
        /// Exact probe configuration JSON with explicit executable paths and identities.
        #[arg(long)]
        configuration: PathBuf,
    },
    /// Compare explicit profiles and inventory offline without executing tools.
    Doctor {
        #[command(flatten)]
        arguments: ToolchainArguments,
    },
    /// Print reviewable setup actions without installing, registering, or downloading.
    Plan {
        #[command(flatten)]
        arguments: ToolchainArguments,
    },
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Explicit generated support metadata without media/provider work or upload.
    Diagnostics {
        #[command(subcommand)]
        command: diagnostics::DiagnosticsCommands,
    },
    /// Describe versioned native/library interfaces without probing or launching tools.
    ReleaseContract,
    /// Check explicitly selected delivery profiles over current accepted media.
    Delivery {
        #[command(subcommand)]
        command: delivery::DeliveryCommands,
    },
    /// Plan optional video-finishing operations from explicit imported evidence.
    Video {
        #[command(subcommand)]
        command: VideoCommands,
    },
    /// Inspect toolchain inventories, prepare setup plans, or explicitly probe tools.
    Toolchain {
        #[command(subcommand)]
        command: ToolchainCommands,
    },
    /// Inspect or explicitly manage an owned local Pipeline v3 cache.
    Cache {
        #[command(subcommand)]
        command: CacheCommands,
    },
    /// Inspect exact rational timing and explicit stream-support decisions.
    Temporal {
        #[command(subcommand)]
        command: TemporalCommands,
    },
    /// Convert lyrics and timed text with explicit loss reports.
    TimedText {
        #[command(subcommand)]
        command: TimedTextCommands,
    },
    /// Inspect bounded PCM16 WAV sources with explicitly pinned local tools.
    Audio {
        #[command(subcommand)]
        command: Box<AudioCommands>,
    },
    /// Verify required runtime dependencies.
    Doctor {
        /// Also verify every enabled tool required by this pipeline.
        #[arg(long)]
        pipeline: Option<PathBuf>,
    },
    /// Inspect a source video with ffprobe.
    Inspect {
        /// Source video to inspect.
        input: PathBuf,
        /// Compatibility alias for `--output json`.
        #[arg(long, hide = true)]
        json: bool,
        #[command(flatten)]
        streams: StreamArguments,
    },
    /// Print the stages that would execute without modifying media.
    Plan {
        /// Source video to process.
        #[arg(long)]
        input: PathBuf,
        /// Pipeline YAML file.
        #[arg(long)]
        pipeline: PathBuf,
        #[command(flatten)]
        streams: StreamArguments,
    },
    /// Resolve a Pipeline v3 configuration without executing providers or writing artifacts.
    PlanV3 {
        /// Pipeline v3 YAML file.
        #[arg(long)]
        pipeline: PathBuf,
        /// Bind one declared input artifact to a local file or directory.
        #[arg(
            long,
            value_name = "ARTIFACT_ID=PATH",
            value_parser = parse_pipeline_input_binding
        )]
        input: Vec<PipelineInputBinding>,
        /// Explicit portable provider registration document.
        #[arg(long)]
        provider_registration: Vec<PathBuf>,
        /// Bind explicit audio stages to an offline toolchain preflight JSON; never probes tools.
        #[arg(long)]
        toolchain_preflight: Option<PathBuf>,
        /// Observed logical CPU threads available to providers.
        #[arg(long)]
        host_cpu_threads: u16,
        /// Observed host memory available to providers, in MiB.
        #[arg(long)]
        host_memory_mib: u64,
        /// Observed host storage available to providers, in MiB.
        #[arg(long)]
        host_storage_mib: u64,
        /// Declare that a GPU is available on the host.
        #[arg(long)]
        host_gpu_available: bool,
        /// Declare that network access is available on the host.
        #[arg(long)]
        host_network_available: bool,
        /// Authorize one provider side effect during later execution.
        #[arg(long, value_enum)]
        allow_side_effect: Vec<SideEffectArgument>,
        /// Require resolution to reject network-dependent providers.
        #[arg(long)]
        offline: bool,
    },
    /// Plan and execute a new content-aware Pipeline v3 run.
    RunV3 {
        /// Pipeline v3 YAML file.
        #[arg(long)]
        pipeline: PathBuf,
        /// Bind one declared input artifact to a local file or directory.
        #[arg(
            long,
            value_name = "ARTIFACT_ID=PATH",
            value_parser = parse_pipeline_input_binding
        )]
        input: Vec<PipelineInputBinding>,
        /// Explicit portable provider registration document.
        #[arg(long)]
        provider_registration: Vec<PathBuf>,
        /// Check an explicit offline toolchain preflight JSON before running its bound audio stages.
        #[arg(long)]
        toolchain_preflight: Option<PathBuf>,
        /// Observed logical CPU threads available to providers.
        #[arg(long)]
        host_cpu_threads: u16,
        /// Observed host memory available to providers, in MiB.
        #[arg(long)]
        host_memory_mib: u64,
        /// Observed host storage available to providers, in MiB.
        #[arg(long)]
        host_storage_mib: u64,
        /// Declare that a GPU is available on the host.
        #[arg(long)]
        host_gpu_available: bool,
        /// Declare that network access is available on the host.
        #[arg(long)]
        host_network_available: bool,
        /// Authorize one provider side effect during execution.
        #[arg(long, value_enum)]
        allow_side_effect: Vec<SideEffectArgument>,
        /// Reject network-dependent providers.
        #[arg(long)]
        offline: bool,
        /// Parent directory for the new Pipeline v3 run.
        #[arg(long)]
        output_directory: Option<PathBuf>,
        /// Explicit JSON cache policy; absent means no cross-run cache access.
        #[arg(long)]
        cache_policy: Option<PathBuf>,
        /// Force this stage and its dependents to execute; repeat for multiple roots.
        #[arg(long)]
        rerun_stage: Vec<String>,
        #[command(flatten)]
        provider_limits: ProviderLimitArguments,
    },
    /// Start a new isolated pipeline run.
    Run {
        /// Source video to process.
        #[arg(long)]
        input: PathBuf,
        /// Pipeline YAML file.
        #[arg(long)]
        pipeline: PathBuf,
        /// Parent directory for the new run.
        #[arg(long = "output-directory", visible_alias = "output-dir")]
        output_directory: Option<PathBuf>,
        #[command(flatten)]
        streams: StreamArguments,
    },
    /// Continue an interrupted or failed run.
    Resume {
        /// Existing aniflow run directory.
        run_directory: PathBuf,
    },
    /// Resume a Pipeline v3 run from compatible content-addressed checkpoints.
    ResumeV3 {
        /// Existing Pipeline v3 run directory.
        run_directory: PathBuf,
        /// Rebind one declared input artifact to a local file or directory.
        #[arg(
            long,
            required = true,
            value_name = "ARTIFACT_ID=PATH",
            value_parser = parse_pipeline_input_binding
        )]
        input: Vec<PipelineInputBinding>,
        /// Explicit portable provider registration document.
        #[arg(long, required = true)]
        provider_registration: Vec<PathBuf>,
        /// Recheck the same explicit toolchain preflight JSON when resuming a bound run.
        #[arg(long)]
        toolchain_preflight: Option<PathBuf>,
        /// Explicit JSON cache policy; absent means no cross-run cache access.
        #[arg(long)]
        cache_policy: Option<PathBuf>,
        /// Force this stage and its dependents to execute; repeat for multiple roots.
        #[arg(long)]
        rerun_stage: Vec<String>,
        #[command(flatten)]
        provider_limits: ProviderLimitArguments,
    },
    /// Display stage and artifact status for a run.
    Status {
        /// Existing aniflow run directory.
        run_directory: PathBuf,
    },
    /// Display immutable Pipeline v3 run state without modifying the workspace.
    StatusV3 {
        /// Existing Pipeline v3 run directory.
        run_directory: PathBuf,
    },
    /// Plan, execute, resume, or reconstruct a short-segment workflow.
    Segment {
        #[command(subcommand)]
        command: SegmentCommands,
    },
}

#[derive(Debug, Subcommand)]
enum CacheCommands {
    /// Read the owned namespace inventory without mutation or acceptance claims.
    Inspect {
        #[arg(long)]
        policy: PathBuf,
    },
    /// Remove one sealed owned cache entry under exclusive access.
    Invalidate {
        #[arg(long)]
        policy: PathBuf,
        #[arg(long)]
        key: String,
    },
    /// Preview retention; --apply explicitly authorizes bounded deletion.
    Prune {
        #[arg(long)]
        policy: PathBuf,
        #[arg(long)]
        apply: bool,
    },
}

#[derive(Debug, Args)]
struct AudioSourceArguments {
    /// Immutable PCM16 WAV source (original mix when selecting a stem).
    #[arg(long)]
    input: PathBuf,
    /// JSON configuration with exact FFmpeg/ffprobe paths, versions, and digests.
    #[arg(long)]
    configuration: PathBuf,
    /// Completed Pipeline v3 separation workspace containing the selected stem.
    #[arg(long, requires_all = ["stem_stage", "stem_id"])]
    stem_run: Option<PathBuf>,
    /// Exact accepted separation stage identity.
    #[arg(long, requires = "stem_run")]
    stem_stage: Option<String>,
    /// Exact declared stem artifact identity; no inferred instrument names.
    #[arg(long, requires = "stem_run")]
    stem_id: Option<String>,
    /// Explicit zero-based channels. This profile requires all channels in order.
    #[arg(long, value_delimiter = ',', num_args = 1, requires = "stem_run")]
    stem_channels: Option<Vec<u16>>,
    /// Start of the selected half-open stem frame range; currently must be zero.
    #[arg(long, requires_all = ["stem_run", "stem_end_frame"])]
    stem_start_frame: Option<u64>,
    /// Exclusive end of the range; currently must equal the full stem frame count.
    #[arg(long, requires_all = ["stem_run", "stem_start_frame"])]
    stem_end_frame: Option<u64>,
    /// Maximum duration difference in milliseconds (0–20; defaults to 20).
    #[arg(long, value_parser = clap::value_parser!(u16).range(0..=20), requires = "stem_run")]
    stem_duration_tolerance_milliseconds: Option<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum AudioAnalysisKind {
    Technical,
    Signal,
    Musical,
    Transcription,
    LyricsAlignment,
    MidiCandidates,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum AudioEstimateKind {
    Signal,
    Musical,
}

#[derive(Debug, Args)]
struct AudioAnalysisSelectionArguments {
    /// Select technical, signal, musical, transcription, reviewed lyrics, or MIDI candidates.
    #[arg(long, value_enum, default_value_t = AudioAnalysisKind::Technical)]
    analysis: AudioAnalysisKind,
    /// Versioned signal settings, required when --analysis signal is selected.
    #[arg(
        long,
        required_if_eq("analysis", "signal"),
        conflicts_with_all = ["musical_configuration", "transcription_configuration", "alignment_configuration", "lyrics", "midi_configuration"]
    )]
    signal_configuration: Option<PathBuf>,
    /// Exact local analyzer settings, required for --analysis musical.
    #[arg(
        long,
        required_if_eq("analysis", "musical"),
        conflicts_with_all = ["signal_configuration", "transcription_configuration", "alignment_configuration", "lyrics", "midi_configuration"]
    )]
    musical_configuration: Option<PathBuf>,
    /// Pinned local speech tool/model settings, required for transcription.
    #[arg(long, required_if_eq("analysis", "transcription"), conflicts_with_all = ["signal_configuration", "musical_configuration", "alignment_configuration", "lyrics", "midi_configuration"])]
    transcription_configuration: Option<PathBuf>,
    /// Pinned offline alignment configuration, required for lyrics-alignment.
    #[arg(long, required_if_eq("analysis", "lyrics-alignment"), requires = "lyrics", conflicts_with_all = ["signal_configuration", "musical_configuration", "transcription_configuration", "midi_configuration"])]
    alignment_configuration: Option<PathBuf>,
    /// Explicitly reviewed timed-text JSON; never modified.
    #[arg(
        long,
        required_if_eq("analysis", "lyrics-alignment"),
        requires = "alignment_configuration"
    )]
    lyrics: Option<PathBuf>,
    /// Pinned local note/model settings, required for midi-candidates.
    #[arg(long, required_if_eq("analysis", "midi-candidates"), conflicts_with_all = ["signal_configuration", "musical_configuration", "transcription_configuration", "alignment_configuration", "lyrics"])]
    midi_configuration: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
enum AudioCommands {
    /// Extract probabilistic note candidates and export a declared MIDI subset.
    Midi {
        #[command(subcommand)]
        command: MidiCommands,
    },
    /// Propose alignment timing for reviewed lyrics and export candidate cues.
    Lyrics {
        #[command(subcommand)]
        command: LyricsCommands,
    },
    /// Observe English transcript segments with an explicitly pinned offline provider.
    Transcribe {
        #[command(flatten)]
        source: AudioSourceArguments,
        #[arg(long)]
        transcription_configuration: PathBuf,
        #[arg(long)]
        output_directory: Option<PathBuf>,
        #[command(flatten)]
        provider_limits: AudioLimitArguments,
    },
    /// Export observed transcript cues using the loss-aware timed-text converter.
    TranscriptExport {
        /// Validated transcription report; source bytes remain unchanged.
        #[arg(long)]
        transcription: PathBuf,
        /// Target: plain, lrc, srt, webvtt, ttml, or json.
        #[arg(long)]
        to: String,
        /// New output package directory beneath an existing canonical parent.
        #[arg(long)]
        output_directory: PathBuf,
        /// Explicit permission for each reported loss kind.
        #[arg(long, value_delimiter = ',')]
        allow_loss: Vec<String>,
    },
    /// Preflight pinned tools and resolve a plan without creating a workspace.
    Plan {
        #[command(flatten)]
        source: AudioSourceArguments,
        #[command(flatten)]
        selection: AudioAnalysisSelectionArguments,
    },
    /// Inspect and decode a private source snapshot into versioned evidence.
    Inspect {
        #[command(flatten)]
        source: AudioSourceArguments,
        /// Parent directory for the isolated inspection run.
        #[arg(long)]
        output_directory: Option<PathBuf>,
        #[command(flatten)]
        provider_limits: AudioLimitArguments,
    },
    /// Analyze immutable PCM16 audio with the selected pinned local provider.
    Analyze {
        #[command(flatten)]
        source: AudioSourceArguments,
        /// Select signal measurements or musical estimates.
        #[arg(long, value_enum, default_value_t = AudioEstimateKind::Signal)]
        analysis: AudioEstimateKind,
        /// Versioned thresholds and window settings for signal measurements.
        #[arg(
            long,
            required_if_eq("analysis", "signal"),
            conflicts_with = "musical_configuration"
        )]
        signal_configuration: Option<PathBuf>,
        /// Exact local analyzer settings, required for musical estimates.
        #[arg(
            long,
            required_if_eq("analysis", "musical"),
            conflicts_with = "signal_configuration"
        )]
        musical_configuration: Option<PathBuf>,
        /// Parent directory for the isolated two-stage analysis run.
        #[arg(long)]
        output_directory: Option<PathBuf>,
        #[command(flatten)]
        provider_limits: AudioLimitArguments,
    },
    /// Recheck pinned tools and reuse only compatible inspection checkpoints.
    Resume {
        /// Existing inspection run directory. Use status-v3 for read-only status.
        run_directory: PathBuf,
        #[command(flatten)]
        source: AudioSourceArguments,
        #[command(flatten)]
        selection: AudioAnalysisSelectionArguments,
        #[command(flatten)]
        provider_limits: AudioLimitArguments,
    },
}

#[derive(Debug, Subcommand)]
enum MidiCommands {
    /// Extract note candidates with an explicitly pinned local model.
    Extract {
        #[command(flatten)]
        source: Box<AudioSourceArguments>,
        #[arg(long)]
        midi_configuration: PathBuf,
        #[arg(long)]
        output_directory: Option<PathBuf>,
        #[command(flatten)]
        provider_limits: AudioLimitArguments,
    },
    /// Export validated note candidates with MIDI timing and mapping evidence.
    Export {
        /// Validated MIDI candidate report; never modified.
        #[arg(long)]
        candidate: PathBuf,
        /// New output directory; existing paths are refused.
        #[arg(long)]
        output_directory: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
enum LyricsCommands {
    /// Align explicitly reviewed text with a pinned offline provider.
    Align {
        #[command(flatten)]
        source: Box<AudioSourceArguments>,
        #[arg(long)]
        lyrics: PathBuf,
        #[arg(long)]
        alignment_configuration: PathBuf,
        #[arg(long)]
        output_directory: Option<PathBuf>,
        #[command(flatten)]
        provider_limits: AudioLimitArguments,
    },
    /// Export proposed timing while preserving reviewed text and reporting losses.
    Export {
        #[arg(long)]
        alignment: PathBuf,
        #[arg(long)]
        to: String,
        #[arg(long)]
        output_directory: PathBuf,
        #[arg(long, value_delimiter = ',')]
        allow_loss: Vec<String>,
    },
}

#[derive(Debug, Subcommand)]
enum SegmentCommands {
    /// Inspect and normalize a segmentation request without writing artifacts.
    Plan {
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        output_directory: PathBuf,
        #[arg(long)]
        segment_duration_ms: u64,
        #[arg(long, value_enum, default_value_t = SegmentModeArgument::StreamCopy)]
        mode: SegmentModeArgument,
        #[arg(long, default_value_t = 3_600)]
        process_timeout_seconds: u64,
        #[command(flatten)]
        streams: StreamArguments,
    },
    /// Start a resumable segmentation run.
    Run {
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        output_directory: PathBuf,
        #[arg(long)]
        segment_duration_ms: u64,
        #[arg(long, value_enum, default_value_t = SegmentModeArgument::StreamCopy)]
        mode: SegmentModeArgument,
        #[arg(long, default_value_t = 3_600)]
        process_timeout_seconds: u64,
        #[command(flatten)]
        streams: StreamArguments,
    },
    /// Resume an interrupted segmentation run from its verified prefix.
    Resume {
        #[arg(long)]
        run_directory: PathBuf,
    },
    /// Reconstruct and validate a complete segment manifest.
    Reconstruct {
        #[arg(long)]
        run_directory: PathBuf,
        /// Reconstructed media destination.
        #[arg(long)]
        output_file: PathBuf,
    },
}

impl Commands {
    fn name(&self) -> CommandName {
        match self {
            Self::Diagnostics { command } => command.name(),
            Self::Delivery { command } => command.name(),
            Self::Video { command } => match command {
                VideoCommands::PrepareSource {command}=>command.name(),
                VideoCommands::InterpolationPlan { .. } => CommandName::VideoInterpolationPlan,
                VideoCommands::FrameSelectionPlan { .. } => CommandName::VideoFrameSelectionPlan,
                VideoCommands::ImportFrames { .. } => CommandName::VideoImportFrames,
                VideoCommands::RepairFrames { .. } => CommandName::VideoRepairFrames,
                VideoCommands::UpscaleFrames { .. } => CommandName::VideoUpscaleFrames,
                VideoCommands::UpscalePreview { .. } => CommandName::VideoUpscalePreview,
                VideoCommands::AssembleFrames { .. } => CommandName::VideoAssembleFrames,
                VideoCommands::ExtractFrames { .. } => CommandName::VideoExtractFrames,
                VideoCommands::MusicVideo { .. } => CommandName::VideoMusicVideo,
                VideoCommands::MusicVideoStatus { .. } => CommandName::VideoMusicVideoStatus,
                VideoCommands::Completion { .. } => CommandName::VideoCompletion,
                VideoCommands::Lyrics { command } => command.name(),
                VideoCommands::Captions { command } => command.name(),
                VideoCommands::Watermark { command } => command.name(),
                VideoCommands::MasterFinish { command } => command.name(),
                VideoCommands::ImportSource { command } => command.name(),
                VideoCommands::Finishing { command } => command.name(),
                VideoCommands::HistoricalImport { command } => command.name(),
                VideoCommands::UpscaleStorageEstimate(_) => CommandName::VideoUpscaleStorageEstimate,
                VideoCommands::UpscaleStorageRemaining(_) => CommandName::VideoUpscaleStorageRemaining,
                VideoCommands::UpscaleStoragePreflight(_) => CommandName::VideoUpscaleStoragePreflight,
                VideoCommands::UpscaleRecovery { command } => command.name(),
                VideoCommands::SpatialCarrier { command } => command.name(),
                VideoCommands::Deflicker { command } => command.name(),
                VideoCommands::Advisory { command } => command.name(),
                VideoCommands::Stages { command } => command.name(),
                VideoCommands::Recovered { command } => command.name(),
                VideoCommands::MetadataRemux { command } => command.name(),
                VideoCommands::FrameReview { command } => command.name(),
                VideoCommands::Rife { command } => command.name(),
                VideoCommands::Share { command } => command.name(),
                VideoCommands::Bundle { command } => command.name(),
                VideoCommands::Variants { command } => command.name(),
                VideoCommands::CpuUpscale{command}=>command.name(),
            },
            Self::Toolchain { command } => match command {
                ToolchainCommands::Managed(_) => CommandName::ToolchainManaged,
                ToolchainCommands::Doctor { .. } => CommandName::ToolchainDoctor,
                ToolchainCommands::Plan { .. } => CommandName::ToolchainPlan,
                ToolchainCommands::Probe { .. } => CommandName::ToolchainProbe,
                ToolchainCommands::PrepareRegistration { .. } => {
                    CommandName::ToolchainPrepareRegistration
                }
                ToolchainCommands::PrepareMedia { .. } => CommandName::ToolchainPrepareMedia,
                ToolchainCommands::PreparePublishing { .. } => {
                    CommandName::ToolchainPreparePublishing
                }
                ToolchainCommands::PrepareCore { .. } => CommandName::ToolchainPrepareCore,
                ToolchainCommands::PrepareWorkflow { .. } => CommandName::ToolchainPrepareWorkflow,
                ToolchainCommands::PackageWorkflow { .. } => CommandName::ToolchainPackageWorkflow,
                ToolchainCommands::InspectWorkflowBundle { .. } => {
                    CommandName::ToolchainInspectWorkflowBundle
                }
            },
            Self::Cache { command } => match command {
                CacheCommands::Inspect { .. } => CommandName::CacheInspect,
                CacheCommands::Invalidate { .. } => CommandName::CacheInvalidate,
                CacheCommands::Prune { .. } => CommandName::CachePrune,
            },
            Self::Temporal { .. } => CommandName::TemporalInspect,
            Self::TimedText { command } => match command {
                TimedTextCommands::Formats => CommandName::TimedTextFormats,
                TimedTextCommands::Convert { .. } => CommandName::TimedTextConvert,
            },
            Self::Audio { command } => match command.as_ref() {
                AudioCommands::Midi { command } => match command {
                    MidiCommands::Extract { .. } => CommandName::AudioMidiExtract,
                    MidiCommands::Export { .. } => CommandName::AudioMidiExport,
                },
                AudioCommands::Lyrics { command } => match command {
                    LyricsCommands::Align { .. } => CommandName::AudioLyricsAlign,
                    LyricsCommands::Export { .. } => CommandName::AudioLyricsExport,
                },
                AudioCommands::Plan { .. } => CommandName::AudioPlan,
                AudioCommands::Inspect { .. } => CommandName::AudioInspect,
                AudioCommands::Analyze { .. } => CommandName::AudioAnalyze,
                AudioCommands::Resume { .. } => CommandName::AudioResume,
                AudioCommands::Transcribe { .. } => CommandName::AudioTranscribe,
                AudioCommands::TranscriptExport { .. } => CommandName::AudioTranscriptExport,
            },
            Self::ReleaseContract => CommandName::ReleaseContract,
            Self::Doctor { .. } => CommandName::Doctor,
            Self::Inspect { .. } => CommandName::Inspect,
            Self::Plan { .. } => CommandName::Plan,
            Self::PlanV3 { .. } => CommandName::PlanV3,
            Self::RunV3 { .. } => CommandName::RunV3,
            Self::Run { .. } => CommandName::Run,
            Self::Resume { .. } => CommandName::Resume,
            Self::ResumeV3 { .. } => CommandName::ResumeV3,
            Self::Status { .. } => CommandName::Status,
            Self::StatusV3 { .. } => CommandName::StatusV3,
            Self::Segment { command } => match command {
                SegmentCommands::Plan { .. } => CommandName::SegmentPlan,
                SegmentCommands::Run { .. } => CommandName::SegmentRun,
                SegmentCommands::Resume { .. } => CommandName::SegmentResume,
                SegmentCommands::Reconstruct { .. } => CommandName::SegmentReconstruct,
            },
        }
    }

    const fn requests_legacy_json(&self) -> bool {
        matches!(self, Self::Inspect { json: true, .. })
    }
}

pub fn execute() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().collect();
    if arguments
        .get(1)
        .is_some_and(|argument| argument == aniflow::PROVIDER_INVOCATION_ARGUMENT)
    {
        let result = if arguments.len() == 3 {
            audio_inspection::execute_provider_invocation(PathBuf::from(&arguments[2]))
        } else {
            Err(Error::new(
                ErrorCategory::Configuration,
                "expected exactly --aniflow-invocation <absolute-request-path>",
            ))
        };
        return match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {}", escape_terminal_controls(&error.to_string()));
                ExitCode::from(error.category().exit_code())
            }
        };
    }
    if arguments.len() == 2 && root_help::literal_root_help(&arguments[1..]) {
        if let Err(help) = Cli::try_parse_from(&arguments) {
            if help.kind() == clap::error::ErrorKind::DisplayHelp {
                if root_help::selected(&arguments[1..]).is_none() {
                    // Clap's Display preserves semantic help without ANSI, even
                    // when its automatic terminal color policy would add it.
                    use std::io::Write;
                    return match std::io::stdout()
                        .lock()
                        .write_all(help.to_string().as_bytes())
                    {
                        Ok(()) => ExitCode::SUCCESS,
                        Err(_) => ExitCode::from(1),
                    };
                }
                root_help::write_if_selected(&arguments[1..]);
                help.exit();
            }
        }
    }
    let cli = Cli::parse();
    let command = cli.command.name();
    let presentation = match (cli.output, cli.command.requests_legacy_json()) {
        (OutputFormat::Json, _) => Presentation::Machine,
        (OutputFormat::Human, true) => Presentation::LegacyInspectJson,
        (OutputFormat::Human, false) => Presentation::Human,
    };

    match dispatch(cli.command, presentation) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            if let Err(render_error) = print_error(command, presentation, &failure) {
                eprintln!("error: {render_error}");
                return ExitCode::from(ErrorCategory::Internal.exit_code());
            }
            ExitCode::from(failure.error.category().exit_code())
        }
    }
}

fn dispatch(command: Commands, presentation: Presentation) -> CommandResult<()> {
    match command {
        Commands::Diagnostics { command } => diagnostics::dispatch(command, presentation),
        Commands::ReleaseContract => {
            let report = aniflow::release_contract::describe();
            print_result(CommandName::ReleaseContract, presentation, &report, || {
                println!(
                    "{} {}: source interface inventory; native qualification is separate",
                    report.tool, report.version
                )
            })
        }
        Commands::Delivery { command } => delivery::dispatch(command, presentation),
        Commands::Video { command } => dispatch_video(command, presentation),
        Commands::Toolchain { command } => dispatch_toolchain(command, presentation),
        Commands::Cache { command } => dispatch_cache(command, presentation),
        Commands::Temporal {
            command: TemporalCommands::Inspect { input, streams },
        } => {
            let report = aniflow::temporal::inspect(input, &streams.into())?;
            print_result(CommandName::TemporalInspect, presentation, &report, || {
                println!(
                    "{} streams; processing supported: {}",
                    report.streams.len(),
                    report.processing.supported
                );
                for reason in &report.processing.diagnostics {
                    println!(
                        "{:?}: {}",
                        reason.code,
                        escape_terminal_controls(&reason.message)
                    );
                }
            })
        }
        Commands::TimedText { command } => dispatch_timed_text(command, presentation),
        Commands::Audio { command } => dispatch_audio(*command, presentation),
        Commands::Doctor { pipeline } => {
            let report = aniflow::doctor(pipeline.as_deref())?;
            if !report.is_ready() {
                if presentation == Presentation::Human {
                    print_doctor(&report);
                }
                return Err(Error::new(
                    ErrorCategory::Dependency,
                    format!(
                        "install the missing runtime dependencies: {}",
                        report.missing_commands().collect::<Vec<_>>().join(", ")
                    ),
                )
                .into());
            }
            print_result(CommandName::Doctor, presentation, &report, || {
                print_doctor(&report);
            })
        }
        Commands::Inspect { input, streams, .. } => {
            let inspection = aniflow::inspect_with_selection(input, &streams.into())?;
            print_result(CommandName::Inspect, presentation, &inspection, || {
                print_inspection(&inspection);
            })
        }
        Commands::Plan {
            input,
            pipeline,
            streams,
        } => {
            let plan = aniflow::plan_with_selection(input, pipeline, &streams.into())?;
            print_result(CommandName::Plan, presentation, &plan, || print_plan(&plan))
        }
        Commands::PlanV3 {
            pipeline,
            input,
            provider_registration,
            toolchain_preflight,
            host_cpu_threads,
            host_memory_mib,
            host_storage_mib,
            host_gpu_available,
            host_network_available,
            allow_side_effect,
            offline,
        } => dispatch_plan_v3(
            pipeline,
            input,
            provider_registration,
            toolchain_preflight,
            pipeline_v3_context(
                host_cpu_threads,
                host_memory_mib,
                host_storage_mib,
                host_gpu_available,
                host_network_available,
                allow_side_effect,
                offline,
            ),
            presentation,
        ),
        Commands::RunV3 {
            pipeline,
            input,
            provider_registration,
            toolchain_preflight,
            host_cpu_threads,
            host_memory_mib,
            host_storage_mib,
            host_gpu_available,
            host_network_available,
            allow_side_effect,
            offline,
            output_directory,
            provider_limits,
            cache_policy,
            rerun_stage,
        } => {
            let context = pipeline_v3_context(
                host_cpu_threads,
                host_memory_mib,
                host_storage_mib,
                host_gpu_available,
                host_network_available,
                allow_side_effect,
                offline,
            );
            let plan = aniflow::plan_v3(pipeline, &input, &provider_registration, &context)?;
            let registry = load_provider_registry(&provider_registration)?;
            let preflight = toolchain_preflight
                .map(ToolchainPreflightConfiguration::load)
                .transpose()?;
            let plan = if let Some(configuration) = &preflight {
                aniflow::bind_toolchain_preflight(plan, &registry, configuration)?
            } else {
                plan
            };
            let mut request = PipelineV3RunRequest::new(plan, input, registry)
                .with_execution_limits(provider_limits.into())
                .with_rerun_stages(rerun_stage);
            if let Some(configuration) = preflight {
                request = request.with_toolchain_preflight(configuration);
            }
            if let Some(path) = cache_policy {
                request = request.with_cache(load_cache_policy(&path)?);
            }
            if let Some(output_directory) = output_directory {
                request = request.with_output_directory(output_directory);
            }
            let cancellation = cli_cancellation_token()?;
            let mut recovery_run_directory = None;
            let outcome = aniflow::run_v3_with_progress_and_cancellation(
                request,
                &cancellation,
                |progress| {
                    observe_pipeline_v3_progress(
                        presentation,
                        &mut recovery_run_directory,
                        progress,
                    );
                },
            )
            .map_err(|error| CommandFailure::pipeline_v3(error, recovery_run_directory))?;
            print_result(CommandName::RunV3, presentation, &outcome, || {
                print_pipeline_v3_outcome(&outcome);
            })
        }
        Commands::Run {
            input,
            pipeline,
            output_directory,
            streams,
        } => {
            let mut request =
                RunRequest::new(input, pipeline).with_stream_selection(streams.into());
            if let Some(output_directory) = output_directory {
                request = request.with_output_directory(output_directory);
            }
            let cancellation = cli_cancellation_token()?;
            let outcome = if presentation == Presentation::Human {
                aniflow::run_with_progress_and_cancellation(request, &cancellation, print_progress)?
            } else {
                aniflow::run_with_progress_and_cancellation(request, &cancellation, |_| {})?
            };
            print_result(CommandName::Run, presentation, &outcome, || {
                print_outcome(&outcome);
            })
        }
        Commands::Resume { run_directory } => {
            let cancellation = cli_cancellation_token()?;
            let outcome = if presentation == Presentation::Human {
                aniflow::resume_with_progress_and_cancellation(
                    run_directory,
                    &cancellation,
                    print_progress,
                )?
            } else {
                aniflow::resume_with_progress_and_cancellation(
                    run_directory,
                    &cancellation,
                    |_| {},
                )?
            };
            print_result(CommandName::Resume, presentation, &outcome, || {
                print_outcome(&outcome);
            })
        }
        Commands::ResumeV3 {
            run_directory,
            input,
            provider_registration,
            toolchain_preflight,
            provider_limits,
            cache_policy,
            rerun_stage,
        } => {
            let registry = load_provider_registry(&provider_registration)?;
            let mut request = PipelineV3ResumeRequest::new(run_directory, input, registry)
                .with_execution_limits(provider_limits.into())
                .with_rerun_stages(rerun_stage);
            if let Some(path) = toolchain_preflight {
                request =
                    request.with_toolchain_preflight(ToolchainPreflightConfiguration::load(path)?);
            }
            if let Some(path) = cache_policy {
                request = request.with_cache(load_cache_policy(&path)?);
            }
            let cancellation = cli_cancellation_token()?;
            let mut recovery_run_directory = None;
            let outcome = aniflow::resume_v3_with_progress_and_cancellation(
                request,
                &cancellation,
                |progress| {
                    observe_pipeline_v3_progress(
                        presentation,
                        &mut recovery_run_directory,
                        progress,
                    );
                },
            )
            .map_err(|error| CommandFailure::pipeline_v3(error, recovery_run_directory))?;
            print_result(CommandName::ResumeV3, presentation, &outcome, || {
                print_pipeline_v3_outcome(&outcome);
            })
        }
        Commands::Status { run_directory } => {
            let status = aniflow::status(run_directory)?;
            print_result(CommandName::Status, presentation, &status, || {
                print_status(&status);
            })
        }
        Commands::StatusV3 { run_directory } => {
            let status = aniflow::status_v3(run_directory)?;
            print_result(CommandName::StatusV3, presentation, &status, || {
                print_pipeline_v3_status(&status);
            })
        }
        Commands::Segment { command } => dispatch_segment(command, presentation),
    }
}

fn parse_text_format(value: &str) -> Result<TimedTextFormat> {
    let canonical = match value {
        "text" => "plain",
        "vtt" => "webvtt",
        other => other,
    };
    canonical.parse().map_err(|_| {
        Error::new(
            ErrorCategory::Configuration,
            "unsupported timed-text format; use plain, lrc, srt, webvtt, ttml, or json",
        )
    })
}

fn dispatch_timed_text(
    command: TimedTextCommands,
    presentation: Presentation,
) -> CommandResult<()> {
    match command {
        TimedTextCommands::Formats => {
            let registry = timed_text::registry();
            print_result(
                CommandName::TimedTextFormats,
                presentation,
                &registry,
                || {
                    for profile in &registry.formats {
                        println!(
                            "{} (.{}): {}",
                            profile.format.as_str(),
                            profile.extension,
                            profile.subset
                        );
                    }
                },
            )
        }
        TimedTextCommands::Convert {
            input,
            from,
            to,
            output_directory,
            context,
            allow_loss,
        } => {
            let result = (|| -> std::result::Result<_, timed_text::ConversionFailure> {
                let from = parse_text_format(&from)?;
                let to = parse_text_format(&to)?;
                let context: Option<timed_text::ImportContext> = context
                    .as_deref()
                    .map(|path| {
                        let bytes = read_audio_configuration(path, "timed-text import context")?;
                        timed_text::ImportContext::from_json_slice(&bytes)
                    })
                    .transpose()?;
                let allow_losses = allow_loss.iter().map(|value| {
                    value.replace('-', "_").parse::<ConversionLossKind>()
                        .map_err(|_| Error::new(ErrorCategory::Configuration,
                            "unsupported loss kind; use timing, end_times, precision, cue_identifiers, speaker, metadata, or language"))
                }).collect::<Result<Vec<_>>>()?;
                timed_text::convert_file(
                    &input,
                    from,
                    to,
                    &output_directory,
                    context.as_ref(),
                    &ConversionOptions { allow_losses },
                )
            })()?;
            print_result(CommandName::TimedTextConvert, presentation, &result, || {
                println!(
                    "Converted payload: {}",
                    escape_terminal_controls(&result.payload_path.display().to_string())
                );
                println!(
                    "Completion report: {}",
                    escape_terminal_controls(&result.report_path.display().to_string())
                );
                println!("Reported losses: {}", result.report.losses.len());
            })
        }
    }
}

fn read_audio_configuration(path: &std::path::Path, label: &str) -> Result<Vec<u8>> {
    read_bounded_configuration(path, label, 65_536)
}

fn read_delivery_document<T: serde::de::DeserializeOwned>(
    path: &std::path::Path,
    label: &str,
) -> Result<T> {
    serde_json::from_slice(&read_audio_configuration(path, label)?).map_err(|_| {
        Error::new(
            ErrorCategory::Configuration,
            format!("invalid {label} JSON"),
        )
    })
}

fn absolute_delivery_path(path: PathBuf) -> Result<PathBuf> {
    if path.is_absolute() {
        Ok(path)
    } else {
        std::env::current_dir()
            .map(|directory| directory.join(path))
            .map_err(|_| Error::new(ErrorCategory::Input, "cannot resolve delivery path"))
    }
}

fn read_bounded_configuration(
    path: &std::path::Path,
    label: &str,
    maximum_bytes: u64,
) -> Result<Vec<u8>> {
    use std::io::Read as _;
    let metadata = std::fs::symlink_metadata(path).map_err(|_| {
        Error::new(
            ErrorCategory::Configuration,
            format!("{label} is unavailable"),
        )
    })?;
    if !metadata.is_file() || metadata.len() > maximum_bytes {
        return Err(Error::new(
            ErrorCategory::Configuration,
            format!(
                "{label} must be a regular file no larger than {} KiB",
                maximum_bytes / 1024
            ),
        ));
    }
    let file = std::fs::File::open(path).map_err(|_| {
        Error::new(
            ErrorCategory::Configuration,
            format!("{label} is unavailable"),
        )
    })?;
    let mut bytes = Vec::new();
    file.take(maximum_bytes + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| {
            Error::new(
                ErrorCategory::Configuration,
                format!("{label} cannot be read"),
            )
        })?;
    if bytes.len() as u64 > maximum_bytes {
        return Err(Error::new(
            ErrorCategory::Configuration,
            format!("{label} exceeds {} KiB", maximum_bytes / 1024),
        ));
    }
    Ok(bytes)
}

fn audio_request(source: AudioSourceArguments) -> Result<AudioInspectionRequest> {
    let bytes = read_audio_configuration(&source.configuration, "audio inspection configuration")?;
    let configuration = AudioInspectionConfiguration::from_json_slice(&bytes)?;
    let executable = std::env::current_exe().map_err(|_| {
        Error::new(
            ErrorCategory::Internal,
            "cannot locate the native aniflow provider executable",
        )
    })?;
    let mut request = AudioInspectionRequest::new(source.input, configuration, executable);
    if let Some(run_directory) = source.stem_run {
        let selection = aniflow::audio_stem::StemSelection {
            run_directory,
            stage_id: source.stem_stage.ok_or_else(|| {
                Error::new(
                    ErrorCategory::Configuration,
                    "stem selection requires --stem-stage",
                )
            })?,
            stem_id: source.stem_id.ok_or_else(|| {
                Error::new(
                    ErrorCategory::Configuration,
                    "stem selection requires --stem-id",
                )
            })?,
            channels: source.stem_channels,
            range: match (source.stem_start_frame, source.stem_end_frame) {
                (Some(start), Some(end)) => {
                    Some(aniflow::audio_analysis::AudioFrameRange { start, end })
                }
                (None, None) => None,
                _ => {
                    return Err(Error::new(
                        ErrorCategory::Configuration,
                        "stem range requires both frame boundaries",
                    ));
                }
            },
            duration_tolerance_milliseconds: source
                .stem_duration_tolerance_milliseconds
                .unwrap_or(20),
        };
        request = request.with_stem_selection(selection);
    }
    Ok(request)
}

fn signal_settings(path: &std::path::Path) -> Result<SelectedAudioAnalysis> {
    let bytes = read_audio_configuration(path, "audio signal configuration")?;
    let document: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| {
        Error::new(
            ErrorCategory::Configuration,
            "invalid audio signal configuration JSON",
        )
    })?;
    if document.get("schema").and_then(serde_json::Value::as_str)
        == Some("aniflow.audio-signal.configuration/v2")
    {
        NativeSignalAnalysisConfiguration::from_json_slice(&bytes)
            .map(SelectedAudioAnalysis::NativeSignal)
    } else {
        SignalAnalysisConfiguration::from_json_slice(&bytes).map(SelectedAudioAnalysis::Signal)
    }
}

fn transcription_settings(path: &std::path::Path) -> Result<TranscriptionConfiguration> {
    TranscriptionConfiguration::from_json_slice(&read_audio_configuration(
        path,
        "audio transcription configuration",
    )?)
}

fn alignment_settings(path: &std::path::Path) -> Result<AlignmentConfiguration> {
    AlignmentConfiguration::from_json_slice(&read_audio_configuration(
        path,
        "audio alignment configuration",
    )?)
}

fn midi_settings(path: &std::path::Path) -> Result<MidiConfiguration> {
    MidiConfiguration::from_json_slice(&read_audio_configuration(path, "audio MIDI configuration")?)
}

enum SelectedAudioAnalysis {
    Technical,
    Signal(SignalAnalysisConfiguration),
    NativeSignal(NativeSignalAnalysisConfiguration),
    Musical(MusicalAnalysisConfiguration),
    Transcription(TranscriptionConfiguration),
    LyricsAlignment(AlignmentConfiguration, PathBuf),
    MidiCandidates(MidiConfiguration),
}

fn selected_audio_settings(
    selection: AudioAnalysisSelectionArguments,
) -> Result<SelectedAudioAnalysis> {
    match (
        selection.analysis,
        selection.signal_configuration,
        selection.musical_configuration,
        selection.transcription_configuration,
        selection.alignment_configuration,
        selection.lyrics,
        selection.midi_configuration,
    ) {
        (AudioAnalysisKind::Technical, None, None, None, None, None, None) => {
            Ok(SelectedAudioAnalysis::Technical)
        }
        (AudioAnalysisKind::Signal, Some(path), None, None, None, None, None) => {
            signal_settings(&path)
        }
        (AudioAnalysisKind::Musical, None, Some(path), None, None, None, None) => {
            MusicalAnalysisConfiguration::from_json_slice(&read_audio_configuration(
                &path,
                "audio musical configuration",
            )?)
            .map(SelectedAudioAnalysis::Musical)
        }
        (AudioAnalysisKind::Transcription, None, None, Some(path), None, None, None) => {
            transcription_settings(&path).map(SelectedAudioAnalysis::Transcription)
        }
        (AudioAnalysisKind::LyricsAlignment, None, None, None, Some(path), Some(lyrics), None) => {
            Ok(SelectedAudioAnalysis::LyricsAlignment(
                alignment_settings(&path)?,
                lyrics,
            ))
        }
        (AudioAnalysisKind::MidiCandidates, None, None, None, None, None, Some(path)) => {
            midi_settings(&path).map(SelectedAudioAnalysis::MidiCandidates)
        }
        _ => Err(Error::new(
            ErrorCategory::Configuration,
            "analysis selection requires exactly its matching configuration; technical takes none",
        )),
    }
}

fn dispatch_audio(command: AudioCommands, presentation: Presentation) -> CommandResult<()> {
    let cancellation = cli_cancellation_token()?;
    match command {
        AudioCommands::Midi { command } => dispatch_midi(command, presentation, &cancellation),
        AudioCommands::Lyrics { command } => dispatch_lyrics(command, presentation, &cancellation),
        AudioCommands::Transcribe {
            source,
            transcription_configuration,
            output_directory,
            provider_limits,
        } => {
            let inspection =
                audio_request(source)?.with_execution_limits(provider_limits.transcription());
            let request = TranscriptionRequest::new(
                inspection,
                transcription_settings(&transcription_configuration)?,
            );
            let mut recovery_run_directory = None;
            let outcome =
                audio_transcription::run(request, output_directory, &cancellation, |progress| {
                    observe_pipeline_v3_progress(
                        presentation,
                        &mut recovery_run_directory,
                        progress,
                    );
                })
                .map_err(|failure| audio_failure_with_recovery(failure, recovery_run_directory))?;
            print_result(CommandName::AudioTranscribe, presentation, &outcome, || {
                print_pipeline_v3_outcome(&outcome)
            })
        }
        AudioCommands::TranscriptExport {
            transcription,
            to,
            output_directory,
            allow_loss,
        } => {
            let to = parse_text_format(&to)?;
            let allow_losses = allow_loss
                .iter()
                .map(|value| {
                    value
                        .replace('-', "_")
                        .parse::<ConversionLossKind>()
                        .map_err(|_| {
                            Error::new(
                                ErrorCategory::Configuration,
                                "unsupported timed-text loss kind",
                            )
                        })
                })
                .collect::<Result<Vec<_>>>()?;
            let outcome = audio_transcription::export_transcript_file(
                &transcription,
                to,
                &output_directory,
                &ConversionOptions { allow_losses },
            )?;
            print_result(
                CommandName::AudioTranscriptExport,
                presentation,
                &outcome,
                || {
                    println!(
                        "Transcript payload: {}",
                        escape_terminal_controls(
                            &outcome.conversion.payload_path.display().to_string()
                        )
                    );
                    println!(
                        "Completion report: {}",
                        escape_terminal_controls(
                            &outcome.conversion.report_path.display().to_string()
                        )
                    );
                    println!(
                        "Reported losses: {}",
                        outcome.conversion.report.losses.len()
                    );
                },
            )
        }
        AudioCommands::Plan { source, selection } => {
            let request = audio_request(source)?;
            let plan = match selected_audio_settings(selection)? {
                SelectedAudioAnalysis::Signal(settings) => audio_signal::plan(
                    &SignalAnalysisRequest::new(request, settings),
                    &cancellation,
                )?,
                SelectedAudioAnalysis::NativeSignal(settings) => audio_signal::plan(
                    &SignalAnalysisRequest::new_native(request, settings),
                    &cancellation,
                )?,
                SelectedAudioAnalysis::Musical(settings) => audio_musical::plan(
                    &MusicalAnalysisRequest::new(request, settings),
                    &cancellation,
                )?,
                SelectedAudioAnalysis::Transcription(settings) => audio_transcription::plan(
                    &TranscriptionRequest::new(request, settings),
                    &cancellation,
                )?,
                SelectedAudioAnalysis::LyricsAlignment(settings, lyrics) => audio_alignment::plan(
                    &AlignmentRequest::new(request, settings, lyrics),
                    &cancellation,
                )?,
                SelectedAudioAnalysis::MidiCandidates(settings) => {
                    audio_midi::plan(&MidiRequest::new(request, settings), &cancellation)?
                }
                SelectedAudioAnalysis::Technical => {
                    audio_inspection::plan(&request, &cancellation)?
                }
            };
            print_result(CommandName::AudioPlan, presentation, &plan, || {
                print_pipeline_v3_plan(&plan)
            })
        }
        AudioCommands::Inspect {
            source,
            output_directory,
            provider_limits,
        } => {
            let request = audio_request(source)?.with_execution_limits(provider_limits.into());
            let mut recovery_run_directory = None;
            let outcome =
                audio_inspection::run(request, output_directory, &cancellation, |progress| {
                    observe_pipeline_v3_progress(
                        presentation,
                        &mut recovery_run_directory,
                        progress,
                    );
                })
                .map_err(|failure| audio_failure_with_recovery(failure, recovery_run_directory))?;
            print_result(CommandName::AudioInspect, presentation, &outcome, || {
                print_pipeline_v3_outcome(&outcome)
            })
        }
        AudioCommands::Resume {
            run_directory,
            source,
            selection,
            provider_limits,
        } => {
            let limits = if selection.analysis == AudioAnalysisKind::Transcription {
                provider_limits.transcription()
            } else if selection.analysis == AudioAnalysisKind::MidiCandidates {
                provider_limits.midi()
            } else if selection.analysis == AudioAnalysisKind::LyricsAlignment {
                provider_limits.alignment()
            } else {
                provider_limits.into()
            };
            let request = audio_request(source)?.with_execution_limits(limits);
            let mut recovery_run_directory = None;
            let progress = |progress: &PipelineV3RunProgress| {
                observe_pipeline_v3_progress(presentation, &mut recovery_run_directory, progress);
            };
            let outcome = match selected_audio_settings(selection)? {
                SelectedAudioAnalysis::Signal(settings) => audio_signal::resume(
                    SignalAnalysisRequest::new(request, settings),
                    run_directory,
                    &cancellation,
                    progress,
                )
                .map_err(CommandFailure::from),
                SelectedAudioAnalysis::NativeSignal(settings) => audio_signal::resume(
                    SignalAnalysisRequest::new_native(request, settings),
                    run_directory,
                    &cancellation,
                    progress,
                )
                .map_err(CommandFailure::from),
                SelectedAudioAnalysis::Musical(settings) => audio_musical::resume(
                    MusicalAnalysisRequest::new(request, settings),
                    run_directory,
                    &cancellation,
                    progress,
                )
                .map_err(CommandFailure::from),
                SelectedAudioAnalysis::Transcription(settings) => audio_transcription::resume(
                    TranscriptionRequest::new(request, settings),
                    run_directory,
                    &cancellation,
                    progress,
                )
                .map_err(CommandFailure::from),
                SelectedAudioAnalysis::LyricsAlignment(settings, lyrics) => {
                    audio_alignment::resume(
                        AlignmentRequest::new(request, settings, lyrics),
                        run_directory,
                        &cancellation,
                        progress,
                    )
                    .map_err(CommandFailure::from)
                }
                SelectedAudioAnalysis::MidiCandidates(settings) => audio_midi::resume(
                    MidiRequest::new(request, settings),
                    run_directory,
                    &cancellation,
                    progress,
                )
                .map_err(CommandFailure::from),
                SelectedAudioAnalysis::Technical => {
                    audio_inspection::resume(request, run_directory, &cancellation, progress)
                        .map_err(CommandFailure::from)
                }
            }
            .map_err(|failure| audio_failure_with_recovery(failure, recovery_run_directory))?;
            print_result(CommandName::AudioResume, presentation, &outcome, || {
                print_pipeline_v3_outcome(&outcome)
            })
        }
        AudioCommands::Analyze {
            source,
            analysis,
            signal_configuration,
            musical_configuration,
            output_directory,
            provider_limits,
        } => {
            let inspection = audio_request(source)?.with_execution_limits(provider_limits.into());
            let settings = selected_audio_settings(AudioAnalysisSelectionArguments {
                analysis: match analysis {
                    AudioEstimateKind::Signal => AudioAnalysisKind::Signal,
                    AudioEstimateKind::Musical => AudioAnalysisKind::Musical,
                },
                signal_configuration,
                musical_configuration,
                transcription_configuration: None,
                alignment_configuration: None,
                lyrics: None,
                midi_configuration: None,
            })?;
            let mut recovery_run_directory = None;
            let progress = |progress: &PipelineV3RunProgress| {
                observe_pipeline_v3_progress(presentation, &mut recovery_run_directory, progress);
            };
            let outcome = match settings {
                SelectedAudioAnalysis::Signal(settings) => audio_signal::run(
                    SignalAnalysisRequest::new(inspection, settings), output_directory, &cancellation, progress,
                ),
                SelectedAudioAnalysis::NativeSignal(settings) => audio_signal::run(
                    SignalAnalysisRequest::new_native(inspection, settings), output_directory, &cancellation, progress,
                ),
                SelectedAudioAnalysis::Musical(settings) => audio_musical::run(
                    MusicalAnalysisRequest::new(inspection, settings), output_directory, &cancellation, progress,
                ),
                SelectedAudioAnalysis::Technical | SelectedAudioAnalysis::Transcription(_) | SelectedAudioAnalysis::LyricsAlignment(_, _) | SelectedAudioAnalysis::MidiCandidates(_) => return Err(Error::new(
                    ErrorCategory::Configuration, "audio analyze requires --analysis signal or musical; use audio inspect for technical inspection",
                ).into()),
            }
            .map_err(|failure| audio_failure_with_recovery(failure, recovery_run_directory))?;
            print_result(CommandName::AudioAnalyze, presentation, &outcome, || {
                print_pipeline_v3_outcome(&outcome)
            })
        }
    }
}

fn dispatch_midi(
    command: MidiCommands,
    presentation: Presentation,
    cancellation: &aniflow::CancellationToken,
) -> CommandResult<()> {
    match command {
        MidiCommands::Extract {
            source,
            midi_configuration,
            output_directory,
            provider_limits,
        } => {
            let inspection = audio_request(*source)?.with_execution_limits(provider_limits.midi());
            let request = MidiRequest::new(inspection, midi_settings(&midi_configuration)?);
            let mut recovery_run_directory = None;
            let outcome = audio_midi::run(request, output_directory, cancellation, |progress| {
                observe_pipeline_v3_progress(presentation, &mut recovery_run_directory, progress);
            })
            .map_err(|failure| audio_failure_with_recovery(failure, recovery_run_directory))?;
            print_result(
                CommandName::AudioMidiExtract,
                presentation,
                &outcome,
                || print_pipeline_v3_outcome(&outcome),
            )
        }
        MidiCommands::Export {
            candidate,
            output_directory,
        } => {
            let outcome = audio_midi::export_midi_file(&candidate, &output_directory)?;
            print_result(CommandName::AudioMidiExport, presentation, &outcome, || {
                println!(
                    "Candidate MIDI and evidence: {}",
                    escape_terminal_controls(&output_directory.display().to_string())
                );
            })
        }
    }
}

fn dispatch_lyrics(
    command: LyricsCommands,
    presentation: Presentation,
    cancellation: &aniflow::CancellationToken,
) -> CommandResult<()> {
    match command {
        LyricsCommands::Align {
            source,
            lyrics,
            alignment_configuration,
            output_directory,
            provider_limits,
        } => {
            let inspection =
                audio_request(*source)?.with_execution_limits(provider_limits.alignment());
            let request = AlignmentRequest::new(
                inspection,
                alignment_settings(&alignment_configuration)?,
                lyrics,
            );
            let mut recovery_run_directory = None;
            let outcome =
                audio_alignment::run(request, output_directory, cancellation, |progress| {
                    observe_pipeline_v3_progress(
                        presentation,
                        &mut recovery_run_directory,
                        progress,
                    );
                })
                .map_err(|failure| audio_failure_with_recovery(failure, recovery_run_directory))?;
            print_result(
                CommandName::AudioLyricsAlign,
                presentation,
                &outcome,
                || print_pipeline_v3_outcome(&outcome),
            )
        }
        LyricsCommands::Export {
            alignment,
            to,
            output_directory,
            allow_loss,
        } => {
            let to = parse_text_format(&to)?;
            let allow_losses = allow_loss
                .iter()
                .map(|value| value.replace('-', "_").parse::<ConversionLossKind>())
                .collect::<Result<Vec<_>>>()?;
            let outcome = audio_alignment::export_alignment_file(
                &alignment,
                to,
                &output_directory,
                &ConversionOptions { allow_losses },
            )?;
            print_result(
                CommandName::AudioLyricsExport,
                presentation,
                &outcome,
                || {
                    println!(
                        "Candidate timing payload: {}",
                        escape_terminal_controls(
                            &outcome.conversion.payload_path.display().to_string()
                        )
                    );
                    println!(
                        "Completion report: {}",
                        escape_terminal_controls(
                            &outcome.conversion.report_path.display().to_string()
                        )
                    );
                    println!(
                        "Reported losses: {}",
                        outcome.conversion.report.losses.len()
                    );
                },
            )
        }
    }
}

fn audio_failure_with_recovery(
    failure: impl Into<CommandFailure>,
    run_directory: Option<PathBuf>,
) -> CommandFailure {
    let mut failure = failure.into();
    if failure.audio_preflight.is_none()
        && failure.transcription_preflight.is_none()
        && failure.alignment_preflight.is_none()
        && failure.midi_preflight.is_none()
        && failure.planning.is_none()
    {
        failure.pipeline_v3_recovery = run_directory.map(pipeline_v3_recovery).map(Box::new);
    }
    failure
}

fn load_cache_policy(path: &std::path::Path) -> Result<aniflow::cache_v3::CachePolicy> {
    let bytes = read_audio_configuration(path, "cache policy")?;
    let mut policy: aniflow::cache_v3::CachePolicy =
        serde_json::from_slice(&bytes).map_err(|error| {
            Error::new(
                ErrorCategory::Configuration,
                format!("invalid cache policy: {error}"),
            )
        })?;
    if policy.root.is_relative() {
        policy.root = path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join(&policy.root);
    }
    policy.validate()?;
    Ok(policy)
}

#[derive(Debug)]
enum MusicVideoEntryArguments {
    Indexed {
        frames_directory: PathBuf,
        frame_index: PathBuf,
    },
    Source,
}

fn music_video_entry_arguments(
    bytes: &[u8],
    frames_directory: Option<PathBuf>,
    frame_index: Option<PathBuf>,
) -> Result<MusicVideoEntryArguments> {
    use aniflow::music_video_recipe::{
        MUSIC_VIDEO_CONFIGURATION_SCHEMA_V1, SOURCE_MUSIC_VIDEO_CONFIGURATION_SCHEMA_V1,
    };
    if bytes.len() > 131_072 {
        return Err(Error::new(
            ErrorCategory::Configuration,
            "music-video recipe configuration exceeds 128 KiB",
        ));
    }
    if bytes
        .iter()
        .copied()
        .find(|byte| !byte.is_ascii_whitespace())
        != Some(b'{')
    {
        return Err(Error::new(
            ErrorCategory::Configuration,
            "music-video recipe configuration must be a JSON object",
        ));
    }
    // The header selects a closed public decoder; it does not validate the recipe.
    #[derive(serde::Deserialize)]
    struct Header {
        schema: String,
    }
    let header: Header = serde_json::from_slice(bytes).map_err(|_| {
        Error::new(
            ErrorCategory::Configuration,
            "music-video recipe configuration must contain a valid schema header",
        )
    })?;
    match header.schema.as_str() {
        MUSIC_VIDEO_CONFIGURATION_SCHEMA_V1 => match (frames_directory, frame_index) {
            (Some(frames_directory), Some(frame_index)) => Ok(MusicVideoEntryArguments::Indexed {
                frames_directory,
                frame_index,
            }),
            _ => Err(Error::new(
                ErrorCategory::Configuration,
                "indexed music-video recipes require both --frames-directory and --frame-index",
            )),
        },
        SOURCE_MUSIC_VIDEO_CONFIGURATION_SCHEMA_V1 => {
            if frames_directory.is_some() || frame_index.is_some() {
                return Err(Error::new(
                    ErrorCategory::Configuration,
                    "source music-video recipes extract their own frames; omit --frames-directory and --frame-index",
                ));
            }
            Ok(MusicVideoEntryArguments::Source)
        }
        _ => Err(Error::new(
            ErrorCategory::Configuration,
            "unsupported music-video recipe configuration schema",
        )),
    }
}

fn dispatch_video(command: VideoCommands, presentation: Presentation) -> CommandResult<()> {
    match command {
        VideoCommands::CpuUpscale{command}=>cpu_upscale::dispatch(command,presentation),
        VideoCommands::PrepareSource {command}=>source_preparation::dispatch(command,presentation),
        VideoCommands::UpscaleStorageEstimate(arguments) => storage_preflight::dispatch(arguments, presentation),
        VideoCommands::UpscaleStorageRemaining(arguments) => storage_remaining::dispatch(arguments, presentation),
        VideoCommands::UpscaleStoragePreflight(arguments) => operator_preflight::dispatch(arguments, presentation),
        VideoCommands::Lyrics { command } => video_lyrics::dispatch(command, presentation),
        VideoCommands::Captions { command } => captions::dispatch(command, presentation),
        VideoCommands::Watermark { command } => watermark::dispatch(command, presentation),
        VideoCommands::MasterFinish { command } => master_finishing::dispatch(command, presentation),
        VideoCommands::ImportSource { command } => source_video_import::dispatch(command, presentation),
        VideoCommands::Finishing { command } => finishing::dispatch(command, presentation),
        VideoCommands::HistoricalImport { command } => {
            historical_import::dispatch(command, presentation)
        }
        VideoCommands::UpscaleRecovery { command } => recovery::dispatch(command, presentation),
        VideoCommands::SpatialCarrier { command } => {
            spatial_carrier::dispatch(command, presentation)
        }
        VideoCommands::Deflicker { command } => deflicker::dispatch(command, presentation),
        VideoCommands::Advisory { command } => amv_advisory::dispatch(command, presentation),
        VideoCommands::Stages { command } => release_stages::dispatch(command, presentation),
        VideoCommands::Recovered { command } => recovered::dispatch(command, presentation),
        VideoCommands::MetadataRemux { command } => metadata_remux::dispatch(command, presentation),
        VideoCommands::FrameReview { command } => frame_review::dispatch(command, presentation),
        VideoCommands::Rife { command } => rife::dispatch(command, presentation),
        VideoCommands::Share { command } => share::dispatch(command,presentation),
        VideoCommands::Bundle { command } => media_bundle::dispatch(command,presentation),
        VideoCommands::Variants { command } => variants::dispatch(command,presentation),
        VideoCommands::Completion {
            run_directory,
            public_summary,
        } => {
            let root = run_directory
                .canonicalize()
                .map_err(|_| Error::new(ErrorCategory::Input, "completion run is unavailable"))?;
            let value = aniflow::final_video::observe(&root)?;
            let rendered = if public_summary {
                value.public_summary()
            } else {
                serde_json::to_value(&value).map_err(|_| {
                    Error::new(ErrorCategory::State, "cannot serialize completion evidence")
                })?
            };
            print_result(
                CommandName::VideoCompletion,
                presentation,
                &rendered,
                || {
                    println!(
                        "Accepted video completion {} ({} artifacts; no publication authority)",
                        value.completion_id,
                        value.artifacts.len()
                    )
                },
            )
        }
        VideoCommands::ExtractFrames {
            source_video,
            configuration,
            output_directory,
            resume_run_directory,
            plan,
        } => {
            let configuration =
                aniflow::frame_extraction::FrameExtractionConfiguration::from_json_slice(
                    &read_audio_configuration(&configuration, "frame extraction configuration")?,
                )?;
            let source_video = if source_video.is_absolute() {
                source_video
            } else {
                std::env::current_dir()
                    .map_err(|_| {
                        Error::new(ErrorCategory::Input, "cannot resolve source video path")
                    })?
                    .join(source_video)
            };
            let provider = std::env::current_exe().map_err(|_| {
                Error::new(
                    ErrorCategory::Dependency,
                    "cannot identify the native aniflow provider executable",
                )
            })?;
            let request = aniflow::frame_extraction::FrameExtractionRequest::new(
                source_video,
                configuration,
                provider,
            );
            let cancellation = cli_cancellation_token()?;
            if plan {
                let result = aniflow::frame_extraction::plan(&request, &cancellation)?;
                print_result(
                    CommandName::VideoExtractFrames,
                    presentation,
                    &result,
                    || {
                        print_pipeline_v3_plan(&result);
                        println!();
                        println!("  source admission, geometry and frame count await extraction");
                    },
                )
            } else {
                let mut recovery = None;
                let progress = |event: &aniflow::PipelineV3RunProgress| {
                    observe_pipeline_v3_progress(presentation, &mut recovery, event)
                };
                let result = if let Some(directory) = resume_run_directory {
                    aniflow::frame_extraction::resume(request, directory, &cancellation, progress)
                } else {
                    aniflow::frame_extraction::run(
                        request,
                        output_directory,
                        &cancellation,
                        progress,
                    )
                }
                .map_err(|error| CommandFailure::pipeline_v3(error, recovery))?;
                print_result(
                    CommandName::VideoExtractFrames,
                    presentation,
                    &result,
                    || print_pipeline_v3_outcome(&result),
                )
            }
        }
        VideoCommands::MusicVideo {
            source_video,
            frames_directory,
            frame_index,
            prior_upscale_run_directory,
            configuration,
            managed,
            output_directory,
            resume_run_directory,
            storage_preflight,
            preflight_timeout_milliseconds,
            preflight_capture_bytes,
            plan,
        } => {
            let cancellation = cli_cancellation_token()?;
            let configuration_path = configuration.clone();
            let bytes = if let Some(path) = configuration {
                read_bounded_configuration(&path, "music-video recipe configuration", 131_072)?
            } else if let Some(directory) = &resume_run_directory {
                if managed.resume_overrides_present() {
                    return Err(Error::new(ErrorCategory::Configuration, "resume without --configuration reuses retained exact native settings; omit managed dependency/settings overrides").into());
                }
                managed::retained_source_configuration(directory)?
            } else {
                serde_json::to_vec(
                    &aniflow::managed_experience::ManagedMusicVideoConfiguration::default(),
                )
                .map_err(|_| {
                    Error::new(
                        ErrorCategory::Internal,
                        "cannot encode managed source defaults",
                    )
                })?
            };
            let bytes = if managed::is_schema(
                &bytes,
                aniflow::managed_experience::MANAGED_MUSIC_VIDEO_SCHEMA,
            ) {
                if resume_run_directory.is_some() {
                    return Err(Error::new(ErrorCategory::Configuration,"managed recipe resume reuses retained native settings: omit --configuration and all managed overrides; no acquisition was started").into());
                }
                if frames_directory.is_some()
                    || frame_index.is_some()
                    || prior_upscale_run_directory.is_some()
                {
                    return Err(Error::new(ErrorCategory::Configuration,"managed music-video configuration selects source extraction; omit indexed/prior-output arguments").into());
                }
                if !storage_preflight && !source_video.is_file() {
                    return Err(Error::new(
                        ErrorCategory::Input,
                        "source video is unavailable; no managed acquisition started",
                    )
                    .into());
                }
                let settings = if storage_preflight {
                    managed.apply(managed::read_managed_source(&bytes).map_err(|_| Error::new(
                        ErrorCategory::Configuration, "managed preflight configuration is malformed",
                    ))?).map_err(|_| Error::new(
                        ErrorCategory::Configuration, "managed preflight overrides or user configuration are invalid or unavailable",
                    ))?
                } else {
                    managed.apply(managed::read_managed_source(&bytes)?)?
                };
                if storage_preflight {
                    let defaults = aniflow::managed_experience::preflight::ScanOptions::default();
                    return managed_preflight::dispatch(
                        source_video, output_directory, settings,
                        aniflow::managed_experience::preflight::ScanOptions {
                            maximum_elapsed_milliseconds: preflight_timeout_milliseconds
                                .unwrap_or(defaults.maximum_elapsed_milliseconds),
                            maximum_capture_bytes: preflight_capture_bytes
                                .unwrap_or(defaults.maximum_capture_bytes),
                        },
                        &cancellation, presentation,
                    );
                }
                let mut guarded = vec![source_video.clone()];
                guarded.extend(configuration_path.clone());
                guarded.extend(output_directory.clone());
                guarded.extend(resume_run_directory.clone());
                aniflow::managed_experience::guard_cache_separation(&settings.tools, &guarded)?;
                if let Some(rife) = &settings.interpolation {
                    aniflow::managed_experience::guard_cache_separation(&rife.tools, &guarded)?;
                }
                match managed::prepare_source(
                    &source_video,
                    &settings,
                    plan,
                    &cancellation,
                    presentation,
                )? {
                    Some(configuration) => serde_json::to_vec(&configuration).map_err(|_| {
                        Error::new(
                            ErrorCategory::Internal,
                            "cannot encode resolved native configuration",
                        )
                    })?,
                    None => return Ok(()),
                }
            } else {
                if storage_preflight {
                    return Err(Error::new(
                        ErrorCategory::Configuration,
                        "storage preflight supports only omitted or managed-source configuration; indexed/native custom profiles require their explicit existing operator contract",
                    ).into());
                }
                if managed.resume_overrides_present() {
                    return Err(Error::new(ErrorCategory::Configuration,"managed dependency/settings flags require the managed configuration schema or omitted --configuration; explicit legacy pins remain unchanged").into());
                }
                bytes
            };
            let entry = music_video_entry_arguments(&bytes, frames_directory, frame_index)?;
            let absolute = |path: PathBuf| -> Result<PathBuf> {
                if path.is_absolute() {
                    Ok(path)
                } else {
                    std::env::current_dir()
                        .map(|directory| directory.join(path))
                        .map_err(|_| {
                            Error::new(ErrorCategory::Input, "cannot resolve input directory")
                        })
                }
            };
            let provider = std::env::current_exe().map_err(|_| {
                Error::new(
                    ErrorCategory::Dependency,
                    "cannot identify the native aniflow provider executable",
                )
            })?;
            match entry {
                MusicVideoEntryArguments::Indexed {
                    frames_directory,
                    frame_index,
                } => {
                    let configuration =
                        aniflow::music_video_recipe::MusicVideoConfiguration::from_json_slice(
                            &bytes,
                        )?;
                    let mut request = aniflow::music_video_recipe::MusicVideoRequest::new(
                        absolute(source_video)?,
                        absolute(frames_directory)?,
                        absolute(frame_index)?,
                        configuration,
                        provider,
                    );
                    request.prior_upscale_run =
                        prior_upscale_run_directory.map(absolute).transpose()?;
                    if plan {
                        let result = aniflow::music_video_recipe::plan(&request, &cancellation)?;
                        print_result(CommandName::VideoMusicVideo, presentation, &result, || {
                            print_music_video_plan(&result)
                        })
                    } else {
                        let mut recovery = None;
                        let progress = |event: &aniflow::music_video_recipe::MusicVideoProgress| {
                            observe_music_video_progress(presentation, &mut recovery, event);
                        };
                        let result = if let Some(directory) = resume_run_directory {
                            aniflow::music_video_recipe::resume(
                                request,
                                directory,
                                &cancellation,
                                progress,
                            )
                        } else {
                            aniflow::music_video_recipe::run(
                                request,
                                output_directory,
                                &cancellation,
                                progress,
                            )
                        }
                        .map_err(|error| CommandFailure::music_video(error, recovery))?;
                        print_result(CommandName::VideoMusicVideo, presentation, &result, || {
                            print_music_video_outcome(&result)
                        })
                    }
                }
                MusicVideoEntryArguments::Source => {
                    if prior_upscale_run_directory.is_some() {
                        return Err(Error::new(
                            ErrorCategory::Configuration,
                            "prior Upscayl runs require indexed-entry configuration",
                        )
                        .into());
                    }
                    let configuration = aniflow::music_video_recipe::SourceMusicVideoConfiguration::from_json_slice(&bytes)?;
                    let request = aniflow::music_video_recipe::SourceMusicVideoRequest::new(
                        absolute(source_video)?,
                        configuration,
                        provider,
                    );
                    if plan {
                        let result =
                            aniflow::music_video_recipe::plan_source(&request, &cancellation)?;
                        print_result(CommandName::VideoMusicVideo, presentation, &result, || {
                            print_source_music_video_plan(&result)
                        })
                    } else {
                        let mut recovery = None;
                        let progress = |event: &aniflow::music_video_recipe::MusicVideoProgress| {
                            observe_music_video_progress(presentation, &mut recovery, event);
                        };
                        let result = if let Some(directory) = resume_run_directory {
                            aniflow::music_video_recipe::resume_source(
                                request,
                                directory,
                                &cancellation,
                                progress,
                            )
                        } else {
                            aniflow::music_video_recipe::run_source(
                                request,
                                output_directory,
                                &cancellation,
                                progress,
                            )
                        }
                        .map_err(|error| CommandFailure::music_video(error, recovery))?;
                        print_result(CommandName::VideoMusicVideo, presentation, &result, || {
                            print_source_music_video_outcome(&result)
                        })
                    }
                }
            }
        }
        VideoCommands::MusicVideoStatus { run_directory } => {
            match aniflow::music_video_recipe::entry_kind(&run_directory)? {
                aniflow::music_video_recipe::MusicVideoEntryKind::Indexed => {
                    let result = aniflow::music_video_recipe::status(run_directory)?;
                    print_result(
                        CommandName::VideoMusicVideoStatus,
                        presentation,
                        &result,
                        || print_music_video_status(&result),
                    )
                }
                aniflow::music_video_recipe::MusicVideoEntryKind::Source => {
                    let result = aniflow::music_video_recipe::status_source(run_directory)?;
                    print_result(
                        CommandName::VideoMusicVideoStatus,
                        presentation,
                        &result,
                        || print_source_music_video_status(&result),
                    )
                }
            }
        }
        VideoCommands::AssembleFrames {
            source_video,
            frames_directory,
            frame_index,
            configuration,
            output_directory,
            resume_run_directory,
            plan,
        } => {
            let configuration = aniflow::video_assembly::AssemblyConfiguration::from_json_slice(
                &read_audio_configuration(&configuration, "video assembly configuration")?,
            )?;
            let absolute = |path: PathBuf| -> Result<PathBuf> {
                if path.is_absolute() {
                    Ok(path)
                } else {
                    std::env::current_dir()
                        .map(|directory| directory.join(path))
                        .map_err(|_| {
                            Error::new(ErrorCategory::Input, "cannot resolve input directory")
                        })
                }
            };
            let provider = std::env::current_exe().map_err(|_| {
                Error::new(
                    ErrorCategory::Dependency,
                    "cannot identify the native aniflow provider executable",
                )
            })?;
            let request = aniflow::video_assembly::AssemblyRequest::new(
                absolute(source_video)?,
                absolute(frames_directory)?,
                absolute(frame_index)?,
                configuration,
                provider,
            );
            let cancellation = cli_cancellation_token()?;
            if plan {
                let result = aniflow::video_assembly::plan(&request, &cancellation)?;
                print_result(
                    CommandName::VideoAssembleFrames,
                    presentation,
                    &result,
                    || print_pipeline_v3_plan(&result),
                )
            } else {
                let mut recovery = None;
                let progress = |event: &aniflow::PipelineV3RunProgress| {
                    observe_pipeline_v3_progress(presentation, &mut recovery, event)
                };
                let result = if let Some(directory) = resume_run_directory {
                    aniflow::video_assembly::resume(request, directory, &cancellation, progress)
                } else {
                    aniflow::video_assembly::run(request, output_directory, &cancellation, progress)
                }
                .map_err(|error| CommandFailure::pipeline_v3(error, recovery))?;
                print_result(
                    CommandName::VideoAssembleFrames,
                    presentation,
                    &result,
                    || print_pipeline_v3_outcome(&result),
                )
            }
        }
        VideoCommands::UpscaleFrames {
            source_video,
            frames_directory,
            frame_index,
            configuration,
            output_directory,
            resume_run_directory,
            plan,
        } => {
            let configuration =
                aniflow::upscayl_recovery::UpscaylRecoveryConfiguration::from_json_slice(
                    &read_audio_configuration(&configuration, "Upscayl recovery configuration")?,
                )?;
            let absolute = |path: PathBuf| -> Result<PathBuf> {
                if path.is_absolute() {
                    Ok(path)
                } else {
                    std::env::current_dir()
                        .map(|directory| directory.join(path))
                        .map_err(|_| {
                            Error::new(ErrorCategory::Input, "cannot resolve input directory")
                        })
                }
            };
            let provider = std::env::current_exe().map_err(|_| {
                Error::new(
                    ErrorCategory::Dependency,
                    "cannot identify the native aniflow provider executable",
                )
            })?;
            let request = aniflow::upscayl_recovery::UpscaylRecoveryRequest::new(
                absolute(source_video)?,
                absolute(frames_directory)?,
                absolute(frame_index)?,
                configuration,
                provider,
            );
            let cancellation = cli_cancellation_token()?;
            if plan {
                let result = aniflow::upscayl_recovery::plan(&request, &cancellation)?;
                print_result(
                    CommandName::VideoUpscaleFrames,
                    presentation,
                    &result,
                    || print_pipeline_v3_plan(&result),
                )
            } else {
                let mut recovery = None;
                let on_progress =
                    |progress: &aniflow::upscayl_recovery::UpscaylRecoveryProgress| {
                        observe_upscayl_progress(presentation, &mut recovery, progress);
                    };
                let result = if let Some(directory) = resume_run_directory {
                    aniflow::upscayl_recovery::resume(
                        request,
                        directory,
                        &cancellation,
                        on_progress,
                    )
                } else {
                    aniflow::upscayl_recovery::run(
                        request,
                        output_directory,
                        &cancellation,
                        on_progress,
                    )
                }
                .map_err(|error| CommandFailure::pipeline_v3(error, recovery))?;
                print_result(
                    CommandName::VideoUpscaleFrames,
                    presentation,
                    &result,
                    || print_pipeline_v3_outcome(&result),
                )
            }
        }
        VideoCommands::UpscalePreview {
            source_video,
            frames_directory,
            frame_index,
            configuration,
            range,
            output_directory,
            resume_run_directory,
            plan,
        } => {
            let configuration =
                aniflow::upscayl_recovery::preview::PreviewConfiguration::from_json_slice(
                    &read_audio_configuration(&configuration, "Upscayl preview configuration")?,
                )?;
            let absolute = |path: PathBuf| -> Result<PathBuf> {
                if path.is_absolute() {
                    Ok(path)
                } else {
                    std::env::current_dir()
                        .map(|directory| directory.join(path))
                        .map_err(|_| {
                            Error::new(ErrorCategory::Input, "cannot resolve input directory")
                        })
                }
            };
            let provider = std::env::current_exe().map_err(|_| {
                Error::new(
                    ErrorCategory::Dependency,
                    "cannot identify the native aniflow provider executable",
                )
            })?;
            let request = aniflow::upscayl_recovery::preview::PreviewRequest::new(
                absolute(source_video)?,
                absolute(frames_directory)?,
                absolute(frame_index)?,
                configuration,
                range,
                provider,
            );
            let cancellation = cli_cancellation_token()?;
            if plan {
                let result = aniflow::upscayl_recovery::preview::plan(&request, &cancellation)?;
                print_result(
                    CommandName::VideoUpscalePreview,
                    presentation,
                    &result,
                    || print_upscale_preview_plan(&result),
                )
            } else {
                let mut recovery = None;
                let on_progress =
                    |progress: &aniflow::upscayl_recovery::UpscaylRecoveryProgress| {
                        observe_upscayl_progress(presentation, &mut recovery, progress);
                    };
                let result = if let Some(directory) = resume_run_directory {
                    aniflow::upscayl_recovery::preview::resume(
                        request,
                        directory,
                        &cancellation,
                        on_progress,
                    )
                } else {
                    aniflow::upscayl_recovery::preview::run(
                        request,
                        output_directory,
                        &cancellation,
                        on_progress,
                    )
                }
                .map_err(|error| CommandFailure::pipeline_v3(error, recovery))?;
                print_result(
                    CommandName::VideoUpscalePreview,
                    presentation,
                    &result,
                    || print_upscale_preview_outcome(&result),
                )
            }
        }
        VideoCommands::RepairFrames {
            source_video,
            frames_directory,
            frame_index,
            configuration,
            ranges,
            output_directory,
            resume_run_directory,
            plan,
        } => {
            let bytes = read_audio_configuration(&configuration, "frame repair configuration")?;
            let document: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| {
                Error::new(
                    ErrorCategory::Input,
                    "invalid frame repair configuration JSON",
                )
            })?;
            let named = document.get("schema").and_then(serde_json::Value::as_str)
                == Some(aniflow::frame_repair::allenk::ALLENK_REPAIR_CONFIGURATION_SCHEMA_V1);
            let ranges = ranges
                .iter()
                .map(|range| range.parse())
                .collect::<Result<Vec<aniflow::frame_selection::InclusiveFrameRange>>>()?;
            let absolute = |path: PathBuf| -> Result<PathBuf> {
                if path.is_absolute() {
                    Ok(path)
                } else {
                    std::env::current_dir()
                        .map(|directory| directory.join(path))
                        .map_err(|_| {
                            Error::new(ErrorCategory::Input, "cannot resolve input directory")
                        })
                }
            };
            let provider = std::env::current_exe().map_err(|_| {
                Error::new(
                    ErrorCategory::Dependency,
                    "cannot identify the native aniflow provider executable",
                )
            })?;
            let cancellation = cli_cancellation_token()?;
            if named {
                let configuration =
                    aniflow::frame_repair::allenk::AllenkRepairConfiguration::from_json_slice(
                        &bytes,
                    )?;
                let request = aniflow::frame_repair::allenk::AllenkRepairRequest::new(
                    absolute(source_video)?,
                    absolute(frames_directory)?,
                    absolute(frame_index)?,
                    configuration,
                    ranges,
                    provider,
                );
                if plan {
                    let result = aniflow::frame_repair::allenk::plan(&request, &cancellation)?;
                    print_result(
                        CommandName::VideoRepairFrames,
                        presentation,
                        &result,
                        || print_pipeline_v3_plan(&result),
                    )
                } else {
                    let mut recovery = None;
                    let progress = |event: &aniflow::PipelineV3RunProgress| {
                        observe_pipeline_v3_progress(presentation, &mut recovery, event)
                    };
                    let result = if let Some(directory) = resume_run_directory {
                        aniflow::frame_repair::allenk::resume(
                            request,
                            directory,
                            &cancellation,
                            progress,
                        )
                    } else {
                        aniflow::frame_repair::allenk::run(
                            request,
                            output_directory,
                            &cancellation,
                            progress,
                        )
                    }
                    .map_err(|error| CommandFailure::pipeline_v3(error, recovery))?;
                    print_result(
                        CommandName::VideoRepairFrames,
                        presentation,
                        &result,
                        || print_pipeline_v3_outcome(&result),
                    )
                }
            } else {
                let configuration =
                    aniflow::frame_repair::FrameRepairConfiguration::from_json_slice(&bytes)?;
                if resume_run_directory.is_some() {
                    return Err(Error::new(ErrorCategory::Configuration, "generic direct-image repair remains fresh-run only; resume requires an explicit named configuration").into());
                }
                let request = aniflow::frame_repair::FrameRepairRequest::new(
                    absolute(source_video)?,
                    absolute(frames_directory)?,
                    absolute(frame_index)?,
                    configuration,
                    ranges,
                    provider,
                );
                if plan {
                    let result = aniflow::frame_repair::plan(&request, &cancellation)?;
                    print_result(
                        CommandName::VideoRepairFrames,
                        presentation,
                        &result,
                        || print_pipeline_v3_plan(&result),
                    )
                } else {
                    let mut recovery = None;
                    let result = aniflow::frame_repair::run(
                        request,
                        output_directory,
                        &cancellation,
                        |progress| {
                            observe_pipeline_v3_progress(presentation, &mut recovery, progress);
                        },
                    )
                    .map_err(|error| CommandFailure::pipeline_v3(error, recovery))?;
                    print_result(
                        CommandName::VideoRepairFrames,
                        presentation,
                        &result,
                        || print_pipeline_v3_outcome(&result),
                    )
                }
            }
        }
        VideoCommands::ImportFrames {
            source_video,
            frames_directory,
            frame_index,
            configuration,
            output_directory,
            plan,
        } => {
            let configuration = aniflow::frame_import::FrameImportConfiguration::from_json_slice(
                &read_audio_configuration(&configuration, "frame import configuration")?,
            )?;
            let absolute = |path: PathBuf| -> Result<PathBuf> {
                if path.is_absolute() {
                    Ok(path)
                } else {
                    std::env::current_dir()
                        .map(|directory| directory.join(path))
                        .map_err(|_| {
                            Error::new(ErrorCategory::Input, "cannot resolve input directory")
                        })
                }
            };
            let provider = std::env::current_exe().map_err(|_| {
                Error::new(
                    ErrorCategory::Dependency,
                    "cannot identify the native aniflow provider executable",
                )
            })?;
            let request = aniflow::frame_import::FrameImportRequest::new(
                absolute(source_video)?,
                absolute(frames_directory)?,
                absolute(frame_index)?,
                configuration,
                provider,
            );
            let cancellation = cli_cancellation_token()?;
            if plan {
                let result = aniflow::frame_import::plan(&request, &cancellation)?;
                print_result(
                    CommandName::VideoImportFrames,
                    presentation,
                    &result,
                    || print_pipeline_v3_plan(&result),
                )
            } else {
                let mut recovery = None;
                let result = aniflow::frame_import::run(
                    request,
                    output_directory,
                    &cancellation,
                    |progress| {
                        observe_pipeline_v3_progress(presentation, &mut recovery, progress);
                    },
                )
                .map_err(|error| CommandFailure::pipeline_v3(error, recovery))?;
                print_result(
                    CommandName::VideoImportFrames,
                    presentation,
                    &result,
                    || print_pipeline_v3_outcome(&result),
                )
            }
        }
        VideoCommands::InterpolationPlan {
            configuration,
            frame_index,
        } => dispatch_interpolation_plan(&configuration, &frame_index, presentation),
        VideoCommands::FrameSelectionPlan {
            frame_index,
            ranges,
        } => {
            let ranges = ranges
                .iter()
                .map(|range| range.parse())
                .collect::<Result<Vec<aniflow::frame_selection::InclusiveFrameRange>>>()?;
            let index = read_video_frame_index(&frame_index)?;
            let plan = aniflow::frame_selection::plan_from_rife_index(&index, &ranges)?;
            print_result(
                CommandName::VideoFrameSelectionPlan,
                presentation,
                &plan,
                || {
                    println!("aniflow frame selection preview");
                    println!(
                        "  selected: {}; unselected: {}; total: {}",
                        plan.selected_frame_count,
                        plan.unselected_frame_count,
                        plan.source_frame_count
                    );
                    for range in &plan.ranges {
                        println!(
                            "  frames {}:{} -> ordinals [{}, {}); {} frames; time [{}, {})",
                            range.first_frame,
                            range.last_frame,
                            range.start_ordinal,
                            range.end_ordinal_exclusive,
                            range.frame_count,
                            range.source_time.start,
                            range.source_time.end
                        );
                        println!(
                            "    {} through {}",
                            range.first_filename, range.last_filename
                        );
                    }
                    println!("  evidence: index declarations only; historical processing: unknown");
                    println!(
                        "  source/frame bytes, decoded images and untouched bytes: not verified"
                    );
                    println!("  import, repair, provider launch and file writes: not performed");
                },
            )
        }
    }
}

fn read_video_frame_index(
    path: &std::path::Path,
) -> Result<aniflow::video_interpolation::RifeFrameIndex> {
    use aniflow::video_interpolation::{RIFE_MAXIMUM_INDEX_BYTES, RifeFrameIndex};
    use std::io::Read;
    let metadata = std::fs::symlink_metadata(path)
        .map_err(|_| Error::new(ErrorCategory::Input, "frame index is unavailable"))?;
    if !metadata.is_file() || metadata.len() > RIFE_MAXIMUM_INDEX_BYTES {
        return Err(Error::new(
            ErrorCategory::Input,
            "frame index must be a regular file no larger than 16 MiB",
        ));
    }
    let file = std::fs::File::open(path)
        .map_err(|_| Error::new(ErrorCategory::Input, "frame index cannot be opened"))?;
    let mut bytes = Vec::new();
    file.take(RIFE_MAXIMUM_INDEX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::new(ErrorCategory::Input, "frame index cannot be read"))?;
    RifeFrameIndex::from_json_slice(&bytes)
}

fn dispatch_interpolation_plan(
    configuration: &std::path::Path,
    frame_index: &std::path::Path,
    presentation: Presentation,
) -> CommandResult<()> {
    use aniflow::video_interpolation::{self, RifeConfiguration};
    let configuration = RifeConfiguration::from_json_slice(&read_audio_configuration(
        configuration,
        "RIFE configuration",
    )?)?;
    let index = read_video_frame_index(frame_index)?;
    let plan = video_interpolation::plan(&configuration, &index)?;
    print_result(
        CommandName::VideoInterpolationPlan,
        presentation,
        &plan,
        || {
            println!("aniflow RIFE interpolation plan");
            println!("  enabled: {}", plan.enabled);
            println!(
                "  frames: {} -> {}",
                plan.source_frame_count, plan.output_frame_count
            );
            println!(
                "  frame rate: {} -> {}",
                plan.source_frame_rate, plan.output_frame_rate
            );
            println!("  unchanged duration: {}", plan.duration);
            if let Some(resources) = &plan.resources {
                println!(
                    "  preset: {:?}; active pairs: {}; workers: {}",
                    resources.preset, resources.maximum_active_pairs, resources.threads
                );
                println!(
                    "  padded geometry: {} x {}",
                    resources.padded_width, resources.padded_height
                );
                println!(
                    "  uncalibrated estimate: {} MiB; admission budget: {} MiB",
                    resources.estimated_working_memory_mib, resources.working_memory_budget_mib
                );
            }
            println!("  memory quota enforced: false; native qualified: false");
            println!("  tool/model inspection, launch, downloads, media assembly: not performed");
        },
    )
}

fn dispatch_toolchain(command: ToolchainCommands, presentation: Presentation) -> CommandResult<()> {
    let (command_name, arguments) = match command {
        ToolchainCommands::PackageWorkflow {
            configuration,
            output_directory,
        } => {
            let request = toolchain::WorkflowSetupRequest::load(configuration)?;
            let value = toolchain::workflow_bundle::create(
                &request,
                &absolute_delivery_path(output_directory)?,
                &cli_cancellation_token()?,
            )?;
            return print_result(
                CommandName::ToolchainPackageWorkflow,
                presentation,
                &value,
                || {
                    println!(
                        "Private inert package: {} files; manifest {}; no installation, registration or execution",
                        value.file_count, value.manifest_sha256
                    )
                },
            );
        }
        ToolchainCommands::InspectWorkflowBundle {
            directory,
            manifest_sha256,
            reobserve_dependencies,
        } => {
            let value = toolchain::workflow_bundle::observe(
                &absolute_delivery_path(directory)?,
                &manifest_sha256,
                reobserve_dependencies,
                &cli_cancellation_token()?,
            )?;
            return print_result(
                CommandName::ToolchainInspectWorkflowBundle,
                presentation,
                &value,
                || {
                    println!(
                        "Retained package {}; current dependencies {}; native qualification remains false",
                        value.retained_integrity, value.current_dependencies
                    )
                },
            );
        }
        ToolchainCommands::PrepareWorkflow { configuration } => {
            let request = toolchain::WorkflowSetupRequest::load(configuration)?;
            let report = toolchain::prepare_workflow_setup(&request)?;
            return print_result(
                CommandName::ToolchainPrepareWorkflow,
                presentation,
                &report,
                || {
                    println!("Selected workflow prerequisites ready: {}", report.ready);
                    for step in &report.selections {
                        println!("  {}: {}", step.role, step.preparation.ready);
                    }
                    for diagnostic in &report.diagnostics {
                        println!("  {}", escape_terminal_controls(diagnostic));
                    }
                    println!("Omitted roles: {}", report.omitted_roles.join(", "));
                },
            );
        }
        ToolchainCommands::PrepareCore { configuration } => {
            let request = toolchain::CoreMediaSetupRequest::load(configuration)?;
            let report = toolchain::prepare_core_media_setup(&request)?;
            return print_result(
                CommandName::ToolchainPrepareCore,
                presentation,
                &report,
                || {
                    println!("Selected core prerequisites ready: {}", report.ready);
                    for diagnostic in &report.diagnostics {
                        println!("  {diagnostic}");
                    }
                    println!("Source/runtime/provider qualification remains unobserved");
                },
            );
        }
        ToolchainCommands::PreparePublishing { configuration } => {
            let request = toolchain::PublishingSetupRequest::load(configuration)?;
            let report = toolchain::prepare_publishing_setup(&request)?;
            return print_result(
                CommandName::ToolchainPreparePublishing,
                presentation,
                &report,
                || {
                    println!("Selected publishing prerequisites ready: {}", report.ready);
                    for step in &report.selections {
                        println!("  {}: {}", step.capability_id, step.preparation.ready);
                    }
                    for diagnostic in &report.diagnostics {
                        println!("  {diagnostic}");
                    }
                    println!(
                        "Runtime/source/provider qualification and publication authority: unestablished"
                    );
                },
            );
        }
        ToolchainCommands::Managed(arguments) => {
            return managed_commands::dispatch(arguments, presentation);
        }
        ToolchainCommands::Doctor { arguments } => (CommandName::ToolchainDoctor, arguments),
        ToolchainCommands::Plan { arguments } => (CommandName::ToolchainPlan, arguments),
        ToolchainCommands::Probe { configuration } => {
            return dispatch_toolchain_probe(configuration, presentation);
        }
        ToolchainCommands::PrepareRegistration { configuration } => {
            return dispatch_toolchain_registration(configuration, presentation);
        }
        ToolchainCommands::PrepareMedia { configuration } => {
            return dispatch_media_setup(configuration, presentation);
        }
    };
    let profile = ToolchainProfile::load(&arguments.profile)?;
    let inventory = ToolchainInventory::load(&arguments.inventory)?;
    let report = toolchain::inspect_profile(&profile, &inventory, &arguments.capabilities)?;
    if command_name == CommandName::ToolchainDoctor && !report.ready {
        if presentation == Presentation::Human {
            print_toolchain_report(command_name, &arguments, &report);
        }
        let mut failure = CommandFailure::from(Error::new(
            ErrorCategory::Dependency,
            "toolchain inventory is not ready; review the retained facts and setup actions",
        ));
        failure.toolchain_report = Some(Box::new(report));
        return Err(failure);
    }
    print_result(command_name, presentation, &report, || {
        print_toolchain_report(command_name, &arguments, &report);
    })
}

fn dispatch_media_setup(
    configuration_path: PathBuf,
    presentation: Presentation,
) -> CommandResult<()> {
    let request = MediaSetupRequest::load(&configuration_path)?;
    let preparation = toolchain::prepare_media_setup(&request)?;
    if !preparation.ready {
        if presentation == Presentation::Human {
            print_media_setup(&preparation);
        }
        let mut failure = CommandFailure::from(Error::new(
            ErrorCategory::Dependency,
            "media setup is not ready; review the retained diagnostics and inventory facts",
        ));
        failure.media_setup_preparation = Some(Box::new(preparation));
        return Err(failure);
    }
    print_result(
        CommandName::ToolchainPrepareMedia,
        presentation,
        &preparation,
        || {
            print_media_setup(&preparation);
        },
    )
}

fn print_media_setup(preparation: &MediaSetupPreparation) {
    println!(
        "Selected media setup: {}",
        if preparation.ready {
            "ready for review"
        } else {
            "not ready"
        }
    );
    println!("Request SHA-256: {}", preparation.request_sha256);
    for diagnostic in &preparation.diagnostics {
        println!("  {}", escape_terminal_controls(diagnostic));
    }
    let failures = preparation
        .inspection
        .facts
        .iter()
        .filter(|fact| fact.status != toolchain::ToolchainStatus::Installed)
        .collect::<Vec<_>>();
    for fact in failures.iter().take(8) {
        let (detail, shortened) = toolchain_probe_human_preview(&fact.detail);
        println!(
            "  {} {}: {}{}",
            escape_terminal_controls(&fact.capability_id),
            escape_terminal_controls(&fact.check),
            detail,
            if shortened { "…" } else { "" }
        );
    }
    if failures.len() > 8 {
        println!(
            "  {} more inventory facts are available with --output json.",
            failures.len() - 8
        );
    }
    for action in &preparation.inspection.actions {
        let (detail, shortened) = toolchain_probe_human_preview(&action.detail);
        println!(
            "  Action {}: {}{}",
            escape_terminal_controls(&action.kind),
            detail,
            if shortened { "…" } else { "" }
        );
    }
    for file in &preparation.files {
        println!(
            "  {} SHA-256: {}",
            escape_terminal_controls(&file.relative_path),
            file.sha256
        );
    }
    if preparation.ready {
        println!(
            "Use --output json to review configuration.json content, then save the approved configuration and pass it explicitly to the selected video command."
        );
    }
    println!(
        "No setup files written or tools launched. Native qualification remains pending; host runtime identity remains unobserved."
    );
}

fn dispatch_toolchain_registration(
    configuration_path: PathBuf,
    presentation: Presentation,
) -> CommandResult<()> {
    let request = AudioInspectionRegistrationRequest::load(&configuration_path)?;
    let preparation = toolchain::prepare_audio_inspection_registration(&request)?;
    if !preparation.ready {
        if presentation == Presentation::Human {
            print_toolchain_registration(&preparation);
        }
        let mut failure = CommandFailure::from(Error::new(
            ErrorCategory::Dependency,
            "registration preparation is not ready; review the retained diagnostics and inventory facts",
        ));
        failure.toolchain_registration_preparation = Some(Box::new(preparation));
        return Err(failure);
    }
    print_result(
        CommandName::ToolchainPrepareRegistration,
        presentation,
        &preparation,
        || {
            print_toolchain_registration(&preparation);
        },
    )
}

fn print_toolchain_registration(preparation: &ToolchainRegistrationPreparation) {
    println!(
        "Native audio registration preparation: {}",
        if preparation.ready {
            "ready for review"
        } else {
            "not ready"
        }
    );
    println!("Request SHA-256: {}", preparation.request_sha256);
    if let Some(adapter) = &preparation.adapter {
        println!(
            "Adapter {} SHA-256: {}",
            escape_terminal_controls(&adapter.id),
            adapter.executable_sha256
        );
    }
    for diagnostic in &preparation.diagnostics {
        println!("  {}", escape_terminal_controls(diagnostic));
    }
    let failures = preparation
        .inspection
        .facts
        .iter()
        .filter(|fact| fact.status != toolchain::ToolchainStatus::Installed)
        .collect::<Vec<_>>();
    for fact in failures.iter().take(8) {
        let (detail, shortened) = toolchain_probe_human_preview(&fact.detail);
        println!(
            "  {} {}: {}{}",
            escape_terminal_controls(&fact.capability_id),
            escape_terminal_controls(&fact.check),
            detail,
            if shortened { "…" } else { "" }
        );
    }
    if failures.len() > 8 {
        println!(
            "  {} more inventory facts are available with --output json.",
            failures.len() - 8
        );
    }
    for file in &preparation.files {
        println!(
            "  {} SHA-256: {}",
            escape_terminal_controls(&file.relative_path),
            file.sha256
        );
    }
    if preparation.ready {
        println!(
            "Use --output json to review the four document contents. Save approved documents in the declared registration directory, then supply registration.json and preflight.json explicitly to Pipeline v3."
        );
        println!(
            "Before adopting the first plan, compare its locked adapter digest with this preparation. Re-prepare and review if the adapter changed."
        );
    }
    println!(
        "No setup files written or providers registered. Native qualification remains pending."
    );
}

fn dispatch_toolchain_probe(
    configuration_path: PathBuf,
    presentation: Presentation,
) -> CommandResult<()> {
    let configuration = ToolchainProbeConfiguration::load(&configuration_path)?;
    let cancellation = cli_cancellation_token()?;
    let report = toolchain::probe_tools(&configuration, &cancellation)?;
    if !report.complete {
        if presentation == Presentation::Human {
            print_toolchain_probe_report(&configuration_path, &report);
        }
        let mut failure = CommandFailure::from(Error::new(
            ErrorCategory::Dependency,
            "toolchain probe is incomplete; review the retained process evidence and diagnostics",
        ));
        failure.toolchain_probe_report = Some(Box::new(report));
        return Err(failure);
    }
    print_result(CommandName::ToolchainProbe, presentation, &report, || {
        print_toolchain_probe_report(&configuration_path, &report);
    })
}

fn print_toolchain_probe_report(
    configuration_path: &std::path::Path,
    report: &ToolchainProbeReport,
) {
    println!("aniflow toolchain probe");
    println!(
        "  configuration: {}",
        escape_terminal_controls(&configuration_path.display().to_string())
    );
    println!(
        "  request SHA-256: {}",
        escape_terminal_controls(&report.request_sha256)
    );
    println!("  probe complete: {}", report.complete);
    println!("  native qualification: {}", report.native_qualification);
    println!("  inventory and provider registration: not written");
    println!("  human previews are bounded; use --output json for full retained evidence");
    println!("requested tools");
    for requested in &report.configuration.tools {
        println!(
            "  {} / {:?}: {}",
            escape_terminal_controls(&requested.dependency_id),
            requested.profile,
            escape_terminal_controls(&requested.path.display().to_string()),
        );
        println!(
            "    expected SHA-256: {}",
            escape_terminal_controls(&requested.expected_sha256)
        );
        if let Some(revision) = &requested.caller_package_revision {
            println!(
                "    caller-supplied package revision: {}",
                escape_terminal_controls(revision)
            );
        }
    }
    let limits = &report.configuration.limits;
    println!(
        "  time bounds: command {} ms; total {} ms; termination grace {} ms",
        limits.timeout_milliseconds,
        limits.total_timeout_milliseconds,
        limits.termination_grace_milliseconds,
    );
    println!(
        "  capture bounds: stdout {} bytes; stderr {} bytes; total {} bytes",
        limits.maximum_stdout_bytes,
        limits.maximum_stderr_bytes,
        limits.maximum_total_capture_bytes,
    );
    println!(
        "  hash bounds: executable {} bytes; total {} bytes",
        limits.maximum_executable_bytes, limits.maximum_total_hash_bytes,
    );
    println!("probe evidence");
    for tool in &report.tools {
        println!(
            "  {} / {:?}: {:?}",
            escape_terminal_controls(&tool.dependency_id),
            tool.profile,
            tool.status,
        );
        println!(
            "    executable SHA-256 before: {}; after: {}",
            escape_terminal_controls(tool.before_sha256.as_deref().unwrap_or("unobserved")),
            escape_terminal_controls(tool.after_sha256.as_deref().unwrap_or("unobserved")),
        );
        if tool.commands.is_empty() {
            println!("    no process command was started");
        }
        for command in &tool.commands {
            println!(
                "    command: {}",
                escape_terminal_controls(&command.command_id)
            );
            println!(
                "      direct argv: {}",
                escape_terminal_controls(&format!("{:?}", command.arguments))
            );
            println!(
                "      process outcome: {:?}; exit code: {:?}; signal: {:?}; duration: {} ms",
                command.outcome, command.exit_code, command.signal, command.duration_milliseconds,
            );
            if let Some(detail) = &command.detail {
                println!("      process detail: {}", escape_terminal_controls(detail));
            }
            for (stream, capture) in [("stdout", &command.stdout), ("stderr", &command.stderr)] {
                println!(
                    "      {stream}: {} retained / {} observed bytes; capture truncated: {}; retained SHA-256: {}",
                    capture.retained_hex.len() / 2,
                    capture.total_bytes,
                    capture.truncated,
                    escape_terminal_controls(&capture.sha256),
                );
                let (label, (preview, shortened)) = match capture.text() {
                    Ok(text) => ("text", toolchain_probe_human_preview(&text)),
                    Err(_) => (
                        "non-UTF-8 retained bytes (hex)",
                        toolchain_probe_human_preview(&capture.retained_hex),
                    ),
                };
                println!("        {label} preview (shortened: {shortened}): {preview}");
            }
        }
        if let Some(version) = &tool.version {
            println!(
                "    parsed version token: {}",
                escape_terminal_controls(&version.raw_token)
            );
            println!(
                "    normalized version: {}; normalization: {:?}",
                escape_terminal_controls(
                    version
                        .normalized_semver
                        .as_deref()
                        .unwrap_or("unavailable")
                ),
                version.normalization,
            );
        }
        if let Some(observation) = &tool.observation {
            println!(
                "    observation SHA-256: {}",
                escape_terminal_controls(&observation.executable_sha256)
            );
            println!(
                "    observed version: {}",
                escape_terminal_controls(observation.version.as_deref().unwrap_or("unavailable"))
            );
            println!(
                "    caller-supplied package revision: {}",
                escape_terminal_controls(
                    observation
                        .package_revision
                        .as_deref()
                        .unwrap_or("unavailable")
                )
            );
            println!("    native scale: {:?}", observation.native_scale);
            for (label, values) in [
                ("flags", &observation.flags),
                ("features", &observation.features),
            ] {
                let shown = values.len().min(12);
                println!(
                    "    parsed {label}: {} total; first {shown}: {}; {} more",
                    values.len(),
                    escape_terminal_controls(&format!("{:?}", &values[..shown])),
                    values.len() - shown,
                );
            }
            println!(
                "    provenance: {}",
                escape_terminal_controls(&observation.provenance)
            );
        } else {
            println!("    digest-bound observation: unavailable");
        }
        for diagnostic in &tool.diagnostics {
            println!("    diagnostic: {}", escape_terminal_controls(diagnostic));
        }
    }
}

fn toolchain_probe_human_preview(value: &str) -> (String, bool) {
    // Bound before escaping as well, so large captures cannot expand the preview buffer.
    let prefix: String = value.chars().take(501).collect();
    let escaped = escape_terminal_controls(&prefix);
    let mut characters = escaped.chars();
    let preview = characters.by_ref().take(500).collect();
    (preview, characters.next().is_some())
}

fn print_toolchain_report(
    command: CommandName,
    arguments: &ToolchainArguments,
    report: &ToolchainReport,
) {
    let operation = if command == CommandName::ToolchainDoctor {
        "doctor"
    } else {
        "plan"
    };
    println!("aniflow toolchain {operation}");
    println!(
        "  profile: {}",
        escape_terminal_controls(&arguments.profile.display().to_string())
    );
    println!(
        "  inventory: {}",
        escape_terminal_controls(&arguments.inventory.display().to_string())
    );
    println!(
        "  profile ID: {}",
        escape_terminal_controls(&report.profile_id)
    );
    println!(
        "  selected capabilities: {}",
        escape_terminal_controls(&report.selected_capabilities.join(", "))
    );
    println!("  inventory consistency ready: {}", report.ready);
    println!("  native qualification: {}", report.native_qualification);
    println!("  tool execution: not performed; provider registration: manual");
    println!("facts");
    for fact in &report.facts {
        println!(
            "  {} / {} / {}: {:?}",
            escape_terminal_controls(&fact.capability_id),
            escape_terminal_controls(fact.dependency_id.as_deref().unwrap_or("capability")),
            escape_terminal_controls(&fact.check),
            fact.status,
        );
        println!("    {}", escape_terminal_controls(&fact.detail));
        println!(
            "    provenance: {}",
            escape_terminal_controls(fact.provenance.as_deref().unwrap_or("unspecified"))
        );
    }
    println!("reviewable setup actions");
    if report.actions.is_empty() {
        println!("  none identified by this inventory comparison");
    }
    for action in &report.actions {
        println!(
            "  {} / {} / {}: {}",
            escape_terminal_controls(&action.capability_id),
            escape_terminal_controls(action.dependency_id.as_deref().unwrap_or("capability")),
            escape_terminal_controls(&action.kind),
            escape_terminal_controls(&action.detail),
        );
        for locator in &action.suggested_locators {
            println!("    {}", escape_terminal_controls(locator));
        }
    }
}

fn dispatch_cache(command: CacheCommands, presentation: Presentation) -> CommandResult<()> {
    match command {
        CacheCommands::Inspect { policy } => {
            let report = aniflow::cache_v3::inspect_cache(&load_cache_policy(&policy)?)?;
            print_result(CommandName::CacheInspect, presentation, &report, || {
                println!(
                    "{} entries, {} bytes; writer present: {}",
                    report.entries.len(),
                    report.byte_count,
                    report.writer_present
                );
                for entry in &report.entries {
                    println!(
                        "{} {:?} {} bytes",
                        entry.key_sha256, entry.state, entry.byte_count
                    );
                }
            })
        }
        CacheCommands::Invalidate { policy, key } => {
            let report = aniflow::cache_v3::invalidate_cache(&load_cache_policy(&policy)?, &key)?;
            print_result(CommandName::CacheInvalidate, presentation, &report, || {
                println!(
                    "{} entries invalidated; {} bytes reclaimed",
                    report.removed_keys.len(),
                    report.reclaimed_bytes
                );
            })
        }
        CacheCommands::Prune { policy, apply } => {
            let report = aniflow::cache_v3::prune_cache(&load_cache_policy(&policy)?, !apply)?;
            print_result(CommandName::CachePrune, presentation, &report, || {
                println!(
                    "{} entries selected, {} removed; preview: {}",
                    report.selected_keys.len(),
                    report.removed_keys.len(),
                    report.dry_run
                );
                for key in &report.selected_keys {
                    println!("{key}");
                }
            })
        }
    }
}

fn dispatch_plan_v3(
    pipeline: PathBuf,
    input_bindings: Vec<PipelineInputBinding>,
    provider_registrations: Vec<PathBuf>,
    toolchain_preflight: Option<PathBuf>,
    context: PipelinePlanningContext,
    presentation: Presentation,
) -> CommandResult<()> {
    let plan = aniflow::plan_v3(pipeline, &input_bindings, &provider_registrations, &context)?;
    let plan = if let Some(path) = toolchain_preflight {
        let configuration = ToolchainPreflightConfiguration::load(path)?;
        let registry = load_provider_registry(&provider_registrations)?;
        aniflow::bind_toolchain_preflight(plan, &registry, &configuration)?
    } else {
        plan
    };
    print_result(CommandName::PlanV3, presentation, &plan, || {
        print_pipeline_v3_plan(&plan);
    })
}

fn pipeline_v3_context(
    cpu_threads: u16,
    memory_mib: u64,
    storage_mib: u64,
    gpu_available: bool,
    network_available: bool,
    allow_side_effect: Vec<SideEffectArgument>,
    offline: bool,
) -> PipelinePlanningContext {
    PipelinePlanningContext {
        host: HostResources {
            cpu_threads,
            memory_mib,
            storage_mib,
            gpu_available,
            network_available,
        },
        allowed_side_effects: allow_side_effect.into_iter().map(Into::into).collect(),
        offline,
    }
}

fn load_provider_registry(paths: &[PathBuf]) -> Result<ProviderRegistry> {
    let mut registry = ProviderRegistry::new();
    for path in paths {
        let registration = ProviderRegistrationDocument::load(path)?.into_registration()?;
        registry.register(registration)?;
    }
    Ok(registry)
}

fn dispatch_segment(command: SegmentCommands, presentation: Presentation) -> CommandResult<()> {
    match command {
        SegmentCommands::Plan {
            input,
            output_directory,
            segment_duration_ms,
            mode,
            process_timeout_seconds,
            streams,
        } => {
            let request =
                SegmentRequest::new(input, output_directory, segment_duration_ms, mode.into())
                    .with_process_timeout_seconds(process_timeout_seconds)
                    .with_stream_selection(streams.into());
            let plan = aniflow::plan_segments(&request)?;
            print_result(CommandName::SegmentPlan, presentation, &plan, || {
                print_segment_plan(&plan);
            })
        }
        SegmentCommands::Run {
            input,
            output_directory,
            segment_duration_ms,
            mode,
            process_timeout_seconds,
            streams,
        } => {
            let request =
                SegmentRequest::new(input, output_directory, segment_duration_ms, mode.into())
                    .with_process_timeout_seconds(process_timeout_seconds)
                    .with_stream_selection(streams.into());
            let cancellation = cli_cancellation_token()?;
            let outcome = if presentation == Presentation::Human {
                aniflow::segment_with_progress(request, &cancellation, print_segment_progress)?
            } else {
                aniflow::segment_with_progress(request, &cancellation, |_| {})?
            };
            print_result(CommandName::SegmentRun, presentation, &outcome, || {
                print_segment_outcome(&outcome);
            })
        }
        SegmentCommands::Resume { run_directory } => {
            let cancellation = cli_cancellation_token()?;
            let outcome = if presentation == Presentation::Human {
                aniflow::resume_segments_with_progress(
                    &run_directory,
                    &cancellation,
                    print_segment_progress,
                )?
            } else {
                aniflow::resume_segments_with_progress(&run_directory, &cancellation, |_| {})?
            };
            print_result(CommandName::SegmentResume, presentation, &outcome, || {
                print_segment_outcome(&outcome);
            })
        }
        SegmentCommands::Reconstruct {
            run_directory,
            output_file,
        } => {
            let cancellation = cli_cancellation_token()?;
            let report = if presentation == Presentation::Human {
                aniflow::reconstruct_segments_with_progress(
                    &run_directory,
                    &output_file,
                    &cancellation,
                    print_segment_progress,
                )?
            } else {
                aniflow::reconstruct_segments_with_progress(
                    &run_directory,
                    &output_file,
                    &cancellation,
                    |_| {},
                )?
            };
            print_result(
                CommandName::SegmentReconstruct,
                presentation,
                &report,
                || print_reconstruction_report(&report),
            )
        }
    }
}

fn cli_cancellation_token() -> Result<aniflow::CancellationToken> {
    let cancellation = aniflow::CancellationToken::default();
    let signal = cancellation.clone();
    ctrlc::set_handler(move || signal.cancel()).map_err(|error| {
        Error::new(
            ErrorCategory::Internal,
            format!("failed to install cancellation handler: {error}"),
        )
    })?;
    Ok(cancellation)
}

fn print_segment_plan(plan: &SegmentPlan) {
    println!("aniflow short-segment plan");
    println!("  source: {}", plan.source.display());
    println!("  segments: {}", plan.expected_segments);
    println!("  duration: {} ms", plan.segment_duration_ms);
    println!("  mode: {:?}", plan.mode);
    println!("  accuracy: {:?}", plan.boundary_accuracy);
    println!("  stream policy: {}", plan.stream_policy);
    println!("  estimated bytes: {}", plan.estimated_required_bytes);
}

fn print_segment_outcome(outcome: &SegmentOutcome) {
    println!("segment manifest: {}", outcome.manifest.display());
    println!("segments: {}", outcome.segment_count);
    println!("generated: {}", outcome.generated_segments);
    println!("reused: {}", outcome.resumed_segments);
}

fn print_reconstruction_report(report: &ReconstructionReport) {
    println!("reconstructed: {}", report.output.display());
    println!("validated: {}", report.validated);
    println!("duration delta: {} ms", report.duration_delta_ms);
    println!("tolerance: {} ms", report.tolerance_ms);
}

fn print_segment_progress(progress: &SegmentProgress) {
    match progress {
        SegmentProgress::Planned { segments } => println!("planned {segments} segments"),
        SegmentProgress::SegmentStarted { index, total } => {
            println!("segment {index}/{total}: running")
        }
        SegmentProgress::SegmentReused { index, total } => {
            println!("segment {index}/{total}: reused")
        }
        SegmentProgress::SegmentComplete { index, total } => {
            println!("segment {index}/{total}: complete")
        }
        SegmentProgress::ReconstructionStarted => println!("reconstruction: running"),
        SegmentProgress::ReconstructionComplete => println!("reconstruction: complete"),
        _ => {}
    }
}

fn print_result<T, F>(
    command: CommandName,
    presentation: Presentation,
    result: &T,
    print_human: F,
) -> CommandResult<()>
where
    T: Clone + Serialize,
    F: FnOnce(),
{
    match presentation {
        Presentation::Human => {
            print_human();
            Ok(())
        }
        Presentation::Machine => {
            print_json(&MachineEnvelope::success(command, result.clone())).map_err(Into::into)
        }
        Presentation::LegacyInspectJson => print_json(result).map_err(Into::into),
    }
}

fn print_error(
    command: CommandName,
    presentation: Presentation,
    failure: &CommandFailure,
) -> Result<()> {
    match presentation {
        Presentation::Human | Presentation::LegacyInspectJson => {
            eprintln!(
                "error: {}",
                escape_terminal_controls(&failure.error.to_string())
            );
            if let Some(recovery) = &failure.music_video_recovery {
                eprintln!(
                    "  recipe       {}",
                    escape_terminal_controls(&recovery.run_directory.display().to_string())
                );
                eprintln!(
                    "  resume with the same inputs and configuration using --resume-run-directory"
                );
            }
            if let Some(losses) = &failure.timed_text_losses {
                for loss in losses {
                    eprintln!(
                        "  {:?} {}: {}",
                        loss.kind,
                        escape_terminal_controls(&loss.field),
                        escape_terminal_controls(&loss.detail)
                    );
                }
            }
            if let Some(preflight) = &failure.audio_preflight {
                for diagnostic in &preflight.diagnostics {
                    eprintln!(
                        "  {:?} {}: {}",
                        diagnostic.code,
                        escape_terminal_controls(&diagnostic.tool),
                        escape_terminal_controls(&diagnostic.message)
                    );
                }
            }
            if let Some(preflight) = &failure.transcription_preflight {
                for diagnostic in &preflight.diagnostics {
                    eprintln!(
                        "  {:?} {}: {}",
                        diagnostic.code,
                        escape_terminal_controls(&diagnostic.component),
                        escape_terminal_controls(&diagnostic.message)
                    );
                }
            }
            if let Some(preflight) = &failure.alignment_preflight {
                for diagnostic in &preflight.diagnostics {
                    eprintln!(
                        "  {:?} {}: {}",
                        diagnostic.code,
                        escape_terminal_controls(&diagnostic.component),
                        escape_terminal_controls(&diagnostic.message)
                    );
                }
            }
            if let Some(preflight) = &failure.midi_preflight {
                for diagnostic in &preflight.diagnostics {
                    eprintln!(
                        "  {:?} {}: {}",
                        diagnostic.code,
                        escape_terminal_controls(&diagnostic.component),
                        escape_terminal_controls(&diagnostic.message)
                    );
                }
            }
            if let Some(planning) = &failure.planning {
                for diagnostic in &planning.diagnostics {
                    let mut location = String::new();
                    if let Some(stage) = &diagnostic.stage {
                        location.push_str(&format!(" stage={}", escape_terminal_controls(stage)));
                    }
                    if let Some(field) = &diagnostic.field {
                        location.push_str(&format!(" field={}", escape_terminal_controls(field)));
                    }
                    eprintln!("  diagnostic {:?}{location}", diagnostic.code);
                    for attempt in &diagnostic.attempts {
                        eprintln!(
                            "    {:?} {}: unavailable",
                            attempt.selection.source,
                            escape_terminal_controls(&attempt.candidate.registration_id)
                        );
                        for reason in &attempt.reasons {
                            eprintln!(
                                "      {:?}: {}",
                                reason.code,
                                escape_terminal_controls(&reason.detail)
                            );
                        }
                    }
                }
            }
            Ok(())
        }
        Presentation::Machine => {
            let rendered = if let Some(recovery) = &failure.music_video_recovery {
                render_json(&MachineEnvelope::failure(
                    command,
                    &failure.error,
                    Some(recovery.as_ref()),
                ))?
            } else if let Some(report) = &failure.media_setup_preparation {
                render_json(&MachineEnvelope::failure(
                    command,
                    &failure.error,
                    Some(report.as_ref()),
                ))?
            } else if let Some(report) = &failure.toolchain_registration_preparation {
                render_json(&MachineEnvelope::failure(
                    command,
                    &failure.error,
                    Some(report.as_ref()),
                ))?
            } else if let Some(report) = &failure.toolchain_probe_report {
                render_json(&MachineEnvelope::failure(
                    command,
                    &failure.error,
                    Some(report.as_ref()),
                ))?
            } else if let Some(report) = &failure.toolchain_report {
                render_json(&MachineEnvelope::failure(
                    command,
                    &failure.error,
                    Some(report.as_ref()),
                ))?
            } else if let Some(losses) = &failure.timed_text_losses {
                render_json(&MachineEnvelope::failure(
                    command,
                    &failure.error,
                    Some(serde_json::json!({ "losses": losses })),
                ))?
            } else if let Some(preflight) = &failure.transcription_preflight {
                render_json(&MachineEnvelope::failure(
                    command,
                    &failure.error,
                    Some(preflight.clone()),
                ))?
            } else if let Some(preflight) = &failure.alignment_preflight {
                render_json(&MachineEnvelope::failure(
                    command,
                    &failure.error,
                    Some(preflight.clone()),
                ))?
            } else if let Some(preflight) = &failure.midi_preflight {
                render_json(&MachineEnvelope::failure(
                    command,
                    &failure.error,
                    Some(preflight.clone()),
                ))?
            } else if let Some(preflight) = &failure.audio_preflight {
                render_json(&MachineEnvelope::failure(
                    command,
                    &failure.error,
                    Some(preflight.clone()),
                ))?
            } else if let Some(planning) = &failure.planning {
                render_json(&MachineEnvelope::failure(
                    command,
                    &failure.error,
                    Some(planning.clone()),
                ))?
            } else if let Some(recovery) = &failure.pipeline_v3_recovery {
                render_json(&MachineEnvelope::failure(
                    command,
                    &failure.error,
                    Some(recovery.clone()),
                ))?
            } else {
                render_json(&MachineEnvelope::<Value>::failure(
                    command,
                    &failure.error,
                    None,
                ))?
            };
            eprintln!("{rendered}");
            Ok(())
        }
    }
}

fn observe_music_video_progress(
    presentation: Presentation,
    recovery_run_directory: &mut Option<PathBuf>,
    progress: &aniflow::music_video_recipe::MusicVideoProgress,
) {
    use aniflow::music_video_recipe::MusicVideoProgress;
    match progress {
        MusicVideoProgress::Started { run_directory } => {
            *recovery_run_directory = Some(run_directory.clone());
            if presentation == Presentation::Human {
                println!("aniflow music-video");
                println!(
                    "  recipe       {}",
                    escape_terminal_controls(&run_directory.display().to_string())
                );
            }
        }
        MusicVideoProgress::Child { phase, event, .. } => {
            if presentation == Presentation::Human {
                if matches!(event, PipelineV3RunProgress::Started { .. }) {
                    println!();
                    println!("  phase        {}", escape_terminal_controls(phase));
                }
                print_pipeline_v3_progress(event);
            }
        }
    }
}

fn observe_pipeline_v3_progress(
    presentation: Presentation,
    recovery_run_directory: &mut Option<PathBuf>,
    progress: &PipelineV3RunProgress,
) {
    if let PipelineV3RunProgress::Started { run_directory, .. } = progress {
        *recovery_run_directory = Some(run_directory.clone());
    }
    if presentation == Presentation::Human {
        print_pipeline_v3_progress(progress);
    }
}

fn observe_upscayl_progress(
    presentation: Presentation,
    recovery_run_directory: &mut Option<PathBuf>,
    progress: &aniflow::upscayl_recovery::UpscaylRecoveryProgress,
) {
    observe_pipeline_v3_progress(presentation, recovery_run_directory, &progress.runtime);
    if presentation == Presentation::Human {
        let counts = &progress.frames;
        eprintln!(
            "  frames: {}/{} complete ({} reused), {} pending, {} failed",
            counts.completed, counts.total, counts.reused, counts.pending, counts.failed
        );
        if let Some(remaining) = counts.estimated_remaining_milliseconds {
            eprintln!(
                "  frame ETA from measured throughput: {} seconds",
                remaining.div_ceil(1000)
            );
        }
    }
}

fn pipeline_v3_recovery(run_directory: PathBuf) -> PipelineV3RunRecovery {
    let run_manifest = PipelineV3Workspace::open_read_only(&run_directory)
        .ok()
        .and_then(|workspace| {
            aniflow::status_v3(workspace.root())
                .ok()
                .map(|manifest| workspace.manifest_revision(manifest.payload.revision))
        });
    PipelineV3RunRecovery {
        schema: PIPELINE_V3_RUN_RECOVERY_SCHEMA_V1.to_owned(),
        run_directory,
        run_manifest,
    }
}

fn escape_terminal_controls(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        if character.is_control() {
            escaped.extend(character.escape_default());
        } else {
            escaped.push(character);
        }
    }
    escaped
}

fn print_json<T>(value: &T) -> Result<()>
where
    T: Serialize,
{
    println!("{}", render_json(value)?);
    Ok(())
}

fn render_json<T>(value: &T) -> Result<String>
where
    T: Serialize,
{
    serde_json::to_string_pretty(value).map_err(|error| {
        Error::new(
            ErrorCategory::Internal,
            format!("failed to serialize machine output: {error}"),
        )
    })
}

fn print_doctor(report: &DoctorReport) {
    println!("aniflow doctor");
    println!();
    for dependency in &report.dependencies {
        if let Some(summary) = &dependency.summary {
            println!("  {:<24} ok  {summary}", dependency.command);
        } else {
            println!("  {:<24} missing", dependency.command);
        }
    }
    if report.is_ready() {
        println!();
        println!("ready");
    }
}

fn print_inspection(inspection: &MediaInspection) {
    println!("aniflow inspect");
    println!();
    println!("  source       {}", inspection.source);
    println!("  duration     {:.3} seconds", inspection.duration_seconds);
    println!("  dimensions   {}x{}", inspection.width, inspection.height);
    println!(
        "  frame rate   {} ({:.6} fps)",
        inspection.average_frame_rate, inspection.frames_per_second
    );
    println!("  decoded frames {}", inspection.estimated_frame_count);
    println!("  video        {}", inspection.video_codec);
    println!(
        "  audio        {}",
        inspection.audio_codec.as_deref().unwrap_or("none")
    );
    println!(
        "  subtitles    {}",
        if inspection.has_subtitles {
            "yes"
        } else {
            "no"
        }
    );
}

fn print_plan(plan: &PipelinePlan) {
    println!("aniflow plan");
    println!();
    println!("source");
    println!("  path         {}", plan.inspection.source);
    println!(
        "  media        {}x{} @ {:.6} fps",
        plan.inspection.width, plan.inspection.height, plan.inspection.frames_per_second
    );
    println!("  decoded frames {}", plan.inspection.estimated_frame_count);
    println!();
    println!("pipeline");
    println!("  name         {}", plan.pipeline_name);
    println!("  version      {}", plan.pipeline_version);
    println!("  output       {}", plan.output_file.display());
    println!();
    println!("stages");
    for (index, stage) in plan.stages.iter().enumerate() {
        println!("  {:>2}. {stage}", index + 1);
    }
    if !plan.frame_processors.is_empty() {
        println!();
        println!("frame processors");
        for processor in &plan.frame_processors {
            println!(
                "  {:<20} {:<16} {}",
                processor.id, processor.command, processor.execution
            );
        }
    }
    println!();
    println!("required commands");
    for command in &plan.required_commands {
        println!("  {command}");
    }
}

fn print_upscale_preview_plan(plan: &aniflow::upscayl_recovery::preview::PreviewPlan) {
    println!("aniflow upscale preview plan");
    print_upscale_preview_selection(&plan.selected);
    print_upscale_target_decision(&plan.target_resolution);
    print_upscale_target_components(&plan.required_components);
    print_upscale_target_resources(&plan.resources);
    println!();
    print_pipeline_v3_plan(&plan.pipeline);
}

fn print_upscale_preview_outcome(outcome: &aniflow::upscayl_recovery::preview::PreviewOutcome) {
    println!("aniflow upscale preview");
    print_upscale_preview_selection(&outcome.selected);
    print_upscale_target_decision(&outcome.target_resolution);
    print_upscale_target_components(&outcome.required_components);
    print_upscale_target_resources(&outcome.resources);
    print_pipeline_v3_outcome(&outcome.runtime);
}

fn print_upscale_preview_selection(selected: &aniflow::frame_selection::SelectedFrameRange) {
    println!(
        "  excerpt      frames {}:{} ({} frames)",
        selected.first_frame, selected.last_frame, selected.frame_count
    );
    println!(
        "  ordinals     [{}, {})",
        selected.start_ordinal, selected.end_ordinal_exclusive
    );
    println!(
        "  source time  [{}, {})",
        selected.source_time.start, selected.source_time.end
    );
    println!("  scope        selected PNG excerpt; full-recipe acceptance is separate");
}

fn print_upscale_target_decision(decision: &aniflow::upscale_target::UpscaleTargetDecision) {
    use aniflow::upscale_target::{UpscaleTargetMode, UpscaleTargetStatus};
    println!();
    println!("target resolution");
    println!(
        "  current      {}x{}",
        decision.input.width, decision.input.height
    );
    if let Some(policy) = &decision.policy {
        let mode = match policy.mode {
            UpscaleTargetMode::Exact => "exact",
            UpscaleTargetMode::Minimum => "minimum",
        };
        println!("  target       {}x{} ({mode})", policy.width, policy.height);
        println!(
            "  reprocess    {}",
            if policy.force_reprocess {
                "forced"
            } else {
                "skip when already sufficient"
            }
        );
    } else {
        println!("  target       disabled");
    }
    println!(
        "  effective    {}x{}",
        decision.effective_width, decision.effective_height
    );
    let action = match decision.status {
        UpscaleTargetStatus::Disabled => "skip: disabled",
        UpscaleTargetStatus::AlreadyTarget => "skip: already at target",
        UpscaleTargetStatus::AboveTarget => "skip: above target",
        UpscaleTargetStatus::Execute => "execute Upscayl",
    };
    println!("  action       {action}");
    println!(
        "  reason       {}",
        escape_terminal_controls(&decision.reason)
    );
    if let Some(scale) = decision.output_scale {
        println!("  output scale {scale}x");
    }
    if let Some(identity) = &decision.unchanged_input_sha256 {
        println!(
            "  unchanged    input sha256:{}",
            escape_terminal_controls(identity)
        );
    }
}

fn print_upscale_target_resources(resources: &aniflow::upscale_target::UpscaleTargetResources) {
    println!();
    println!("target resource bounds");
    println!("  frames       {}", resources.frame_count);
    println!(
        "  pixels/frame {} input; {} effective",
        resources.input_pixels_per_frame, resources.effective_pixels_per_frame
    );
    println!(
        "  RGB24 bytes  {} per frame; {} total (geometric estimate)",
        resources.effective_rgb24_bytes_per_frame, resources.effective_rgb24_bytes_total
    );
    if let Some(pixels) = resources.native_intermediate_pixels_per_frame {
        println!("  native pixels {pixels} per frame");
    }
    if let Some(bytes) = resources.maximum_output_frame_bytes {
        println!("  PNG ceiling  {bytes} bytes per frame");
    }
    if let Some(bytes) = resources.maximum_output_png_bytes {
        println!("  PNG ceiling  {bytes} bytes total");
    }
    if let Some(bytes) = resources.maximum_working_bytes {
        println!("  working cap  {bytes} bytes");
    }
    if let Some(bytes) = resources.minimum_free_bytes {
        println!("  free reserve {bytes} bytes");
    }
    println!(
        "  memory limit {}",
        if resources.memory_limit_enforced {
            "enforced"
        } else {
            "not enforced"
        }
    );
}

fn print_music_video_target_resolution(
    target: &aniflow::music_video_recipe::MusicVideoTargetResolution,
) {
    use aniflow::music_video_recipe::MusicVideoTargetInputPhase;
    print_upscale_target_decision(&target.decision);
    let input = match target.input_phase {
        MusicVideoTargetInputPhase::OriginalInput => "original indexed frames",
        MusicVideoTargetInputPhase::PreparedFrames => "accepted prepared frames",
    };
    println!("  based on     {input}; current PNG structure");
    print_upscale_target_components(&target.required_components);
    print_upscale_target_resources(&target.resources);
}

fn print_upscale_target_components(components: &[String]) {
    if components.is_empty() {
        println!("  upscale tools none required for this bypass");
    } else {
        println!(
            "  upscale tools {}",
            components
                .iter()
                .map(|component| escape_terminal_controls(component))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
}

fn print_music_video_plan(plan: &aniflow::music_video_recipe::MusicVideoPlan) {
    println!("aniflow music-video plan");
    println!();
    println!("  intent       sha256:{}", plan.intent.intent_sha256);
    println!(
        "  output       {}x{}",
        plan.output_width, plan.output_height
    );
    if let Some(target) = &plan.target_resolution {
        print_music_video_target_resolution(target);
    }
    println!();
    println!("phases");
    for phase in &plan.phases {
        println!(
            "  {:<20} {}",
            music_video_phase(phase.phase),
            music_video_phase_state(phase.state)
        );
        if let Some(reason) = &phase.reason {
            println!("    {}", escape_terminal_controls(reason));
        }
        if let Some(child) = &phase.plan {
            println!(
                "    exact plan sha256:{} ({} stages)",
                child.plan_sha256,
                child.payload.stages.len()
            );
        }
    }
}

fn print_music_video_outcome(outcome: &aniflow::music_video_recipe::MusicVideoOutcome) {
    println!();
    println!("complete");
    println!(
        "  recipe       {}",
        escape_terminal_controls(&outcome.run_directory.display().to_string())
    );
    println!("  intent       sha256:{}", outcome.intent_sha256);
    if let Some(target) = &outcome.target_resolution {
        print_music_video_target_resolution(target);
    }
    print_music_video_phases(&outcome.phases);
    print_music_video_outputs(&outcome.outputs);
}

fn print_music_video_status(status: &aniflow::music_video_recipe::MusicVideoStatus) {
    println!("aniflow music-video status");
    println!();
    println!(
        "  recipe       {}",
        escape_terminal_controls(&status.run_directory.display().to_string())
    );
    println!("  intent       sha256:{}", status.intent_sha256);
    println!(
        "  state        {}",
        if status.complete {
            "complete"
        } else {
            "incomplete"
        }
    );
    if let Some(target) = &status.target_resolution {
        print_music_video_target_resolution(target);
    }
    print_music_video_phases(&status.phases);
    print_music_video_outputs(&status.outputs);
}

fn print_source_music_video_plan(plan: &aniflow::music_video_recipe::SourceMusicVideoPlan) {
    println!("aniflow source music-video plan");
    println!();
    println!("  intent       sha256:{}", plan.intent.intent_sha256);
    print_source_music_video_dimensions(plan.output_width, plan.output_height);
    if let Some(target) = &plan.target_resolution {
        print_music_video_target_resolution(target);
    }
    println!();
    println!("phases");
    for phase in &plan.phases {
        println!(
            "  {:<20} {}",
            source_music_video_phase(phase.phase),
            music_video_phase_state(phase.state)
        );
        if let Some(reason) = &phase.reason {
            println!("    {}", escape_terminal_controls(reason));
        }
        if let Some(child) = &phase.plan {
            println!(
                "    exact plan sha256:{} ({} stages)",
                child.plan_sha256,
                child.payload.stages.len()
            );
        }
    }
}

fn print_source_music_video_outcome(
    outcome: &aniflow::music_video_recipe::SourceMusicVideoOutcome,
) {
    println!();
    println!("complete");
    println!(
        "  recipe       {}",
        escape_terminal_controls(&outcome.run_directory.display().to_string())
    );
    println!("  intent       sha256:{}", outcome.intent_sha256);
    print_source_music_video_dimensions(Some(outcome.output_width), Some(outcome.output_height));
    if let Some(target) = &outcome.target_resolution {
        print_music_video_target_resolution(target);
    }
    print_source_music_video_phases(&outcome.phases);
    print_music_video_outputs(&outcome.outputs);
}

fn print_source_music_video_status(status: &aniflow::music_video_recipe::SourceMusicVideoStatus) {
    println!("aniflow source music-video status");
    println!();
    println!(
        "  recipe       {}",
        escape_terminal_controls(&status.run_directory.display().to_string())
    );
    println!("  intent       sha256:{}", status.intent_sha256);
    println!(
        "  state        {}",
        if status.complete {
            "complete"
        } else {
            "incomplete"
        }
    );
    print_source_music_video_dimensions(status.output_width, status.output_height);
    if let Some(target) = &status.target_resolution {
        print_music_video_target_resolution(target);
    }
    print_source_music_video_phases(&status.phases);
    print_music_video_outputs(&status.outputs);
}

fn print_source_music_video_dimensions(width: Option<u32>, height: Option<u32>) {
    match (width, height) {
        (Some(width), Some(height)) => println!("  output       {width}x{height}"),
        _ => println!("  output       pending accepted extraction"),
    }
}

fn print_source_music_video_phases(
    phases: &[aniflow::music_video_recipe::SourceMusicVideoPhaseStatus],
) {
    println!();
    println!("phases");
    for phase in phases {
        println!(
            "  {:<20} {}",
            source_music_video_phase(phase.phase),
            music_video_phase_state(phase.state)
        );
        if let Some(reason) = &phase.reason {
            println!("    {}", escape_terminal_controls(reason));
        }
        if let Some(directory) = &phase.run_directory {
            println!(
                "    child run  {}",
                escape_terminal_controls(&directory.display().to_string())
            );
        }
    }
}

fn print_music_video_phases(phases: &[aniflow::music_video_recipe::MusicVideoPhaseStatus]) {
    println!();
    println!("phases");
    for phase in phases {
        println!(
            "  {:<20} {}",
            music_video_phase(phase.phase),
            music_video_phase_state(phase.state)
        );
        if let Some(reason) = &phase.reason {
            println!("    {}", escape_terminal_controls(reason));
        }
        if let Some(directory) = &phase.run_directory {
            println!(
                "    child run  {}",
                escape_terminal_controls(&directory.display().to_string())
            );
        }
    }
}

fn print_music_video_outputs(outputs: &[aniflow::PipelineV3Output]) {
    if outputs.is_empty() {
        return;
    }
    println!();
    println!("outputs");
    for output in outputs {
        println!(
            "  {:<20} {} sha256:{}",
            escape_terminal_controls(&output.id),
            escape_terminal_controls(&output.path.display().to_string()),
            output.sha256
        );
    }
}

const fn music_video_phase(phase: aniflow::music_video_recipe::MusicVideoPhase) -> &'static str {
    use aniflow::music_video_recipe::MusicVideoPhase;
    match phase {
        MusicVideoPhase::PrepareFrames => "prepare frames",
        MusicVideoPhase::Upscale => "upscale",
        MusicVideoPhase::Interpolate => "interpolate",
        MusicVideoPhase::Assembly => "assembly",
    }
}

const fn source_music_video_phase(
    phase: aniflow::music_video_recipe::SourceMusicVideoPhase,
) -> &'static str {
    use aniflow::music_video_recipe::SourceMusicVideoPhase;
    match phase {
        SourceMusicVideoPhase::ExtractFrames => "extract frames",
        SourceMusicVideoPhase::PrepareFrames => "prepare frames",
        SourceMusicVideoPhase::Upscale => "upscale",
        SourceMusicVideoPhase::Interpolate => "interpolate",
        SourceMusicVideoPhase::Assembly => "assembly",
    }
}

const fn music_video_phase_state(
    state: aniflow::music_video_recipe::MusicVideoPhaseState,
) -> &'static str {
    use aniflow::music_video_recipe::MusicVideoPhaseState;
    match state {
        MusicVideoPhaseState::Disabled => "disabled",
        MusicVideoPhaseState::AlreadyTarget => "already at target",
        MusicVideoPhaseState::AboveTarget => "above target",
        MusicVideoPhaseState::Pending => "pending",
        MusicVideoPhaseState::Ready => "ready",
        MusicVideoPhaseState::Running => "running",
        MusicVideoPhaseState::Complete => "complete",
        MusicVideoPhaseState::Failed => "failed",
        MusicVideoPhaseState::Cancelled => "cancelled",
        MusicVideoPhaseState::IncompleteInitialization => "incomplete initialization",
        MusicVideoPhaseState::AwaitingInput => "awaiting input",
        MusicVideoPhaseState::AwaitingReview => "awaiting review",
    }
}

fn print_pipeline_v3_plan(plan: &PipelineV3Plan) {
    println!("aniflow plan-v3");
    println!();
    println!("pipeline");
    println!("  name         {}", plan.payload.pipeline_name);
    println!("  schema       {}", plan.payload.pipeline_schema);
    println!("  digest       {}", plan.plan_sha256);
    if let Some(digest) = &plan.payload.toolchain_preflight_sha256 {
        println!("  preflight    {}", escape_terminal_controls(digest));
        println!("  guard scope  explicitly bound audio stages");
        println!("  requirement  same preflight configuration on every run and resume");
        println!("  native qualification is not established by offline preflight");
    }
    println!();
    println!("inputs");
    for input in &plan.payload.inputs {
        println!(
            "  {:<20} {:?}, {} files, {} bytes, sha256:{}",
            input.id, input.kind, input.file_count, input.byte_count, input.content_sha256
        );
    }
    println!();
    println!("stages");
    for (index, stage) in plan.payload.stages.iter().enumerate() {
        println!(
            "  {:>2}. {:<20} {}@{} via {}",
            index + 1,
            stage.id,
            stage.capability.id,
            stage.capability.version,
            stage.provider_lock.payload.registration_id
        );
        for output in &stage.outputs {
            for artifact in &output.artifacts {
                println!(
                    "      {:<16} {} -> {}",
                    output.port, artifact.id, artifact.relative_path
                );
            }
        }
    }
    println!();
    println!("final outputs");
    for output in &plan.payload.outputs {
        println!("  {:<20} {}", output.id, output.artifact);
    }
}

fn print_pipeline_v3_progress(progress: &PipelineV3RunProgress) {
    match progress {
        PipelineV3RunProgress::Started {
            operation,
            run_directory,
            pipeline_name,
        } => {
            let operation = format!("{operation:?}").to_lowercase();
            println!("aniflow {operation}-v3");
            println!();
            println!("  workspace    {}", run_directory.display());
            println!("  pipeline     {pipeline_name}");
            println!();
        }
        PipelineV3RunProgress::Stage { stage_id, state } => {
            println!("  {stage_id:<24} {}", pipeline_v3_progress_state(*state));
        }
    }
}

fn print_pipeline_v3_outcome(outcome: &PipelineV3RunOutcome) {
    println!();
    println!("complete");
    println!("  workspace    {}", outcome.run_directory.display());
    println!("  plan         sha256:{}", outcome.plan_sha256);
    println!("  manifest     {}", outcome.run_manifest.display());
    println!("  executed     {}", outcome.executed_stages.len());
    println!("  reused       {}", outcome.reused_stages.len());
    println!("  outputs");
    for output in &outcome.outputs {
        println!(
            "    {:<20} {} sha256:{}",
            output.id,
            output.path.display(),
            output.sha256
        );
    }
}

const fn pipeline_v3_progress_state(state: PipelineV3ProgressState) -> &'static str {
    match state {
        PipelineV3ProgressState::Running => "running",
        PipelineV3ProgressState::Validating => "validating",
        PipelineV3ProgressState::Complete => "complete",
        PipelineV3ProgressState::Reused => "reused",
        PipelineV3ProgressState::Invalidated => "invalidated",
        PipelineV3ProgressState::Failed => "failed",
        PipelineV3ProgressState::Cancelled => "cancelled",
    }
}

fn print_pipeline_v3_status(status: &PipelineV3RunManifest) {
    println!("aniflow status-v3");
    println!();
    println!("  run          {}", status.payload.run_id);
    println!("  plan         sha256:{}", status.payload.plan_sha256);
    println!("  revision     {}", status.payload.revision);
    println!(
        "  state        {}",
        format!("{:?}", status.payload.state).to_lowercase()
    );
    println!();
    println!("stages");
    for stage in &status.payload.stages {
        println!(
            "  {:<24} {}",
            stage.stage_id,
            pipeline_v3_stage_state(stage.state)
        );
        if let Some(message) = &stage.message {
            println!("    {message}");
        }
    }
    println!();
    println!("outputs");
    for output in &status.payload.outputs {
        let path = output.relative_path.as_deref().unwrap_or("external input");
        println!("  {:<24} {path} sha256:{}", output.id, output.sha256);
    }
}

const fn pipeline_v3_stage_state(state: PipelineV3StageState) -> &'static str {
    match state {
        PipelineV3StageState::Pending => "pending",
        PipelineV3StageState::Running => "running",
        PipelineV3StageState::Validating => "validating",
        PipelineV3StageState::Complete => "complete",
        PipelineV3StageState::Failed => "failed",
        PipelineV3StageState::Cancelled => "cancelled",
        PipelineV3StageState::Invalidated => "invalidated",
        PipelineV3StageState::Skipped => "skipped",
    }
}

fn print_progress(progress: &RunProgress) {
    match progress {
        RunProgress::Started {
            operation,
            run_directory,
            pipeline_name,
        } => {
            let command = match operation {
                RunOperation::Run => "run",
                RunOperation::Resume => "resume",
                _ => "run",
            };
            println!("aniflow {command}");
            println!();
            println!("  workspace    {}", run_directory.display());
            println!("  pipeline     {pipeline_name}");
            println!();
        }
        RunProgress::Stage { name, state } => {
            println!("  {name:<24} {}", progress_state(*state));
        }
        _ => {}
    }
}

fn print_outcome(outcome: &RunOutcome) {
    println!();
    println!("complete");
    println!("  output       {}", outcome.output.display());
    println!("  delivery     {}", outcome.delivery_manifest.display());
    println!("  manifest     {}", outcome.run_manifest.display());
}

fn print_status(status: &RunStatus) {
    println!("aniflow status");
    println!();
    println!("  run        {}", status.run_id);
    println!("  pipeline   {}", status.pipeline_name);
    println!("  source     {}", status.source_file.display());
    println!();
    println!("stages");
    for stage in &status.stages {
        println!("  {:<24} {}", stage.name, progress_state(stage.state));
        if let Some(message) = &stage.message {
            println!("    {message}");
        }
    }
    println!();
    println!("artifacts");
    for artifact in &status.artifacts {
        println!("  {:<24} {}", artifact.name, artifact.path.display());
    }
}

const fn progress_state(state: ProgressState) -> &'static str {
    match state {
        ProgressState::Waiting => "waiting",
        ProgressState::Cached => "cached",
        ProgressState::Running => "running",
        ProgressState::Complete => "complete",
        ProgressState::Failed => "failed",
        _ => "unknown",
    }
}

#[cfg(test)]
mod upscale_preview_cli_tests {
    use super::*;

    const INPUTS: [(&str, &str); 4] = [
        ("--source-video", "source videos/original.mp4"),
        ("--frames-directory", "processed frames/current"),
        ("--frame-index", "processed frames/frame index.json"),
        ("--configuration", "profiles/upscale preview.json"),
    ];

    fn arguments() -> Vec<&'static str> {
        let mut arguments = vec!["aniflow", "--output", "json", "video", "upscale-preview"];
        for (flag, value) in INPUTS {
            arguments.extend([flag, value]);
        }
        arguments
    }

    #[test]
    fn preview_modes_preserve_explicit_inputs_and_original_frame_selection() {
        for mode in ["plan", "run", "resume"] {
            let mut arguments = arguments();
            arguments.extend(["--range", "33:96"]);
            match mode {
                "plan" => arguments.push("--plan"),
                "run" => arguments.extend(["--output-directory", "preview runs"]),
                "resume" => {
                    arguments.extend(["--resume-run-directory", "preview runs/existing excerpt"])
                }
                _ => unreachable!(),
            }
            let parsed = Cli::try_parse_from(arguments)
                .expect("preview parsing reads no source or tool files");
            assert_eq!(parsed.output, OutputFormat::Json);
            assert_eq!(parsed.command.name(), CommandName::VideoUpscalePreview);
            let Commands::Video {
                command:
                    VideoCommands::UpscalePreview {
                        source_video,
                        frames_directory,
                        frame_index,
                        configuration,
                        range,
                        output_directory,
                        resume_run_directory,
                        plan,
                    },
            } = parsed.command
            else {
                panic!("video upscale-preview expected");
            };
            assert_eq!(source_video, PathBuf::from(INPUTS[0].1));
            assert_eq!(frames_directory, PathBuf::from(INPUTS[1].1));
            assert_eq!(frame_index, PathBuf::from(INPUTS[2].1));
            assert_eq!(configuration, PathBuf::from(INPUTS[3].1));
            assert_eq!(
                range,
                aniflow::frame_selection::InclusiveFrameRange {
                    first: 33,
                    last: 96
                }
            );
            assert_eq!(plan, mode == "plan");
            assert_eq!(
                output_directory,
                (mode == "run").then(|| PathBuf::from("preview runs"))
            );
            assert_eq!(
                resume_run_directory,
                (mode == "resume").then(|| PathBuf::from("preview runs/existing excerpt"))
            );
        }
    }

    #[test]
    fn preview_requires_each_explicit_input_and_one_valid_range() {
        for omitted in 0..INPUTS.len() {
            let mut arguments = vec![
                "aniflow",
                "video",
                "upscale-preview",
                "--range",
                "1:16",
                "--plan",
            ];
            for (index, (flag, value)) in INPUTS.into_iter().enumerate() {
                if index != omitted {
                    arguments.extend([flag, value]);
                }
            }
            assert!(Cli::try_parse_from(arguments).is_err());
        }
        assert!(Cli::try_parse_from(arguments().into_iter().chain(["--plan"])).is_err());
        for range in ["0:16", "16:1", "1", "-1:16", "1:2:3"] {
            assert!(
                Cli::try_parse_from(arguments().into_iter().chain(["--range", range, "--plan"]))
                    .is_err()
            );
        }
        assert!(
            Cli::try_parse_from(
                arguments()
                    .into_iter()
                    .chain(["--range", "1:16", "--range", "33:48", "--plan"])
            )
            .is_err()
        );
    }

    #[test]
    fn preview_requires_exactly_one_mode() {
        let invalid_modes: &[&[&str]] = &[
            &[],
            &["--plan", "--output-directory", "preview runs"],
            &[
                "--plan",
                "--resume-run-directory",
                "preview runs/existing excerpt",
            ],
            &[
                "--output-directory",
                "preview runs",
                "--resume-run-directory",
                "preview runs/existing excerpt",
            ],
        ];
        for mode in invalid_modes {
            let mut arguments = arguments();
            arguments.extend(["--range", "1:16"]);
            assert!(
                Cli::try_parse_from(arguments.into_iter().chain(mode.iter().copied())).is_err()
            );
        }
    }
}

#[cfg(test)]
mod music_video_recipe_cli_tests {
    use super::*;

    const INPUTS: [(&str, &str); 4] = [
        ("--source-video", "source videos/original.mp4"),
        ("--frames-directory", "original frames/complete"),
        ("--frame-index", "original frames/frame index.json"),
        ("--configuration", "profiles/music video recipe.json"),
    ];

    fn arguments() -> Vec<&'static str> {
        let mut arguments = vec!["aniflow", "--output", "json", "video", "music-video"];
        for (flag, path) in INPUTS {
            arguments.extend([flag, path]);
        }
        arguments
    }

    fn source_arguments() -> Vec<&'static str> {
        vec![
            "aniflow",
            "--output",
            "json",
            "video",
            "music-video",
            "--source-video",
            INPUTS[0].1,
            "--configuration",
            "profiles/source music video recipe.json",
        ]
    }

    #[test]
    fn recipe_modes_preserve_explicit_paths_and_machine_name() {
        for mode in ["plan", "run", "resume"] {
            let mut arguments = arguments();
            match mode {
                "plan" => arguments.push("--plan"),
                "run" => arguments.extend(["--output-directory", "recipe runs"]),
                "resume" => {
                    arguments.extend(["--resume-run-directory", "recipe runs/existing recipe"])
                }
                _ => unreachable!(),
            }
            let parsed = Cli::try_parse_from(arguments)
                .expect("recipe mode parses without reading files or launching tools");
            assert_eq!(parsed.output, OutputFormat::Json);
            assert_eq!(parsed.command.name(), CommandName::VideoMusicVideo);
            let Commands::Video {
                command:
                    VideoCommands::MusicVideo {
                        source_video,
                        frames_directory,
                        frame_index,
                        configuration,
                        output_directory,
                        resume_run_directory,
                        plan,
                        ..
                    },
            } = parsed.command
            else {
                panic!("video music-video expected");
            };
            assert_eq!(source_video, PathBuf::from(INPUTS[0].1));
            assert_eq!(frames_directory, Some(PathBuf::from(INPUTS[1].1)));
            assert_eq!(frame_index, Some(PathBuf::from(INPUTS[2].1)));
            assert_eq!(configuration, Some(PathBuf::from(INPUTS[3].1)));
            assert_eq!(plan, mode == "plan");
            assert_eq!(
                output_directory,
                (mode == "run").then(|| PathBuf::from("recipe runs"))
            );
            assert_eq!(
                resume_run_directory,
                (mode == "resume").then(|| PathBuf::from("recipe runs/existing recipe"))
            );
        }
    }

    #[test]
    fn prior_upscale_requires_the_explicit_indexed_output_pair() {
        let mut args = arguments();
        args.extend([
            "--prior-upscale-run-directory",
            "accepted spatial run",
            "--plan",
        ]);
        let parsed = Cli::try_parse_from(args).expect("indexed prior input");
        let Commands::Video {
            command:
                VideoCommands::MusicVideo {
                    prior_upscale_run_directory,
                    ..
                },
        } = parsed.command
        else {
            panic!("recipe");
        };
        assert_eq!(
            prior_upscale_run_directory,
            Some(PathBuf::from("accepted spatial run"))
        );
        let mut args = source_arguments();
        args.extend([
            "--prior-upscale-run-directory",
            "accepted spatial run",
            "--plan",
        ]);
        assert!(Cli::try_parse_from(args).is_err());
    }

    #[test]
    fn indexed_recipe_requires_each_explicit_input_or_frame_partner() {
        for omitted in 0..INPUTS.len() {
            let mut arguments = vec!["aniflow", "video", "music-video", "--plan"];
            for (index, (flag, path)) in INPUTS.into_iter().enumerate() {
                if index != omitted {
                    arguments.extend([flag, path]);
                }
            }
            assert!(
                Cli::try_parse_from(arguments).is_err(),
                "input {} must be explicit",
                INPUTS[omitted].0
            );
        }
    }

    #[test]
    fn source_recipe_modes_preserve_paths_without_indexed_frame_arguments() {
        for mode in ["plan", "run", "resume"] {
            let mut arguments = source_arguments();
            match mode {
                "plan" => arguments.push("--plan"),
                "run" => arguments.extend(["--output-directory", "recipe runs"]),
                "resume" => {
                    arguments.extend(["--resume-run-directory", "recipe runs/source recipe"])
                }
                _ => unreachable!(),
            }
            let parsed = Cli::try_parse_from(arguments)
                .expect("source recipe mode parses without reading files or launching tools");
            assert_eq!(parsed.output, OutputFormat::Json);
            assert_eq!(parsed.command.name(), CommandName::VideoMusicVideo);
            let Commands::Video {
                command:
                    VideoCommands::MusicVideo {
                        source_video,
                        frames_directory,
                        frame_index,
                        configuration,
                        output_directory,
                        resume_run_directory,
                        plan,
                        ..
                    },
            } = parsed.command
            else {
                panic!("video music-video expected");
            };
            assert_eq!(source_video, PathBuf::from(INPUTS[0].1));
            assert_eq!(frames_directory, None);
            assert_eq!(frame_index, None);
            assert_eq!(
                configuration,
                Some(PathBuf::from("profiles/source music video recipe.json"))
            );
            assert_eq!(plan, mode == "plan");
            assert_eq!(
                output_directory,
                (mode == "run").then(|| PathBuf::from("recipe runs"))
            );
            assert_eq!(
                resume_run_directory,
                (mode == "resume").then(|| PathBuf::from("recipe runs/source recipe"))
            );
        }
    }

    #[test]
    fn source_recipe_requires_source_and_paired_frames_but_allows_managed_defaults() {
        assert!(
            Cli::try_parse_from([
                "aniflow",
                "video",
                "music-video",
                INPUTS[3].0,
                INPUTS[3].1,
                "--plan"
            ])
            .is_err()
        );
        let parsed=Cli::try_parse_from(["aniflow", "video", "music-video", INPUTS[0].0, INPUTS[0].1, "--plan"]).expect("source-only planning selects managed defaults without reading media or acquiring dependencies");
        let Commands::Video {
            command:
                VideoCommands::MusicVideo {
                    configuration,
                    frames_directory,
                    frame_index,
                    ..
                },
        } = parsed.command
        else {
            panic!("source music-video")
        };
        assert!(configuration.is_none());
        assert!(frames_directory.is_none());
        assert!(frame_index.is_none());
        for (flag, path) in [INPUTS[1], INPUTS[2]] {
            assert!(
                Cli::try_parse_from(source_arguments().into_iter().chain([flag, path, "--plan"]))
                    .is_err()
            );
        }
    }

    #[test]
    fn recipe_configuration_schema_controls_the_frame_argument_contract() {
        let indexed = br#"{"schema":"aniflow.music-video-recipe/v1"}"#;
        let source = br#"{"schema":"aniflow.source-music-video-recipe/v1"}"#;
        for (has_directory, has_index) in
            [(false, false), (true, false), (false, true), (true, true)]
        {
            let directory = has_directory.then(|| PathBuf::from(INPUTS[1].1));
            let index = has_index.then(|| PathBuf::from(INPUTS[2].1));
            let indexed_result =
                music_video_entry_arguments(indexed, directory.clone(), index.clone());
            assert_eq!(indexed_result.is_ok(), has_directory && has_index);
            if let Ok(MusicVideoEntryArguments::Indexed {
                frames_directory,
                frame_index,
            }) = indexed_result
            {
                assert_eq!(frames_directory, PathBuf::from(INPUTS[1].1));
                assert_eq!(frame_index, PathBuf::from(INPUTS[2].1));
            }
            let source_result = music_video_entry_arguments(source, directory, index);
            assert_eq!(source_result.is_ok(), !has_directory && !has_index);
            if !has_directory && !has_index {
                assert!(matches!(
                    source_result.unwrap(),
                    MusicVideoEntryArguments::Source
                ));
            }
        }
    }

    #[test]
    fn recipe_dispatch_rejects_invalid_or_oversized_schema_headers() {
        for bytes in [
            b"{}".as_slice(), b"null".as_slice(), b"{".as_slice(),
            br#"{"schema":1}"#.as_slice(),
            br#"["aniflow.source-music-video-recipe/v1"]"#.as_slice(),
            br#"{"schema":"aniflow.source-music-video-recipe/v2"}"#.as_slice(),
            br#"{"schema":"aniflow.source-music-video-recipe/v1","schema":"aniflow.music-video-recipe/v1"}"#.as_slice(),
        ] {
            assert!(music_video_entry_arguments(bytes, None, None).is_err());
        }
        let mut source = br#"{"schema":"aniflow.source-music-video-recipe/v1"}"#.to_vec();
        source.resize(131_072, b' ');
        assert!(matches!(
            music_video_entry_arguments(&source, None, None).unwrap(),
            MusicVideoEntryArguments::Source
        ));
        source.push(b' ');
        let error = music_video_entry_arguments(&source, None, None).unwrap_err();
        assert!(error.message().contains("128 KiB"));
    }

    #[test]
    fn indexed_configuration_keeps_its_existing_size_limit() {
        let mut indexed = br#"{"schema":"aniflow.music-video-recipe/v1"}"#.to_vec();
        indexed.resize(65_537, b' ');
        let error = aniflow::music_video_recipe::MusicVideoConfiguration::from_json_slice(&indexed)
            .unwrap_err();
        assert!(error.message().contains("64 KiB"));
    }

    #[test]
    fn recipe_requires_exactly_one_mode() {
        let invalid_modes: &[&[&str]] = &[
            &[],
            &["--plan", "--output-directory", "recipe runs"],
            &[
                "--plan",
                "--resume-run-directory",
                "recipe runs/existing recipe",
            ],
            &[
                "--output-directory",
                "recipe runs",
                "--resume-run-directory",
                "recipe runs/existing recipe",
            ],
            &[
                "--plan",
                "--output-directory",
                "recipe runs",
                "--resume-run-directory",
                "recipe runs/existing recipe",
            ],
        ];
        for mode in invalid_modes {
            assert!(
                Cli::try_parse_from(arguments().into_iter().chain(mode.iter().copied())).is_err()
            );
            assert!(
                Cli::try_parse_from(source_arguments().into_iter().chain(mode.iter().copied()))
                    .is_err()
            );
        }
    }

    #[test]
    fn recipe_status_requires_only_the_recipe_directory_and_refuses_execution_flags() {
        let arguments = [
            "aniflow",
            "--output",
            "json",
            "video",
            "music-video-status",
            "recipe runs/existing recipe",
        ];
        let parsed = Cli::try_parse_from(arguments)
            .expect("read-only status needs no source or tool configuration");
        assert_eq!(parsed.command.name(), CommandName::VideoMusicVideoStatus);
        let Commands::Video {
            command: VideoCommands::MusicVideoStatus { run_directory },
        } = parsed.command
        else {
            panic!("video music-video-status expected");
        };
        assert_eq!(run_directory, PathBuf::from("recipe runs/existing recipe"));
        assert!(Cli::try_parse_from(["aniflow", "video", "music-video-status"]).is_err());
        for extra in [
            "--plan",
            "--output-directory",
            "--resume-run-directory",
            "--configuration",
        ] {
            assert!(Cli::try_parse_from(arguments.into_iter().chain([extra])).is_err());
        }
    }

    #[test]
    fn recipe_recovery_keeps_the_recipe_root_when_child_runs_start() {
        use aniflow::music_video_recipe::MusicVideoProgress;
        let root = PathBuf::from("/synthetic/recipe root");
        let mut recovery = None;
        observe_music_video_progress(
            Presentation::Machine,
            &mut recovery,
            &MusicVideoProgress::Started {
                run_directory: root.clone(),
            },
        );
        for phase in ["extract_frames", "assembly"] {
            let child = root.join("children").join(phase);
            observe_music_video_progress(
                Presentation::Machine,
                &mut recovery,
                &MusicVideoProgress::Child {
                    phase: phase.to_owned(),
                    run_directory: child.clone(),
                    event: PipelineV3RunProgress::Started {
                        operation: aniflow::PipelineV3RunOperation::Run,
                        run_directory: child,
                        pipeline_name: format!("synthetic-{phase}"),
                    },
                },
            );
        }
        assert_eq!(recovery.as_ref(), Some(&root));
        let failure = CommandFailure::music_video(
            Error::new(ErrorCategory::Execution, "synthetic interruption"),
            recovery,
        );
        assert!(failure.pipeline_v3_recovery.is_none());
        let envelope = MachineEnvelope::failure(
            CommandName::VideoMusicVideo,
            &failure.error,
            failure.music_video_recovery,
        );
        let value = serde_json::to_value(envelope).unwrap();
        assert_eq!(value["status"], "error");
        assert_eq!(value["result"]["schema"], "aniflow.music-video-recovery/v1");
        assert_eq!(value["result"]["run_directory"], root.to_str().unwrap());
    }
}

#[cfg(test)]
mod frame_extraction_cli_tests {
    use super::*;

    const INPUTS: [(&str, &str); 2] = [
        ("--source-video", "source videos/original.mp4"),
        ("--configuration", "profiles/extraction configuration.json"),
    ];

    fn arguments() -> Vec<&'static str> {
        let mut arguments = vec!["aniflow", "--output", "json", "video", "extract-frames"];
        for (flag, path) in INPUTS {
            arguments.extend([flag, path]);
        }
        arguments
    }

    #[test]
    fn extraction_modes_need_no_existing_frame_workspace() {
        for mode in ["plan", "run", "resume"] {
            let mut arguments = arguments();
            match mode {
                "plan" => arguments.push("--plan"),
                "run" => arguments.extend(["--output-directory", "extraction runs"]),
                "resume" => {
                    arguments.extend(["--resume-run-directory", "extraction runs/existing run"])
                }
                _ => unreachable!(),
            }
            let parsed = Cli::try_parse_from(arguments).expect(
                "extraction mode should parse without reading source media or launching tools",
            );
            assert_eq!(parsed.output, OutputFormat::Json);
            assert_eq!(parsed.command.name(), CommandName::VideoExtractFrames);
            let Commands::Video {
                command:
                    VideoCommands::ExtractFrames {
                        source_video,
                        configuration,
                        output_directory,
                        resume_run_directory,
                        plan,
                    },
            } = parsed.command
            else {
                panic!("video extract-frames expected");
            };
            assert_eq!(source_video, PathBuf::from(INPUTS[0].1));
            assert_eq!(configuration, PathBuf::from(INPUTS[1].1));
            assert_eq!(plan, mode == "plan");
            assert_eq!(
                output_directory,
                (mode == "run").then(|| PathBuf::from("extraction runs"))
            );
            assert_eq!(
                resume_run_directory,
                (mode == "resume").then(|| PathBuf::from("extraction runs/existing run"))
            );
        }
    }

    #[test]
    fn extraction_requires_source_and_configuration_and_refuses_frame_inputs() {
        for omitted in 0..INPUTS.len() {
            let mut arguments = vec!["aniflow", "video", "extract-frames", "--plan"];
            for (index, (flag, path)) in INPUTS.into_iter().enumerate() {
                if index != omitted {
                    arguments.extend([flag, path]);
                }
            }
            assert!(
                Cli::try_parse_from(arguments).is_err(),
                "input {} must be explicit",
                INPUTS[omitted].0
            );
        }
        for flag in ["--frames-directory", "--frame-index"] {
            assert!(
                Cli::try_parse_from(arguments().into_iter().chain([
                    "--plan",
                    flag,
                    "existing frames"
                ]))
                .is_err()
            );
        }
    }

    #[test]
    fn extraction_requires_exactly_one_mode() {
        let invalid_modes: &[&[&str]] = &[
            &[],
            &["--plan", "--output-directory", "extraction runs"],
            &[
                "--plan",
                "--resume-run-directory",
                "extraction runs/existing run",
            ],
            &[
                "--output-directory",
                "extraction runs",
                "--resume-run-directory",
                "extraction runs/existing run",
            ],
            &[
                "--plan",
                "--output-directory",
                "extraction runs",
                "--resume-run-directory",
                "extraction runs/existing run",
            ],
        ];
        for mode in invalid_modes {
            assert!(
                Cli::try_parse_from(arguments().into_iter().chain(mode.iter().copied())).is_err()
            );
        }
    }
}

#[cfg(test)]
mod video_assembly_cli_tests {
    use super::*;

    const INPUTS: [(&str, &str); 4] = [
        ("--source-video", "source videos/original.mp4"),
        ("--frames-directory", "processed frames/final"),
        ("--frame-index", "processed frames/frame index.json"),
        ("--configuration", "profiles/assembly configuration.json"),
    ];

    fn arguments() -> Vec<&'static str> {
        let mut arguments = vec!["aniflow", "--output", "json", "video", "assemble-frames"];
        for (flag, path) in INPUTS {
            arguments.extend([flag, path]);
        }
        arguments
    }

    #[test]
    fn assembly_modes_preserve_explicit_paths_and_machine_name() {
        for mode in ["plan", "run", "resume"] {
            let mut arguments = arguments();
            match mode {
                "plan" => arguments.push("--plan"),
                "run" => arguments.extend(["--output-directory", "assembly runs"]),
                "resume" => {
                    arguments.extend(["--resume-run-directory", "assembly runs/existing run"])
                }
                _ => unreachable!(),
            }
            let parsed = Cli::try_parse_from(arguments)
                .expect("assembly mode should parse without reading files or launching tools");
            assert_eq!(parsed.output, OutputFormat::Json);
            assert_eq!(parsed.command.name(), CommandName::VideoAssembleFrames);
            let Commands::Video {
                command:
                    VideoCommands::AssembleFrames {
                        source_video,
                        frames_directory,
                        frame_index,
                        configuration,
                        output_directory,
                        resume_run_directory,
                        plan,
                    },
            } = parsed.command
            else {
                panic!("video assemble-frames expected");
            };
            assert_eq!(source_video, PathBuf::from(INPUTS[0].1));
            assert_eq!(frames_directory, PathBuf::from(INPUTS[1].1));
            assert_eq!(frame_index, PathBuf::from(INPUTS[2].1));
            assert_eq!(configuration, PathBuf::from(INPUTS[3].1));
            assert_eq!(plan, mode == "plan");
            assert_eq!(
                output_directory,
                (mode == "run").then(|| PathBuf::from("assembly runs"))
            );
            assert_eq!(
                resume_run_directory,
                (mode == "resume").then(|| PathBuf::from("assembly runs/existing run"))
            );
        }
    }

    #[test]
    fn assembly_requires_each_explicit_input() {
        for omitted in 0..INPUTS.len() {
            let mut arguments = vec!["aniflow", "video", "assemble-frames", "--plan"];
            for (index, (flag, path)) in INPUTS.into_iter().enumerate() {
                if index != omitted {
                    arguments.extend([flag, path]);
                }
            }
            assert!(
                Cli::try_parse_from(arguments).is_err(),
                "input {} must be explicit",
                INPUTS[omitted].0
            );
        }
    }

    #[test]
    fn assembly_requires_exactly_one_mode() {
        let invalid_modes: &[&[&str]] = &[
            &[],
            &["--plan", "--output-directory", "assembly runs"],
            &[
                "--plan",
                "--resume-run-directory",
                "assembly runs/existing run",
            ],
            &[
                "--output-directory",
                "assembly runs",
                "--resume-run-directory",
                "assembly runs/existing run",
            ],
            &[
                "--plan",
                "--output-directory",
                "assembly runs",
                "--resume-run-directory",
                "assembly runs/existing run",
            ],
        ];
        for mode in invalid_modes {
            assert!(
                Cli::try_parse_from(arguments().into_iter().chain(mode.iter().copied())).is_err()
            );
        }
    }
}

#[cfg(test)]
mod toolchain_cli_tests {
    use super::*;

    #[test]
    fn pipeline_v3_preflight_configuration_is_an_optional_explicit_path() {
        for operation in ["plan-v3", "run-v3", "resume-v3"] {
            let mut arguments = vec!["aniflow", "--output", "json", operation];
            if operation == "resume-v3" {
                arguments.push("run-directory");
            } else {
                arguments.extend([
                    "--pipeline",
                    "pipeline.yaml",
                    "--host-cpu-threads",
                    "2",
                    "--host-memory-mib",
                    "1024",
                    "--host-storage-mib",
                    "4096",
                ]);
            }
            arguments.extend([
                "--input",
                "source=input.wav",
                "--provider-registration",
                "provider.json",
            ]);
            for configuration in [None, Some("preflight configuration.json")] {
                let mut selected_arguments = arguments.clone();
                if let Some(path) = configuration {
                    selected_arguments.extend(["--toolchain-preflight", path]);
                }
                let parsed = Cli::try_parse_from(selected_arguments).expect(
                    "preflight selection should parse without reading inputs or running tools",
                );
                assert_eq!(parsed.output, OutputFormat::Json);
                let actual = match parsed.command {
                    Commands::PlanV3 {
                        toolchain_preflight,
                        ..
                    }
                    | Commands::RunV3 {
                        toolchain_preflight,
                        ..
                    }
                    | Commands::ResumeV3 {
                        toolchain_preflight,
                        ..
                    } => toolchain_preflight,
                    _ => panic!("Pipeline v3 command expected"),
                };
                assert_eq!(actual, configuration.map(PathBuf::from));
            }
            assert!(
                Cli::try_parse_from(arguments.into_iter().chain(["--toolchain-preflight"]))
                    .is_err()
            );
        }
    }

    #[test]
    fn probe_human_previews_bound_unicode_after_escaping_terminal_controls() {
        let value = format!("\u{1b}[31m{}\n", "🦊".repeat(600));
        let (preview, shortened) = toolchain_probe_human_preview(&value);
        assert!(shortened);
        assert_eq!(preview.chars().count(), 500);
        assert!(!preview.chars().any(char::is_control));
        assert!(preview.starts_with("\\u{1b}[31m"));
        assert_eq!(
            toolchain_probe_human_preview("café"),
            ("café".to_owned(), false)
        );
    }

    #[test]
    fn toolchain_probe_requires_only_an_explicit_configuration() {
        assert!(Cli::try_parse_from(["aniflow", "toolchain", "probe"]).is_err());
        let prefix = [
            "aniflow",
            "--output",
            "json",
            "toolchain",
            "probe",
            "--configuration",
            "probe configuration.json",
        ];
        let parsed = Cli::try_parse_from(prefix)
            .expect("explicit probe configuration should parse without reading or running tools");
        assert_eq!(parsed.output, OutputFormat::Json);
        assert_eq!(parsed.command.name(), CommandName::ToolchainProbe);
        let Commands::Toolchain {
            command: ToolchainCommands::Probe { configuration },
        } = parsed.command
        else {
            panic!("toolchain probe expected");
        };
        assert_eq!(configuration, PathBuf::from("probe configuration.json"));
        for flag in [
            "--execute",
            "--install",
            "--download",
            "--provider-registration",
            "--write-inventory",
        ] {
            assert!(Cli::try_parse_from(prefix.into_iter().chain([flag])).is_err());
        }
        for flag in ["--profile", "--inventory", "--capability"] {
            assert!(Cli::try_parse_from(prefix.into_iter().chain([flag, "unexpected"])).is_err());
        }
    }

    #[test]
    fn toolchain_registration_preparation_requires_explicit_inert_configuration() {
        assert!(Cli::try_parse_from(["aniflow", "toolchain", "prepare-registration"]).is_err());
        let prefix = [
            "aniflow",
            "--output",
            "json",
            "toolchain",
            "prepare-registration",
            "--configuration",
            "registration request.json",
        ];
        let parsed = Cli::try_parse_from(prefix)
            .expect("setup request should parse without reading files or launching tools");
        assert_eq!(parsed.output, OutputFormat::Json);
        assert_eq!(
            parsed.command.name(),
            CommandName::ToolchainPrepareRegistration
        );
        let Commands::Toolchain {
            command: ToolchainCommands::PrepareRegistration { configuration },
        } = parsed.command
        else {
            panic!("registration preparation expected");
        };
        assert_eq!(configuration, PathBuf::from("registration request.json"));
        for flag in [
            "--execute",
            "--install",
            "--download",
            "--register",
            "--overwrite",
        ] {
            assert!(Cli::try_parse_from(prefix.into_iter().chain([flag])).is_err());
        }
        for flag in [
            "--profile",
            "--inventory",
            "--capability",
            "--output-directory",
        ] {
            assert!(Cli::try_parse_from(prefix.into_iter().chain([flag, "unexpected"])).is_err());
        }
    }

    #[test]
    fn workflow_setup_requires_one_inert_explicit_request() {
        assert!(Cli::try_parse_from(["aniflow", "toolchain", "prepare-workflow"]).is_err());
        let args = [
            "aniflow",
            "toolchain",
            "prepare-workflow",
            "--configuration",
            "workflow.json",
        ];
        assert_eq!(
            Cli::try_parse_from(args).unwrap().command.name(),
            CommandName::ToolchainPrepareWorkflow
        );
        for flag in ["--install", "--execute", "--register", "--download"] {
            assert!(Cli::try_parse_from(args.into_iter().chain([flag])).is_err());
        }
    }

    #[test]
    fn workflow_package_requires_new_output_and_readback_requires_external_pin() {
        let args = [
            "aniflow",
            "toolchain",
            "package-workflow",
            "--configuration",
            "selected workflow.json",
            "--output-directory",
            "private package",
        ];
        assert_eq!(
            Cli::try_parse_from(args).unwrap().command.name(),
            CommandName::ToolchainPackageWorkflow
        );
        assert!(
            Cli::try_parse_from([
                "aniflow",
                "toolchain",
                "package-workflow",
                "--configuration",
                "selected.json"
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "aniflow",
                "toolchain",
                "inspect-workflow-bundle",
                "--directory",
                "private package"
            ])
            .is_err()
        );
        let read = [
            "aniflow",
            "toolchain",
            "inspect-workflow-bundle",
            "--directory",
            "private package",
            "--manifest-sha256",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ];
        assert_eq!(
            Cli::try_parse_from(read).unwrap().command.name(),
            CommandName::ToolchainInspectWorkflowBundle
        );
        for flag in ["--install", "--execute", "--register", "--download"] {
            assert!(Cli::try_parse_from(args.into_iter().chain([flag])).is_err());
        }
    }

    #[test]
    fn core_setup_requires_an_explicit_inert_request_and_has_no_install_switch() {
        assert!(Cli::try_parse_from(["aniflow", "toolchain", "prepare-core"]).is_err());
        let parsed = Cli::try_parse_from([
            "aniflow",
            "toolchain",
            "prepare-core",
            "--configuration",
            "core.json",
        ])
        .unwrap();
        assert_eq!(parsed.command.name(), CommandName::ToolchainPrepareCore);
        assert!(
            Cli::try_parse_from([
                "aniflow",
                "toolchain",
                "prepare-core",
                "--configuration",
                "core.json",
                "--install"
            ])
            .is_err()
        );
    }

    #[test]
    fn publishing_setup_requires_one_explicit_inert_request() {
        assert!(Cli::try_parse_from(["aniflow", "toolchain", "prepare-publishing"]).is_err());
        let parsed = Cli::try_parse_from([
            "aniflow",
            "toolchain",
            "prepare-publishing",
            "--configuration",
            "publishing.json",
        ])
        .unwrap();
        assert_eq!(
            parsed.command.name(),
            CommandName::ToolchainPreparePublishing
        );
        assert!(
            Cli::try_parse_from([
                "aniflow",
                "toolchain",
                "prepare-publishing",
                "--configuration",
                "publishing.json",
                "--install"
            ])
            .is_err()
        );
    }

    #[test]
    fn media_setup_requires_explicit_inert_configuration() {
        assert!(Cli::try_parse_from(["aniflow", "toolchain", "prepare-media"]).is_err());
        let prefix = [
            "aniflow",
            "--output",
            "json",
            "toolchain",
            "prepare-media",
            "--configuration",
            "media setup request.json",
        ];
        let parsed = Cli::try_parse_from(prefix)
            .expect("media setup request should parse without reading files or launching tools");
        assert_eq!(parsed.output, OutputFormat::Json);
        assert_eq!(parsed.command.name(), CommandName::ToolchainPrepareMedia);
        let Commands::Toolchain {
            command: ToolchainCommands::PrepareMedia { configuration },
        } = parsed.command
        else {
            panic!("media setup preparation expected");
        };
        assert_eq!(configuration, PathBuf::from("media setup request.json"));
        for flag in [
            "--execute",
            "--install",
            "--download",
            "--register",
            "--overwrite",
        ] {
            assert!(Cli::try_parse_from(prefix.into_iter().chain([flag])).is_err());
        }
        for flag in [
            "--profile",
            "--inventory",
            "--capability",
            "--output-directory",
        ] {
            assert!(Cli::try_parse_from(prefix.into_iter().chain([flag, "unexpected"])).is_err());
        }
    }

    #[test]
    fn toolchain_commands_require_explicit_profile_and_inventory_paths() {
        for operation in ["doctor", "plan"] {
            assert!(Cli::try_parse_from(["aniflow", "toolchain", operation]).is_err());
            assert!(
                Cli::try_parse_from([
                    "aniflow",
                    "toolchain",
                    operation,
                    "--profile",
                    "profile.json",
                ])
                .is_err()
            );
            assert!(
                Cli::try_parse_from([
                    "aniflow",
                    "toolchain",
                    operation,
                    "--inventory",
                    "inventory.json",
                ])
                .is_err()
            );
            let parsed = Cli::try_parse_from([
                "aniflow",
                "--output",
                "json",
                "toolchain",
                operation,
                "--profile",
                "profile.json",
                "--inventory",
                "inventory.json",
            ])
            .expect("explicit paths should parse without reading or running tools");
            assert_eq!(parsed.output, OutputFormat::Json);
            let expected = if operation == "doctor" {
                CommandName::ToolchainDoctor
            } else {
                CommandName::ToolchainPlan
            };
            assert_eq!(parsed.command.name(), expected);
            let Commands::Toolchain { command } = parsed.command else {
                panic!("toolchain command expected")
            };
            let arguments = match command {
                ToolchainCommands::Doctor { arguments } | ToolchainCommands::Plan { arguments } => {
                    arguments
                }
                ToolchainCommands::Managed(_)
                | ToolchainCommands::Probe { .. }
                | ToolchainCommands::PrepareRegistration { .. }
                | ToolchainCommands::PrepareMedia { .. }
                | ToolchainCommands::PreparePublishing { .. }
                | ToolchainCommands::PrepareCore { .. }
                | ToolchainCommands::PrepareWorkflow { .. }
                | ToolchainCommands::PackageWorkflow { .. }
                | ToolchainCommands::InspectWorkflowBundle { .. } => {
                    panic!("offline inspection command expected")
                }
            };
            assert!(
                arguments.capabilities.is_empty(),
                "default core selection belongs to the public library"
            );
        }
    }

    #[test]
    fn toolchain_capabilities_are_explicit_and_execution_flags_are_refused() {
        let prefix = [
            "aniflow",
            "toolchain",
            "plan",
            "--profile",
            "profile.json",
            "--inventory",
            "inventory.json",
        ];
        let parsed = Cli::try_parse_from(prefix.into_iter().chain([
            "--capability",
            "core",
            "--capability",
            "optional-example",
        ]))
        .expect("repeatable capability IDs should parse");
        let Commands::Toolchain {
            command: ToolchainCommands::Plan { arguments },
        } = parsed.command
        else {
            panic!("toolchain plan expected")
        };
        assert_eq!(arguments.capabilities, vec!["core", "optional-example"]);
        for flag in [
            "--execute",
            "--install",
            "--download",
            "--provider-registration",
        ] {
            assert!(Cli::try_parse_from(prefix.into_iter().chain([flag])).is_err());
        }
    }
}

#[cfg(test)]
mod completion_cli_tests {
    use super::*;
    #[test]
    fn completion_machine_name_and_private_public_modes_are_explicit() {
        for public in [false, true] {
            let mut args = vec![
                "aniflow",
                "--output",
                "json",
                "video",
                "completion",
                "synthetic accepted recipe",
            ];
            if public {
                args.push("--public-summary");
            }
            let parsed = Cli::try_parse_from(args).unwrap();
            assert_eq!(parsed.command.name(), CommandName::VideoCompletion);
            let Commands::Video {
                command:
                    VideoCommands::Completion {
                        run_directory,
                        public_summary,
                    },
            } = parsed.command
            else {
                panic!("completion");
            };
            assert_eq!(run_directory, PathBuf::from("synthetic accepted recipe"));
            assert_eq!(public_summary, public);
        }
    }
}
