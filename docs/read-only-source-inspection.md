# Read-only MOV source inspection

`temporal::read_only::inspect` observes a source video before PNG extraction or
Upscayl/model preparation. It uses the existing bounded process owner, temporal
parser and extraction source-profile checks. This library checkpoint adds no
CLI operation and does not change the existing no-tool `--plan`, snapshot
inspection, native extraction, recovery or assembly paths. The operator wrapper
is a separate #249 checkpoint.

The input is an explicit `Request { source_video, ffprobe, selection, limits }`.
`Limits::validate`, `Request::validate` and
`validate_selection_intent(&StreamSelection)` perform declaration checks without
filesystem or tool I/O. Selection membership and automatic stream resolution
still require observed inventory; a caller must not invent a probe to validate
an unavailable dependency.

The report follows
[the source-observation contract](contracts/read-only-source-inspection-v1.schema.json).
The public report retains the existing temporal inspection; a console consumer
may emit a compact explicit projection and a digest instead of every frame.
Neither the report nor that digest is an accepted checkpoint or snapshot.

## Closed input and tool profile

The selected FFprobe must have an exact 8.0.1 version declaration, bounded
regular executable bytes and a matching SHA-256. Its actual first banner tokens
must be `ffprobe version 8.0.1`. Paths are absolute with canonical raw OS
spelling and nonsymlink leaf files; no implicit PATH selection or acquisition
happens in this API. The source and executable are distinct.

The fixed argv forces the MOV demuxer and its MP4/MOV-family format whitelist,
permits the file protocol only, disables external data references and absolute
aliases, selects one decoder thread and forwards the selected pixel limit.
Inventory uses `-nofind_stream_info` before the existing coded/display geometry
and SDR profile checks. Complete selected frame/packet probes occur only after
that metadata gate. Unsupported containers are refused; HLS/concat/playlist
selection is not enabled by recognizing a filename extension.

These are source-derived FFmpeg 8.0.1 controls, not a native qualification:

- [MOV options and external-track gate](https://github.com/FFmpeg/FFmpeg/blob/n8.0.1/libavformat/mov.c): `enable_drefs` and `use_absolute_path`.
- [Demuxer whitelist](https://github.com/FFmpeg/FFmpeg/blob/n8.0.1/libavformat/demux.c).
- [FFprobe stream-info option](https://github.com/FFmpeg/FFmpeg/blob/n8.0.1/fftools/ffprobe.c).
- [Decoder pixel option](https://github.com/FFmpeg/FFmpeg/blob/n8.0.1/libavcodec/options_table.h).

The subprocess environment is cleared and the existing fixed
`PATH=/usr/bin:/bin` is supplied. No current-directory/TMPDIR override, aniflow
scratch, source snapshot, run, output directory or log file is created.
aniflow requests probe operations only. A trusted pinned executable and these
options are **not an OS sandbox** or proof that a tool cannot perform another
effect. Source reads can update access metadata according to the host filesystem.

## Finite cost and cancellation

| Limit | Default | Maximum |
| --- | --- | --- |
| Source file length | 1 GiB | 64 GiB |
| Cooperative overall deadline | 120 seconds | 6 hours |
| Aggregate retained stdout + stderr | 64 MiB | 256 MiB |
| Selected video frames | 100,000 | 100,000 |
| Selected frame + packet rows | 1,000,000 | 1,000,000 |
| Source pixels | 134,217,728 | 134,217,728 |

The operation performs two complete source hashes and up to six tool
invocations: version, inventory, and frame/packet scans for selected video and
optional audio. It can decode/scatter-read substantial media even though it
creates no PNGs. `source_hash_bytes` measures the two source hash passes;
actual probe I/O is not measured and may reread data. Each invocation separately
rechecks the selected executable before/after; those additional hashes are not
included in the source-byte counter.

Capture admission allocates each stream at most half the remaining aggregate
allowance, capped at the existing 64 MiB per-stream owner ceiling. Actual
stdout and stderr from every call consume the total. This conservative rule
can refuse a large stdout even if stderr is empty. Reader sentinels, temporary
capture copies, JSON materialization and typed timelines can consume additional
bounded memory; the capture limit is not a measured RSS budget.

Cancellation and deadline callbacks run between bounded source/tool hash reads,
during the existing child polling, and around parsing/profile/recheck phases.
The remaining overall time bounds each child request. Kernel reads, filesystem
calls, pure parsing and the inherited stop/wait implementation are not hard
preemptible. This is not a hard wall-time, global descendant-containment or
host-reaping guarantee. The existing process owner retains those limits.

## Observation versus acceptance

Before/after source digests and byte counts must agree. They are contemporary
observations of an original path; a concurrent writer could alter and restore
bytes between observations. No immutable snapshot is made.

The existing parser and source profile check exact zero-origin CFR timing,
selected streams, stable displayed dimensions and the supported SDR metadata.
The resulting temporal `processing.supported` assessment is narrower than full
extraction admission: coded crop/padding, native audio codec/packet handling,
complete output pixel equivalence, model/GPU behavior, quality and final output
acceptance remain with the actual runtime owners. The report explicitly sets
`processing_authorized: false`, `output_reuse_authority: "none"` and
`native_qualified: false`.

Only genuinely missing, unreadable, unexecutable or platform-unavailable FFprobe
uses `Dependency`. Malformed declarations use `Input`/`Configuration`;
observed executable/hash/banner drift uses `State`; malformed or unsupported
media observations use `Media`; cancellation/deadline uses `Execution`.
Unexpected metadata I/O may use `Io`. Consumers may show dependency
unavailability explicitly but must propagate the other failures. No raw capture,
request, source path or executable path is serialized in a successful report.

## Qualification and follow-up

Six unit and nine Unix synthetic process controls are authored, **NOT RUN**.
Compiler, formatter, Clippy, schema engine, actual no-write, FFprobe/native-media,
Mac/GPU and hosted checks are also **NOT RUN**. Synthetic scripts are protocol
fixtures, not FFprobe or media fidelity qualification.

On a working executor, run the applicable repository checks plus:

```sh
cargo test --locked --lib temporal::read_only
cargo test --locked --test read_only_source_inspection
```

The existing temporal/native regression checks must also run because the
shared pure source checks were factored without changing their old callers.
[Proposed ADR-0028](decisions/ADR-0028-read-only-source-observation.md) records
this boundary without ratification. #249/#250/#212 retain operator integration,
physical storage/reserve, exact resume, native and human acceptance;
[flow #88](https://github.com/egohygiene/flow/issues/88) remains the final pass.
