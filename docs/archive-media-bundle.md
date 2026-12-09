# Archive and reviewed-SRT media bundles

Use this explicitly selected profile to copy the current accepted clean FFV1
archival master, a recipe's reviewed SRT, or both into a local integrity bundle.
You may also select current accepted finishing variants. The original files and
their native/private evidence remain in place.

The existing `video bundle plan|create|status` and four v1 contracts keep their
original selected-H264 behavior. This profile uses
[request v2](contracts/media-bundle-request-v2.schema.json) and
`video bundle archive plan|create|status`; it does not silently widen a v1
request or change an old packet's identity.

## Prepare current inputs

An existing initialized, current finishing coordinator is required even for
master-only or SRT-only packets. The coordinator's active plan supplies the
exact original/master native parent and selected configuration authority.
Planning this packet creates no coordinator, derivative, render, review or
native acceptance. No H264 child must have run when no derivative is selected.

Set include_archival_master to true to copy the native clean master to the fixed
relative archive/clean-master.mkv slot. This is the exact accepted lossless
FFV1 archival master, not a renamed H264 delivery or source video. The copy
retains original bytes, picture/audio clocks and the native metadata scope.
Destination loudness goals and genuine full-master visual/audio approval remain
pending; optional per-variant audio receipts do not qualify this master.

To include sidecars/lyrics.srt, select reviewed_srt.recipe_run_directory.
The existing indexed or source recipe must be complete and already have a
current [recipe-lyrics attachment](recipe-lyrics-delivery.md). Prepare the SRT
and supply separate word and timing reviews through those existing owners
beforehand. Select a nonempty SRT carrier; empty exports refuse rather than
become nominal lyric members. No text detection, generated review, alignment,
export or implicit attachment is performed here.

Both the recipe completion and its actual accepted assembly child must equal
the coordinator's exact clean-parent handoff. Existing recipe/manual owners
recheck the original audio, recipe intent, assembly, review records, delivery
receipt, selected export and current exact SRT bytes. The sidecar delivery
extent must equal the complete accepted picture/audio union. Unsupported
origins/extents refuse; cues are never shifted, clipped or regenerated.
Detached lyrics for another recipe cannot be adopted by matching file presence
or caller-provided hashes.

An SRT selection intentionally copies its authored words into public/.
Leave reviewed_srt null to keep them private. The public manifest records only
allowlisted identity/clock/review digests, conversion-loss count/kinds and carrier
omission enums. Raw native requests, reviewer records, free-form loss details,
local paths and richer unselected text carriers remain private. Current review
records are source-bound attestations; this tool does not independently
authenticate the reviewer or approve typography, player appearance or publishing.

## Run the explicit profile

Start with the [synthetic request example](contracts/examples/media-bundle-request-v2.example.json).
Use an empty selected_variant_ids list for master/SRT-only output. At least one
of include_archival_master or reviewed_srt must be selected; an ordinary
H264-only bundle uses the existing v1 profile. Per-variant final_audio_qc entries
remain optional current complete-final-file observations, not live measurements.

```sh
aniflow --json video bundle archive plan --request archive-bundle.json
aniflow video bundle archive create --request archive-bundle.json --bundle-directory /absolute/new/archive-bundle
aniflow --json video bundle archive status --bundle-directory /absolute/existing/archive-bundle
```

The root must be new, have an existing canonical parent, and remain disjoint
from the coordinator, clean parent, native children, recipe/manual workflow,
selected input files and QC evidence. The initial storage owner is the existing
Unix backend; this checkpoint does not qualify Windows or other native hosts.

```text
archive-bundle/
  private/
    request.json
  public/
    variants/                  # exactly the selected H264 copies, possibly empty
    archive/
      clean-master.mkv         # only when explicitly selected
    sidecars/
      lyrics.srt               # only when explicitly selected
    bundle.json
```

**Share only the validated complete public/ directory.** Keep the full root and
private/request.json local. public/ is an allowlisted inventory, not new metadata
sanitation or proof that encoded tags/credentials/signals are absent. Explicit
public metadata fields and selected SRT words are intended public content.
No fonts, models, private reports, review declarations, proof keys, certificates
or unselected carrier files are copied.

## Integrity and remaining gates

The existing pinned-copy, nofollow/create-new, destination reserve,
synchronization and atomic no-clobber marker helpers serve both profiles.
The logical budget includes all selected files, actual private request bytes
and a bounded 2 MiB manifest allowance. It does not measure allocated blocks,
COW savings, reserve space permanently or preempt kernel I/O.

The writer publishes public/bundle.json last after exact membership/hash,
current parent/variant/recipe/review/QC and private-request checks. A missing
marker is incomplete; loose master/SRT files never grant accepted completion.
Failure retains media/request copies for inspection. Owned temporary marker
metadata may be removed. A commit can remain when cancellation is observed
after marker publication. Status, rather than process exit alone, determines
the current integrity state.

Completed observation requires the original native coordinator and producer/
recipe/manual/QC evidence to remain current. Altered reviews, source clocks,
master bytes, exports, native acceptance or membership invalidate the packet.
Unexpected files, symlinks, altered manifest paths and unresolved writer state
refuse rather than repair or adopt a packet. Use a fresh root after inspection
of incomplete work; this profile adds no generic resume/cleanup engine.

Integrity covers only the explicitly selected subset. It does not prove every
required variant exists, establish destination goal matches or set
publication_ready/native_qualified true. Final creative/audio/visual review,
proof adoption, account posting, release tagging and publishing remain separate.

The [plan](contracts/media-bundle-plan-v2.schema.json),
[manifest](contracts/media-bundle-manifest-v2.schema.json),
[status](contracts/media-bundle-status-v2.schema.json) and
[validation scope](validation/aniflow-255-archive-reviewed-srt.md) retain those
boundaries. All authored controls and compiler, schema-engine, native/Mac/media,
operator, CI and release checks remain NOT RUN for this source checkpoint.
