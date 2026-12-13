# Explicit CPU Real-ESRGAN profile

Flow171 P3/A9 retains CPU usability, model/runtime/license, native recovery and
actual host/quality qualification. This draft implements a bounded native
CLI/library CPU option. Automatic fallback is not selected. Explicit managed CPU package preparation is
authored in the dependent source journey, without a curated default CPU bundle.

## Current source interface

- `aniflow --output json video cpu-upscale runtime-inspect --root /absolute/sealed-prefix --site-packages lib/python3.11/site-packages`
- `aniflow --output json video cpu-upscale plan --request /absolute/cpu-request.json`
- `aniflow --output json video cpu-upscale run --request /absolute/cpu-request.json --output-directory /absolute/private-runs`
- `aniflow --output json video cpu-upscale status --request /absolute/cpu-request.json --run-directory /absolute/exact-run`
- `aniflow --output json video cpu-upscale resume --request /absolute/cpu-request.json --run-directory /absolute/exact-run`

These are source commands for the final sweep; **none was executed in this
sprint**. A plan/status hashes existing local files and never launches
Python/FFmpeg, installs packages, fetches a model or qualifies a host.

Use the [request schema](contracts/cpu-upscale-request-v1.schema.json). Select
the real original video, complete admitted original-clock PNG directory/index,
current Aniflow provider executable, exact FFmpeg8.0.1 pin and finite limits.
Runtime inspection returns a local prefix fingerprint; independently inspect
and pin the actual Python executable/version and licensed checkpoint SHA-256.
Synthetic documentation hashes are not acquisition authority.

## Deliberate local dependency setup

Prepare a reviewed full, nonsymlink CPython prefix, Python3.10–3.12, with one
explicit prefix-relative site-packages directory. A typical venv references an
external base interpreter/stdlib and is refused. This draft does not install or
seal such a prefix, resolve a dependency lock, select wheel hashes, qualify
system shared libraries or assert that every Mac can use it.

The prefix needs compatible installed Real-ESRGAN0.3.0, BasicSR1.4.2, stable
PyTorch>=2.6,<3, torchvision, NumPy, OpenCV and their actual import closure.
The entire prefix is fingerprinted with the existing bounded artifact observer;
special files/symlinks and changed membership/content refuse. External OS
loader/system-library inputs remain outside that content identity and require
intended-host qualification.

| Request model | Native scale | RRDB blocks |
| --- | --- | --- |
| `realesrgan_x2plus` | 2x | 23 |
| `realesrgan_x4plus_anime6b` | 4x | 6 |

Use a separately reviewed local .pth checkpoint with its own license/provenance
and exact SHA-256. Existing Upscayl NCNN .param/.bin pairs cannot substitute.
No model URL, arbitrary architecture, DNI, face enhancement, half precision,
MPS/CUDA inference, arbitrary rescale or backend retry is supported.

The adapter reuses the official
[Real-ESRGAN helper](https://github.com/xinntao/Real-ESRGAN/blob/fa4c8a03ae3dbc9ea6ed471a6ab5da94ac15c2ea/realesrgan/utils.py),
Git blob `67e5232d61e93807f22b052499a733cd348a61a0`. It checks those source bytes
before importing the helper. Its upstream BSD code license does not establish
checkpoint or full dependency redistribution permission; review those separately.

## Execution and recovery

Python runs with -I -S -B, only the selected site-packages addition, explicit CPU
device, FP32, one CPU/inter-op thread and bounded tile/chunk/capture/deadline.
A narrow compatibility module maps BasicSR's former torchvision grayscale
import to the maintained function. ABI/import failures refuse without fallback.

The helper's single local checkpoint load is restricted to its exact private
copy and PyTorch weights_only=True, CPU map-location and no mmap. Stable
PyTorch>=2.6 is required; arbitrary pickle loading is not enabled. The upstream
helper catches a tile RuntimeError and can continue with stale tile state; the
adapter translates model RuntimeError into a different exception so the complete
chunk fails before any output can be accepted.

Every input has its exact indexed identity, bounded PNG structure and full
native RGB24 decode checked. Every complete RGB8 native-scale output is checked
independently through the existing FFmpeg decoder. Reports retain original
ordinal/filename/input/output/decoded hashes and false creative/backend
qualification flags.

The existing serial Pipeline v3 runtime owns immutable candidates, validation,
acceptance, cancellation, current exact-plan resume and retained failures.
There are 2..256 frames per chunk, at most100000 frames/1024 chunks. A failed
chunk retries the whole chunk; earlier currently accepted same-run chunks can
be reused. Generic run/resume preflight requires every fixed same-run producer
and collector with identical source/runtime/model/settings; loose leftover PNGs
or reports cannot be adopted.

Runtime/component identities are checked before and after work. Dependencies
remain trusted native code; this is not a Python/OS network or filesystem
sandbox. Supervision retains existing process-group scope and cooperative
storage checks. Disk formulas reuse native recovery's candidate/copy/checkpoint
policy; an existing prefix is not copied into each chunk. Fresh free-space and
total working allowance are distinct. Tensor peaks/RSS, external libraries, all
retained failures and long-run performance are not measured or OS quota promises.

## Existing video assembly

Native output uses its own
[cpu-spatial-index/v1](contracts/cpu-spatial-index-v1.schema.json), preserving the
complete original temporal inspection, cuts, frame order and native model scale.
It does not fabricate an Upscayl/NCNN identity.

The ordinary video assemble-frames command accepts this index with the original
video and current CPU outputs. Use exact cpu_frames/cpu_index paths returned by
the successful native run, recheck that run with cpu-upscale status, and select
an ordinary assembly configuration:

`aniflow --output json video assemble-frames --source-video /absolute/original.mp4 --frames-directory /absolute/current-cpu-frames --frame-index /absolute/current-cpu-index.json --configuration /absolute/assembly.json --plan`

During the deferred native pass, replace --plan with an explicit fresh
--output-directory. Existing assembly retains the exact original clock,
AAC-packet/silence policy, lossless master, separate lossy delivery, full decode
and final-file checks. A loose index declares mapping and cannot prove historical
CPU processing or visual quality.

Explicit managed source preparation, target execution or source-bound bypass,
CPU-to-RIFE and same-run accepted-byte capacity reporting are now authored in the
dependent journey. They reuse the native owners and keep distinct CPU identities.
A bypass avoids CPU package/model lookup; executing geometry must equal the
explicitly selected model's native scale. RIFE keeps an independent device and
resource policy. Combined temporal resource accounting is now source-authored,
including independent caches and derived assembly. Only spatial chunks earn
current logical credit; no temporal credit, physical peak or measured RAM is
claimed. See [RIFE resource accounting](rife-resource-accounting.md).
No curated default CPU archive exists.
See [managed CPU journey](managed-cpu-journey.md), [CPU target policy](cpu-targets.md)
and [package authoring](cpu-package-authoring.md). Real runtime/checkpoint/host/
quality/performance/license and release evidence remain deferred.
