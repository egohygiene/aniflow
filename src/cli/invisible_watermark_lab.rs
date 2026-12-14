//! Thin explicit experimental-frame delivery; no default production watermark.
use super::*;
use aniflow::invisible_watermark_lab as lab;
#[derive(Debug,Subcommand)]
pub(super) enum Commands{
    Plan{#[arg(long)] request:PathBuf},
    Run{#[arg(long)] request:PathBuf,#[arg(long)] output_directory:PathBuf},
    Status{#[arg(long)] pin:PathBuf},
}
impl Commands{
    pub(super) fn name(&self)->CommandName{match self{
        Self::Plan{..}=>CommandName::DeliveryInvisibleWatermarkLabPlan,
        Self::Run{..}=>CommandName::DeliveryInvisibleWatermarkLabRun,
        Self::Status{..}=>CommandName::DeliveryInvisibleWatermarkLabStatus,
    }}
}
pub(super) fn dispatch(command:Commands,presentation:Presentation)->CommandResult<()>{
    let name=command.name();let token=cli_cancellation_token()?;
    match command{
        Commands::Plan{request}=>{
            let r=lab::Request::from_json_slice(&lab::read_request_bytes(&request)?)?;
            let value=lab::plan(&r,&token)?;
            print_result(name,presentation,&value,||println!("Private experimental frame plan: {}; no video/identity/production approval",value.plan_sha256))
        }
        Commands::Run{request,output_directory}=>{
            let r=lab::Request::from_json_slice(&lab::read_request_bytes(&request)?)?;
            let value=lab::run(&r,&absolute_delivery_path(output_directory)?,&token)?;
            print_result(name,presentation,&value,||println!("Private experimental frame lab retained: {}; production remains unqualified",value.directory.display()))
        }
        Commands::Status{pin}=>{
            let r=lab::Pin::from_json_slice(&lab::read_request_bytes(&pin)?)?;
            let value=lab::inspect(&r,&token)?;
            print_result(name,presentation,&value,||println!("Retained frame evidence only; no fresh detector or video/identity/quality approval"))
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn lab_is_explicit_and_never_accepts_inline_payload_or_production_switch(){
        let args=["aniflow","delivery","watermark-lab","run","--request","private.json"];
        assert!(Cli::try_parse_from(args).is_err());
        assert_eq!(Cli::try_parse_from(args.into_iter().chain(["--output-directory","private lab"])).unwrap()
            .command.name(),CommandName::DeliveryInvisibleWatermarkLabRun);
        assert!(Cli::try_parse_from(["aniflow","delivery","watermark-lab","plan","--request","r","--payload","secret"]).is_err());
        assert!(Cli::try_parse_from(["aniflow","delivery","watermark-lab","status","--pin","p","--approve-production"]).is_err());
    }
}
