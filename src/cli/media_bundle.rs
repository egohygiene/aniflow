//! Explicit local bundle adapter; no upload, encode or measurement.
use super::*;
use aniflow::media_bundle::{self,Request,IntegrityState};
#[derive(Debug,Subcommand)]
pub(super) enum BundleCommands {
    Plan {#[arg(long)] request:PathBuf},
    Create {#[arg(long)] request:PathBuf,#[arg(long)] bundle_directory:PathBuf},
    Status {#[arg(long)] bundle_directory:PathBuf},
}
impl BundleCommands {
    pub(super) fn name(&self)->CommandName {
        match self {Self::Plan{..}=>CommandName::VideoBundlePlan,
            Self::Create{..}=>CommandName::VideoBundleCreate,Self::Status{..}=>CommandName::VideoBundleStatus}
    }
}
pub(super) fn dispatch(command:BundleCommands,presentation:Presentation)->CommandResult<()> {
    let name=command.name();let token=cli_cancellation_token()?;
    match command {
        BundleCommands::Plan{request}=>{
            let value=media_bundle::plan(&Request::load(&request)?,&token)?;
            print_result(name,presentation,&value,||{
                println!("Selected accepted members: {}; bounded staging allowance: {} bytes",value.members.len(),value.projected_package_bytes);
                println!("Current native acceptance and any selected complete-file audio observations are separate from pending destination goals and creative approval.");
            })
        }
        BundleCommands::Create{request,bundle_directory}=>{
            let value=media_bundle::create(&Request::load(&request)?,&absolute_delivery_path(bundle_directory)?,&token)?;
            print_result(name,presentation,&value,||{
                println!("Local bundle integrity complete: {} members; identity {}",value.plan.members.len(),value.bundle_id);
                println!("Publication readiness remains pending. Use the public folder as the selected media inventory; private inputs remain separate.");
            })
        }
        BundleCommands::Status{bundle_directory}=>{
            let value=media_bundle::status(&absolute_delivery_path(bundle_directory)?,&token)?;
            print_result(name,presentation,&value,||{
                println!("Bundle integrity: {}",if value.integrity==IntegrityState::Complete{"complete"}else{"incomplete"});
                println!("Present media members: {}; publication is not authorized.",value.present_variant_ids.len());
            })
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundle_requires_explicit_selected_request_and_new_root() {
        assert!(Cli::try_parse_from(["aniflow","video","bundle","plan","--request","bundle.json"]).is_ok());
        assert!(Cli::try_parse_from(["aniflow","video","bundle","create","--request","bundle.json","--bundle-directory","new-root"]).is_ok());
        assert!(Cli::try_parse_from(["aniflow","video","bundle","status","--bundle-directory","root"]).is_ok());
        assert!(Cli::try_parse_from(["aniflow","video","bundle","create","--request","bundle.json"]).is_err());
        for flag in ["--upload","--download","--overwrite","--accept","--publish-ready","--skip-qc"] {
            assert!(Cli::try_parse_from(["aniflow","video","bundle","create","--request","bundle.json","--bundle-directory","new",flag]).is_err());
        }
    }
}
