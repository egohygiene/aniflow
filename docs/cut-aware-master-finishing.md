# Cut-aware full-master temporal candidates

This is an explicit experimental source profile for Flow171 A9. It is not
native/creative/host/release qualification. No tool or media operation was run
while authoring it. The original clean master remains unchanged as the bypass.

## Input and selection

Select an already accepted FFV1 RGB8/full BT709 master through the existing
master-finishing owner. Source/current parent, provider, tools, optional LUT,
geometry and exact zero-origin CFR/AAC admission remain unchanged.
Use request/configuration/profile v3 together. The ordinary master-finish
intent/plan/run/status/resume commands handle the explicit version; no automatic
enhancement or dependency acquisition is added.

Start from [the inert v3 example](contracts/examples/master-finishing-request-v3.example.json).
Replace every placeholder/path/pin and review actual source/tool/limit facts.
An example is not accepted media, measured capacity or an approval.

Temporal selection contains cuts (first frame of each new shot), optional
deflicker and/or adaptive denoise, aggregate maximum_segment_bytes and
buffer_admission_bytes. Cuts must be strictly increasing, within the original
frame count and at most31; zero and the final endpoint are implicit.
Every shot must fit the largest selected temporal window. Short shots refuse
instead of dropping frames or fabricating an unchanged short-shot result.

Deflicker uses odd3..31 frames and mean/median. Adaptive denoise uses odd5..31
frames with integer-thousandth threshold A1..100 and B at least A, at most200.
The fixed order is deflicker, adaptive denoise, optional spatial restoration,
numeric color, optional compatible LUT, then RGB8 encoding. A changed effect,
cut/order/precision/tool/parent invalidates the native request identity.
No arbitrary filter/expression/shell text is accepted.

## Explicit precision

- bt709_sdr_yuv444p8_temporal_to_bgr0 keeps the existing8-bit processing family
  and allows its explicit spatial/numeric effects and optional pinned LUT.
- bt709_sdr_yuv444p16_temporal_to_bgr0 selects16-bit YUV444 temporal arithmetic.
  It refuses spatial/numeric effects that could force an8-bit processing step.
  A compatible pinned unit-domain CUBE can follow through the existing GBRP16
  LUT owner, with an explicit final RGB conversion. Native automatic filter
  conversion is disabled in this branch; an unsupported link refuses instead
  of inserting an unreviewed lower-precision conversion.

Both start with RGB8 and finish as FFV1 RGB8/full BT709. Intermediate16-bit
arithmetic does not create missing source precision, enable HDR/wide gamut,
linear-light handling or a16-bit source/output promise. Quantization/processing
can change samples; native structural acceptance is not visual approval.

The source interface was checked against FFmpeg n8.0.1 commit
894da5ca7d742e4429ffb2af534fcda0103ef593, specifically vf_deflicker.c and
vf_atadenoise.c option tables and YUV444P8/P16 format declarations. This does
not attest an installed binary, linked library, filter implementation or result.

## Native execution, timing and resources

The existing media owner renders shots serially in fresh retained private work.
Each shot uses an isolated temporal filter instance and an explicit frame trim
with local-zero PTS. Current native probes, complete decode, expected per-frame
clock grid, geometry, codec/color and byte pins are checked before recording it.
There is no multi-branch graph buffering an entire movie.

Generated relative basenames feed a safe fixed concat-demuxer list. The existing
FFV1 encoder restores only the already-admitted rational zero-origin CFR grid
with a typed exact clock expression. Original metadata and AAC come from the
separately selected unchanged original, not segment audio. Existing full-media
postflight independently checks every original frame interval, duration,
geometry/color/metadata/container, complete decode and exact copied AAC packets.
No interpolation, frame-rate selection, audio filtering, shortening or cropping
is inferred. Unknown or mismatched native behavior refuses.

Aggregate retained segment bytes are charged to the existing master working
allowance. Each segment gets at most the remaining aggregate budget and the
ordinary output ceiling. Final truncation cannot pass full native admission.
The buffer figure is a conservative declaration for two selected filter windows,
not observed free RAM, total process RSS or an OS reservation. Existing finite
per-tool timeout/capture/cancellation/storage guards apply; these are not a
claim of universal child reaping, syscall preemption or measured host capacity.

Native report v3 records shot ranges, periods, relative member names, byte pins
and aggregate occupancy with the exact join/profile/source identity.
Accepted status revalidates that mapping, current final media/report and source
closure. Segment facts describe observations at the original execution; status
does not rerun native work or independently reprobe private scratch segments.

Resume uses the ordinary v3 full-stage checkpoint. An accepted clean parent and
unrelated expensive upscale remain reusable. Failed shot work is retained, but
individual segment adoption/retry is not invented. Use the same exact request;
no overwrite, automatic cleanup, fallback or clean-master promotion.

## Later selected commands

All following commands are authored and unrun:

```text
aniflow --output json video master-finish intent --request /private/temporal.json
aniflow --output json video master-finish plan --request /private/temporal.json
aniflow --output json video master-finish run --request /private/temporal.json --output-directory /private/new-parent
aniflow --output json video master-finish status --run-directory /private/ACTUAL_RETURNED_RUN
aniflow --output json video master-finish resume --request /private/temporal.json --run-directory /private/ACTUAL_RETURNED_RUN
```

Task aliases color:master:plan and color:master:run accept explicit binary,
request and (for run) output-directory variables. A plan/intent launches no
native filter probe or render. Native availability and actual work remain
selected run effects. Preserve original and complete retained native run.

## Compatibility and remaining acceptance

V1/v2 JSON schema bytes and omission/closed-field behavior are retained.
Adding optional temporal and temporal_evidence fields to public Rust Profile
and Report is a **Rust source migration**: old struct literals need
temporal: None / temporal_evidence: None, or use the closed JSON constructors.
No stable Rust-source compatibility, package version or published release is
claimed. Old native receipts keep their original compiled-tool/source scope.

Nine focused profile/identity/cut/evidence/native-argv controls are authored,
NOT RUN. Actual Mac/native filter/endpoint/hold/pulse/texture/linework/color/
audio/resource/cancellation/recovery and full candidate/bypass review remain
with existing final Flow88 and native owners. See
[proposed ADR0064](decisions/ADR-0064-cut-aware-temporal-master.md).
