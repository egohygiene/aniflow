//! Thin explicit experimental-frame delivery; no default production watermark.
use super::*;
use aniflow::invisible_watermark_lab as lab;
#[derive(Debug,Subcommand)]
pub(super) enum Commands{
    /// Explicit complete short-clip experiment; keeps a separate clean source.
    Clip{#[command(subcommand)] command:ClipCommands},
    Plan{#[arg(long)] request:PathBuf},
    Run{#[arg(long)] request:PathBuf,#[arg(long)] output_directory:PathBuf},
    Status{#[arg(long)] pin:PathBuf},
}
impl Commands{
    pub(super) fn name(&self)->CommandName{match self{
        Self::Clip{command}=>command.name(),
        Self::Plan{..}=>CommandName::DeliveryInvisibleWatermarkLabPlan,
        Self::Run{..}=>CommandName::DeliveryInvisibleWatermarkLabRun,
        Self::Status{..}=>CommandName::DeliveryInvisibleWatermarkLabStatus,
    }}
}
pub(super) fn dispatch(command:Commands,presentation:Presentation)->CommandResult<()>{
    let name=command.name();let token=cli_cancellation_token()?;
    match command{
        Commands::Clip{command}=>return dispatch_clip(command,presentation),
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
#[derive(Debug,Subcommand)]
pub(super) enum ClipCommands{
    Plan{#[arg(long)] request:PathBuf},
    Run{#[arg(long)] request:PathBuf,#[arg(long)] output_directory:PathBuf},
    Status{#[arg(long)] pin:PathBuf},
}
impl ClipCommands{
    fn name(&self)->CommandName{match self{
        Self::Plan{..}=>CommandName::DeliveryInvisibleWatermarkClipPlan,
        Self::Run{..}=>CommandName::DeliveryInvisibleWatermarkClipRun,
        Self::Status{..}=>CommandName::DeliveryInvisibleWatermarkClipStatus,
    }}
}
fn dispatch_clip(command:ClipCommands,presentation:Presentation)->CommandResult<()>{
    let name=command.name();let token=cli_cancellation_token()?;
    match command{
        ClipCommands::Plan{request}=>{
            let r=lab::clip::Request::from_json_slice(&lab::read_request_bytes(&request)?)?;
            let v=lab::clip::plan(&r,&token)?;
            print_result(name,presentation,&v,||println!("Private short-clip plan: {}; native/quality qualification pending",v.plan_sha256))
        }
        ClipCommands::Run{request,output_directory}=>{
            let r=lab::clip::Request::from_json_slice(&lab::read_request_bytes(&request)?)?;
            let v=lab::clip::run(&r,&absolute_delivery_path(output_directory)?,&token)?;
            print_result(name,presentation,&v,||println!("Private clip candidates retained: {}; no production or publishing approval",v.directory.display()))
        }
        ClipCommands::Status{pin}=>{
            let p=lab::Pin::from_json_slice(&lab::read_request_bytes(&pin)?)?;
            let v=lab::clip::inspect(&p,&token)?;
            print_result(name,presentation,&v,||println!("Retained clip measurements for {} frames; no fresh detection or native qualification",v.frame_count))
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
