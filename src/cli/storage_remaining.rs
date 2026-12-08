//! Explicit console adapter. No acquisition, execution or state writes.
use super::*;
use aniflow::upscayl_recovery::remaining::request::Request;
#[derive(Debug, Args)]
pub(super) struct RemainingArguments {
    /// Bounded JSON with existing run, current pinned config and declared budget.
    #[arg(long)]
    request: PathBuf,
}
pub(super) fn dispatch(arguments: RemainingArguments, presentation: Presentation) -> CommandResult<()> {
    let request=Request::load(&arguments.request)?;
    let report=request.observe(&aniflow::CancellationToken::default())?;
    print_result(CommandName::VideoUpscaleStorageRemaining,presentation,&report,|| {
        println!("Volatile read-only remaining storage estimate; execution is not authorized.");
        println!("{} owner-validated PNGs, {} actual accepted bytes, {} capped one-copy credit bytes",
            report.verified.verified_accepted_pngs,report.verified.verified_accepted_png_bytes,
            report.verified_single_copy_credit_bytes);
        for filesystem in &report.filesystems {
            println!("{}: {} additional bytes + {} reserve bytes; fits declared free: {:?}",
                filesystem.id,filesystem.remaining_additional_allowance_bytes,
                filesystem.reserve_bytes,filesystem.planning_fits_declared_free_after_verified_credit);
        }
        println!("Checkpoint counters exclude existing preparation resolver rereads; free space is declared.");
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_request_only_no_execution_or_acquisition_flags() {
        assert!(Cli::try_parse_from(["aniflow","video","upscale-storage-remaining","--request","request.json"]).is_ok());
        for flag in ["--resume","--apply","--download","--output-directory","--model"] {
            assert!(Cli::try_parse_from(["aniflow","video","upscale-storage-remaining","--request","request.json",flag,"unused"]).is_err());
        }
    }
}
