//! CLI delivery over the public preparation/document owner.
use super::*;
use aniflow::managed_experience::preparation::{self,documents};
#[derive(Debug,Subcommand)]
pub(super) enum Commands {
    /// Read only exact prepared/native checkpoints and remaining current capacity.
    Remaining {
        #[arg(long)] directory:PathBuf,
        #[arg(long)] receipt_sha256:String,
        #[arg(long)] source_run_directory:PathBuf,
        #[arg(long,default_value_t=600_000)] checkpoint_timeout_milliseconds:u64,
        #[arg(long,default_value_t=1_099_511_627_776)] checkpoint_read_bytes:u64,
    },
    /// Source-derived native budget review, including separate validator temporary storage.
    Resources {
        #[arg(long)] include_managed_cache:bool,
        #[arg(long)] request:PathBuf,
        #[arg(long)] output_directory:PathBuf,
        #[arg(long,default_value_t=120_000)] preflight_timeout_milliseconds:u64,
        #[arg(long,default_value_t=67_108_864)] preflight_capture_bytes:u64,
        #[command(flatten)] settings:managed::ManagedSourceArguments,
    },
    /// Explicit tiny inference with already-prepared native settings; no source video or downloads.
    GpuProbe {
        #[arg(long)] configuration:PathBuf,
        #[arg(long)] output_directory:PathBuf,
        #[arg(long,default_value_t=120_000)] timeout_milliseconds:u64,
        #[arg(long)] plan:bool,
    },
    /// Bind selected installed tools into a fresh private exact-byte request packet.
    FfmpegBind {
        #[arg(long)] request:PathBuf,
        #[arg(long)] ffmpeg_executable:PathBuf,
        #[arg(long)] ffprobe_executable:PathBuf,
        #[arg(long)] output_directory:PathBuf,
        /// Explicitly replace an older expected byte binding after review.
        #[arg(long)] replace_pins:bool,
    },
    /// Describe the pinned FFmpeg source recipe; no install, download or tool probe.
    FfmpegPlan,
    /// Write inert recipe assets into a fresh private folder; never run Homebrew.
    FfmpegSetup {#[arg(long)] output_directory:PathBuf},
    /// Observe native source color/timing/coded-geometry/AAC profiles without extraction.
    Compatibility {
        #[arg(long)] request:PathBuf,
        #[arg(long,default_value_t=120_000)] preflight_timeout_milliseconds:u64,
        #[arg(long,default_value_t=67_108_864)] preflight_capture_bytes:u64,
        #[command(flatten)] settings:managed::ManagedSourceArguments,
    },
    /// Explicit read-only source/storage observation and advice; no acquisition or upscale.
    Inspect {
        #[arg(long)] request:PathBuf,
        #[arg(long)] output_directory:PathBuf,
        #[arg(long,default_value_t=120_000)] preflight_timeout_milliseconds:u64,
        #[arg(long,default_value_t=67_108_864)] preflight_capture_bytes:u64,
        #[command(flatten)] settings:managed::ManagedSourceArguments,
    },
    /// Observe only selected FFmpeg/ffprobe version banners; no source scan or download.
    Doctor {#[arg(long)] request:PathBuf,#[command(flatten)] settings:managed::ManagedSourceArguments},
    /// Resolve user/project/explicit settings without observing media or dependencies.
    Resolve {#[arg(long)] request:PathBuf,#[command(flatten)] settings:managed::ManagedSourceArguments},
    Plan {#[arg(long)] request:PathBuf,#[command(flatten)] settings:managed::ManagedSourceArguments},
    Run {#[arg(long)] request:PathBuf,#[arg(long)] output_directory:PathBuf,#[command(flatten)] settings:managed::ManagedSourceArguments},
    Status {#[arg(long)] directory:PathBuf,#[arg(long)] receipt_sha256:String},
    Lifecycle {#[arg(long)] directory:PathBuf,#[arg(long)] receipt_sha256:String},
}
impl Commands {
    pub(super) fn name(&self)->CommandName {match self {
        Self::Remaining{..}=>CommandName::VideoPrepareSourceRemaining,
        Self::Resources{..}=>CommandName::VideoPrepareSourceResources,
        Self::GpuProbe{..}=>CommandName::VideoPrepareSourceGpuProbe,
        Self::FfmpegBind{..}=>CommandName::VideoPrepareSourceFfmpegBind,
        Self::FfmpegPlan=>CommandName::VideoPrepareSourceFfmpegPlan,
        Self::FfmpegSetup{..}=>CommandName::VideoPrepareSourceFfmpegSetup,
        Self::Compatibility{..}=>CommandName::VideoPrepareSourceCompatibility,
        Self::Inspect{..}=>CommandName::VideoPrepareSourceInspect,
        Self::Doctor{..}=>CommandName::VideoPrepareSourceDoctor,
        Self::Resolve{..}=>CommandName::VideoPrepareSourceResolve,
        Self::Plan{..}=>CommandName::VideoPrepareSourcePlan,
        Self::Run{..}=>CommandName::VideoPrepareSourceRun,
        Self::Status{..}=>CommandName::VideoPrepareSourceStatus,
        Self::Lifecycle{..}=>CommandName::VideoPrepareSourceLifecycle,
    }}
}
fn request(path:&Path)->Result<preparation::Request> {
    preparation::Request::from_json_slice(&read_bounded_configuration(path,"managed source preparation",262_144)?)
}
fn effective(path:&Path,settings:&managed::ManagedSourceArguments)->Result<preparation::Request> {
    let mut value=request(path)?;
    value.configuration=settings.apply(value.configuration)?;
    value.validate()?;
    Ok(value)
}
pub(super) fn dispatch(command:Commands,presentation:Presentation)->CommandResult<()> {
    let name=command.name();let token=cli_cancellation_token()?;
    match command {
        Commands::FfmpegBind{request:path,ffmpeg_executable,ffprobe_executable,output_directory,replace_pins}=>{
            let selected=request(&path)?;
            let receipt=aniflow::toolchain::ffmpeg_tool_bind::prepare(&selected,&absolute_delivery_path(ffmpeg_executable)?,
                &absolute_delivery_path(ffprobe_executable)?,replace_pins,&absolute_delivery_path(output_directory)?,&token)?;
            print_result(name,presentation,&receipt,||println!("Exact8.0.1 tools bound in {}; media/models/codecs remain separately checked.",receipt.directory.display()))
        }
        Commands::Remaining{directory,receipt_sha256,source_run_directory,checkpoint_timeout_milliseconds,checkpoint_read_bytes}=>{
            let request=aniflow::managed_experience::preflight::remaining::Request{
                schema:aniflow::managed_experience::preflight::remaining::REQUEST_SCHEMA.into(),
                preparation:documents::Pin{directory:absolute_delivery_path(directory)?,receipt_sha256},
                source_run_directory:absolute_delivery_path(source_run_directory)?,
                checkpoint_observation_limits:aniflow::upscayl_recovery::remaining::Limits{
                    maximum_elapsed_milliseconds:checkpoint_timeout_milliseconds,
                    maximum_read_bytes:checkpoint_read_bytes,..Default::default()},
            };
            let report=aniflow::managed_experience::preflight::remaining::observe_selected(&request,&token)?;
            print_result(name,presentation,&report,||{
                let(accepted,remaining,assembly)=report.summary();
                println!("Owner-verified accepted PNGs: {accepted}; remaining native upscale allowance {remaining} bytes; future assembly {assembly} bytes");
                if let aniflow::managed_experience::preflight::remaining::SelectedReport::Temporal(report)=&report{
                    println!("Full future RIFE child allowance {} bytes; no temporal checkpoint credit applied.",report.future_rife_additional_allowance_bytes);
                }
                println!("Capacity uses conditional accepted-copy placement; actual resume revalidates. No processing, reuse, cleanup or reservation authority.");
            })
        }
        Commands::Resources{request:path,output_directory,preflight_timeout_milliseconds,preflight_capture_bytes,include_managed_cache,settings}=>{
            let selected=effective(&path,&settings)?;
            let request=aniflow::managed_experience::preflight::Request {
                source_video:selected.source_video,output_directory:absolute_delivery_path(output_directory)?,
                configuration:selected.configuration,scan:aniflow::managed_experience::preflight::ScanOptions {
                    maximum_elapsed_milliseconds:preflight_timeout_milliseconds,maximum_capture_bytes:preflight_capture_bytes,
                },
            };
            let catalog=aniflow::toolchain::managed::bundled_catalog()?;
            if request.configuration.interpolation.is_some(){
                let report=if include_managed_cache{
                    aniflow::managed_experience::preflight::temporal::cache::observe(&request,&catalog,&token)?
                }else{aniflow::managed_experience::preflight::temporal::observe(&request,&catalog,&token)?};
                return print_result(name,presentation,&report,||{
                    if let Some(allowance)=&report.temporal.allowance{
                        println!("RIFE {}x{}, {} originals -> {} derived; declared child {} bytes, device {}",
                            allowance.width,allowance.height,allowance.source_frame_count,allowance.output_frame_count,
                            allowance.declared_child_additional_bytes,allowance.selected_device_id);
                    }
                    for finding in report.spatial.inspection.advice.findings.iter()
                        .chain(&report.spatial.native_policy.findings).chain(&report.temporal.findings).chain(&report.findings){
                        println!("{:?} {}: {} {}",finding.severity,finding.code,finding.message,finding.next_action);
                    }
                    if let Some(capacity)=&report.capacity_comparison{
                        for filesystem in &capacity.filesystems{
                            println!("{}: required {} bytes, available {} bytes; conditional planning fits {}",
                                filesystem.filesystem_id,filesystem.required_free_bytes,filesystem.observed_available_bytes,filesystem.planning_fits);
                        }
                    }
                    println!("Combined temporal resource declarations only; cache composition complete {}. No model/media execution, reservation or qualification.",
                        report.managed_cache_composition_complete);
                });
            }
            let report=if include_managed_cache {
                aniflow::managed_experience::preflight::cache::observe(&request,&catalog,&token)?
            }else{aniflow::managed_experience::preflight::native_policy::observe(&request,&catalog,&token)?};
            print_result(name,presentation,&report,||{
                for stage in &report.native_policy.stages {
                    println!("{}: native lower {} bytes; selected-ceiling allowance {} bytes; work policy {} bytes",
                        stage.role,stage.native_lower_bound_bytes,stage.declared_upper_allowance_bytes,stage.maximum_working_bytes);
                }
                for finding in report.inspection.advice.findings.iter().chain(&report.native_policy.findings) {
                    println!("{:?} {}: {} {}",finding.severity,finding.code,finding.message,finding.next_action);
                }
                if let Some(capacity)=&report.capacity_comparison {
                    for filesystem in &capacity.filesystems {
                        println!("{} roles {:?}: declared requirement {} bytes; available {} bytes; planning fits {}",
                            filesystem.filesystem_id,filesystem.roles,filesystem.required_free_bytes,
                            filesystem.observed_available_bytes,filesystem.planning_fits);
                    }
                }
                for diagnostic in &report.diagnostics {println!("{diagnostic}");}
                println!("No setting change, disk reservation, model acquisition, native peak measurement or processing/reuse authorization.");
            })
        }
        Commands::GpuProbe{configuration,output_directory,timeout_milliseconds,plan}=>{
            let bytes=read_bounded_configuration(&configuration,"native source recipe",131_072)?;
            let source:aniflow::music_video_recipe::SourceMusicVideoConfiguration=serde_json::from_slice(&bytes)
                .map_err(|_|Error::new(ErrorCategory::Configuration,"exact native source recipe required"))?;
            let request=aniflow::upscayl_recovery::native_probe::Request {
                schema:aniflow::upscayl_recovery::native_probe::REQUEST_SCHEMA.into(),
                configuration:aniflow::upscayl_recovery::native_probe::from_source_configuration(&source)?,
                output_directory:absolute_delivery_path(output_directory)?,timeout_milliseconds,
            };
            if plan {
                let report=aniflow::upscayl_recovery::native_probe::plan(&request,&token)?;
                print_result(name,presentation,&report,||println!("Native probe plan: GPU {}, tile {}; no inference or acquisition",report.selected_gpu_id,report.selected_tile_size))
            } else {
                let report=aniflow::upscayl_recovery::native_probe::run(&request,&token)?;
                print_result(name,presentation,&report,||println!("Tiny synthetic inference completed on selected device {}; actual video and creative qualification remain pending",report.plan.selected_gpu_id))
            }
        }
        Commands::FfmpegPlan=>{
            let report=aniflow::toolchain::ffmpeg_source_setup::plan();
            print_result(name,presentation,&report,||println!("Pinned FFmpeg{} source recipe; GPL build; no installation or native qualification",report.required_version))
        }
        Commands::FfmpegSetup{output_directory}=>{
            let report=aniflow::toolchain::ffmpeg_source_setup::prepare(&absolute_delivery_path(output_directory)?,&token)?;
            print_result(name,presentation,&report,||println!("Inert FFmpeg setup packet: {}; review README before any external build",report.directory.display()))
        }
        Commands::Compatibility{request:path,preflight_timeout_milliseconds,preflight_capture_bytes,settings}=>{
            let selected=effective(&path,&settings)?;
            let ffprobe=aniflow::managed_experience::local_ffmpeg_pin(selected.configuration.ffprobe.as_deref(),"ffprobe")?;
            let ffprobe=aniflow::audio_inspection::AudioToolPin {
                executable:ffprobe.executable.canonicalize()
                    .map_err(|_|Error::new(ErrorCategory::Dependency,"selected FFprobe cannot be resolved"))?,..ffprobe
            };
            let request=aniflow::temporal::read_only::Request {
                source_video:selected.source_video,ffprobe,selection:selected.configuration.source_selection,
                limits:aniflow::temporal::read_only::Limits {
                    maximum_source_bytes:selected.configuration.maximum_source_bytes,
                    timeout_milliseconds:preflight_timeout_milliseconds,
                    maximum_capture_bytes:preflight_capture_bytes,
                    maximum_video_frames:selected.configuration.maximum_frames as usize,
                    maximum_observations:1_000_000,
                    maximum_source_pixels:selected.configuration.maximum_source_pixels,
                },
            };
            let report=aniflow::temporal::read_only::compatibility::observe(&request,&token)?;
            print_result(name,presentation,&report,||{
                println!("Native source profile observation: {:?}",report.state);
                for diagnostic in &report.diagnostics {println!("{} {}",diagnostic.detail,diagnostic.next_action);}
                println!("Original unchanged; no extraction, conversion, model acquisition or processing permission.");
            })
        }
        Commands::Inspect{request:path,output_directory,preflight_timeout_milliseconds,preflight_capture_bytes,settings}=>{
            let selected=effective(&path,&settings)?;
            let input=aniflow::managed_experience::preflight::Request {
                source_video:selected.source_video,
                output_directory:absolute_delivery_path(output_directory)?,
                configuration:selected.configuration,
                scan:aniflow::managed_experience::preflight::ScanOptions {
                    maximum_elapsed_milliseconds:preflight_timeout_milliseconds,
                    maximum_capture_bytes:preflight_capture_bytes,
                },
            };
            let report=aniflow::managed_experience::preflight::advice::observe(&input,
                &aniflow::toolchain::managed::bundled_catalog()?,&token)?;
            print_result(name,presentation,&report,||{
                println!("Source/storage observation: {:?}",report.storage.operator.observation_status);
                if let Some(geometry)=&report.advice.geometry {
                    println!("Requested {}x{}; {} frames; selected video cap {} bytes",
                        geometry.requested_width,geometry.requested_height,geometry.frame_count,geometry.video_output_limit_bytes);
                    println!("RGB24 reference {} bytes; actual encoded size unknown",
                        geometry.uncompressed_rgb24_video_bytes);
                }
                for finding in &report.advice.findings {
                    println!("{:?} {}: {} {}",finding.severity,finding.code,finding.message,finding.next_action);
                }
                println!("Configuration unchanged; no acquisition, processing or reuse authorized.");
            })
        }
        Commands::Doctor{request:path,settings}=>{
            let selected=effective(&path,&settings)?;
            let report=aniflow::managed_experience::prerequisites::observe(&selected.configuration,&token)?;
            print_result(name,presentation,&report,||{
                println!("Exact FFmpeg/ffprobe prerequisites compatible: {}",report.all_tools_compatible);
                for tool in &report.tools {println!("{}: {:?}; {}",tool.role,tool.state,tool.diagnostic);}
                println!("No source scan, GPU qualification, model acquisition or output creation.");
            })
        }
        Commands::Resolve{request:path,settings}=>{
            let value=effective(&path,&settings)?;
            print_result(name,presentation,&value,||println!("{}",serde_json::to_string_pretty(&value).expect("serializable resolved request")))
        }
        Commands::Plan{request:path,settings}=>{
            let value=preparation::plan(&effective(&path,&settings)?,&aniflow::toolchain::managed::bundled_catalog()?,&token)?;
            print_result(name,presentation,&value,||println!("Managed dependencies ready: {}; source identity only; no media probe",value.dependencies.ready))
        }
        Commands::Run{request:path,output_directory,settings}=>{
            let output=absolute_delivery_path(output_directory)?;
            let control=managed::managed_control(&token,presentation);
            let value=documents::prepare_to(&effective(&path,&settings)?,&aniflow::toolchain::managed::bundled_catalog()?,
                &aniflow::toolchain::managed::HttpsDownloader,&control,&output)?;
            print_result(name,presentation,&value,||println!("Prepared configuration: {}; marker {}; native qualification pending",
                value.configuration.path.display(),value.artifact.receipt_sha256))
        }
        Commands::Lifecycle{directory,receipt_sha256}=>{
            let value=documents::lifecycle(&documents::Pin {directory:absolute_delivery_path(directory)?,receipt_sha256},&token)?;
            print_result(name,presentation,&value,||println!("{} exact dependency roles; no acquisition or cleanup authority",value.dependencies.len()))
        }
        Commands::Status{directory,receipt_sha256}=>{
            let value=documents::observe(&documents::Pin {directory:absolute_delivery_path(directory)?,receipt_sha256},&token)?;
            print_result(name,presentation,&value,||println!("{}; exact frozen configuration {}; no media processing",
                value.state,value.configuration.sha256))
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plan_and_run_have_separate_effects_and_status_requires_exact_marker() {
        assert!(Cli::try_parse_from(["aniflow","video","prepare-source","plan","--request","request.json"]).is_ok());
        assert!(Cli::try_parse_from(["aniflow","video","prepare-source","run","--request","request.json"]).is_err());
        assert!(Cli::try_parse_from(["aniflow","video","prepare-source","status","--directory","packet"]).is_err());
        assert!(Cli::try_parse_from(["aniflow","video","prepare-source","status","--directory","packet","--receipt-sha256",&"a".repeat(64)]).is_ok());
    }
}

#[cfg(test)]
mod request_bounds {
    use super::*;
    #[test]
    fn preparation_reader_uses_its_own_256_kib_contract() {
        let temporary=tempfile::tempdir().unwrap();let file=temporary.path().join("request.json");
        let raw=format!("{}{}", " ".repeat(65_536), r#"{"schema":"aniflow.managed-source-preparation-request/v1","source_video":"/private/source.mp4","configuration":{"schema":"aniflow.managed-music-video/v1"}}"#);
        std::fs::write(&file,raw).unwrap();
        assert!(request(&file).is_ok());
    }
}

#[cfg(test)]
mod effective_settings {
    use super::*;
    fn selected(arguments:&[&str])->managed::ManagedSourceArguments {
        let mut argv=vec!["aniflow","video","prepare-source","resolve","--request","request.json"];
        argv.extend_from_slice(arguments);
        let parsed=Cli::try_parse_from(argv).unwrap();
        let super::super::Commands::Video {command:VideoCommands::PrepareSource {
            command:super::Commands::Resolve {settings,..}
        }}=parsed.command else {panic!("expected source resolution");};
        settings
    }
    #[test]
    fn resolution_needs_no_existing_source_or_dependencies_and_keeps_offline_sticky() {
        let directory=tempfile::tempdir().unwrap();
        let file=directory.path().join("request.json");
        std::fs::write(&file,r#"{"schema":"aniflow.managed-source-preparation-request/v1","source_video":"/missing/movie.mp4","allow_download":true,"configuration":{"schema":"aniflow.managed-music-video/v1","output_scale":2,"tools":{"offline":true}}}"#).unwrap();
        let result=effective(&file,&selected(&["--output-scale","3"])).unwrap();
        assert_eq!(result.configuration.output_scale,3);
        assert!(result.configuration.tools.offline);
        assert!(result.allow_download);
        assert!(result.configuration.interpolation.is_none());
    }
    #[test]
    fn user_project_and_flags_use_the_existing_role_precedence() {
        let directory=tempfile::tempdir().unwrap();
        let user=directory.path().join("user.json");
        let file=directory.path().join("request.json");
        std::fs::write(&user,r#"{"schema":"aniflow.managed-options/v1","options":{"upscayl":{"model_param":"/user/a.param","model_weights":"/user/a.bin"},"no_download":true}}"#).unwrap();
        std::fs::write(&file,r#"{"schema":"aniflow.managed-source-preparation-request/v1","source_video":"/missing/movie.mp4","configuration":{"schema":"aniflow.managed-music-video/v1","tools":{"upscayl":{"executable":"/project/upscayl","version":"2.15.0"}}}}"#).unwrap();
        let result=effective(&file,&selected(&["--managed-user-configuration",user.to_str().unwrap(),"--upscayl-model-directory","/explicit/models"])).unwrap();
        let options=&result.configuration.tools;
        assert!(options.no_download);
        assert_eq!(options.upscayl.executable.as_deref(),Some(Path::new("/project/upscayl")));
        assert_eq!(options.upscayl.model_directory.as_deref(),Some(Path::new("/explicit/models")));
        assert!(options.upscayl.model_param.is_none());
        assert!(options.upscayl.model_weights.is_none());
    }
    #[test]
    fn current_readback_does_not_accept_new_configuration_flags() {
        for operation in ["status","lifecycle"] {
            assert!(Cli::try_parse_from(["aniflow","video","prepare-source",operation,"--directory","packet","--receipt-sha256",&"a".repeat(64),"--output-scale","3"]).is_err());
        }
    }
    #[test]
    fn unsupported_effective_policy_is_refused_before_planning() {
        let directory=tempfile::tempdir().unwrap();
        let file=directory.path().join("request.json");
        std::fs::write(&file,r#"{"schema":"aniflow.managed-source-preparation-request/v1","source_video":"/missing/movie.mp4","configuration":{"schema":"aniflow.managed-music-video/v1"}}"#).unwrap();
        assert!(effective(&file,&selected(&["--output-scale","1"])).is_err());
        assert!(effective(&file,&selected(&["--managed-user-configuration","/missing/options.json"])).is_err());
    }
}

#[cfg(test)]
mod inspection_arguments {
    use super::*;
    #[test]
    fn inspect_requires_a_prospective_parent_and_has_no_plan_or_resume_alias() {
        let base=["aniflow","video","prepare-source","inspect","--request","request.json"];
        assert!(Cli::try_parse_from(base).is_err());
        assert!(Cli::try_parse_from(base.into_iter().chain(["--output-directory","prospective-work"])).is_ok());
        for flag in ["--plan","--resume-run-directory"] {
            assert!(Cli::try_parse_from(base.into_iter().chain(["--output-directory","work",flag,"retained"])).is_err());
        }
    }
}

#[cfg(test)]
mod exact_tool_delivery {
    use super::*;
    #[test]
    fn binding_needs_two_explicit_tools_request_and_fresh_output(){
        assert!(Cli::try_parse_from(["aniflow","video","prepare-source","ffmpeg-bind","--request","request.json"]).is_err());
        let cli=Cli::try_parse_from(["aniflow","video","prepare-source","ffmpeg-bind","--request","request.json",
            "--ffmpeg-executable","/synthetic/ffmpeg","--ffprobe-executable","/synthetic/ffprobe","--output-directory","packet"]).unwrap();
        assert_eq!(cli.command.name(),CommandName::VideoPrepareSourceFfmpegBind);
    }
}
