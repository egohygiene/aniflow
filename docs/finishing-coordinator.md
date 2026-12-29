# Coordinate explicit finishing variants

The `music_video_recipe::finishing::coordinator` library and
`video variants` commands execute a finite subset of the existing
[variant intent](finishing-variants.md) through the native
[creator-text](creator-text-watermark.md) and [share](share-video.md) owners.
The original video and accepted clean archival master stay unchanged.
Keeping that master does not generate another clean H.264 copy.

## Rehearse the source and finishing checks

On a Unix host with cached locked Cargo dependencies, Task, Python 3 and
FFmpeg and ffprobe 8.0.1 in the same directory, use a fresh private path
outside the checkout. Allow space for a local Rust release build.

~~~sh
work="$(mktemp -d)"
work="$(cd "$work" && pwd -P)"
task publishing:verify FFMPEG="$(command -v ffmpeg)" FFPROBE="$(command -v ffprobe)" OUTPUT="$work/check"
cat "$work/check/verification.json"
~~~

The command requires 32 named synthetic checks to pass exactly once. They
exercise target selection, stubbed Upscayl recovery, changed inputs, CPU model
dimensions, variant dependencies, text and caption assets and the exclusive
105,000,000 byte cap. The source pilot then generates 64 real frames and two
manual SRT cues, preserves the input, checks resume and refuses unreviewed
export. The QC pilot measures the final H.264 audio and tests stale evidence.
Inspect each step's logs if the run stops. Retry under a new path.

The report keeps actual neural inference, burned text or captions, a real
size-constrained encode, visual review and release qualification open. Before
delivery, inspect those variants from a reviewed clean master, then measure
the final remuxed share again. Keep only files strictly below the byte cap.

## Version 1 text/share selections

Select 1..16 explicit stable IDs and distinct portable relative `.mp4` paths.
Supported roles are `watermarked`, `clean_share` and `watermarked_share`.
A marked share is encoded directly from the same accepted clean master with
the pinned text/font filter in both passes. It never consumes the branded
lossy output. Identical owner requests/native plans share one accepted child;
output IDs and mappings remain independent verified copies.

Caption combinations, a newly generated ordinary clean H.264 output, image
overlays, arbitrary raw video adoption and destination posting remain
unsupported in v1. The original read-only
`video finishing plan-variants` contract is unchanged.

## Later explicit profiles

Version2 adds [independent reviewed master captions](master-caption-composition.md).
Version3 adds an explicitly selected [clean H264 delivery](clean-delivery-coordinator.md)
through the existing destination-video owner, directly from that same accepted
clean archival master. The original master remains a separate retained artifact.
Both profiles reuse these commands and preserve existing v1 request bytes and
native text/share child bindings. Select the matching version deliberately.

## Request and commands

The private closed request uses
`schema: aniflow.finishing-coordinator-request/v1`, the existing finite
`project` request, explicit nullable `creator_text` and `share`
configuration records, and `provider_executable`.
The share configuration is an unmarked baseline; a marked role selects the
creator configuration's text/font. Project tools must equal the selected
native configurations. Its watermark/share configuration hashes must be the
exact existing canonical SHA-256 identities; the selected cap must agree.
No arbitrary filter string, external command or caller acceptance boolean is accepted.

Use one current accepted FFV1 RGB clean master with the native owners'
existing geometry, clock, metadata and AAC-copy-or-silent restrictions.
All tools, provider executable and font are explicitly pinned. An arbitrary
MP4 file or loose frame directory cannot stand in for accepted source evidence.
The output directory must already exist at its canonical absolute path,
outside the source, tools and font. Canonicalizing a temporary path matters on
macOS, where paths such as `/var` may be ancestral symlinks.

```bash
aniflow --output json video variants plan --request selected-variants.json
aniflow --output json video variants run --request selected-variants.json --run-directory /canonical/private/new-coordinator
aniflow --output json video variants status --run-directory /canonical/private/new-coordinator
aniflow --output json video variants resume --request selected-variants.json --run-directory /canonical/private/new-coordinator
```

Plan reobserves actual parent/native plans and assets without creating
directories, locks, logs or media; it refuses occupied requested outputs.
It may hash retained source/assets and resolve existing registrations, but
launches no media tools or acquisition. Run creates exactly the fresh supplied
coordinator root. Progress comes from the existing child runtimes.
A required failed selection returns an execution error; use status on the
known coordinator root to inspect retained results. Optional failures remain
explicit and do not grant readiness.

## State and recovery

The private coordinator stores an immutable owner marker, at most 64 canonical
plan snapshots, an atomically replaced active pointer, finite per-ID state and
native children keyed by complete owner-request/native-plan binding.
The initial root inventory observation is limited to 64 entries; excess retained
metadata refuses for explicit reconciliation. These bounds are not a lifetime
disk quota or cleanup policy.

Before launch, the exact child path and immutable native selection are durable.
Each selection reports pending, running, failed or accepted. Those labels are
observations: accepted status additionally requires the current existing native
owner, exact final handoff, current source/tool/font/configuration identities,
a completed export receipt and observed mapped bytes. File presence, a saved
JSON result or a success counter cannot substitute for those checks.

Normal cancellation preserves completed child checkpoints and private work.
Resume delegates exact-compatible reuse to the existing native owner. An
incomplete native initialization refuses rather than adopting loose output.
The existing exclusive-writer discipline rejects concurrent writers without
waiting or unsafe stale-PID reclamation. A hard crash may leave a lock or
partial initialization requiring deliberate reconciliation; universal crash
recovery and hostile-process containment are not claimed.

A changed text/font/share configuration changes only its affected child
binding. Unchanged accepted siblings can be reobserved and reused. A changed
original/master cannot enter the existing root. Existing published bytes are
never replaced: a changed binding requires an explicit fresh output mapping
when its former destination is occupied. Old snapshots, children and outputs
stay retained. Adding/removing selections requires an explicit request revision;
no Cartesian combination is generated automatically.

Mapped publication copies pinned accepted bytes into a private temporary
directory on the actual output filesystem, checks reserve during copying,
and uses a same-filesystem no-replace hard link. Pending and completed receipts
permit recovery of an interrupted publication only for that exact planned
mapping and current accepted bytes. A different occupied target refuses.
The private staging copy remains retained, including on failure; no cleanup
of user paths occurs. Finite copy admission/live guards are cooperative checks,
not filesystem reservations, hard quotas or a wall-clock guarantee for blocked I/O.

## Downstream accepted selection

`accepted(root, variant_id, token)` returns an opaque `AcceptedVariant`,
which has no deserializer or public constructor. It exposes the stable role/ID,
accepted native-binding hash, shared parent binding, actual final media,
child plan and completion evidence. `recheck(token)` rebuilds the current
observation. Consumers must recheck before and after copying; private locators
are input-only and do not belong in a public package manifest.

Technical readiness does not supply full-file visual/audio approval,
destination approval, certificate trust or publication authority.
`required_ready` and `all_selected_ready` remain separate. All-new compiler,
tests, formatting, Clippy, schema-engine, native media/Mac and actual no-write
checks are **NOT RUN**. See the [qualification record](validation/aniflow-251-finite-coordinator.md).
