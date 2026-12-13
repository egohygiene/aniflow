//! Thin delivery for managed dependency resolution; media remains library-owned.
use super::*;
use aniflow::managed_experience::{
    self as managed, ManagedMusicVideoConfiguration, ManagedOptions, ManagedRifeConfiguration,
    ManagedToolOptions,
};
use aniflow::toolchain::managed::{
    HttpsDownloader, ManagedControl, ManagedProvider, bundled_catalog,
};

#[derive(Debug, Clone, Default, Args)]
pub(super) struct ManagedArguments {
    /// Optional closed user defaults; project config and flags take precedence.
    #[arg(long)]
    managed_user_configuration: Option<PathBuf>,
    /// Self-contained verified binary/model cache; never the source/run directory.
    #[arg(long)]
    managed_cache_directory: Option<PathBuf>,
    /// Refuse network; verified cached artifacts may be installed locally.
    #[arg(long)]
    offline: bool,
    /// Refuse downloads, allowing only installed or verified cached bytes.
    #[arg(long)]
    no_download: bool,
    #[arg(long)]
    upscayl_executable: Option<PathBuf>,
    #[arg(long)]
    upscayl_model_directory: Option<PathBuf>,
    #[arg(long)]
    upscayl_model_param: Option<PathBuf>,
    #[arg(long)]
    upscayl_model_weights: Option<PathBuf>,
    /// Upstream managed release ID, or explicit manual executable version.
    #[arg(long)]
    upscayl_version: Option<String>,
    #[arg(long)]
    upscayl_model: Option<String>,
    #[arg(long)]
    rife_executable: Option<PathBuf>,
    #[arg(long)]
    rife_model_directory: Option<PathBuf>,
    #[arg(long)]
    rife_model_param: Option<PathBuf>,
    #[arg(long)]
    rife_model_weights: Option<PathBuf>,
    #[arg(long)]
    rife_version: Option<String>,
    #[arg(long)]
    rife_model: Option<String>,
}
impl ManagedArguments {
    pub(super) fn present(&self) -> bool {
        self.managed_user_configuration.is_some()
            || self.managed_cache_directory.is_some()
            || self.offline
            || self.no_download
            || self.upscayl_executable.is_some()
            || self.upscayl_model_directory.is_some()
            || self.upscayl_model_param.is_some()
            || self.upscayl_model_weights.is_some()
            || self.upscayl_version.is_some()
            || self.upscayl_model.is_some()
            || self.rife_executable.is_some()
            || self.rife_model_directory.is_some()
            || self.rife_model_param.is_some()
            || self.rife_model_weights.is_some()
            || self.rife_version.is_some()
            || self.rife_model.is_some()
    }
    fn overrides_present(&self) -> bool {
        let mut selected = self.clone();
        selected.offline = false;
        selected.no_download = false;
        selected.present()
    }
    pub(super) fn effective(&self, project: &ManagedOptions) -> Result<ManagedOptions> {
        let user = self
            .managed_user_configuration
            .as_ref()
            .map(managed::load_user_configuration)
            .transpose()?
            .unwrap_or_default();
        let command = ManagedOptions {
            cache_directory: self.managed_cache_directory.clone(),
            offline: self.offline,
            no_download: self.no_download,
            upscayl: ManagedToolOptions {
                executable: self.upscayl_executable.clone(),
                model_directory: self.upscayl_model_directory.clone(),
                model_param: self.upscayl_model_param.clone(),
                model_weights: self.upscayl_model_weights.clone(),
                version: self.upscayl_version.clone(),
                model: self.upscayl_model.clone(),
            },
            rife: ManagedToolOptions {
                executable: self.rife_executable.clone(),
                model_directory: self.rife_model_directory.clone(),
                model_param: self.rife_model_param.clone(),
                model_weights: self.rife_model_weights.clone(),
                version: self.rife_version.clone(),
                model: self.rife_model.clone(),
            },
        };
        Ok(command.over(&project.over(&user)))
    }
}
#[derive(Debug, Clone, Default, Args)]
pub(super) struct ManagedSourceArguments {
    #[command(flatten)]
    pub(super) dependencies: ManagedArguments,
    #[arg(long)]
    ffmpeg_executable: Option<PathBuf>,
    #[arg(long)]
    ffprobe_executable: Option<PathBuf>,
    /// Deliberately clear expected mandatory-tool byte pins before changing paths.
    #[arg(long)] clear_ffmpeg_pins:bool,
    /// Requested spatial scale; managed preset defaults to four.
    #[arg(long)]
    output_scale: Option<u8>,
    #[arg(long)]target_width:Option<u32>,
    #[arg(long)]target_height:Option<u32>,
    #[arg(long,value_parser=["exact","minimum"])]target_mode:Option<String>,
    /// Explicit true/false; never implies a supported 1x or downscale.
    #[arg(long)]force_reprocess:Option<bool>,
    #[arg(long,conflicts_with_all=["target_width","target_height","target_mode","force_reprocess"])]
    no_upscale_target:bool,
    /// Explicit Vulkan device index; this is not a GPU readiness observation.
    #[arg(long)]
    upscayl_gpu_id: Option<u32>,
    /// Finite native Upscayl tile size, 32 through 4096.
    #[arg(long)]
    upscayl_tile_size: Option<u32>,
    /// Finite worst-case disk admission bound, not a reservation.
    #[arg(long)]
    maximum_working_bytes: Option<u64>,
    #[arg(long)]
    maximum_source_bytes: Option<u64>,
    #[arg(long)]
    maximum_video_output_bytes: Option<u64>,
    #[arg(long)]
    maximum_capture_bytes: Option<usize>,
    #[arg(long)]
    minimum_free_bytes: Option<u64>,
    /// Caller-selected PNG cap; exceeding it fails safely instead of truncating.
    #[arg(long)]
    maximum_output_frame_bytes: Option<u64>,
    /// Maximum requested output pixels per frame; does not qualify the native GPU.
    #[arg(long)]
    maximum_output_pixels: Option<u64>,
    /// Separate source/extraction/import pixel cap.
    #[arg(long)]
    maximum_source_pixels: Option<u64>,
    #[arg(long)]
    maximum_input_frame_bytes: Option<u64>,
    #[arg(long)]
    maximum_frames: Option<u64>,
    #[arg(long)]
    maximum_total_frame_bytes: Option<u64>,
    #[arg(long)]
    frames_per_chunk: Option<u32>,
    #[arg(long)]
    chunk_timeout_milliseconds: Option<u64>,
    /// Input-global stream indices; defaults are video 0 and audio 1.
    #[arg(long)]
    video_stream: Option<u32>,
    #[arg(long, conflicts_with = "no_audio")]
    audio_stream: Option<u32>,
    #[arg(long)]
    no_audio: bool,
    #[arg(long, value_delimiter = ',')]
    discard_streams: Vec<u32>,
    /// Explicitly enable a fresh RIFE child; never enabled by dependency overrides.
    #[arg(long)]
    interpolate: bool,
    /// Operator-observed host RAM required when selecting a new managed RIFE child.
    #[arg(long)]
    rife_total_memory_mib: Option<u64>,
    #[arg(long)]
    rife_available_memory_mib: Option<u64>,
    /// -1 selects CPU; a nonnegative value selects one Vulkan device.
    #[arg(long, allow_hyphen_values = true)]
    rife_device_id: Option<i32>,
}
impl ManagedSourceArguments {
    pub(super) fn present(&self) -> bool {
        self.dependencies.present()
            || self.ffmpeg_executable.is_some()
            || self.ffprobe_executable.is_some()
            || self.clear_ffmpeg_pins
            || self.output_scale.is_some()
            || self.target_width.is_some()||self.target_height.is_some()||self.target_mode.is_some()
            || self.force_reprocess.is_some()||self.no_upscale_target
            || self.upscayl_gpu_id.is_some()
            || self.upscayl_tile_size.is_some()
            || self.maximum_working_bytes.is_some()
            || self.maximum_source_bytes.is_some()
            || self.maximum_video_output_bytes.is_some()
            || self.maximum_capture_bytes.is_some()
            || self.minimum_free_bytes.is_some()
            || self.maximum_output_frame_bytes.is_some()
            || self.maximum_output_pixels.is_some()
            || self.maximum_source_pixels.is_some()
            || self.maximum_input_frame_bytes.is_some()
            || self.maximum_frames.is_some()
            || self.maximum_total_frame_bytes.is_some()
            || self.frames_per_chunk.is_some()
            || self.chunk_timeout_milliseconds.is_some()
            || self.video_stream.is_some()
            || self.audio_stream.is_some()
            || self.no_audio
            || !self.discard_streams.is_empty()
            || self.interpolate
            || self.rife_total_memory_mib.is_some()
            || self.rife_available_memory_mib.is_some()
            || self.rife_device_id.is_some()
    }
    pub(super) fn resume_overrides_present(&self) -> bool {
        let mut selected = self.clone();
        selected.dependencies.offline = false;
        selected.dependencies.no_download = false;
        selected.present()
    }
    pub(super) fn apply(
        &self,
        mut configuration: ManagedMusicVideoConfiguration,
    ) -> Result<ManagedMusicVideoConfiguration> {
        if self.clear_ffmpeg_pins {configuration.tool_pins=None;}
        let project_tools = configuration.tools.clone();
        configuration.tools = self.dependencies.effective(&project_tools)?;
        if let Some(path) = &self.ffmpeg_executable {
            configuration.ffmpeg = Some(path.clone());
        }
        if let Some(path) = &self.ffprobe_executable {
            configuration.ffprobe = Some(path.clone());
        }
        if self.no_upscale_target{configuration.upscale_target=None;}
        let target_changed=self.target_width.is_some()||self.target_height.is_some()
            ||self.target_mode.is_some()||self.force_reprocess.is_some();
        if target_changed{
            use aniflow::upscale_target::{UpscaleTargetMode,UpscaleTargetPolicy,UPSCALE_TARGET_POLICY_SCHEMA_V1};
            let old=configuration.upscale_target.as_ref();
            let width=self.target_width.or(old.map(|p|p.width)).ok_or_else(||Error::new(ErrorCategory::Configuration,"target width and height are required"))?;
            let height=self.target_height.or(old.map(|p|p.height)).ok_or_else(||Error::new(ErrorCategory::Configuration,"target width and height are required"))?;
            let mode=match self.target_mode.as_deref(){
                Some("exact")=>UpscaleTargetMode::Exact,Some("minimum")=>UpscaleTargetMode::Minimum,
                Some(_)=>return Err(Error::new(ErrorCategory::Configuration,"target mode must be exact or minimum")),
                None=>old.map(|p|p.mode).unwrap_or(UpscaleTargetMode::Exact),
            };
            configuration.upscale_target=Some(UpscaleTargetPolicy{schema:UPSCALE_TARGET_POLICY_SCHEMA_V1.into(),width,height,mode,
                force_reprocess:self.force_reprocess.or(old.map(|p|p.force_reprocess)).unwrap_or(false)});
        }
        if let Some(scale) = self.output_scale {
            if configuration.upscale_target.is_some(){return Err(Error::new(ErrorCategory::Configuration,
                "choose a target policy or --no-upscale-target with an explicit output scale"));}
            configuration.output_scale = scale;
        }
        if let Some(value) = self.upscayl_gpu_id { configuration.upscayl_gpu_id = value; }
        if let Some(value) = self.upscayl_tile_size { configuration.upscayl_tile_size = value; }
        if let Some(value) = self.maximum_source_bytes {
            configuration.maximum_source_bytes = value;
        }
        if let Some(value) = self.maximum_video_output_bytes {
            configuration.maximum_video_output_bytes = value;
        }
        if let Some(value) = self.maximum_capture_bytes {
            configuration.maximum_capture_bytes = value;
        }
        if let Some(value) = self.maximum_working_bytes {
            configuration.maximum_working_bytes = value;
        }
        if let Some(value) = self.minimum_free_bytes {
            configuration.minimum_free_bytes = value;
        }
        if let Some(value) = self.maximum_output_frame_bytes {
            configuration.maximum_output_frame_bytes = value;
        }
        if let Some(value) = self.maximum_output_pixels {
            configuration.maximum_output_pixels = value;
        }
        if let Some(value) = self.maximum_source_pixels { configuration.maximum_source_pixels = value; }
        if let Some(value) = self.maximum_input_frame_bytes {
            configuration.maximum_input_frame_bytes = value;
        }
        if let Some(value) = self.maximum_frames {
            configuration.maximum_frames = value;
        }
        if let Some(value) = self.maximum_total_frame_bytes {
            configuration.maximum_total_frame_bytes = value;
        }
        if let Some(value) = self.frames_per_chunk {
            configuration.frames_per_chunk = value;
        }
        if let Some(value) = self.chunk_timeout_milliseconds {
            configuration.chunk_timeout_milliseconds = value;
        }
        if let Some(stream) = self.video_stream {
            configuration.source_selection.video_stream = Some(stream);
        }
        if let Some(stream) = self.audio_stream {
            configuration.source_selection.audio_stream = Some(stream);
            configuration.source_selection.no_audio = false;
        }
        if self.no_audio {
            configuration.source_selection.audio_stream = None;
            configuration.source_selection.no_audio = true;
        }
        if !self.discard_streams.is_empty() {
            configuration.source_selection.discard_streams = self.discard_streams.clone();
        }
        if self.interpolate && configuration.interpolation.is_none() {
            let mut settings = self.rife(None)?;
            settings.tools = ManagedOptions::default();
            configuration.interpolation = Some(settings);
        }
        if let Some(settings) = configuration.interpolation.as_mut() {
            settings.tools = self
                .dependencies
                .effective(&settings.tools.over(&project_tools))?;
            if let Some(total) = self.rife_total_memory_mib {
                settings.host.total_memory_mib = total;
            }
            if let Some(available) = self.rife_available_memory_mib {
                settings.host.available_memory_mib = available;
            }
            if let Some(device) = self.rife_device_id {
                settings.device_id = device;
            }
        } else if self.rife_total_memory_mib.is_some()
            || self.rife_available_memory_mib.is_some()
            || self.rife_device_id.is_some()
        {
            return Err(Error::new(
                ErrorCategory::Configuration,
                "RIFE host/device options require --interpolate or selected interpolation in the managed configuration",
            ));
        }
        Ok(configuration)
    }
    pub(super) fn rife(
        &self,
        existing: Option<ManagedRifeConfiguration>,
    ) -> Result<ManagedRifeConfiguration> {
        let mut settings=match existing {Some(value)=>value,None=>ManagedRifeConfiguration {schema:managed::MANAGED_RIFE_SCHEMA.to_owned(),tools:ManagedOptions::default(),host:aniflow::video_interpolation::RifeHost {operating_system:std::env::consts::OS.to_owned(),architecture:std::env::consts::ARCH.to_owned(),total_memory_mib:self.rife_total_memory_mib.ok_or_else(||Error::new(ErrorCategory::Configuration,"selected managed RIFE needs --rife-total-memory-mib and --rife-available-memory-mib observations"))?,available_memory_mib:self.rife_available_memory_mib.ok_or_else(||Error::new(ErrorCategory::Configuration,"selected managed RIFE needs --rife-available-memory-mib"))?},device_id:-1,preset:aniflow::video_interpolation::RifePreset::Auto}};
        settings.tools = self.dependencies.effective(&settings.tools)?;
        if let Some(total) = self.rife_total_memory_mib {
            settings.host.total_memory_mib = total;
        }
        if let Some(available) = self.rife_available_memory_mib {
            settings.host.available_memory_mib = available;
        }
        if let Some(device) = self.rife_device_id {
            settings.device_id = device;
        }
        Ok(settings)
    }
}

