//! Console-only declared-input arithmetic; no media, provider or state effects.
use super::*;
use aniflow::upscayl_recovery::storage_preflight::{self, Request};

#[derive(Debug, Args)]
pub(super) struct StorageEstimateArguments {
    /// Bounded regular JSON request. No source video, model or PNG index is needed.
    #[arg(long)]
    request: PathBuf,
}

pub(super) fn dispatch(
    arguments: StorageEstimateArguments,
    presentation: Presentation,
) -> CommandResult<()> {
    let request = Request::load(&arguments.request)?;
    let report = storage_preflight::estimate(&request)?;
    print_result(CommandName::VideoUpscaleStorageEstimate, presentation, &report, || {
        println!("Declared storage allowance only; no media or free space inspected.");
        println!(
            "Native {}x{}; requested {}x{}; {} declared frames",
            report.geometry.native_width, report.geometry.native_height,
            report.geometry.requested_width, report.geometry.requested_height,
            report.geometry.frame_count
        );
        for filesystem in &report.filesystems {
            println!(
                "{}: fresh additional allowance {} bytes + reserve {} bytes; fits declared free: {:?}",
                filesystem.id, filesystem.fresh_additional_allowance_bytes,
                filesystem.reserve_bytes, filesystem.planning_fits_declared_free_before_credit
            );
        }
        println!("Reuse claims affect only an unverified scenario. Processing and output reuse are not authorized.");
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declaration_request_is_the_only_local_input_and_execution_flags_refuse() {
        assert!(Cli::try_parse_from([
            "aniflow", "video", "upscale-storage-estimate", "--request", "declaration.json",
        ]).is_ok());
        for flag in ["--output-directory", "--run-directory", "--source-video",
                     "--configuration", "--model", "--download", "--resume", "--apply"] {
            assert!(Cli::try_parse_from([
                "aniflow", "video", "upscale-storage-estimate",
                "--request", "declaration.json", flag, "unused",
            ]).is_err());
        }
    }
}
