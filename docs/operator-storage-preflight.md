# Observe a source and estimate Upscayl storage

This explicit command composes the existing source observer, filesystem observer
and declared planner before extraction or acquisition. It creates no aniflow
snapshot, PNG, run state, log, workspace directory or encoded output.

## Prepare and run

Copy the [request example](contracts/examples/upscayl-operator-preflight-request-v1.example.json)
into an operator-owned JSON file. Replace the source and all four workspace
paths with absolute normalized paths. Prospective directories may be missing;
the observer reads a safe existing ancestor without creating them. Select
external-volume paths explicitly when needed.

The example sets native scale 4 and requested output scale 2. Source geometry,
native processing geometry and requested target remain separate. Frame partition,
source bytes, capture bytes, observation counts and deadlines are explicit finite
policies. The example's component, master, delivery, mux and failure sizes are
synthetic future allowances, not measured or recommended budgets.

The example intentionally has `ffprobe: null`. That yields an explicit
`unavailable` result with `required_probe_not_selected`, without reading the
source. It still observes filesystem metadata for the selected workspace paths.
For source observation, replace null with an already installed exact pin:

```json
"ffprobe": {
  "executable": "/absolute/canonical/path/to/ffprobe",
  "version": "8.0.1",
  "sha256": "replace-with-the-64-character-lowercase-sha256"
}
```

Useful operator checks on a Mac include:

```sh
command -v ffprobe
/absolute/canonical/path/to/ffprobe -version
shasum -a 256 /absolute/canonical/path/to/ffprobe
```

A Homebrew command path may be a symlink; resolve it to the actual canonical
executable before recording the pin. If the tool is missing, select or prepare
it separately using your normal setup. This command never installs FFprobe,
Upscayl, models or a managed store.

```sh
aniflow --output json video upscale-storage-preflight --request operator-preflight.json
```

The public library is `upscayl_recovery::operator_preflight::{Request, Report, observe}`.
Request loading reads at most 64 KiB from one regular final-nonsymlink file.
Records are closed objects, the nullable FFprobe key is required, and the
video/audio selectors are explicitly optional in this request contract.
Existing no-tool `video music-video --plan`, declared-only
`video upscale-storage-estimate` and processing commands are unchanged.

## Observations and estimates

The source owner deliberately supports a bounded MOV-family profile such as
MP4/MOV, with a positive demuxer/protocol/data-reference policy. It does not
enable arbitrary containers, URLs or external resources. Before/after source
hashes are volatile observations, not an immutable snapshot. Coded-crop,
audio-codec, decoded-pixel and native processing acceptance remain with the
existing extraction/recovery/assembly owners.

A compact source summary records geometry, exact count/clock, selected streams,
tool identity, applied limits and costs. It omits private paths and full
frame/packet rows. Its owner-report digest binds an in-memory volatile report,
not a retained receipt or authenticated attestation. Source-hash bytes,
invocations and captured output are separate; FFprobe media-I/O bytes are not
measured. There is no hidden sample rendering, PNG extraction or neural work.

Filesystem observation follows source observation. Same observed Unix devices
aggregate fresh demand once and use the maximum requested remaining-headroom
reserve. Distinct device IDs do not prove independent APFS backing pools.
Free bytes are time-bounded observations, not reservations or physical
allocation measurements.

- `observed`: source and all selected filesystem observations were available.
- `partial`: source succeeded but some filesystem observation was unavailable.
- `unavailable`: a required probe was not selected or genuinely unavailable.

None means processing-ready or accepted. Malformed requests, unsupported media,
hash/version drift, cancellation and deadlines remain typed failures. They do
not become successful unavailable reports. Request parsing uses fixed messages
instead of echoing malformed scalar values; the generic argument parser retains
its ordinary error behavior.

The nested `declared_estimate` retains `declared_not_inspected` and false
authority flags. Logical role IDs are accounting buckets; available bytes stay
null there. Only `observed_comparison` contains actual device grouping and
per-filesystem conditional comparisons. There is no global all-fits result.

This is fresh-run planning: existing allocation/checkpoints are not inventoried,
and no resume credit is granted. Zero declared existing bytes do not mean a
workspace was observed empty. PNG, encoder, model/component and retained-failure
allowances remain assumptions; nested prerequisites remain unverified.
The outer cooperative deadline is checked across stages and clips the source
timeout. Blocked kernel I/O, parser and serialization CPU are not hard-preempted.
A trusted pinned executable is not an OS sandbox against a malicious tool.

## Qualification

Thirteen library, one parser and seven shared-fixture integration/console
controls are authored. Compilation, formatting, Clippy, tests, full schema
engines and actual no-write/native/media checks are **NOT RUN** because no
executable workspace was available.

```sh
cargo test --locked --lib upscayl_recovery::operator_preflight
cargo test --locked --test operator_storage_preflight
cargo test --locked --bin aniflow cli::operator_preflight
```

Synthetic FFprobe fixtures do not establish real native media or Mac/Upscayl/GPU
behavior. Validated checkpoint credit, reserve enforcement during processing,
full-video faults/throughput/memory and human output review remain #249/#250/#212
work; flow #88 remains the final pass. See the [request](contracts/upscayl-operator-preflight-request-v1.schema.json),
[report](contracts/upscayl-operator-preflight-report-v1.schema.json), [source owner](read-only-source-inspection.md),
[filesystem owner](filesystem-storage-observation.md) and proposed [ADR-0030](decisions/ADR-0030-operator-storage-preflight.md).