pub(super) fn read_managed_source(bytes: &[u8]) -> Result<ManagedMusicVideoConfiguration> {
    if bytes.len() > 131_072 {
        return Err(Error::new(
            ErrorCategory::Configuration,
            "managed music-video configuration exceeds128KiB",
        ));
    }
    serde_json::from_slice(bytes).map_err(|error| {
        Error::new(
            ErrorCategory::Configuration,
            format!("invalid closed managed music-video configuration: {error}"),
        )
    })
}
pub(super) fn is_schema(bytes: &[u8], schema: &str) -> bool {
    serde_json::from_slice::<Value>(bytes)
        .ok()
        .and_then(|value| {
            value
                .get("schema")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .as_deref()
        == Some(schema)
}

pub(super) fn prepare_source(
    source: &Path,
    configuration: &ManagedMusicVideoConfiguration,
    plan: bool,
    cancellation: &aniflow::CancellationToken,
    presentation: Presentation,
) -> Result<Option<aniflow::music_video_recipe::SourceMusicVideoConfiguration>> {
    configuration.validate()?;
    let catalog = bundled_catalog()?;
    let report = managed::plan_unobserved_source_dependencies(&catalog, configuration)?;
    if plan && !report.ready {
        let preview = managed::plan_source_preview(source, configuration, &catalog)?;
        print_result(CommandName::VideoMusicVideo, presentation, &preview, || {
            println!(
                "Source: {} ({} bytes; file identity only)",
                preview.source_video.display(),
                preview.source_bytes
            );
            println!(
                "Requested spatial scale: {}x; geometry and native storage admission pending",
                configuration.output_scale
            );
            println!(
                "Bounds: {} working bytes, {} output PNG bytes/frame, {} frames/chunk",
                configuration.maximum_working_bytes,
                configuration.maximum_output_frame_bytes,
                configuration.frames_per_chunk
            );
            for effect in &preview.ordered_effects {
                println!("  {effect}");
            }
            println!("{}", report.next_action);
            for tool in &report.tools {
                println!(
                    "  {:?}: {} ({})",
                    tool.provider, tool.package_id, tool.backend
                );
                if let Some(acquisition) = &tool.acquisition {
                    println!(
                        "    {:?}; network{} bytes",
                        acquisition.state, acquisition.network_bytes
                    );
                }
                for note in &tool.notes {
                    println!("    {note}");
                }
            }
        })
        .map_err(|failure| failure.error)?;
        return Ok(None);
    }
    if managed::cpu::selected(configuration).is_some(){
        if plan {
            let selected=managed::cpu::current(configuration,cancellation)?;
            let rife=configuration.interpolation.as_ref().map(|settings|
                managed::observe_tool(&catalog,&settings.tools,ManagedProvider::Rife,cancellation)).transpose()?;
            return Ok(Some(managed::build_source_cpu_with_rife(configuration,&selected,rife.as_ref())?));
        }
        let request=managed::preparation::Request{schema:managed::preparation::REQUEST_SCHEMA.into(),
            source_video:source.to_path_buf(),configuration:configuration.clone(),
            allow_download:!configuration.tools.offline&&!configuration.tools.no_download};
        let prepared=managed::preparation::prepare(&request,&catalog,&HttpsDownloader,
            &managed_control(cancellation,presentation))?;
        return Ok(Some(prepared.native_configuration));
    }
    if !plan&&configuration.upscale_target.is_some(){
        let request=managed::preparation::Request{schema:managed::preparation::REQUEST_SCHEMA.into(),
            source_video:source.to_path_buf(),configuration:configuration.clone(),
            allow_download:!configuration.tools.offline&&!configuration.tools.no_download};
        let prepared=managed::preparation::prepare(&request,&catalog,&HttpsDownloader,
            &managed_control(cancellation,presentation))?;
        return Ok(Some(prepared.native_configuration));
    }
    if !plan {
        // Apply the existing bounded source identity and cache/source separation
        // guards before an explicit run can acquire managed assets.
        managed::plan_source_preview(source, configuration, &catalog)?;
    }
    // Only explicit preparation/run observes native banners; plans remain
    // read/hash-only even when all managed assets are already installed.
    let prerequisites = if plan { None } else {
        Some(managed::prerequisites::require_compatible(configuration, cancellation)?)
    };
    // Pin local mandatory tools before any managed network request.
    managed::local_ffmpeg_pin(configuration.ffmpeg.as_deref(), "ffmpeg")?;
    managed::local_ffmpeg_pin(configuration.ffprobe.as_deref(), "ffprobe")?;
    let control = managed_control(cancellation, presentation);
    let upscayl = managed::resolve_tool(
        &catalog,
        &configuration.tools,
        ManagedProvider::Upscayl,
        &HttpsDownloader,
        &control,
    )?;
    let rife = configuration
        .interpolation
        .as_ref()
        .map(|settings| {
            managed::resolve_tool(
                &catalog,
                &settings.tools,
                ManagedProvider::Rife,
                &HttpsDownloader,
                &control,
            )
        })
        .transpose()?;
    let native = managed::build_source(configuration, &upscayl, rife.as_ref())?;
    if let Some(prerequisites) = &prerequisites {
        managed::prerequisites::require_same_tools(prerequisites,
            &native.extraction.ffmpeg, &native.extraction.ffprobe)?;
    }
    if !plan {
        let bytes = serde_json::to_vec(&native).map_err(|_| {
            Error::new(
                ErrorCategory::Internal,
                "cannot encode exact managed native configuration",
            )
        })?;
        managed::retain_native_configuration(&configuration.tools, &upscayl, &bytes)?;
        if let (Some(settings), Some(tool)) = (&configuration.interpolation, rife.as_ref()) {
            managed::retain_native_configuration(&settings.tools, tool, &bytes)?;
        }
    }
    Ok(Some(native))
}
fn print_managed_plan(
    report: &managed::ManagedExperiencePlan,
    presentation: Presentation,
    name: CommandName,
) -> CommandResult<()> {
    print_result(name, presentation, report, || {
        println!("Managed dependencies ready: {}", report.ready);
        println!("Cache: {}", report.cache_directory.display());
        for tool in &report.tools {
            println!(
                "  {:?}: {} / {} ({})",
                tool.provider, tool.package_id, tool.model, tool.backend
            );
            if let Some(acquisition) = &tool.acquisition {
                println!(
                    "    {:?}; network{} bytes; installed{} bytes",
                    acquisition.state, acquisition.network_bytes, acquisition.installed_bytes
                );
            }
            for note in &tool.notes {
                println!("    {note}");
            }
        }
        println!("{}", report.next_action);
        println!("Native qualification: {}", report.native_qualification);
    })
}

pub(super) fn retained_source_configuration(directory: &Path) -> Result<Vec<u8>> {
    let bytes = read_bounded_configuration(
        &directory.join("intent.json"),
        "retained source recipe intent",
        262_144,
    )?;
    let intent: aniflow::music_video_recipe::SourceMusicVideoIntent =
        serde_json::from_slice(&bytes).map_err(|_| {
            Error::new(
                ErrorCategory::State,
                "resume without --configuration requires a valid retained source-entry intent",
            )
        })?;
    intent.validate()?;
    serde_json::to_vec(&intent.payload.configuration).map_err(|_| {
        Error::new(
            ErrorCategory::Internal,
            "cannot encode retained source configuration",
        )
    })
}

#[derive(Debug, Clone, Default, Args)]
pub(super) struct ManagedRifeArguments {
    #[command(flatten)]
    dependencies: ManagedArguments,
    #[arg(long)]
    rife_total_memory_mib: Option<u64>,
    #[arg(long)]
    rife_available_memory_mib: Option<u64>,
    #[arg(long, allow_hyphen_values = true)]
    rife_device_id: Option<i32>,
}
impl ManagedRifeArguments {
    pub(super) fn present(&self) -> bool {
        self.dependencies.overrides_present()
            || self.rife_total_memory_mib.is_some()
            || self.rife_available_memory_mib.is_some()
            || self.rife_device_id.is_some()
    }
    pub(super) fn settings(
        &self,
        configuration: Option<ManagedRifeConfiguration>,
    ) -> Result<ManagedRifeConfiguration> {
        ManagedSourceArguments {
            dependencies: self.dependencies.clone(),
            rife_total_memory_mib: self.rife_total_memory_mib,
            rife_available_memory_mib: self.rife_available_memory_mib,
            rife_device_id: self.rife_device_id,
            ..ManagedSourceArguments::default()
        }
        .rife(configuration)
    }
    pub(super) fn prepare(
        &self,
        bytes: Option<&[u8]>,
        plan: bool,
        cancellation: &aniflow::CancellationToken,
        presentation: Presentation,
        name: CommandName,
        paths: &[PathBuf],
    ) -> Result<Option<aniflow::video_interpolation::RifeConfiguration>> {
        let configuration = if let Some(bytes) = bytes {
            if !is_schema(bytes, managed::MANAGED_RIFE_SCHEMA) {
                if self.present() {
                    return Err(Error::new(
                        ErrorCategory::Configuration,
                        "managed RIFE flags require omitted configuration or the managed RIFE schema; explicit legacy pins are unchanged",
                    ));
                }
                return aniflow::video_interpolation::RifeConfiguration::from_json_slice(bytes)
                    .map(Some);
            }
            Some(
                serde_json::from_slice::<ManagedRifeConfiguration>(bytes).map_err(|_| {
                    Error::new(
                        ErrorCategory::Configuration,
                        "invalid closed managed RIFE configuration",
                    )
                })?,
            )
        } else {
            None
        };
        let project = configuration
            .as_ref()
            .map(|value| &value.tools)
            .cloned()
            .unwrap_or_default();
        let effective = self.dependencies.effective(&project)?;
        managed::guard_cache_separation(&effective, paths)?;
        let catalog = bundled_catalog()?;
        let report = managed::plan_experience(&catalog, &effective, false, true)?;
        if plan && !report.ready {
            print_managed_plan(&report, presentation, name).map_err(|failure| failure.error)?;
            return Ok(None);
        }
        let settings = self.settings(configuration)?;
        settings.validate()?;
        let tool = managed::resolve_tool(
            &catalog,
            &effective,
            ManagedProvider::Rife,
            &HttpsDownloader,
            &managed_control(cancellation, presentation),
        )?;
        let native = managed::build_rife(&settings, &tool)?;
        if !plan {
            let bytes = serde_json::to_vec(&native).map_err(|_| {
                Error::new(
                    ErrorCategory::Internal,
                    "cannot encode exact managed RIFE configuration",
                )
            })?;
            managed::retain_native_configuration(&effective, &tool, &bytes)?;
        }
        Ok(Some(native))
    }
}

pub(super) fn managed_control(
    cancellation: &aniflow::CancellationToken,
    presentation: Presentation,
) -> ManagedControl {
    use aniflow::toolchain::managed::ManagedProgress;
    use std::sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    };
    let observer = if presentation == Presentation::Human {
        let last = Arc::new(AtomicU64::new(0));
        Some(Arc::new(move |progress: ManagedProgress| match progress {
            ManagedProgress::DownloadStarted { artifact_id, bytes } => {
                last.store(0, Ordering::Relaxed);
                eprintln!("Acquiring managed {artifact_id} ({bytes} bytes)…");
            }
            ManagedProgress::DownloadProgress {
                artifact_id,
                bytes,
                total,
            } => {
                let bucket = bytes / 16_777_216;
                if bucket > last.load(Ordering::Relaxed) {
                    last.store(bucket, Ordering::Relaxed);
                    eprintln!("  {artifact_id}: {bytes}/{total} bytes");
                }
            }
            ManagedProgress::ArchiveVerified { artifact_id } => {
                eprintln!("  Verified {artifact_id}; preparing isolated installation…")
            }
            ManagedProgress::Installed { package_id } => {
                eprintln!("Managed package ready: {package_id}")
            }
            ManagedProgress::FileInstalled { .. } => {}
        }) as Arc<dyn Fn(ManagedProgress) + Send + Sync>)
    } else {
        None
    };
    ManagedControl {
        cancellation: cancellation.clone(),
        observer,
        ..ManagedControl::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn managed_source_defaults_parse_without_full_pin_configuration() {
        let parsed = Cli::try_parse_from([
            "aniflow",
            "video",
            "music-video",
            "--source-video",
            "clip.mp4",
            "--plan",
            "--offline",
            "--maximum-source-bytes",
            "1048576",
            "--maximum-video-output-bytes",
            "2097152",
        ])
        .unwrap();
        let Commands::Video {
            command:
                VideoCommands::MusicVideo {
                    configuration,
                    managed,
                    ..
                },
        } = parsed.command
        else {
            panic!("music-video")
        };
        assert!(configuration.is_none());
        let effective = managed
            .apply(ManagedMusicVideoConfiguration::default())
            .unwrap();
        assert!(effective.tools.offline);
        assert_eq!(effective.maximum_source_bytes, 1_048_576);
        assert_eq!(effective.maximum_video_output_bytes, 2_097_152);
        assert!(effective.interpolation.is_none());
    }
    #[test]
    fn project_nested_rife_beats_global_and_user_while_cli_beats_project() {
        let temporary = tempfile::tempdir().unwrap();
        let user = temporary.path().join("user.json");
        std::fs::write(
            &user,
            serde_json::to_vec(&managed::ManagedUserConfiguration {
                schema: managed::MANAGED_OPTIONS_SCHEMA.to_owned(),
                options: ManagedOptions {
                    rife: ManagedToolOptions {
                        version: Some("1.0.0".to_owned()),
                        ..ManagedToolOptions::default()
                    },
                    ..ManagedOptions::default()
                },
            })
            .unwrap(),
        )
        .unwrap();
        let mut project = ManagedMusicVideoConfiguration::default();
        project.tools.rife.version = Some("2.0.0".to_owned());
        project.interpolation = Some(ManagedRifeConfiguration {
            schema: managed::MANAGED_RIFE_SCHEMA.to_owned(),
            tools: ManagedOptions {
                rife: ManagedToolOptions {
                    version: Some("3.0.0".to_owned()),
                    ..ManagedToolOptions::default()
                },
                ..ManagedOptions::default()
            },
            host: aniflow::video_interpolation::RifeHost {
                operating_system: std::env::consts::OS.to_owned(),
                architecture: std::env::consts::ARCH.to_owned(),
                total_memory_mib: 8192,
                available_memory_mib: 4096,
            },
            device_id: -1,
            preset: aniflow::video_interpolation::RifePreset::Auto,
        });
        let mut args = ManagedSourceArguments::default();
        args.dependencies.managed_user_configuration = Some(user);
        assert_eq!(
            args.apply(project.clone())
                .unwrap()
                .interpolation
                .unwrap()
                .tools
                .rife
                .version
                .as_deref(),
            Some("3.0.0")
        );
        args.dependencies.rife_version = Some("4.0.0".to_owned());
        assert_eq!(
            args.apply(project)
                .unwrap()
                .interpolation
                .unwrap()
                .tools
                .rife
                .version
                .as_deref(),
            Some("4.0.0")
        );
    }
    #[test]
    fn offline_policy_is_allowed_with_retained_configuration_without_override() {
        let mut args = ManagedSourceArguments::default();
        args.dependencies.offline = true;
        args.dependencies.no_download = true;
        assert!(!args.resume_overrides_present());
        args.dependencies.upscayl_model = Some("anime".to_owned());
        assert!(args.resume_overrides_present());
    }
}

#[cfg(test)]
mod output_pixel_policy {
    use super::*;

    #[test]
    fn explicit_pixel_limit_overrides_project_and_counts_as_a_resume_change() {
        let parsed = Cli::try_parse_from([
            "aniflow", "video", "prepare-source", "resolve", "--request", "request.json",
            "--maximum-output-pixels", "8294400",
        ]).unwrap();
        let Commands::Video { command: VideoCommands::PrepareSource {
            command: source_preparation::Commands::Resolve { settings, .. }
        }} = parsed.command else { panic!("expected source resolution"); };
        let mut project = ManagedMusicVideoConfiguration::default();
        project.maximum_output_pixels = 33_177_600;
        let effective = settings.apply(project).unwrap();
        assert_eq!(effective.maximum_output_pixels, 8_294_400);
        assert!(settings.present());
        assert!(settings.resume_overrides_present());
        assert_eq!(effective.output_scale, 4);
        assert!(effective.interpolation.is_none());
    }

    #[test]
    fn invalid_pixel_limit_is_refused_without_observing_source_or_tools() {
        for limit in [0, 134_217_729] {
            let settings = ManagedSourceArguments {
                maximum_output_pixels: Some(limit), ..Default::default()
            };
            assert!(settings.apply(ManagedMusicVideoConfiguration::default()).is_err());
        }
    }
}

#[cfg(test)]
mod managed_gpu_policy {
    use super::*;
    #[test]
    fn gpu_and_tile_flags_override_project_without_enabling_interpolation() {
        let parsed=Cli::try_parse_from(["aniflow","video","prepare-source","resolve",
            "--request","request.json","--upscayl-gpu-id","2","--upscayl-tile-size","64"]).unwrap();
        let Commands::Video {command:VideoCommands::PrepareSource {
            command:source_preparation::Commands::Resolve {settings,..}
        }}=parsed.command else {panic!("expected source resolution");};
        let value=settings.apply(ManagedMusicVideoConfiguration::default()).unwrap();
        assert_eq!(value.upscayl_gpu_id,2);assert_eq!(value.upscayl_tile_size,64);
        assert!(value.interpolation.is_none());assert!(settings.resume_overrides_present());
    }
    #[test]
    fn default_serialization_keeps_legacy_shape_and_invalid_native_values_refuse() {
        let value=serde_json::to_value(ManagedMusicVideoConfiguration::default()).unwrap();
        assert!(value.get("upscayl_gpu_id").is_none()&&value.get("upscayl_tile_size").is_none());
        for (gpu,tile) in [(256,32),(0,31),(0,4097)] {
            let mut settings=ManagedMusicVideoConfiguration::default();
            settings.upscayl_gpu_id=gpu;settings.upscayl_tile_size=tile;
            assert!(settings.validate().is_err());
        }
        assert!(Cli::try_parse_from(["aniflow","video","prepare-source","resolve",
            "--request","request.json","--upscayl-gpu-id","-1"]).is_err());
    }
}

#[cfg(test)]
mod source_pixel_policy {
    use super::*;
    #[test]
    fn source_pixel_policy_is_distinct_and_does_not_rewrite_resume() {
        let parsed=Cli::try_parse_from(["aniflow","video","prepare-source","resolve",
            "--request","request.json","--maximum-source-pixels","33554432",
            "--maximum-output-pixels","134217728"]).unwrap();
        let Commands::Video {command:VideoCommands::PrepareSource {
            command:source_preparation::Commands::Resolve {settings,..}
        }}=parsed.command else {panic!("expected source resolution");};
        let value=settings.apply(ManagedMusicVideoConfiguration::default()).unwrap();
        assert_eq!(value.maximum_source_pixels,33_554_432);
        assert_eq!(value.maximum_output_pixels,134_217_728);
        assert!(settings.resume_overrides_present());
        let old=serde_json::to_value(ManagedMusicVideoConfiguration::default()).unwrap();
        assert!(old.get("maximum_source_pixels").is_none());
    }
}

#[cfg(test)]
mod managed_target_policy{
    use super::*;
    #[test]fn target_flags_are_explicit_resume_changes_and_keep_legacy_default_shape(){
        let parsed=Cli::try_parse_from(["aniflow","video","prepare-source","resolve","--request","request.json",
            "--target-width","3840","--target-height","2160","--target-mode","minimum","--force-reprocess","false"]).unwrap();
        let Commands::Video{command:VideoCommands::PrepareSource{
            command:source_preparation::Commands::Resolve{settings,..}
        }}=parsed.command else{panic!("expected managed source resolution");};
        let effective=settings.apply(ManagedMusicVideoConfiguration::default()).unwrap();
        assert_eq!(effective.upscale_target.as_ref().unwrap().width,3840);
        assert!(settings.resume_overrides_present());assert!(effective.interpolation.is_none());
        assert!(serde_json::to_value(ManagedMusicVideoConfiguration::default()).unwrap().get("upscale_target").is_none());
    }
    #[test]fn incomplete_or_conflicting_target_selection_refuses(){
        let width_only=ManagedSourceArguments{target_width:Some(3840),..Default::default()};
        assert!(width_only.apply(ManagedMusicVideoConfiguration::default()).is_err());
        let conflict=ManagedSourceArguments{target_width:Some(3840),target_height:Some(2160),output_scale:Some(2),..Default::default()};
        assert!(conflict.apply(ManagedMusicVideoConfiguration::default()).is_err());
    }
}

#[cfg(test)]
mod tool_binding_flags {
    use super::*;
    #[test]
    fn clearing_expected_tool_bytes_is_an_explicit_changed_selection(){
        let cli=Cli::try_parse_from(["aniflow","video","prepare-source","resolve","--request","request.json","--clear-ffmpeg-pins"]).unwrap();
        let Commands::Video {command:VideoCommands::PrepareSource {command:source_preparation::Commands::Resolve {settings,..}}}=cli.command else{panic!("expected source resolution");};
        assert!(settings.present()&&settings.resume_overrides_present());
        let configuration=ManagedMusicVideoConfiguration::default();
        assert!(settings.apply(configuration).unwrap().tool_pins.is_none());
    }
}
