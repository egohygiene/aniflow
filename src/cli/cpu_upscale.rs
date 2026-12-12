//! Thin explicit CPU adapter; no package or model installation.
use super::*;
use aniflow::cpu_upscale::{self,Request};
#[derive(Debug,Subcommand)]
pub(super) enum Commands {
    /// Fingerprint an already prepared nonsymlink Python prefix, without imports.
    RuntimeInspect { #[arg(long)] root:PathBuf, #[arg(long)] site_packages:String },
    Plan { #[arg(long)] request:PathBuf },
    Run { #[arg(long)] request:PathBuf, #[arg(long)] output_directory:PathBuf },
    Resume { #[arg(long)] request:PathBuf, #[arg(long)] run_directory:PathBuf },
    Status { #[arg(long)] request:PathBuf, #[arg(long)] run_directory:PathBuf },
}
impl Commands {
    pub(super) fn name(&self)->CommandName {match self {
        Self::RuntimeInspect{..}=>CommandName::VideoCpuUpscaleRuntimeInspect,
        Self::Plan{..}=>CommandName::VideoCpuUpscalePlan,
        Self::Run{..}=>CommandName::VideoCpuUpscaleRun,
        Self::Resume{..}=>CommandName::VideoCpuUpscaleResume,
        Self::Status{..}=>CommandName::VideoCpuUpscaleStatus,
    }}
}
fn read(path:&Path)->Result<Request> {
    Request::from_json_slice(&read_bounded_configuration(path,"CPU upscale request",262_144)?)
}
pub(super) fn dispatch(command:Commands,presentation:Presentation)->CommandResult<()> {
    let name=command.name();let token=cli_cancellation_token()?;
    match command {
        Commands::RuntimeInspect{root,site_packages}=>{
            let v=cpu_upscale::inspect_runtime(&absolute_delivery_path(root)?,site_packages,&token)?;
            print_result(name,presentation,&v,||println!("Existing CPU prefix fingerprinted; compatibility remains unqualified."))
        }
        Commands::Plan{request}=>{
            let v=cpu_upscale::plan(&read(&request)?,&token)?;
            print_result(name,presentation,&v,||println!("Explicit CPU plan; {} fixed stages; no tools launched.",v.payload.stages.len()))
        }
        Commands::Run{request,output_directory}=>{
            let mut recovery=None;
            let v=cpu_upscale::run(read(&request)?,Some(absolute_delivery_path(output_directory)?),&token,
                |p|observe_pipeline_v3_progress(presentation,&mut recovery,p))
                .map_err(|error|CommandFailure::pipeline_v3(error,recovery))?;
            print_result(name,presentation,&v,||print_pipeline_v3_outcome(&v))
        }
        Commands::Resume{request,run_directory}=>{
            let mut recovery=None;
            let v=cpu_upscale::resume(read(&request)?,&absolute_delivery_path(run_directory)?,&token,
                |p|observe_pipeline_v3_progress(presentation,&mut recovery,p))
                .map_err(|error|CommandFailure::pipeline_v3(error,recovery))?;
            print_result(name,presentation,&v,||print_pipeline_v3_outcome(&v))
        }
        Commands::Status{request,run_directory}=>{
            let v=cpu_upscale::status(&read(&request)?,&absolute_delivery_path(run_directory)?,&token)?;
            print_result(name,presentation,&v,||println!("Current exact CPU checkpoint manifest observed."))
        }
    }
}

#[cfg(test)]mod tests {
    use super::*;
    #[test]fn no_implicit_backend_assets_or_network_switches() {
        assert!(Cli::try_parse_from(["aniflow","video","cpu-upscale","run","--request","input.json"]).is_err());
        for flag in ["--download","--gpu","--fallback","--approve","--overwrite","--half"] {
            assert!(Cli::try_parse_from(["aniflow","video","cpu-upscale","plan","--request","input.json",flag]).is_err());
        }
        assert_eq!(Cli::try_parse_from(["aniflow","video","cpu-upscale","status","--request","input.json",
            "--run-directory","private run"]).unwrap().command.name(),CommandName::VideoCpuUpscaleStatus);
    }
}
