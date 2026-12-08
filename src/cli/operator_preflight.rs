//! Explicit read-only source/storage observations; legacy plan/runtime paths are unchanged.
use super::*;
use aniflow::upscayl_recovery::operator_preflight::{self, Request};

#[derive(Debug, Args)]
pub(super) struct StoragePreflightArguments {
    /// Bounded JSON with explicit source/tool, paths, scales and finite policies.
    #[arg(long)]
    request: PathBuf,
}
pub(super) fn dispatch(
    arguments: StoragePreflightArguments,
    presentation: Presentation,
) -> CommandResult<()> {
    let request = Request::load(&arguments.request)?;
    let token = cli_cancellation_token()?;
    let report = operator_preflight::observe(&request, &token)?;
    print_result(CommandName::VideoUpscaleStoragePreflight, presentation, &report, || {
        let status = match report.observation_status {
            operator_preflight::ObservationStatus::Observed => "observed",
            operator_preflight::ObservationStatus::Partial => "partial",
            operator_preflight::ObservationStatus::Unavailable => "unavailable",
        };
        println!("Storage preflight: {status}");
        if let Some(source) = &report.source_observation {
            println!("Source {}x{}, {} frames, clock {}/{}",
                source.width, source.height, source.frame_count,
                source.frame_rate_numerator, source.frame_rate_denominator);
        }
        if let Some(estimate) = &report.declared_estimate {
            println!("Target {}x{} (model scale {}, output scale {})",
                estimate.geometry.requested_width, estimate.geometry.requested_height,
                request.native_scale, request.output_scale);
        }
        if let Some(comparison) = &report.observed_comparison {
            for filesystem in &comparison.filesystems {
                println!("{}: estimated additional {} bytes, reserve {} bytes, available {} bytes",
                    filesystem.filesystem_id, filesystem.additional_bytes,
                    filesystem.reserve_bytes, filesystem.observed_available_bytes);
                if !filesystem.planning_fits {
                    println!("{}: estimated demand exceeds current available space by {} bytes.",
                        filesystem.filesystem_id, filesystem.shortfall_bytes);
                }
            }
            for role in &comparison.unavailable_roles {
                println!("{role}: available space could not be read.");
            }
        }
        for diagnostic in &report.diagnostics {
            println!("{}", diagnostic.message);
        }
        println!("Available space can change. Processing has not started.");
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_preflight_is_separate_from_legacy_plan_and_rejects_write_options() {
        assert!(Cli::try_parse_from([
            "aniflow", "video", "upscale-storage-preflight", "--request", "request.json",
        ]).is_ok());
        for flag in [
            "--output-directory", "--run-directory", "--resume", "--apply",
            "--download", "--source-video", "--model", "--configuration", "--plan",
        ] {
            assert!(Cli::try_parse_from([
                "aniflow", "video", "upscale-storage-preflight", "--request", "request.json", flag,
            ]).is_err());
        }
    }
}
