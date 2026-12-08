//! Managed source flags feed the existing read-only operator owner.
use super::*;
use aniflow::managed_experience::preflight::{self, Request, ScanOptions};
use aniflow::managed_experience::ManagedMusicVideoConfiguration;
use aniflow::upscayl_recovery::operator_preflight::ObservationStatus;

pub(super) fn dispatch(
    source_video: PathBuf,
    output_directory: Option<PathBuf>,
    configuration: ManagedMusicVideoConfiguration,
    scan: ScanOptions,
    token: &aniflow::CancellationToken,
    presentation: Presentation,
) -> CommandResult<()> {
    let parent = output_directory.ok_or_else(|| Error::new(
        ErrorCategory::Configuration,
        "managed storage preflight requires the prospective --output-directory",
    ))?;
    let catalog = aniflow::toolchain::managed::bundled_catalog()?;
    let report = preflight::observe(&Request {
        source_video, output_directory: parent, configuration, scan,
    }, &catalog, token)?;
    print_result(CommandName::VideoMusicVideo, presentation, &report, || {
        let status = match report.operator.observation_status {
            ObservationStatus::Observed => "observed",
            ObservationStatus::Partial => "partial",
            ObservationStatus::Unavailable => "unavailable",
        };
        println!("Managed source storage preflight: {status}");
        println!(
            "Selected model {}: declared native {}x, requested output {}x, {} frames/checkpoint",
            report.selected.model, report.selected.declared_native_scale,
            report.selected.requested_output_scale, report.selected.frames_per_checkpoint
        );
        if let Some(source) = &report.operator.source_observation {
            println!("Source {}x{}, {} frames, clock {}/{}",
                source.width, source.height, source.frame_count,
                source.frame_rate_numerator, source.frame_rate_denominator);
        }
        if let Some(estimate) = &report.operator.declared_estimate {
            println!("Requested target {}x{}",
                estimate.geometry.requested_width, estimate.geometry.requested_height);
        }
        if let Some(comparison) = &report.operator.observed_comparison {
            for filesystem in &comparison.filesystems {
                println!(
                    "{}: additional planning allowance {} bytes + reserve {} bytes; available {} bytes",
                    filesystem.filesystem_id, filesystem.additional_bytes,
                    filesystem.reserve_bytes, filesystem.observed_available_bytes
                );
                if !filesystem.planning_fits {
                    println!("{}: current shortfall {} bytes", filesystem.filesystem_id, filesystem.shortfall_bytes);
                }
            }
        }
        if let Some(acquisition) = &report.selected.acquisition {
            println!(
                "Separate cache acquisition plan: {:?}, network {} bytes, installed {} bytes; cache free space is not compared here.",
                acquisition.state, acquisition.planned_network_bytes, acquisition.planned_installed_bytes
            );
        }
        for diagnostic in &report.operator.diagnostics {
            println!("{}", diagnostic.message);
        }
        println!("Allowances are declared; no model acquisition or media processing started.");
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn managed_preflight_needs_a_parent_and_excludes_execution_or_indexed_modes() {
        let normal = [
            "aniflow", "video", "music-video", "--source-video", "source.mp4",
            "--output-directory", "prospective-work",
        ];
        assert!(Cli::try_parse_from(normal).is_ok());
        assert!(Cli::try_parse_from(normal.into_iter().chain(["--storage-preflight"])).is_ok());
        assert!(Cli::try_parse_from([
            "aniflow", "video", "music-video", "--source-video", "source.mp4",
            "--storage-preflight",
        ]).is_err());
        let plan = ["aniflow", "video", "music-video", "--source-video", "source.mp4", "--plan"];
        assert!(Cli::try_parse_from(plan).is_ok());
        assert!(Cli::try_parse_from(plan.into_iter().chain(["--storage-preflight", "--output-directory", "work"])).is_err());
        let resume = ["aniflow", "video", "music-video", "--source-video", "source.mp4", "--resume-run-directory", "run"];
        assert!(Cli::try_parse_from(resume).is_ok());
        assert!(Cli::try_parse_from(resume.into_iter().chain(["--storage-preflight"])).is_err());
        let indexed = normal.into_iter().chain([
            "--frames-directory", "frames", "--frame-index", "index.json",
            "--configuration", "recipe.json",
        ]).collect::<Vec<_>>();
        assert!(Cli::try_parse_from(indexed.clone()).is_ok());
        assert!(Cli::try_parse_from(indexed.iter().copied().chain(["--storage-preflight"])).is_err());
        assert!(Cli::try_parse_from(indexed.into_iter().chain([
            "--prior-upscale-run-directory", "upscale", "--storage-preflight",
        ])).is_err());
    }

    #[test]
    fn source_scan_limits_require_the_explicit_preflight_mode() {
        for flag in ["--preflight-timeout-milliseconds", "--preflight-capture-bytes"] {
            assert!(Cli::try_parse_from([
                "aniflow", "video", "music-video", "--source-video", "source.mp4",
                "--output-directory", "work", flag, "120000",
            ]).is_err());
            assert!(Cli::try_parse_from([
                "aniflow", "video", "music-video", "--source-video", "source.mp4",
                "--output-directory", "work", "--storage-preflight", flag, "120000",
            ]).is_ok());
        }
        assert!(Cli::try_parse_from([
            "aniflow", "video", "music-video", "--source-video", "source.mp4", "--plan",
        ]).is_ok());
    }
}
