# Fixed-overlay prototype documentation review

Owner: [#304](https://github.com/egohygiene/aniflow/issues/304). December10,2026.
This is a public sanitized source-review checkpoint, not a completed private-code
audit. Owner-held originals remain in their private archive unchanged.

The archived README and archive receipt were read. Folder/file metadata and a
bounded revision lookup were inspected. The connector exposed the Python/TOML
files as download-only references; its text/revision reader did not support
their MIME type. The selected executor failed startup. **Python source,
dependency lock and license provenance were not fully inspected.** No private
source, media, calibration image, directory, account, file ID or download URL
is reproduced here. A source-access clarification is pending.

| Review question | Documentation observation / current source comparison | Disposition |
| --- | --- | --- |
| What is potentially reusable? | Fixed calibrated white-overlay matching and deterministic blend inversion are the distinctive proposed operation. | Reference material for an optional future frame processor |
| Does Aniflow lack a generic execution engine? | Existing `pipeline.rs`/`processor_runtime.rs` already adapt explicit frame and whole-video processors to provider manifests, locks, bounded direct argv and candidate validation. | Reuse these owners if a later justified adapter is selected; do not import another engine |
| Does the standalone wrapper preserve current contracts? | Documented CFR RGB8 re-encode and limited stream retention do not meet arbitrary-input exact timing/audio/precision guarantees. | Do not register it as a production video profile |
| Does calibration imply reliable recovery? | Fixed placement/scale/white-alpha assumptions exclude opaque, fading/moving and uncertain/compressed/color-shifted cases. | No perfect-restoration or broad repair claim |
| Is native quality demonstrated now? | Archive notes describe historical trial/synthetic checks. No current tool/media/model execution or human-visible comparison occurred. | Remains unqualified |
| Can code be copied or a dependency selected? | Complete private source, lock and rights audit is still missing. | No source/calibration adaptation or redistribution |

**Recommendation: retain as reference-only at this checkpoint.** No missing
generic runtime justifies adding a second wrapper. This is an engineering
recommendation, not a maintainer-approved product no-go or a completed source/
license review. The original #304 acceptance remains open until the requested
private inspection is completed. No implementation subtask is created under
#300 because no adaptation has been justified.

If that review later supports an adapter, first scope a short synthetic
bypass/control/candidate trial through existing frame ownership, with pinned
tool/settings/calibration, exact stream/clock/audio admission, bounds,
cancellation and a genuine usefulness review. Keep original and candidate
lineage private. This checkpoint performs none of those operations.
