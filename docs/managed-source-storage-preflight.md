# Managed source storage preflight

Use the normal source recipe flags to inspect a source and its prospective run
filesystem before downloads, full PNG extraction or processing. No separate
preflight JSON request is needed:

~~~sh
aniflow --output json video music-video \
  --source-video "/path/to/song.mp4" \
  --output-directory "$PWD/.cache/aniflow/runs" \
  --storage-preflight \
  --output-scale 2
~~~

Omit `--output json` for a compact console view. The prospective parent may be
absent; observation samples its existing ancestor without creating it. This
entry requires a managed source configuration (or omitted `--configuration`),
an existing compatible FFprobe 8.0.1, and the supported MP4/MOV source profile.
It is a source implementation checkpoint; Mac/native execution is **NOT RUN**.

## Existing selection, new explicit mode

Existing explicit user defaults, project configuration and command flags keep
their precedence. Use `--managed-user-configuration`, `--configuration`,
`--managed-cache-directory`, tool/model overrides, `--video-stream`,
`--audio-stream` or `--no-audio` as with the normal managed source command.
For a silent source, explicitly select its video index and `--no-audio`.
The usual defaults select video 0 and audio 1; this mode never guesses streams.

`--storage-preflight` is exclusive with `--plan`, resume, indexed frames and
prior-upscale inputs. Selected interpolation/RIFE and native custom/repair
profiles are refused because this estimate does not represent their costs.
The existing `video upscale-storage-preflight --request ...` remains the
separate explicit library/operator interface. Existing no-tool `--plan`,
normal processing, retained configuration and resume fingerprints are unchanged.

Explicit invalid tool/model paths are errors; no alternative is silently
selected. FFprobe alone can perform this inspection; an explicit FFmpeg path is
checked without launching FFmpeg. An available FFprobe is selected from its
explicit override or PATH. This mode resolves that selected alias to the
canonical target before hashing, so a normal Homebrew symlink can work without
changing it. A pin records locally observed bytes, not official publisher
authenticity. The source owner still requires the exact 8.0.1 banner and retained
hash. Missing PATH availability returns an explicit unavailable observation
without acquiring a tool or scanning the source; a bad explicit path, version
drift, malformed source, cancellation or profile refusal remains an error.

## Scan limits and policy boundaries

`--preflight-timeout-milliseconds` defaults to 120000, within 1..21600000.
`--preflight-capture-bytes` defaults to 67108864, within 8192..268435456,
counting aggregate stdout/stderr across source observations. These are separate
from the existing native `--chunk-timeout-milliseconds` and per-call
`--maximum-capture-bytes`; neither existing setting changes meaning.

The effective source-byte/frame/pixel limits feed the existing bounded source
owner. Settings outside that owner's finite subset are refused rather than
silently truncated. Known requested output geometry exceeding the selected
output-pixel policy is refused. Other native byte, memory, decode, crop/audio,
working-policy and model compatibility checks remain with the existing runtime.
The result explicitly leaves selected processing compatibility unestablished.

Dependency selection may read bounded existing cache receipts/artifacts and hash
explicit files before the source/storage deadline begins; its elapsed time is
reported separately. Selection hashing uses existing bounded owners and checks
cancellation between operations. Deadlines are cooperative, not hard kernel-I/O
preemption. A pinned trusted tool with a clean process environment is not an OS
sandbox or proof that arbitrary tool code has no effects.

## Reading the result

`aniflow.managed-source-storage-preflight/v1` reports a path-free selection,
the unchanged effective configuration digest, processing policy and a nested
existing operator report. It does not serialize configuration paths, raw probe
captures or local cache topology.

Catalog package closure lengths are declarations. Explicit role byte lengths
come from bounded local reads. Fully manual native 4x is the current provider
profile assumption, not model architecture detection. Future component-copy
allowances include the full catalog closure, explicit roles and two 128 MiB
external-tool copy ceilings; mixed overrides can be conservatively overcounted.
The declared PNG allowance is an encoder planning assumption, not a universal
file-size or filesystem bound.

The normal recipe creates fresh children under the selected parent. All four
workspace roles therefore sample that parent's filesystem, combine demand on
the same observed device and apply the maximum reserve once. Additional
declarations allow three maximum-sized source copies, one maximum-sized master
and delivery each, and two mux/faststart copies. The selected output cap supplies
those final-output allowances. Existing bounded failure terms remain; arbitrary
retries, APFS/COW/snapshots, allocation effects and unknown tool behavior prevent
a measured complete-peak claim.

Managed-cache acquisition network/installed bytes are reported separately.
They are not charged against workspace free space: the cache may be on another
filesystem, and its installation peak is not observed here. Per-filesystem
planning comparisons are conditional. There is no global fit/readiness result,
space reservation, accepted-checkpoint credit, model acquisition, snapshot,
PNG, run directory, output or processing authorization.

Issue [#249](https://github.com/egohygiene/aniflow/issues/249) retains the real
operator/source-video journey; [#250](https://github.com/egohygiene/aniflow/issues/250)
retains resource/resume/reserve acceptance. Proposed
[ADR-0031](decisions/ADR-0031-managed-source-storage-preflight.md) and
[validation limits](validation/aniflow-249-managed-source-preflight.md) record
this source boundary.
