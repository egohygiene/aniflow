//! Thin adapter for the finite finishing coordinator.
use super::*;
use aniflow::music_video_recipe::finishing::coordinator::{self, Request};
#[derive(Debug, Subcommand)]
pub(super) enum VariantsCommands {
    /// Resolve an existing accepted export to its retained clean master; no media.
    FromExportPlan { #[arg(long)] request:PathBuf },
    /// Save an ordinary finishing request in a fresh private packet; no media.
    FromExportPrepare { #[arg(long)] request:PathBuf, #[arg(long)] output_directory:PathBuf },
    Plan { #[arg(long)] request: PathBuf },
    Run { #[arg(long)] request: PathBuf, #[arg(long)] run_directory: PathBuf },
    Resume { #[arg(long)] request: PathBuf, #[arg(long)] run_directory: PathBuf },
    Status { #[arg(long)] run_directory: PathBuf },
}
impl VariantsCommands {
    pub(super) fn name(&self) -> CommandName {
        match self {
            Self::FromExportPlan{..}=>CommandName::VideoVariantsFromExportPlan,
            Self::FromExportPrepare{..}=>CommandName::VideoVariantsFromExportPrepare,
            Self::Plan{..}=>CommandName::VideoVariantsPlan,
            Self::Run{..}=>CommandName::VideoVariantsRun,
            Self::Resume{..}=>CommandName::VideoVariantsResume,
            Self::Status{..}=>CommandName::VideoVariantsStatus,
        }
    }
}
fn read(path: &Path) -> Result<Request> {
    Request::from_json_slice(&read_bounded_configuration(path, "finite finishing request", 262_144)?)
}
pub(super) fn dispatch(command: VariantsCommands, presentation: Presentation) -> CommandResult<()> {
    let name = command.name();
    let token = cli_cancellation_token()?;
    match command {
        VariantsCommands::FromExportPlan{request}=>{
            let selected=aniflow::music_video_recipe::finishing::from_export::Request::from_json_slice(
                &read_bounded_configuration(&request,"from-export finishing request",262_144)?)?;
            let report=aniflow::music_video_recipe::finishing::from_export::plan(&selected,&token)?;
            print_result(name,presentation,&report,||println!("Finishing from retained accepted master; no extraction or upscale requested."))
        }
        VariantsCommands::FromExportPrepare{request,output_directory}=>{
            let selected=aniflow::music_video_recipe::finishing::from_export::Request::from_json_slice(
                &read_bounded_configuration(&request,"from-export finishing request",262_144)?)?;
            let report=aniflow::music_video_recipe::finishing::from_export::prepare(&selected,&absolute_delivery_path(output_directory)?,&token)?;
            print_result(name,presentation,&report,||println!("Ordinary finishing request saved under {}",report.directory.display()))
        }
        VariantsCommands::Plan{request}=>{
            let value=coordinator::plan(&read(&request)?,&token)?;
            print_result(name,presentation,&value,||println!("Explicit native finishing selections: {}",value.payload.variants.len()))
        }
        VariantsCommands::Run{request,run_directory}=>{
            let root=absolute_delivery_path(run_directory)?;
            let mut recovery=None;
            let value=coordinator::run(read(&request)?,&root,&token,|p|observe_pipeline_v3_progress(presentation,&mut recovery,p))?;
            print_status(name,presentation,&value)
        }
        VariantsCommands::Resume{request,run_directory}=>{
            let root=absolute_delivery_path(run_directory)?;
            let mut recovery=None;
            let value=coordinator::resume(read(&request)?,&root,&token,|p|observe_pipeline_v3_progress(presentation,&mut recovery,p))?;
            print_status(name,presentation,&value)
        }
        VariantsCommands::Status{run_directory}=>{
            let value=coordinator::status(&absolute_delivery_path(run_directory)?,&token)?;
            print_status(name,presentation,&value)
        }
    }
}
fn print_status(name:CommandName,presentation:Presentation,value:&coordinator::Status)->CommandResult<()> {
    print_result(name,presentation,value,||{
        println!("Required finishing outputs ready: {}",value.required_ready);
        for variant in &value.variants {println!("  {}: {:?}",variant.id,variant.state);}
        println!("Clean archival master retained; creative review and publishing remain separate.");
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_request_and_fresh_or_retained_root_are_required() {
        for command in ["plan","run","resume","status"] {
            assert!(Cli::try_parse_from(["aniflow","video","variants",command]).is_err());
        }
        for (action,name) in [("run",CommandName::VideoVariantsRun),("resume",CommandName::VideoVariantsResume)] {
            assert_eq!(Cli::try_parse_from(["aniflow","video","variants",action,"--request","selected.json",
                "--run-directory","private variants"]).unwrap().command.name(),name);
        }
        assert_eq!(Cli::try_parse_from(["aniflow","video","variants","plan","--request","selected.json"]).unwrap().command.name(),CommandName::VideoVariantsPlan);
        assert_eq!(Cli::try_parse_from(["aniflow","video","variants","status","--run-directory","private variants"]).unwrap().command.name(),CommandName::VideoVariantsStatus);
    }
    #[test]
    fn no_implicit_cartesian_outputs_overwrite_or_approval_switch() {
        for flag in ["--all","--overwrite","--approve","--upload","--download","--image"] {
            assert!(Cli::try_parse_from(["aniflow","video","variants","plan","--request","selected.json",flag]).is_err());
        }
    }
    #[test]
    fn from_export_delivery_requires_explicit_request_and_separate_packet() {
        assert!(Cli::try_parse_from(["aniflow","video","variants","from-export-plan"]).is_err());
        assert!(Cli::try_parse_from(["aniflow","video","variants","from-export-prepare","--request","source.json"]).is_err());
        assert_eq!(Cli::try_parse_from(["aniflow","video","variants","from-export-plan","--request","source.json"]).unwrap().command.name(),
            CommandName::VideoVariantsFromExportPlan);
    }

}
