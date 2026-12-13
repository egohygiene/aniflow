use super::*;
use aniflow::source_video_import::{self as finishing, Request};
#[derive(Debug, Subcommand)]
pub(super) enum ImportCommands {
    Intent {
        #[arg(long)]
        request: PathBuf,
    },
    Plan {
        #[arg(long)]
        request: PathBuf,
    },
    Run {
        #[arg(long)]
        request: PathBuf,
        #[arg(long)]
        output_directory: PathBuf,
    },
    Resume {
        #[arg(long)]
        request: PathBuf,
        #[arg(long)]
        run_directory: PathBuf,
    },
    Status {
        #[arg(long)]
        run_directory: PathBuf,
    },
}
impl ImportCommands {
    pub(super) fn name(&self) -> CommandName {
        match self {
            Self::Intent { .. } => CommandName::VideoSourceImportIntent,
            Self::Plan { .. } => CommandName::VideoSourceImportPlan,
            Self::Run { .. } => CommandName::VideoSourceImportRun,
            Self::Resume { .. } => CommandName::VideoSourceImportResume,
            Self::Status { .. } => CommandName::VideoSourceImportStatus,
        }
    }
}
pub(super) fn read(path: &Path) -> Result<Request> {
    Request::load(path)
}
pub(super) fn dispatch(
    command: ImportCommands,
    presentation: Presentation,
) -> CommandResult<()> {
    let name = command.name();
    let token = cli_cancellation_token()?;
    match command {
        ImportCommands::Plan { request } => {
            let value = finishing::plan(&read(&request)?, &token)?;
            print_result(name, presentation, &value, || {
                println!("Source import plan: {}", value.plan_sha256)
            })
        }
        ImportCommands::Run {
            request,
            output_directory,
        } => {
            let mut recovery = None;
            let value = finishing::run(
                read(&request)?,
                &absolute_delivery_path(output_directory)?,
                &token,
                |e| observe_pipeline_v3_progress(presentation, &mut recovery, e),
            )
            .map_err(|e| CommandFailure::pipeline_v3(e, recovery))?;
            print_result(name, presentation, &value, || {
                println!(
                    "Source import stages executed: {}",
                    value.executed_stages.len()
                )
            })
        }
        ImportCommands::Resume {
            request,
            run_directory,
        } => {
            let root = absolute_delivery_path(run_directory)?;
            let mut recovery = Some(root.clone());
            let value = finishing::resume(read(&request)?, &root, &token, |e| {
                observe_pipeline_v3_progress(presentation, &mut recovery, e)
            })
            .map_err(|e| CommandFailure::pipeline_v3(e, recovery))?;
            print_result(name, presentation, &value, || {
                println!(
                    "Source import stages executed: {}",
                    value.executed_stages.len()
                )
            })
        }
        ImportCommands::Status { run_directory } => {
            let value = finishing::observe(&absolute_delivery_path(run_directory)?, &token)?;
            print_result(name, presentation, &value, || {
                println!(
                    "Accepted imported master bytes: {}; master: {}; original history and creative/platform review remain separate",
                    value.report.output_bytes, value.candidate_path.display()
                )
            })
        }
        ImportCommands::Intent { request } => {
            let value = finishing::intent(&read(&request)?, &token)?;
            print_result(name, presentation, &value, || {
                println!("Source import intent: {}", value.intent_sha256);
                println!("Source retained; native admission and exact RGB8/AAC/clock checks happen on run");

            })
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_delivery_requires_explicit_output_or_exact_resume_request() {
        let run = [
            "aniflow",
            "video",
            "import-source",
            "run",
            "--request",
            "selected.json",
        ];
        assert!(Cli::try_parse_from(run).is_err());
        assert_eq!(
            Cli::try_parse_from(
                run.into_iter()
                    .chain(["--output-directory", "private candidates"])
            )
            .unwrap()
            .command
            .name(),
            CommandName::VideoSourceImportRun
        );
        let resume = [
            "aniflow",
            "video",
            "import-source",
            "resume",
            "--run-directory",
            "private run",
        ];
        assert!(Cli::try_parse_from(resume).is_err());
        assert_eq!(
            Cli::try_parse_from(resume.into_iter().chain(["--request", "exact.json"]))
                .unwrap()
                .command
                .name(),
            CommandName::VideoSourceImportResume
        );
    }
    #[test]
    fn intent_requires_an_explicit_request_without_automatic_transform_flags() {
        let args = [
            "aniflow",
            "video",
            "import-source",
            "intent",
            "--request",
            "private intent.json",
        ];
        assert_eq!(
            Cli::try_parse_from(args).unwrap().command.name(),
            CommandName::VideoSourceImportIntent
        );
        for flag in ["--crop", "--trim", "--normalize", "--post", "--download"] {
            assert!(Cli::try_parse_from(args.into_iter().chain([flag])).is_err());
        }
    }
}
