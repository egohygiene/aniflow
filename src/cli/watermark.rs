use super::*;
use aniflow::creator_watermark::{self as watermark, Request};
#[derive(Debug, Subcommand)]
pub(super) enum WatermarkCommands {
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
    ImageIntent {
        #[arg(long)]
        request: PathBuf,
    },
    ImagePlan {
        #[arg(long)]
        request: PathBuf,
    },
    ImageRun {
        #[arg(long)]
        request: PathBuf,
        #[arg(long)]
        output_directory: PathBuf,
    },
    ImageResume {
        #[arg(long)]
        request: PathBuf,
        #[arg(long)]
        run_directory: PathBuf,
    },
    ImageStatus {
        #[arg(long)]
        run_directory: PathBuf,
    },
}
impl WatermarkCommands {
    pub(super) fn name(&self) -> CommandName {
        match self {
            Self::Intent { .. } => CommandName::VideoWatermarkIntent,
            Self::Plan { .. } => CommandName::VideoWatermarkPlan,
            Self::Run { .. } => CommandName::VideoWatermarkRun,
            Self::Resume { .. } => CommandName::VideoWatermarkResume,
            Self::Status { .. } => CommandName::VideoWatermarkStatus,
            Self::ImageIntent { .. } => CommandName::VideoWatermarkImageIntent,
            Self::ImagePlan { .. } => CommandName::VideoWatermarkImagePlan,
            Self::ImageRun { .. } => CommandName::VideoWatermarkImageRun,
            Self::ImageResume { .. } => CommandName::VideoWatermarkImageResume,
            Self::ImageStatus { .. } => CommandName::VideoWatermarkImageStatus,
        }
    }
}
pub(super) fn read(path: &Path) -> Result<Request> {
    Request::load(path)
}
pub(super) fn dispatch(
    command: WatermarkCommands,
    presentation: Presentation,
) -> CommandResult<()> {
    let name = command.name();
    let token = cli_cancellation_token()?;
    match command {
        WatermarkCommands::Plan { request } => {
            let value = watermark::plan(&read(&request)?, &token)?;
            print_result(name, presentation, &value, || {
                println!("Creator text plan: {}", value.plan_sha256)
            })
        }
        WatermarkCommands::Run {
            request,
            output_directory,
        } => {
            let mut recovery = None;
            let value = watermark::run(
                read(&request)?,
                &absolute_delivery_path(output_directory)?,
                &token,
                |e| observe_pipeline_v3_progress(presentation, &mut recovery, e),
            )
            .map_err(|e| CommandFailure::pipeline_v3(e, recovery))?;
            print_result(name, presentation, &value, || {
                println!(
                    "Creator text stages executed: {}",
                    value.executed_stages.len()
                )
            })
        }
        WatermarkCommands::Resume {
            request,
            run_directory,
        } => {
            let root = absolute_delivery_path(run_directory)?;
            let mut recovery = Some(root.clone());
            let value = watermark::resume(read(&request)?, &root, &token, |e| {
                observe_pipeline_v3_progress(presentation, &mut recovery, e)
            })
            .map_err(|e| CommandFailure::pipeline_v3(e, recovery))?;
            print_result(name, presentation, &value, || {
                println!(
                    "Creator text stages executed: {}",
                    value.executed_stages.len()
                )
            })
        }
        WatermarkCommands::Status { run_directory } => {
            let value = watermark::observe(&absolute_delivery_path(run_directory)?, &token)?;
            print_result(name, presentation, &value, || {
                println!(
                    "Accepted branded bytes: {}; final creative/platform review remains separate",
                    value.output_bytes
                )
            })
        }
        WatermarkCommands::Intent { request } => {
            let value = watermark::intent(&read(&request)?, &token)?;
            print_result(name, presentation, &value, || {
                let g = &value.payload.geometry;
                println!("Creator text intent: {}", value.intent_sha256);
                println!(
                    "Scaled content: {} x {}; canvas: {} x {}",
                    g.scaled_width, g.scaled_height, g.width, g.height
                );
                println!(
                    "Clean parent retained; text appearance and final creative review remain awaiting"
                );
            })
        }
        WatermarkCommands::ImagePlan { request } => {
            let value = watermark::image::plan(&watermark::image::Request::load(&request)?, &token)?;
            print_result(name, presentation, &value, || {
                println!("Creator PNG plan: {}", value.plan_sha256)
            })
        }
        WatermarkCommands::ImageRun {
            request,
            output_directory,
        } => {
            let mut recovery = None;
            let value = watermark::image::run(
                watermark::image::Request::load(&request)?,
                &absolute_delivery_path(output_directory)?,
                &token,
                |e| observe_pipeline_v3_progress(presentation, &mut recovery, e),
            )
            .map_err(|e| CommandFailure::pipeline_v3(e, recovery))?;
            print_result(name, presentation, &value, || {
                println!(
                    "Creator PNG stages executed: {}",
                    value.executed_stages.len()
                )
            })
        }
        WatermarkCommands::ImageResume {
            request,
            run_directory,
        } => {
            let root = absolute_delivery_path(run_directory)?;
            let mut recovery = Some(root.clone());
            let value = watermark::image::resume(watermark::image::Request::load(&request)?, &root, &token, |e| {
                observe_pipeline_v3_progress(presentation, &mut recovery, e)
            })
            .map_err(|e| CommandFailure::pipeline_v3(e, recovery))?;
            print_result(name, presentation, &value, || {
                println!(
                    "Creator PNG stages executed: {}",
                    value.executed_stages.len()
                )
            })
        }
        WatermarkCommands::ImageStatus { run_directory } => {
            let value = watermark::image::observe(&absolute_delivery_path(run_directory)?, &token)?;
            print_result(name, presentation, &value, || {
                println!(
                    "Accepted branded bytes: {}; final creative/platform review remains separate",
                    value.output_bytes
                )
            })
        }
        WatermarkCommands::ImageIntent { request } => {
            let value = watermark::image::intent(&watermark::image::Request::load(&request)?, &token)?;
            print_result(name, presentation, &value, || {
                let g = &value.payload.geometry;
                println!("Creator PNG intent: {}", value.intent_sha256);
                println!(
                    "Scaled content: {} x {}; canvas: {} x {}",
                    g.scaled_width, g.scaled_height, g.width, g.height
                );
                println!(
                    "Clean parent retained; logo appearance and final creative review remain awaiting"
                );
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
            "watermark",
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
            CommandName::VideoWatermarkRun
        );
        let resume = [
            "aniflow",
            "video",
            "watermark",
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
            CommandName::VideoWatermarkResume
        );
    }
    #[test]
    fn intent_requires_an_explicit_request_without_automatic_transform_flags() {
        let args = [
            "aniflow",
            "video",
            "watermark",
            "intent",
            "--request",
            "private intent.json",
        ];
        assert_eq!(
            Cli::try_parse_from(args).unwrap().command.name(),
            CommandName::VideoWatermarkIntent
        );
        for flag in ["--crop", "--trim", "--normalize", "--post", "--download"] {
            assert!(Cli::try_parse_from(args.into_iter().chain([flag])).is_err());
        }
    }
    #[test]
    fn image_commands_have_distinct_machine_names_and_explicit_write_destinations() {
        for (sub,name) in [("image-intent",CommandName::VideoWatermarkImageIntent),("image-plan",CommandName::VideoWatermarkImagePlan)] {
            assert_eq!(Cli::try_parse_from(["aniflow","video","watermark",sub,"--request","selected.json"]).unwrap().command.name(),name);
        }
        let run=["aniflow","video","watermark","image-run","--request","selected.json"];
        assert!(Cli::try_parse_from(run).is_err());
        assert_eq!(Cli::try_parse_from(run.into_iter().chain(["--output-directory","selected output"])).unwrap().command.name(),CommandName::VideoWatermarkImageRun);
        let resume=["aniflow","video","watermark","image-resume","--run-directory","selected run"];
        assert!(Cli::try_parse_from(resume).is_err());
        assert_eq!(Cli::try_parse_from(resume.into_iter().chain(["--request","selected.json"])).unwrap().command.name(),CommandName::VideoWatermarkImageResume);
        assert_eq!(Cli::try_parse_from(["aniflow","video","watermark","image-status","--run-directory","selected run"]).unwrap().command.name(),CommandName::VideoWatermarkImageStatus);
    }
    #[test]
    fn image_commands_reject_freeform_graph_or_implicit_conversion_flags() {
        let base=["aniflow","video","watermark","image-intent","--request","selected.json"];
        for flag in ["--filter-complex","--premultiplied","--crop","--normalize","--download","--post"] {
            assert!(Cli::try_parse_from(base.into_iter().chain([flag])).is_err());
        }
    }

}
