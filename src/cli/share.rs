use super::*;
use aniflow::destination::video::share::{self, ShareRequest};
#[derive(Debug, Subcommand)]
pub(super) enum ShareCommands {
    Plan {
        #[arg(long)]
        request: PathBuf,
        /// Exclusive decimal MB cap; 105 means fewer than 105,000,000 bytes.
        #[arg(long)]
        max_mb: Option<String>,
    },
    Run {
        #[arg(long)]
        request: PathBuf,
        /// Exclusive decimal MB cap; 105 means fewer than 105,000,000 bytes.
        #[arg(long)]
        max_mb: Option<String>,
        #[arg(long)]
        output_directory: PathBuf,
    },
    Resume {
        #[arg(long)]
        request: PathBuf,
        /// Exclusive decimal MB cap; 105 means fewer than 105,000,000 bytes.
        #[arg(long)]
        max_mb: Option<String>,
        #[arg(long)]
        run_directory: PathBuf,
    },
    Status {
        #[arg(long)]
        run_directory: PathBuf,
    },
}
impl ShareCommands {
    pub(super) fn name(&self) -> CommandName {
        match self {
            Self::Plan { .. } => CommandName::VideoSharePlan,
            Self::Run { .. } => CommandName::VideoShareRun,
            Self::Resume { .. } => CommandName::VideoShareResume,
            Self::Status { .. } => CommandName::VideoShareStatus,
        }
    }
}
pub(super) fn read(path: &Path,maximum:Option<String>) -> Result<ShareRequest> {
    let mut value=
    ShareRequest::from_json_slice(&read_audio_configuration(
        path,
        "share video request",
    )?)?;
    if let Some(maximum)=maximum {value.configuration.policy.exclusive_maximum_bytes=share::decimal_megabytes(&maximum)?;}
    value.validate()?;
    Ok(value)
}
pub(super) fn dispatch(
    command: ShareCommands,
    presentation: Presentation,
) -> CommandResult<()> {
    let name = command.name();
    let token = cli_cancellation_token()?;
    match command {
        ShareCommands::Plan { request,max_mb } => {
            let value = share::plan(&read(&request,max_mb)?, &token)?;
            print_result(name, presentation, &value, || {
                println!("Share plan: {}", value.plan_sha256)
            })
        }
        ShareCommands::Run {
            request,max_mb,
            output_directory,
        } => {
            let mut recovery = None;
            let value = share::run(
                read(&request,max_mb)?,
                &absolute_delivery_path(output_directory)?,
                &token,
                |e| observe_pipeline_v3_progress(presentation, &mut recovery, e),
            )
            .map_err(|e| CommandFailure::pipeline_v3(e, recovery))?;
            print_result(name, presentation, &value, || {
                println!(
                    "Share stages executed: {}",
                    value.executed_stages.len()
                )
            })
        }
        ShareCommands::Resume {
            request,max_mb,
            run_directory,
        } => {
            let root = absolute_delivery_path(run_directory)?;
            let mut recovery = Some(root.clone());
            let value = share::resume(read(&request,max_mb)?, &root, &token, |e| {
                observe_pipeline_v3_progress(presentation, &mut recovery, e)
            })
            .map_err(|e| CommandFailure::pipeline_v3(e, recovery))?;
            print_result(name, presentation, &value, || {
                println!(
                    "Share stages executed: {}",
                    value.executed_stages.len()
                )
            })
        }
        ShareCommands::Status { run_directory } => {
            let value = share::status(&absolute_delivery_path(run_directory)?, &token)?;
            print_result(name, presentation, &value, || {
                match &value.accepted {
                    Some(report)=>println!("Share ready: {} bytes (under {} bytes).",report.output_bytes,report.operation.intent.payload.request.configuration.policy.exclusive_maximum_bytes),
                    None=>println!("Share encoding has not completed."),
                }
            })
        }

    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn share_requires_exact_request_and_isolated_run_or_resume_location() {
        for action in ["plan","run","resume"] {
            assert!(Cli::try_parse_from(["aniflow","video","share",action]).is_err());
        }
        for (action,location,name) in [("run","--output-directory",CommandName::VideoShareRun),
            ("resume","--run-directory",CommandName::VideoShareResume)] {
            assert_eq!(Cli::try_parse_from(["aniflow","video","share",action,"--request","share request.json",
                location,"private share"]).unwrap().command.name(),name);
        }
        assert_eq!(Cli::try_parse_from(["aniflow","video","share","plan","--request","share.json"]).unwrap().command.name(),CommandName::VideoSharePlan);
        assert_eq!(Cli::try_parse_from(["aniflow","video","share","status","--run-directory","share run"]).unwrap().command.name(),CommandName::VideoShareStatus);
    }
    #[test]
    fn no_truncation_trim_audio_reencode_or_download_override() {
        for flag in ["--fs","--trim","--aac","--download","--normalize","--overwrite"] {
            assert!(Cli::try_parse_from(["aniflow","video","share","plan","--request","share.json",flag]).is_err());
        }
    }
}
