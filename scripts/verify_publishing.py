"""Run named synthetic Rust checks and fresh Aniflow source and QC observations."""

import argparse
from collections import Counter
import json
import os
from pathlib import Path
import re
import sys
import time

from corpus.process import execute, require_passed
from corpus.storage import regular_bytes, safe_new_directory

ROOT = Path(__file__).resolve().parents[1]
CHECKS = (
    # tests/upscale_target.rs
    "portrait_and_landscape_uhd_select_exact_integer_output_without_changing_model_native_scale",
    "exact_and_above_target_preserve_current_input_without_neural_files_or_downscaling",
    # tests/upscayl_recovery.rs
    "native_four_to_requested_two_uses_exact_argv_and_observes_scaled_output",
    "zero_exit_missing_corrupt_wrong_geometry_and_extra_outputs_are_not_accepted",
    "tool_model_and_source_mutations_fail_before_processor_launch",
    "cancellation_after_good_frames_resumes_pending_frames_without_reprocessing",
    # tests/upscayl_chunks.rs
    "batches_launch_once_per_chunk_and_preserve_complete_mapping_and_sources",
    "cancellation_between_chunks_resumes_only_pending_chunks_with_weighted_progress",
    "a_partial_failed_chunk_is_retried_whole_while_accepted_chunks_are_reused",
    "zero_exit_missing_extra_corrupt_or_wrong_size_batch_members_never_complete",
    # src/cpu_upscale/tests.rs
    "selected_model_alone_fixes_scale_and_model_changes_invalidate_configuration",
    "wrong_partition_duplicate_name_unknown_runtime_and_gpu_switch_are_refused",
    # src/music_video_recipe/finishing/variants/tests.rs
    "explicit_subset_never_expands_all_configured_finishes_into_a_cartesian_product",
    "duplicate_ids_and_portable_case_or_ancestor_output_collisions_are_refused",
    "watermark_changes_invalidate_only_the_selected_branded_media_identities",
    "share_owner_or_budget_changes_leave_full_quality_siblings_reusable",
    "caption_font_or_style_bindings_affect_only_captioned_descendants",
    "changed_original_master_or_producer_acceptance_invalidates_every_descendant",
    # src/music_video_recipe/finishing/coordinator/tests.rs
    "marked_share_uses_same_original_master_and_exact_text_without_branded_intermediate",
    "text_or_share_edits_leave_unaffected_native_requests_identical",
    "captioned_child_uses_the_same_clean_master_and_exact_supplied_preview_declaration",
    "caption_edits_change_only_caption_native_intent_and_never_rewrite_unrelated_siblings",
    # src/creator_watermark/text/tests.rs
    "larger_default_preserves_reference_opacity_and_width_based_vertical_margin",
    "missing_glyph_and_unsupported_non_bmp_cmap_are_refused",
    "materialized_assets_are_exact_new_only_and_rechecked_for_both_share_passes",
    # src/destination/video/share/tests.rs
    "decimal_megabytes_are_exact_exclusive_decimal_bytes",
    "retry_feedback_is_monotonic_finite_and_never_crosses_quality_floor",
    "no_recursive_lossy_or_subtitle_master_admission",
    # src/destination/video/share/captioned/tests.rs
    "explicit_plain_and_combined_share_profiles_keep_one_master_and_fixed_program",
    "cap_review_master_tools_and_duplicate_branding_cannot_be_changed_implicitly",
    "materialized_caption_assets_are_exact_new_only_and_tamper_refuses",
    "cancellation_and_loose_declared_review_never_mint_current_caption_share_acceptance",
)


def checked_names(stdout):
    passed = re.findall(r"^test (?:\w+::)*(\w+) \.\.\. ok$", stdout, re.MULTILINE)
    if Counter(passed) != Counter(CHECKS):
        raise ValueError("Rust result lacks a unique pass for every selected test, inspect contracts.stdout")
    return len(passed)


def checked_reports(pilot, qc):
    if (pilot.get("state") != "passed" or qc.get("state") != "passed"
            or pilot.get("source_preserved") is not True
            or pilot.get("manual_cues_preserved") != 2
            or pilot.get("unreviewed_export_refused") is not True
            or pilot.get("completed_resume_preserved") is not True
            or qc.get("original_inventory_preserved") is not True
            or qc.get("qc_readback_preserved") is not True
            or qc.get("wrong_receipt_pin_refused") is not True):
        raise ValueError("incomplete synthetic media or QC observation")
    return {"source_preserved": True, "manual_cues": 2, "review_required": True,
            "delivery": pilot["outputs"]["h264_delivery"], "measurement": qc["measurement"],
            "qc_receipt_sha256": qc["qc_receipt_sha256"]}


def verify(args):
    if os.name != "posix":
        raise ValueError("this local verification needs a Unix host")
    output = safe_new_directory(args.output, ROOT)
    output.mkdir(mode=0o700)
    report = {"schema": "aniflow.publishing-check/v1", "state": "failed", "steps": [],
              "release_qualified": False, "neural_runtime_exercised": False,
              "burned_variants_exercised": False, "share_encode_exercised": False}
    logs = output / "logs"

    def run(name, argv, limit):
        step = execute(argv, cwd=ROOT, logs=logs, name=name, deadline=time.monotonic() + limit)
        report["steps"].append(step)
        require_passed(step)

    try:
        run("contracts", ["cargo", "test", "--locked", "--offline", "--lib",
                         "--test", "upscale_target", "--test", "upscayl_recovery",
                         "--test", "upscayl_chunks", "--", "--color", "never", "--test-threads", "1",
                         "--format", "pretty", *CHECKS], 1800)
        report["synthetic_contract_passes"] = checked_names(
            regular_bytes(logs / "contracts.stdout", 4 * 1024**2).decode())
        target = output / "build"
        run("build", ["cargo", "build", "--locked", "--offline", "--release",
                      "--bin", "aniflow", "--target-dir", target], 1800)
        binary = target / "release" / "aniflow"
        baseline, qc = output / "source", output / "qc"
        run("source", [sys.executable, "-B", ROOT / "scripts/publishing-pilot.py",
                       "--aniflow", binary, "--ffmpeg", args.ffmpeg.resolve(strict=True),
                       "--ffprobe", args.ffprobe.resolve(strict=True), "--output", baseline], 240)
        run("qc", [sys.executable, "-B", ROOT / "scripts/publishing-qc-pilot.py",
                   "--aniflow", binary, "--pilot-root", baseline, "--output", qc], 240)
        report["real_media"] = checked_reports(
            json.loads(regular_bytes(baseline / "pilot-report.json", 65536)),
            json.loads(regular_bytes(qc / "qc-pilot-report.json", 131072)))
        report["state"] = "passed"
    except (ValueError, OSError, KeyError, TypeError) as exc:
        report["failure"] = str(exc)[:1500]
    finally:
        with (output / "verification.json").open("x", encoding="utf-8") as stream:
            json.dump(report, stream, indent=2, allow_nan=False)
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("output", "ffmpeg", "ffprobe"):
        parser.add_argument("--" + flag, type=Path, required=True)
    args = parser.parse_args()
    try:
        result = verify(args)
    except (OSError, ValueError) as exc:
        print(str(exc), file=sys.stderr)
        return 2
    print(json.dumps({"state": result["state"], "report": str(args.output / "verification.json"),
                      "release_qualified": False}))
    return 0 if result["state"] == "passed" else 1


if __name__ == "__main__":
    sys.exit(main())
