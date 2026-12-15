# Explicit invisible-watermark frame lab

A separate [short-video composition](invisible-watermark-clip-lab.md) now has
source for complete bounded clean clips and final encoded-frame detection.
The still-frame lab's evidence scope remains unchanged; neither lab is qualified.

Flow171 A13, December14,2026. **Experimental, private, source-only and unqualified.**
This adds actual embed/detect calls to one selected licensed helper. It does not
add a production video watermark, promise invisibility/robustness or prove identity.

## Selected algorithm and license

Profile `dwt_dct_u_scale36_block4_payload256_exact` selects
[ShieldMnt/invisible-watermark0.2.0](https://github.com/ShieldMnt/invisible-watermark/tree/68d0376d94a4701ed240af0841ec12e00676e325),
immutable commit `68d0376d94a4701ed240af0841ec12e00676e325`,
[MIT notice](licenses/invisible-watermark-MIT.txt), and the exact
[`maxDct.py` Git blob](https://github.com/ShieldMnt/invisible-watermark/blob/68d0376d94a4701ed240af0841ec12e00676e325/imwatermark/maxDct.py)
`323331d1a14fcab153f274f1d65f8be390ca12ff`.
The upstream code/license/setup were inspected, not executed. Only the MIT notice
is copied into this repository and included in Cargo source packaging.

The method uses Haar DWT,4x4 DCT blocks, scales[0,36,36] and256 payload bits.
There are **no learned weights and no cryptographic algorithm key**.
The explicitly selected32-byte payload token is unauthenticated and can be
extracted/copied from the signal. Private token storage is operational hygiene,
not a secrecy/authorship/security guarantee. A display label is not a key identity.

The unchanged upstream helper swaps horizontal/vertical detail coefficient
positions in its inverse-DWT call. That source fact is preserved for evaluation;
it may affect color/quality. The lab does not silently patch it, claim a visual
pass or promote it to ordinary delivery. Actual perceptual testing is required.

## Inputs and execution

Use [the closed private request](contracts/invisible-watermark-frame-request-v1.schema.json).
Select one to eight exact static unrotated RGB8 PNG files with unique IDs,
hash/byte counts and dimensions. Each dimension is256..2048, divisible by8;
total pixels per frame are at most1M. Existing Aniflow PNG admission independently
checks source/candidate/crop/resize structure, CRC, color policy and geometry.
The profile treats selected encoded RGB samples as unmanaged SDR; native output
PNG metadata is not a preserved production color contract.

Select a whole nonsymlink **sealed CPython3.10..3.12 prefix**, its exact byte/file
fingerprint and contained interpreter pin, plus an exact copy of the selected
algorithm's MIT notice. The existing `cpu_upscale::inspect_runtime` byte observer
supplies that RuntimePin; a venv referring to an external unpinned base is refused.
The runtime must already contain compatible NumPy, OpenCV and PyWavelets, and the
exact reviewed `imwatermark/maxDct.py`. The worker adds only the pinned explicit
site-packages directory under `-I -S -B`; it verifies the helper Git blob before
loading it directly. It never imports the package's model-backed entry points,
installs packages or downloads a model. Actual dependency versions are recorded;
whole-prefix matching is not ABI, license-closure or native readiness proof.

Select a32-byte token file, its current SHA-256 and nonsecret payload ID.
The token must be a single-link nonsymlink owner-only current-user regular file
inside a canonical private directory. The private request is not serializable
or debuggable. Token values never enter command arguments, environment, native
stdout/stderr, reports or public evidence. A private worker job retains the token
file locator/pin, not its contents. **Exclude the entire lab/work directory from
public media and software bundles.** No detector/embed authentication key exists.

Select512MiB..8GiB of virtual address space, at most120seconds, at most1GiB of
logical working allowance and minimum free space. The worker must successfully
apply Unix RLIMIT_AS and16MiB per-file RLIMIT_FSIZE before native-array imports;
unsupported limits cause refusal. These limits do not establish peak RSS,
GPU support, platform compatibility or a filesystem quota. The existing isolated
owner supplies bounded capture, cancellation and remaining wall-time handling;
cooperative file checks cannot preempt blocked kernel I/O. Dependencies remain
trusted native code, not an OS/network sandbox.

```sh
aniflow --output json delivery watermark-lab plan --request /absolute/private/lab.json
aniflow --output json delivery watermark-lab run --request /absolute/private/lab.json --output-directory /absolute/private/new-lab
aniflow --output json delivery watermark-lab status --pin /absolute/private/lab-pin.json
```

Retain the exact returned pin object, not its CLI envelope, for status.
The SDK is `invisible_watermark_lab::{plan,run,inspect}`. Planning reads only
selected bytes. Run snapshots the exact unmarked frames, writes a private job
and embedded first-party adapter, delegates one bounded batch, independently
checks current PNG/artifact bytes, reobserves original/prefix/token/license
selection and commits a receipt last. Existing or failed work is not adopted or
retried. No original is overwritten and no full video is produced.

## Actual retained observations and remaining acceptance

Each frame retains an unmarked PNG snapshot, marked candidate PNG,
JPEG-quality85 recompression bytes,8-pixel-per-edge crop PNG and75% resize PNG.
The report records exact source/output identities, native decoded RGB MSE/PSNR,
256-bit error/exact-match outcomes for unmarked control/candidate/wrong token
and every selected transform. Wrong-token uses one flipped expected bit.
Exact match is a detector result, not calibrated confidence or authorship.
Failed/inconclusive detection remains data; it is never rewritten as a pass.

Read-only status checks exact receipt/plan/private-job/helper/control/candidate/
transform membership and current bytes. It does not rerun a detector, read a
current token, certify semantic quality or qualify a native/platform profile.
Perceptual approval, video/audio/timing examination, production/native
qualification, authorship and publication flags remain false.

Three Rust/CLI protocol controls are authored, **NOT RUN**. Real algorithm,
dependency/host/resource, wrong-token/false-positive/false-negative quality and
native failure checks remain final B5/B6 work. This still-frame experiment cannot
stand in for full-resolution video/stereo/timing/color testing, actual final/share
encode survival or a temporal production integration. Those retained video
requirements remain open; ordinary clean/visible/caption/share exports do not
depend on the lab.
