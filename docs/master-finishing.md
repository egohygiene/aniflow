# Full-duration restoration and color candidate

This selected source profile processes a complete current accepted clean master
through the existing assembly media and native v3 owners. It is authored,
uncompiled and unqualified. It is distinct from the silent, short deflicker
comparison renderer; that excerpt renderer is not used here.

The input is an original assembly/recipe-owned clean FFV1 RGB8/full-range BT709
master, square unrotated progressive frames starting at zero, at most 100,000
frames, with optional exact 48k AAC-LC mono/stereo audio. Caller locators,
accepted flags and loose reports do not admit it. The current original owner,
master bytes, source clock and parent evidence must remain available.

## Additive cut-aware temporal v3

The [explicit temporal guide](cut-aware-master-finishing.md) describes full-master
shot-isolated deflicker/adaptive denoise and selected SDR16 intermediate arithmetic.
It reuses this owner, native media validation and ordinary commands; old v1/v2
wire meanings remain. The processing section below describes legacy v1.

## Select and run

Start with the [synthetic request](contracts/examples/master-finishing-request-v1.example.json).
Replace paths/digests/tools/limits with actual current local settings and select
the actual accepted clean artifact ID. The example is not a native qualification
or a reusable media acceptance token.

```sh
aniflow --output json video master-finish intent --request /private/master-finishing.json
aniflow --output json video master-finish plan --request /private/master-finishing.json
aniflow --output json video master-finish run --request /private/master-finishing.json --output-directory /private/candidates
aniflow --output json video master-finish status --run-directory /private/candidates/ACTUAL_RETURNED_RUN
aniflow video master-finish resume --request /private/master-finishing.json --run-directory /private/candidates/ACTUAL_RETURNED_RUN
```

These instructions are for the later qualification session; none ran here.
The output directory is a canonical existing parent for a fresh isolated native
run. Use the actual run directory returned by run/progress, never the placeholder.
Plan/intent are read-only. The native filter inventory is not probed by intent;
the selected run refuses a build missing any required filter.

## Legacy v1 processing and precision

The profile requires `processing_precision: bt709_sdr_yuv444p8_to_bgr0`.
Processing order is fixed and bound into request, profile/filter hashes and report:

1. Explicit BT709 RGB8/full to 8-bit YUV444/limited conversion.
2. Selected existing bounded NLMeans denoise, then fixed-sampling deband,
   then bounded positive luma sharpen.
3. Selected numeric brightness, contrast, saturation and gamma.
4. Explicit BT709 YUV444/limited to RGB8/full bgr0 conversion and square pixels.
5. FFV1 level 3/slice CRC encoding in the existing exact-clock MP4 profile,
   with the original selected AAC packets/configuration/timing copied.

Select at least one actual effect. A color-only all-neutral record is refused;
a neutral color record may accompany active spatial processing. Numeric color
bounds are brightness -0.100..0.100, contrast 0.500..1.500,
saturation 0.000..2.000 and gamma 0.500..2.000. Integer thousandths avoid arbitrary
filter strings. Unknown selectors, null/array records, unsupported precision,
LUT/OCIO/automatic balance, HDR/wide-gamut/high-bit-depth, temporal filtering,
interpolation, scaling/cropping, audio processing and cloud fallback are refused.
No missing feature is silently selected or treated as available.

FFV1 stores the processed result losslessly; the selected processing and 8-bit
color conversions can still change/discard source information. This is a
restored archival candidate, never a new approved clean master or proof of
better appearance. The original exact clean master remains unchanged as the
bypass/control; no extra control encode or unrelated upscale/RIFE work is run.

## Native evidence and recovery

The fixed native stage copies exact source/tool bytes into retained private work,
uses direct argv and existing process groups, finite timeout/capture/output
limits and cooperative storage reserve checks, then validates the complete
rational frame grid and source/candidate clock. It compares copied AAC packet
payload/configuration/timing, geometry, RGB8/color tags, selected metadata policy,
bounded MP4 metadata/container facts, complete decode and faststart layout.
A truncated file or successful tool exit cannot replace these gates.

Accepted status reopens the exact native plan, current source/profile/tool/
provider closure and accepted media/report checkpoints. It checks output bytes,
provider lock, full report/metadata/media joins and current parent again.
The current observation includes `candidate_path`, accepted report hash/bytes and the full private report, with output digest/bytes,
original accepted parent, exact processing/filter/precision, complete media
observations and an awaiting creative-review marker. The immutable provider report
binds a stable artifact ID/fixed relative path; it never stores an attempt or
promised final locator. The observation resolves the actual published file only
after complete native acceptance. The accepted candidate is
at the current observation's actual path (fixed relative member
`artifacts/master-finishing/candidate.mp4` inside its native run).

Resume requires the exact same request and native plan; changed parent/source,
settings, profile/precision, metadata policy, tool/provider bytes or bounds
refuse reuse. Native v3 owns accepted checkpoint reuse and full-stage retry.
There is no within-stage adoption, automatic cleanup, silent overwrite or
promotion of an unknown root. Failed private work stays for inspection.
No new checkpoint engine is added.

## Using the candidate downstream

This owner deliberately does not widen `FinalVideoHandoff/v1` or relabel its
output as `clean_archival_master`. Existing clean-parent-only finishing and
bundle routes may refuse this derivative. Keep the complete native run/report
and original parent together; do not edit a handoff or substitute the candidate
at the original clean path.

For a new processing journey, use its actual accepted `candidate_path` as an
explicit new source through the existing source-admission/extraction owner,
with a compatible closed extraction configuration and new isolated output:

```sh
aniflow video extract-frames --source-video /private/ACTUAL_CANDIDATE.mp4 --configuration /private/extraction.json --plan
aniflow video extract-frames --source-video /private/ACTUAL_CANDIDATE.mp4 --configuration /private/extraction.json --output-directory /private/new-source-runs
```

That route rehashes and natively inspects the candidate under its own contract.
It does not carry forward original clean-master approval or avoid its current
admission gates. Retain this profile's private report as separate processing
lineage. Direct derivative-to-finishing/bundle acceptance needs a future explicit
versioned owner; it is not claimed implemented by this checkpoint.

Inspect representative motion, tile edges, textures, colors/skin/glyphs and the
full final candidate against the unchanged clean master. No metric, profile,
filter inventory, decode or exit status creates a genuine creative approval.
Short representative comparison orchestration and such review remain separate.
Actual Mac/model/native/resource/cancellation/release qualification is pending.
See [validation](validation/aniflow-256-full-master-finishing.md) and
[ADR-0050](decisions/ADR-0050-full-master-restoration-color.md).
