//! Thin explicit signing and independent verification; credential setup remains separate.
use super::*;
use aniflow::release_evidence::creator_signature::{self as signature,PrepareRequest,Request};
#[derive(Debug,Subcommand)]
pub(super) enum SignatureCommands{
    /// Separately generate/import encrypted credentials in a new private directory; self-declared certificate only.
    SetupCredentials{#[arg(long)] request:PathBuf,#[arg(long)] output_directory:PathBuf},
    /// Sign with an explicit encrypted PKCS8 key and owner-only pinned passphrase file.
    SignEncrypted{#[arg(long)] request:PathBuf},
    /// Sign with one explicitly selected existing private PKCS8 key; never discover or create credentials.
    Sign{#[arg(long)] request:PathBuf},
    /// Write exact canonical public statement bytes from explicitly public retained subjects.
    Prepare{#[arg(long)] request:PathBuf,#[arg(long)] statement:PathBuf},
    /// Bind actual current public input bytes into an existing Pipeline v3 plan; no OpenSSL execution.
    Plan{#[arg(long)] request:PathBuf},
    /// Independently execute pinned OpenSSL verification now; no prior receipt grants success.
    Verify{#[arg(long)] request:PathBuf},
    /// Execute the fixed public verifier in a fresh resumable native v3 run.
    Run{#[arg(long)] request:PathBuf,#[arg(long)] output_directory:PathBuf},
    Resume{#[arg(long)] request:PathBuf,#[arg(long)] run_directory:PathBuf},
    /// Rehash published outputs AND reexecute OpenSSL for a completed native run.
    Status{#[arg(long)] run_directory:PathBuf},
}
impl SignatureCommands{
    pub(super) fn name(&self)->CommandName{
        match self{Self::SetupCredentials{..}=>CommandName::DeliveryCreatorCredentialSetup,
            Self::SignEncrypted{..}=>CommandName::DeliveryCreatorSignatureSignEncrypted,
            Self::Sign{..}=>CommandName::DeliveryCreatorSignatureSign,
            Self::Prepare{..}=>CommandName::DeliveryCreatorSignaturePrepare,
            Self::Plan{..}=>CommandName::DeliveryCreatorSignaturePlan,Self::Verify{..}=>CommandName::DeliveryCreatorSignatureVerify,
            Self::Run{..}=>CommandName::DeliveryCreatorSignatureRun,Self::Resume{..}=>CommandName::DeliveryCreatorSignatureResume,
            Self::Status{..}=>CommandName::DeliveryCreatorSignatureStatus}
    }
}
fn read(path:&Path)->Result<Request>{
    Request::from_json_slice(&read_bounded_configuration(path,"public creator signature verification request",65_536)?)
        .map_err(Into::into)
}
pub(super) fn dispatch(command:SignatureCommands,presentation:Presentation)->CommandResult<()>{
    let name=command.name();let token=cli_cancellation_token()?;
    match command{
        SignatureCommands::SetupCredentials{request,output_directory}=>{
            let selected=signature::credentials::SetupRequest::from_json_slice(
                &read_bounded_configuration(&request,"private credential setup request",65_536)?)?;
            let value=signature::credentials::setup(&selected,&absolute_delivery_path(output_directory)?,&token)?;
            print_result(name,presentation,&value,||println!("Private encrypted credential set: {}; public identity remains self-declared and unqualified.",value.directory.display()))
        }
        SignatureCommands::SignEncrypted{request}=>{
            let selected=signature::signing::EncryptedSigningRequest::from_json_slice(
                &read_bounded_configuration(&request,"private encrypted-key signing request",65_536)?)?;
            let value=signature::signing::sign_encrypted(&selected,&token)?;
            print_result(name,presentation,&value,||println!("Detached encrypted-key signature independently verified: {}; creator identity remains self-declared.",value.signature_sha256))
        }
        SignatureCommands::Sign{request}=>{
            let value=signature::signing::SigningRequest::from_json_slice(
                &read_bounded_configuration(&request,"private existing-key signing request",65_536)?)?;
            let result=signature::signing::sign(&value,&token)?;
            print_result(name,presentation,&result,||println!("Detached signature independently verified: {}; key identity remains self-declared.",result.signature_sha256))
        }
        SignatureCommands::Prepare{request,statement}=>{
            let r=PrepareRequest::from_json_slice(&read_bounded_configuration(&request,"creator signature preparation request",65_536)?)?;
            let value=signature::write_statement(&r,&absolute_delivery_path(statement)?,&token)?;
            print_result(name,presentation,&value,||println!("Public canonical statement prepared: {} ({} bytes); external signing remains separate.",value.statement_sha256,value.statement_byte_count))
        }
        SignatureCommands::Plan{request}=>{
            let value=signature::plan(&read(&request)?,&token)?;
            print_result(name,presentation,&value,||println!("Public signature verification plan: {}",value.plan_sha256))
        }
        SignatureCommands::Verify{request}=>{
            let value=signature::verify(&read(&request)?,&token)?;
            print_result(name,presentation,&value,||println!("Exact statement signature: {}; identity is self-declared and certificate chain is not validated.",value.signature_state))
        }
        SignatureCommands::Run{request,output_directory}=>{
            let mut recovery=None;
            let value=signature::run(read(&request)?,&absolute_delivery_path(output_directory)?,&token,
                |e|observe_pipeline_v3_progress(presentation,&mut recovery,e)).map_err(|e|CommandFailure::pipeline_v3(e,recovery))?;
            print_result(name,presentation,&value,||println!("Signature verifier stages executed: {}",value.executed_stages.len()))
        }
        SignatureCommands::Resume{request,run_directory}=>{
            let root=absolute_delivery_path(run_directory)?;let mut recovery=Some(root.clone());
            let value=signature::resume(read(&request)?,&root,&token,
                |e|observe_pipeline_v3_progress(presentation,&mut recovery,e)).map_err(|e|CommandFailure::pipeline_v3(e,recovery))?;
            print_result(name,presentation,&value,||println!("Signature verifier stages executed: {}",value.executed_stages.len()))
        }
        SignatureCommands::Status{run_directory}=>{
            let value=signature::status(&absolute_delivery_path(run_directory)?,&token)?;
            print_result(name,presentation,&value,||println!("Signature run: {}; current independent verification: {}.",value.state,
                if value.current.is_some(){"complete"}else{"not complete"}))
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn public_verification_and_existing_key_signing_require_explicit_requests(){
        for (action,command) in [("plan",CommandName::DeliveryCreatorSignaturePlan),("verify",CommandName::DeliveryCreatorSignatureVerify),("sign",CommandName::DeliveryCreatorSignatureSign)]{
            assert!(Cli::try_parse_from(["aniflow","delivery","creator-signature",action]).is_err());
            assert_eq!(Cli::try_parse_from(["aniflow","delivery","creator-signature",action,"--request","proof.json"]).unwrap().command.name(),command);
        }
        for action in ["sign","generate","import-key","keychain","c2pa","trust"]{
            assert!(Cli::try_parse_from(["aniflow","delivery","creator-signature",action]).is_err());
        }
    }
}

#[cfg(test)]
mod encrypted_cli_tests{
    use super::*;
    #[test]
    fn encrypted_signing_has_an_explicit_request_and_no_inline_password_flag(){
        let args=["aniflow","delivery","creator-signature","sign-encrypted","--request","private.json"];
        assert_eq!(Cli::try_parse_from(args).unwrap().command.name(),CommandName::DeliveryCreatorSignatureSignEncrypted);
        assert!(Cli::try_parse_from(args.into_iter().chain(["--password","inline-secret"])).is_err());
    }
}

#[cfg(test)]
mod setup_cli_tests{
    use super::*;
    #[test]
    fn key_setup_needs_its_own_explicit_request_and_output_without_inline_password(){
        let args=["aniflow","delivery","creator-signature","setup-credentials","--request","private.json"];
        assert!(Cli::try_parse_from(args).is_err());
        assert_eq!(Cli::try_parse_from(args.into_iter().chain(["--output-directory","private credentials"])).unwrap()
            .command.name(),CommandName::DeliveryCreatorCredentialSetup);
        assert!(Cli::try_parse_from(args.into_iter().chain(["--password","secret"])).is_err());
    }
}
