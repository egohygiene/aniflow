use super::*;
use aniflow::video_interpolation::chunks::{self, Request};
use aniflow::managed_experience::recovered_chunks as managed_chunks;
#[derive(Debug, Subcommand)]
pub(super) enum ChunkCommands {
    Plan {
        #[arg(long)]
        request: PathBuf,
        #[command(flatten)]
        managed: managed::ManagedRifeArguments,
    },
    Run {
        #[arg(long)]
        request: PathBuf,
        #[arg(long)]
        run_directory: PathBuf,
        #[command(flatten)]
        managed: managed::ManagedRifeArguments,
    },
    Resume {
        #[arg(long)]
        run_directory: PathBuf,
    },
    Status {
        #[arg(long)]
        run_directory: PathBuf,
    },
    BindAssembly {
        #[arg(long)]
        run_directory: PathBuf,
        #[arg(long)]
        output_file: PathBuf,
    },
}
impl ChunkCommands {
    pub(super) fn name(&self) -> CommandName {
        match self {
            Self::Plan { .. } => CommandName::VideoRifeChunksPlan,
            Self::Run { .. } => CommandName::VideoRifeChunksRun,
            Self::Resume { .. } => CommandName::VideoRifeChunksResume,
            Self::Status { .. } => CommandName::VideoRifeChunksStatus,
            Self::BindAssembly { .. } => CommandName::VideoRifeChunksBindAssembly,
        }
    }
}
fn read(path: &Path) -> Result<Vec<u8>> {
    read_bounded_configuration(path, "chunked recovered RIFE request", 65_536)
}
fn managed_request(bytes: &[u8], arguments: &managed::ManagedRifeArguments,
    request_path: &Path, root: Option<&Path>) -> Result<Option<managed_chunks::Request>>
{
    if !managed::is_schema(bytes, managed_chunks::REQUEST_SCHEMA) {
        if arguments.present() {
            return Err(Error::new(ErrorCategory::Configuration,
                "managed RIFE overrides require the explicit managed recovered-chunks request"));
        }
        return Ok(None);
    }
    let mut request = managed_chunks::Request::from_json_slice(bytes)?;
    request.configuration = arguments.settings(Some(request.configuration))?;
    request.validate()?;
    let mut paths = vec![request_path.to_path_buf()];
    if let Some(root) = root { paths.push(root.to_path_buf()); }
    aniflow::managed_experience::guard_cache_separation(&request.configuration.tools, &paths)?;
    Ok(Some(request))
}
pub(super) fn dispatch(command: ChunkCommands, presentation: Presentation) -> CommandResult<()> {
    let name = command.name();
    let token = cli_cancellation_token()?;
    let result = match command {
        ChunkCommands::Plan { request, managed } => {
            let bytes = read(&request)?;
            if let Some(selected) = managed_request(&bytes, &managed, &request, None)? {
                let value = managed_chunks::plan(&selected,
                    &aniflow::toolchain::managed::bundled_catalog()?, &token)?;
                return print_result(name, presentation, &value, || {
                    println!("Recovered RIFE chunks: {}; native plan pending; dependency ready: {}",
                        value.selected_chunk_count, value.dependencies.ready);
                });
            }
            let value = chunks::plan(&Request::from_json_slice(&bytes)?, &token)?;
            return print_result(name, presentation, &value, || {
                println!("Selected native chunk graph: {}", value.intent_sha256)
            });
        }
        ChunkCommands::BindAssembly {
            run_directory,
            output_file,
        } => {
            let value = chunks::bind_assembly(
                &absolute_delivery_path(run_directory)?,
                &absolute_delivery_path(output_file)?,
                &token,
            )?;
            return print_result(name, presentation, &value, || {
                println!(
                    "Complete accepted recovered RIFE assembly carrier; review remains separate"
                )
            });
        }
        ChunkCommands::Run { request, run_directory, managed } => {
            let root = absolute_delivery_path(run_directory)?;
            let bytes = read(&request)?;
            let selected = managed_request(&bytes, &managed, &request, Some(&root))?;
            let mut recovery = Some(root.clone());
            let result = if let Some(selected) = selected {
                managed_chunks::run(&selected, &root,
                    &managed::managed_control(&token, presentation), |e| {
                        observe_pipeline_v3_progress(presentation, &mut recovery, e)
                    })
            } else {
                chunks::run(&Request::from_json_slice(&bytes)?, &root, &token, |e| {
                    observe_pipeline_v3_progress(presentation, &mut recovery, e)
                })
            };
            result
            .map_err(|e| CommandFailure::pipeline_v3(e, Some(root)))?
        }
        ChunkCommands::Resume { run_directory } => {
            let root = absolute_delivery_path(run_directory)?;
            let mut recovery = Some(root.clone());
            chunks::resume(&root, &token, |e| {
                observe_pipeline_v3_progress(presentation, &mut recovery, e)
            })
            .map_err(|e| CommandFailure::pipeline_v3(e, Some(root)))?
        }
        ChunkCommands::Status { run_directory } => {
            chunks::status(&absolute_delivery_path(run_directory)?, &token)?
        }
    };
    print_result(name, presentation, &result, || {
        println!(
            "Accepted chunks: {}; pending: {}; complete: {}",
            result.completed_chunks, result.pending_chunks, result.complete
        )
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_binding_output_file_preserves_global_presentation() {
        let command = [
            "video",
            "rife",
            "recovered",
            "chunks",
            "bind-assembly",
            "--run-directory",
            "private/chunks",
        ];
        for placement in 0..3 {
            let mut arguments = vec!["aniflow"];
            if placement == 0 {
                arguments.extend(["--output", "json"]);
            }
            arguments.extend(command);
            arguments.extend(["--output-file", "private/assembly.json"]);
            if placement == 1 {
                arguments.extend(["--output", "json"]);
            }
            let parsed = Cli::try_parse_from(arguments).expect("independent chunk destination");
            assert_eq!(matches!(parsed.output, OutputFormat::Json), placement != 2);
            let Commands::Video {
                command:
                    VideoCommands::Rife {
                        command:
                            rife::RifeCommands::Recovered {
                                command:
                                    recovered_rife::RecoveredRifeCommands::Chunks {
                                        command: ChunkCommands::BindAssembly { output_file, .. },
                                    },
                            },
                    },
            } = parsed.command
            else {
                panic!("expected chunked RIFE assembly binding");
            };
            assert_eq!(output_file, PathBuf::from("private/assembly.json"));
        }
        assert!(Cli::try_parse_from(std::iter::once("aniflow").chain(command)).is_err());
        assert!(
            Cli::try_parse_from(
                std::iter::once("aniflow")
                    .chain(command)
                    .chain(["--output", "private/assembly.json"])
            )
            .is_err()
        );
    }

    #[test]
    fn chunk_resume_has_no_replacement_request_or_file_adoption() {
        assert!(
            Cli::try_parse_from([
                "aniflow",
                "video",
                "rife",
                "recovered",
                "chunks",
                "run",
                "--request",
                "chunks.json"
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "aniflow",
                "video",
                "rife",
                "recovered",
                "chunks",
                "resume",
                "--run-directory",
                "private/chunks"
            ])
            .is_ok()
        );
        assert!(
            Cli::try_parse_from([
                "aniflow",
                "video",
                "rife",
                "recovered",
                "chunks",
                "resume",
                "--run-directory",
                "private/chunks",
                "--request",
                "changed.json"
            ])
            .is_err()
        );
    }

    #[test]
    fn managed_chunk_flags_are_selected_only_for_fresh_plan_or_run() {
        for operation in ["plan","run"] {
            let mut args=vec!["aniflow","video","rife","recovered","chunks",operation,
                "--request","managed.json","--offline","--rife-model","rife-v4.6"];
            if operation=="run" {args.extend(["--run-directory","private/chunks"]);}
            assert!(Cli::try_parse_from(args).is_ok());
        }
        for operation in ["resume","status"] {
            assert!(Cli::try_parse_from(["aniflow","video","rife","recovered","chunks",operation,
                "--run-directory","private/chunks","--rife-model","latest"]).is_err());
            assert!(Cli::try_parse_from(["aniflow","video","rife","recovered","chunks",operation,
                "--run-directory","private/chunks","--request","replacement.json"]).is_err());
        }
    }
    #[test]
    fn managed_overrides_cannot_amend_an_explicit_legacy_chunk_request() {
        let args=Cli::try_parse_from(["aniflow","video","rife","recovered","chunks","plan",
            "--request","legacy.json","--rife-model","rife-v4.6"]).unwrap();
        let Commands::Video { command:VideoCommands::Rife { command:rife::RifeCommands::Recovered {
            command:recovered_rife::RecoveredRifeCommands::Chunks {command:ChunkCommands::Plan {managed,..}}
        }}} = args.command else {panic!("expected selected chunk plan");};
        assert!(managed_request(br#"{"schema":"aniflow.chunked-recovered-rife-request/v1"}"#,
            &managed,Path::new("/synthetic/request.json"),None).is_err());
    }

}
