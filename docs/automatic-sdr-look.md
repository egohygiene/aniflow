# Explicit automatic SDR balance and looks

This optional development-source path samples a current accepted clean master,
derives a small global gray-world/look LUT, and writes an ordinary pinned
master-finishing request. It preserves the original and unchanged bypass.
It never renders or approves a candidate automatically.

The profile supports the existing FFV1 RGB8/BT709 square/unrotated CFR master
and optional exact48k AAC scope. It uses the existing FFmpeg/ffprobe8.0.1
process owner and existing full-master LUT renderer. It does not add another
video engine, model, dependency installer or Flow/sibling import.

## Select and inspect

Copy [the inert request](contracts/examples/automatic-color-request-v1.json.in)
and supply an actual accepted run/artifact, exact tool/provider paths and pins,
metadata policy and finite limits. Existing tools must be independently built
and qualified for the intended host. The source is not a released installer.

Choose16..1024 maximum evenly spaced samples, one explicit look
(neutral, warm, cool or soft_contrast), and whether to use gray-world balancing.
Neutral with balancing disabled produces an explicit identity LUT/control.
The sampling stride/count derives from the actual complete frame count.

```sh
/absolute/candidate/aniflow --output json video master-finish automatic-plan --request /absolute/private/automatic.json
```

Plan performs current accepted-parent and bounded file-identity observations,
without launching a native tool or writing a workspace. It refuses unsupported
masters, insufficient capture/working limits and time allowances above120seconds.
It declares sampled input membership; no memory/RSS or physical reservation is
invented from a byte budget. Time checks are cooperative, including private
copy/hash loops and the native supervisor. Inherited accepted-run observations,
blocked filesystem calls and kernel cleanup are not hard wall-time guarantees.

## Analyze explicitly, then review

```sh
/absolute/candidate/aniflow --output json video master-finish automatic-analyze --request /absolute/private/automatic.json --output-directory /absolute/private/new-automatic-look
/absolute/candidate/aniflow --output json video master-finish automatic-status --pin /absolute/private/automatic-pin.json
```

Analyze is the explicit native action. Save its returned Pin from the machine
envelope's result field separately for status. It snapshots source and tools
privately, captures actual version banners and fixed sampled channel metadata,
then binds frame membership/times, finite values, generated LUT/request and
capture identities into a receipt written last. Existing output is refused;
failed private work is retained and never adopted or silently retried.

Gray-world balancing assumes the overall encoded scene color should average
neutral. Colored illumination, animation palettes, cuts and intentional grades
can make that assumption wrong. Gains are clamped to0.8..1.25; optional warm/cool/
soft-contrast looks remain deliberately mild. This is a candidate look, not an
exposure meter, physical white reference, automatic scene grading, linear-light
transform, HDR/OCIO or perceptual-quality claim. Timing checks on the metadata's
printed sample times do not replace full native exact-clock validation.

The output contains look.cube and finishing-request.json, private sample/report/
plan data and retained work copies. Status rechecks those exact bytes and derived
settings, including complete namespace membership. It does not reopen the
original, rerun native analysis, authenticate history or record a human review.

After reviewing the preparation, invoke the ordinary existing owner explicitly:

```sh
/absolute/candidate/aniflow --output json video master-finish intent --request /absolute/private/new-automatic-look/finishing-request.json
/absolute/candidate/aniflow --output json video master-finish run --request /absolute/private/new-automatic-look/finishing-request.json --output-directory /absolute/private/new-finished-candidate
```

Rendering uses existing complete source/candidate media, copied audio, exact
clock, metadata, resource and v3 acceptance checks. The accepted clean master
stays the control; the processed result remains a restored archival candidate
awaiting actual visual review and any later final-file QC/delivery selection.

## Evidence and remaining work

Seven sampling/palette/refusal/partial-work controls, one shared-copy guard
control and one CLI control are
authored. All compiler/build/tests/fmt/lint/schema engines/native/media/host/
creative checks are NOT RUN here. No actual LUT, processed video, benchmark or
passing native result was produced by this source checkpoint.

The [closed bundle](contracts/automatic-color-v1.schema.json) describes new
records without rewriting old master/LUT contracts. Proposed ADR0050 remains
unratified. Flow171 A9 still retains compatible OCIO/temporal/other-precision
implementation and real comparison/quality obligations; Flow88 keeps the final
fresh-clone operator/native audit and qualification.
