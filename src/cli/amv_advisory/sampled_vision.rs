use super::*;
fn request(path:&Path)->Result<vision::Request>{
    vision::Request::from_json_slice(&read_bounded_configuration(path,"sampled vision request",262_144)?)
}
fn configuration(path:&Path)->Result<vision::Configuration>{
    vision::Configuration::from_json_slice(&read_bounded_configuration(path,"sampled vision configuration",32_768)?)
}
pub(super) fn dispatch(command:AdvisoryCommands,presentation:Presentation)->CommandResult<()>{
    let name=command.name();let token=cli_cancellation_token()?;
    match command {
        AdvisoryCommands::PrepareVision{request:r,configuration:c}=>{
            let r=request(&r)?;
            if !r.enabled{return print_result(name,presentation,&serde_json::json!({
                "schema":"aniflow.amv-vision-preparation/v1","enabled":false,"packet":null,
                "review_context_sha256":null,"review_subject_sha256":null,"review_ready":false,
                "review_authority":"disabled; no media, deployment or model operation"}),||println!("Sampled vision disabled"));}
            let value=vision::prepare(&r,&configuration(&c)?,&token)?;
            print_result(name,presentation,&value,||println!("Sampled packet ready: {}; sharing review required: {}",value.enabled,!value.review_ready))
        }
        AdvisoryCommands::NotesVision{request:r,configuration:c,packet:p,candidate:n}=>{
            let r=request(&r)?;let c=configuration(&c)?;
            let p=vision::Packet::from_json_slice(&read_bounded_configuration(&p,"selected vision packet",131_072)?)?;
            let n=vision::Candidate::from_json_slice(&read_bounded_configuration(&n,"supplied sampled vision notes",65_536)?)?;
            let value=vision::validate_candidate(&r,&c,&p,&n,&token)?;
            print_result(name,presentation,&value,||println!("Sampled advisory {}; interpretation and approval remain unverified",value.advisory_sha256))
        }
        AdvisoryCommands::RunVisionLocal{request:r,configuration:c,host:h,output_directory}=>{
            let r=request(&r)?;
            if !r.enabled{return print_result(name,presentation,&serde_json::json!({
                "schema":"aniflow.amv-vision-preparation/v1","enabled":false,"packet":null,
                "review_context_sha256":null,"review_subject_sha256":null,"review_ready":false,
                "review_authority":"disabled; no media, deployment or model operation"}),||println!("Sampled vision disabled"));}
            let c=configuration(&c)?;
            let host=if c.deployment.enabled {
                serde_json::from_slice::<aniflow::HostResources>(&read_bounded_configuration(&h,"sampled vision host observations",4096)?)
                    .map_err(|_|aniflow::Error::new(aniflow::ErrorCategory::Configuration,"closed explicit sampled vision host observations required"))?
            }else{aniflow::HostResources{cpu_threads:1,memory_mib:0,storage_mib:0,gpu_available:false,network_available:false}};
            let value=vision::run(&r,&c,&output_directory,host,&token)?;
            print_result(name,presentation,&value,||println!("Sampled local advice: {:?}; no complete-movie or human approval",value.telemetry.state))
        }
        _=>Err(aniflow::Error::new(aniflow::ErrorCategory::Internal,"unexpected sampled vision command").into()),
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn sampled_commands_require_deployment_and_explicit_host_without_auto_review(){
        assert!(Cli::try_parse_from(["aniflow","video","advisory","prepare-vision","--request","r","--configuration","c"]).is_ok());
        assert!(Cli::try_parse_from(["aniflow","video","advisory","run-vision-local","--request","r","--configuration","c","--host","h","--output-directory","/new"]).is_ok());
        assert!(Cli::try_parse_from(["aniflow","video","advisory","run-vision-local","--request","r","--configuration","c","--output-directory","/new"]).is_err());
        assert!(Cli::try_parse_from(["aniflow","video","advisory","prepare-vision","--request","r","--configuration","c","--auto-approve"]).is_err());
    }
}
