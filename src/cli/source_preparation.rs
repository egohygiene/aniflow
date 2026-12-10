//! CLI delivery over the public preparation/document owner.
use super::*;
use aniflow::managed_experience::preparation::{self,documents};
#[derive(Debug,Subcommand)]
pub(super) enum Commands {
    Plan {#[arg(long)] request:PathBuf},
    Run {#[arg(long)] request:PathBuf,#[arg(long)] output_directory:PathBuf},
    Status {#[arg(long)] directory:PathBuf,#[arg(long)] receipt_sha256:String},
    Lifecycle {#[arg(long)] directory:PathBuf,#[arg(long)] receipt_sha256:String},
}
impl Commands {
    pub(super) fn name(&self)->CommandName {match self {
        Self::Plan{..}=>CommandName::VideoPrepareSourcePlan,
        Self::Run{..}=>CommandName::VideoPrepareSourceRun,
        Self::Status{..}=>CommandName::VideoPrepareSourceStatus,
        Self::Lifecycle{..}=>CommandName::VideoPrepareSourceLifecycle,
    }}
}
fn request(path:&Path)->Result<preparation::Request> {
    preparation::Request::from_json_slice(&read_bounded_configuration(path,"managed source preparation",262_144)?)
}
pub(super) fn dispatch(command:Commands,presentation:Presentation)->CommandResult<()> {
    let name=command.name();let token=cli_cancellation_token()?;
    match command {
        Commands::Plan{request:path}=>{
            let value=preparation::plan(&request(&path)?,&aniflow::toolchain::managed::bundled_catalog()?,&token)?;
            print_result(name,presentation,&value,||println!("Managed dependencies ready: {}; source identity only; no media probe",value.dependencies.ready))
        }
        Commands::Run{request:path,output_directory}=>{
            let output=absolute_delivery_path(output_directory)?;
            let control=managed::managed_control(&token,presentation);
            let value=documents::prepare_to(&request(&path)?,&aniflow::toolchain::managed::bundled_catalog()?,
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
