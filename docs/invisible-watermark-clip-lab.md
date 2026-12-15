# Private short-video watermark lab

Flow171 A13 source checkpoint, December14,2026. **Experimental; not executed
or qualified.** This composes the [selected frame algorithm](invisible-watermark-frame-lab.md)
with existing native media owners. It does not enable a production watermark.

## Input and retained outputs

Select an **already accepted complete clean short FFV1 RGB8 BT709 master** from
the existing assembly, recipe or native-import owner. The lab accepts1..64
frames, at most5seconds, at most1M pixels, square pixels, zero-origin CFR and
dimensions256..2048 divisible by8. Original optional48k mono/stereo AAC-LC is
copied with exact original packets and clocks. Extra tracks/chapters/programs,
implicit HDR conversion, arbitrary movie excerpt trimming and recursive
derivative parents refuse. Preparing a selected short source remains a separate
explicit source operation; this command never silently trims a song.

A fresh private root retains:

- Exact clean source snapshot and all original decoded PNG frames.
- Original frame-lab embed receipts, including actual JPEG85/crop8/resize75 cases.
- A complete marked PNG sequence and separate FFV1/H.264 candidate MP4s.
- Complete decoded FFV1/H.264 PNG sequences and native RGB24 frame hashes.
- Four paired decode-only roles: unmarked control, marked PNG before encoding,
  FFV1 after encoding, and H.264 after encoding.
- Bit errors/exact matches for the selected token and its one-bit-wrong control,
  RGB MSE/PSNR against original frames, fixed helpers and private job records.

The decode-only helper calls the selected decoder on **the existing pixels**.
It never embeds again, repairs a failed signal, downloads a model or substitutes
a detector. Actual PNG RGB pixels must match independent complete-video native
decoded hashes. The FFV1 candidate must match the embedded PNG pixels exactly.
Detection failures remain measurements, not a reason to fabricate a pass or
silently choose another algorithm. An unmarked exact match is a false-positive
observation; a marked mismatch is a false-negative observation in this lab.
The one-bit wrong token is a negative control, not a secret cryptographic key.

## Explicit commands for the later local session

Use a reviewed built Aniflow binary and real exact locally observed pins.
The [inert example](contracts/examples/invisible-watermark-clip-request-v1.example.json)
contains fake paths, hashes and prefix counts; it is not an executable setup.
Its8GiB admission is suitable only when the actual selected clip fits the
formula below. Start with a few frames. The closed
[request schema](contracts/invisible-watermark-clip-request-v1.schema.json)
is self-contained; the SDK additionally checks canonical paths, current clean
acceptance, complete clip facts, pins and cross-field/resource relationships.

```sh
task watermark:lab:clip:plan ANIFLOW_BIN=/absolute/bin/aniflow REQUEST=/absolute/private/clip-request.json
task watermark:lab:clip:run ANIFLOW_BIN=/absolute/bin/aniflow REQUEST=/absolute/private/clip-request.json OUTPUT=/absolute/private/new-clip-lab
task watermark:lab:clip:status ANIFLOW_BIN=/absolute/bin/aniflow PIN=/absolute/private/clip-pin.json
```

Equivalent CLI is `aniflow --output json delivery watermark-lab clip
plan|run|status`, with request/output-directory or pin as shown by those tasks.
Run returns the same private directory/receipt-sha256 pin shape as the frame
lab; use the **clip status** command for this receipt. No native operation was
run while authoring these commands. There is no partial-run adoption, automatic
retry, overwrite or publication. Failed work remains private for inspection;
select a fresh root for another experiment.

## Pins, privacy and resources

The algorithm remains ShieldMnt/invisible-watermark0.2.0 revision
68d0376d94a4701ed240af0841ec12e00676e325, maxDct.py blob
323331d1a14fcab153f274f1d65f8be390ca12ff, preserved MIT notice, fixed unkeyed
256-bit DWT/DCT profile. The exact sealed CPython3.10..3.12 prefix must already
exist and include its selected compatible NumPy/OpenCV/PyWavelets/native
dependencies. There is no package installer, network or model acquisition.
The original32-byte token stays in its owner-only file/private directory and
never enters argv or report contents. Private jobs retain its locator/hash;
the entire lab remains excluded from portable/public publishing bundles.

Native tools remain exact pinned FFmpeg/ffprobe8.0.1, with fixed image2, FFV1,
H.264, metadata, frame-grid, copied-AAC, MP4 and full-decode checks. No alternate
decoder, general filter program, subprocess engine or sibling crate is added.
Frame batches contain at most8frames and inherit the existing isolated runner,
native hard memory/file limits, storage/cancellation guards and120second bound.
The clip is serial and finite; native calls each use the explicit tool timeout.
Its selected <=600second overall budget is a **cooperative acceptance deadline**
checked between composite phases and at receipt creation. A composite native
phase or blocked filesystem operation can overrun that deadline before
refusal. This is not a kernel-enforced whole-job wall/RSS reservation.

Conservative retained-work admission is:
`source bytes + 2 * selected encoded-file cap + 18 * frames * 16MiB + 64MiB`.
It accounts for original/marked/decoded PNGs, embed transforms, paired detector
snapshots, source/candidates and records. The caller selects at most32GiB,
matching assembly work/free bounds; original free reserve is also required.
Actual retained bytes are bounded and hashed through the existing artifact
reader before the final receipt. This is disk admission, not measured free
RAM or peak RSS. Rehashing a large sealed prefix per batch may be expensive.

## Evidence and remaining qualification

Receipt-last status rechecks the exact private work tree, helper bytes,
source/candidate/pair ordering, token-selection identities, snapshots and
retained native/algorithm relationships. It neither runs a fresh detector nor
requalifies the current parent, a dependency distribution, platform or release.
The shared worker refactor intentionally changes its compiled helper digest.
Receipts made by another helper version require their original reviewed binary;
they are not automatically migrated or reclassified as current evidence.

Four meaningful source controls cover clip bounds, private/resource request
refusals, wrong-token/authorship forgery and reference/pixel-metric mismatch.
They are authored **NOT RUN**. Compiler, tests, formatter, schema engines,
native/model/media execution and host/CI/release checks remain deferred.

Actual representative video/audio/endpoints, encode/recompression/crop/resize,
false-positive/false-negative, invisibility, visual quality, resource and
Mac/Linux dependency behavior still require the final native session.
The upstream inverse-DWT detail-coefficient ordering remains unchanged and
must be examined during quality review. PSNR and exact token matches do not
establish quality, robust watermarking, creator identity or ownership.
No production/publishing authority follows from this private experiment.
