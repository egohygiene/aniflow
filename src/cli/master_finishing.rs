use super::*;
use aniflow::master_finishing::{self as finishing, Request};
#[derive(Debug, Subcommand)]
pub(super) enum MasterFinishingCommands {
    OcioPlan { #[arg(long)] request:PathBuf },
    OcioBake { #[arg(long)] request:PathBuf, #[arg(long)] output_directory:PathBuf },
    OcioStatus { #[arg(long)] pin:PathBuf },
    AutomaticPlan { #[arg(long)] request:PathBuf },
    AutomaticAnalyze { #[arg(long)] request:PathBuf, #[arg(long)] output_directory:PathBuf },
    AutomaticStatus { #[arg(long)] pin:PathBuf },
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
impl MasterFinishingCommands {
    pub(super) fn name(&self) -> CommandName {
        match self {
            Self::OcioPlan{..}=>CommandName::VideoMasterFinishingOcioPlan,
            Self::OcioBake{..}=>CommandName::VideoMasterFinishingOcioBake,
            Self::OcioStatus{..}=>CommandName::VideoMasterFinishingOcioStatus,
            Self::AutomaticPlan{..}=>CommandName::VideoMasterFinishingAutomaticPlan,
            Self::AutomaticAnalyze{..}=>CommandName::VideoMasterFinishingAutomaticAnalyze,
            Self::AutomaticStatus{..}=>CommandName::VideoMasterFinishingAutomaticStatus,
            Self::Intent { .. } => CommandName::VideoMasterFinishingIntent,
            Self::Plan { .. } => CommandName::VideoMasterFinishingPlan,
            Self::Run { .. } => CommandName::VideoMasterFinishingRun,
            Self::Resume { .. } => CommandName::VideoMasterFinishingResume,
            Self::Status { .. } => CommandName::VideoMasterFinishingStatus,
        }
    }
}
pub(super) fn read(path: &Path) -> Result<Request> {
    Request::load(path)
}
pub(super) fn dispatch(
    command: MasterFinishingCommands,
    presentation: Presentation,
) -> CommandResult<()> {
    let name = command.name();
    let token = cli_cancellation_token()?;
    match command {
        MasterFinishingCommands::OcioPlan{request}=>{
            let selected=finishing::ocio::Request::from_json_slice(&finishing::ocio::read_request_bytes(&request)?)?;
            let value=finishing::ocio::plan(&selected,&token)?;
            print_result(name,presentation,&value,||println!("Explicit self-contained OCIO plan: {}",value.plan_sha256))
        }
        MasterFinishingCommands::OcioBake{request,output_directory}=>{
            let selected=finishing::ocio::Request::from_json_slice(&finishing::ocio::read_request_bytes(&request)?)?;
            let value=finishing::ocio::bake(&selected,&absolute_delivery_path(output_directory)?,&token)?;
            print_result(name,presentation,&value,||println!("Private OCIO LUT preparation: {}",value.directory.display()))
        }
        MasterFinishingCommands::OcioStatus{pin}=>{
            let selected=finishing::ocio::Pin::from_json_slice(&finishing::ocio::read_request_bytes(&pin)?)?;
            let value=finishing::ocio::inspect(&selected,&token)?;
            print_result(name,presentation,&value,||println!("Retained SDR LUT: {}; render and review remain separate",value.lut.file.display()))
        }
        MasterFinishingCommands::AutomaticPlan{request}=>{
            let selected=finishing::automatic::Request::from_json_slice(
                &aniflow::master_finishing::automatic::read_request_bytes(&request)?)?;
            let value=finishing::automatic::plan(&selected,&token)?;
            print_result(name,presentation,&value,||println!("Automatic SDR look plan: {}",value.plan_sha256))
        }
        MasterFinishingCommands::AutomaticAnalyze{request,output_directory}=>{
            let selected=finishing::automatic::Request::from_json_slice(
                &finishing::automatic::read_request_bytes(&request)?)?;
            let value=finishing::automatic::analyze(&selected,&absolute_delivery_path(output_directory)?,&token)?;
            print_result(name,presentation,&value,||println!("Private automatic SDR look preparation: {}",value.directory.display()))
        }
        MasterFinishingCommands::AutomaticStatus{pin}=>{
            let selected=finishing::automatic::Pin::from_json_slice(
                &finishing::automatic::read_request_bytes(&pin)?)?;
            let value=finishing::automatic::inspect(&selected,&token)?;
            print_result(name,presentation,&value,||println!("Automatic look request ready for review; candidate not rendered"))
        }
        MasterFinishingCommands::Plan { request } => {
            let value = finishing::plan(&read(&request)?, &token)?;
            print_result(name, presentation, &value, || {
                println!("Master finishing plan: {}", value.plan_sha256)
            })
        }
        MasterFinishingCommands::Run {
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
                    "Master finishing stages executed: {}",
                    value.executed_stages.len()
                )
            })
        }
        MasterFinishingCommands::Resume {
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
                    "Master finishing stages executed: {}",
                    value.executed_stages.len()
                )
            })
        }
        MasterFinishingCommands::Status { run_directory } => {
            let value = finishing::observe(&absolute_delivery_path(run_directory)?, &token)?;
            print_result(name, presentation, &value, || {
                println!(
                    "Accepted restored archival bytes: {}; candidate: {}; final creative/platform review remains separate",
                    value.report.output_bytes, value.candidate_path.display()
                )
            })
        }
        MasterFinishingCommands::Intent { request } => {
            let value = finishing::intent(&read(&request)?, &token)?;
            print_result(name, presentation, &value, || {
                let g = &value.payload.geometry;
                println!("Master finishing intent: {}", value.intent_sha256);
                println!(
                    "Scaled content: {} x {}; canvas: {} x {}",
                    g.scaled_width, g.scaled_height, g.width, g.height
                );
                println!(
                    "Clean parent retained as bypass; restoration/color and final creative review remain awaiting"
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
            "master-finish",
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
            CommandName::VideoMasterFinishingRun
        );
        let resume = [
            "aniflow",
            "video",
            "master-finish",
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
            CommandName::VideoMasterFinishingResume
        );
    }
    #[test]
    fn intent_requires_an_explicit_request_without_automatic_transform_flags() {
        let args = [
            "aniflow",
            "video",
            "master-finish",
            "intent",
            "--request",
            "private intent.json",
        ];
        assert_eq!(
            Cli::try_parse_from(args).unwrap().command.name(),
            CommandName::VideoMasterFinishingIntent
        );
        for flag in ["--crop", "--trim", "--normalize", "--post", "--download"] {
            assert!(Cli::try_parse_from(args.into_iter().chain([flag])).is_err());
        }
    }
}

#[cfg(test)]
mod automatic_cli_tests{
    use super::*;
    #[test]
    fn automatic_analysis_is_explicit_and_does_not_select_a_render_or_filter(){
        let args=["aniflow","video","master-finish","automatic-analyze","--request","private.json"];
        assert!(Cli::try_parse_from(args).is_err());
        assert_eq!(Cli::try_parse_from(args.into_iter().chain(["--output-directory","private look"])).unwrap()
            .command.name(),CommandName::VideoMasterFinishingAutomaticAnalyze);
        assert!(Cli::try_parse_from(["aniflow","video","master-finish","automatic-plan","--request","r","--filter","arbitrary"]).is_err());
        assert!(Cli::try_parse_from(["aniflow","video","master-finish","automatic-status","--pin","p"]).is_ok());
    }
}

#[cfg(test)]
mod ocio_cli_tests{
    use super::*;
    #[test]
    fn ocio_baking_requires_an_explicit_request_and_fresh_output(){
        let args=["aniflow","video","master-finish","ocio-bake","--request","selected.json"];
        assert!(Cli::try_parse_from(args).is_err());
        assert_eq!(Cli::try_parse_from(args.into_iter().chain(["--output-directory","private ocio"])).unwrap()
            .command.name(),CommandName::VideoMasterFinishingOcioBake);
        assert!(Cli::try_parse_from(["aniflow","video","master-finish","ocio-plan","--request","r","--lut","arbitrary"]).is_err());
        assert_eq!(Cli::try_parse_from(["aniflow","video","master-finish","ocio-status","--pin","p"]).unwrap()
            .command.name(),CommandName::VideoMasterFinishingOcioStatus);
    }
}
