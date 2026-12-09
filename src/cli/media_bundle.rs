//! Explicit local bundle adapter; no upload, encode or measurement.
use super::*;
use aniflow::media_bundle::{self,Request,IntegrityState};
#[derive(Debug,Subcommand)]
pub(super) enum BundleCommands {
    Plan {#[arg(long)] request:PathBuf},
    Create {#[arg(long)] request:PathBuf,#[arg(long)] bundle_directory:PathBuf},
    Status {#[arg(long)] bundle_directory:PathBuf},
    /// Explicit archival-master and reviewed-sidecar collection.
    Archive {#[command(subcommand)] command:ArchiveCommands},
}
impl BundleCommands {
    pub(super) fn name(&self)->CommandName {
        match self {Self::Plan{..}=>CommandName::VideoBundlePlan,
            Self::Create{..}=>CommandName::VideoBundleCreate,Self::Status{..}=>CommandName::VideoBundleStatus,Self::Archive{command}=>command.name()}
    }
}
pub(super) fn dispatch(command:BundleCommands,presentation:Presentation)->CommandResult<()> {
    let name=command.name();let token=cli_cancellation_token()?;
    match command {
        BundleCommands::Archive{command}=>dispatch_archive(command,presentation,&token),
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
#[derive(Debug,Subcommand)]
pub(super) enum ArchiveCommands {
    Plan {#[arg(long)] request:PathBuf},
    Create {#[arg(long)] request:PathBuf,#[arg(long)] bundle_directory:PathBuf},
    Status {#[arg(long)] bundle_directory:PathBuf},
}
impl ArchiveCommands {
    fn name(&self)->CommandName {
        match self {Self::Plan{..}=>CommandName::VideoBundleArchivePlan,
            Self::Create{..}=>CommandName::VideoBundleArchiveCreate,
            Self::Status{..}=>CommandName::VideoBundleArchiveStatus}
    }
}
fn dispatch_archive(command:ArchiveCommands,presentation:Presentation,token:&aniflow::CancellationToken)->CommandResult<()> {
    let name=command.name();
    match command {
        ArchiveCommands::Plan{request}=>{
            let value=media_bundle::v2::plan(&media_bundle::v2::Request::load(request)?,token)?;
            print_result(name,presentation,&value,||{
                println!("Selected variants: {}; clean master: {}; reviewed SRT: {}",
                    value.variants.len(),value.archival_master.is_some(),value.reviewed_srt.is_some());
                println!("Bounded logical staging allowance: {} bytes",value.projected_package_bytes);
            })
        }
        ArchiveCommands::Create{request,bundle_directory}=>{
            let value=media_bundle::v2::create(&media_bundle::v2::Request::load(request)?,
                &absolute_delivery_path(bundle_directory)?,token)?;
            print_result(name,presentation,&value,||{
                println!("Selected archive bundle integrity complete: {}",value.bundle_id);
                println!("Share only the validated public folder; final review and publication remain pending.");
            })
        }
        ArchiveCommands::Status{bundle_directory}=>{
            let value=media_bundle::v2::status(&absolute_delivery_path(bundle_directory)?,token)?;
            print_result(name,presentation,&value,||{
                println!("Selected archive integrity: {}",if value.integrity==IntegrityState::Complete{"complete"}else{"incomplete"});
                println!("Present variants: {}; master: {}; SRT: {}",
                    value.present_variant_ids.len(),value.archival_master_present,value.reviewed_srt_present);
            })
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archive_profile_is_explicit_and_never_widens_legacy_commands() {
        for action in ["plan","create"] {
            let mut args=vec!["aniflow","video","bundle","archive",action,"--request","archive.json"];
            if action=="create" {args.extend(["--bundle-directory","new-root"]);}
            assert!(Cli::try_parse_from(args).is_ok());
        }
        assert!(Cli::try_parse_from(["aniflow","video","bundle","archive","status","--bundle-directory","root"]).is_ok());
        assert!(Cli::try_parse_from(["aniflow","video","bundle","archive","create","--request","archive.json"]).is_err());
        for flag in ["--accept","--overwrite","--publish","--sign","--download"] {
            assert!(Cli::try_parse_from(["aniflow","video","bundle","archive","create","--request","archive.json","--bundle-directory","new",flag]).is_err());
        }
    }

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
