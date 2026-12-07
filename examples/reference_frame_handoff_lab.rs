//! Opt-in source-checkout experiment for #267; not a supported production CLI.
#[path = "reference_frame_handoff_lab/model.rs"]
mod model;
#[path = "reference_frame_handoff_lab/store.rs"]
mod store;
use clap::{Parser, Subcommand};
use model::LabResult;
use std::path::PathBuf;

#[derive(Parser)]
#[command(about = "Evaluate a reviewed local reference handoff without a cloud provider")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    Prepare {
        #[arg(long)] workspace: PathBuf,
        #[arg(long)] request_id: String,
        #[arg(long)] manifest: PathBuf,
        #[arg(long)] frames: PathBuf,
        #[arg(long)] review: PathBuf,
        #[arg(long)] private_request: PathBuf,
    },
    FakeSubmit {
        #[arg(long)] workspace: PathBuf,
        #[arg(long)] fixture: PathBuf,
        #[arg(long)] fixture_sha256: String,
    },
    AdmitReturned {
        #[arg(long)] workspace: PathBuf,
        #[arg(long)] configuration: PathBuf,
        #[arg(long)] aniflow_executable: PathBuf,
        #[arg(long)] run_parent: PathBuf,
        #[arg(long)] resume_run: Option<PathBuf>,
    },
    Status {
        #[arg(long)] workspace: PathBuf,
    },
}
fn now() -> LabResult<u64> {
    Ok(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs())
}
fn execute(cli: Cli) -> LabResult<model::PublicStatus> {
    match cli.command {
        Command::Prepare { workspace, request_id, manifest, frames, review, private_request } =>
            store::prepare(&workspace, &request_id, &manifest, &frames, &review, &private_request, now()?),
        Command::FakeSubmit { workspace, fixture, fixture_sha256 } =>
            store::fake_submit(&workspace, &fixture, &fixture_sha256, now()?, false),
        Command::AdmitReturned { workspace, configuration, aniflow_executable, run_parent, resume_run } =>
            store::admit(&workspace, &configuration, &aniflow_executable, &run_parent, resume_run.as_deref()),
        Command::Status { workspace } => store::status(&workspace),
    }
}
fn main() {
    match execute(Cli::parse()) {
        Ok(status) => match serde_json::to_string_pretty(&status) {
            Ok(json) => println!("{json}"),
            Err(_) => { eprintln!("lab status serialization failed"); std::process::exit(1); }
        },
        Err(_) => {
            // Owner/native failures can contain private paths or producer details.
            eprintln!("reference handoff lab refused; inspect private inputs and retained workspace locally; no remote action was performed");
            std::process::exit(1);
        }
    }
}
#[cfg(test)]
#[path = "reference_frame_handoff_lab/tests.rs"]
mod tests;
