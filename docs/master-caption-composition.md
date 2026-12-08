# Caption an accepted clean master directly

The explicit caption v2 profile applies reviewed supplied lyrics to the current
accepted clean FFV1 master and creates one independent H.264 delivery.
It uses the existing caption, assembly, geometry, process and validation owners.
The original video and clean archival master remain unchanged; no intermediate
clean H.264 encode is required.

## Select the source and supplied lyrics

Start with a current accepted `clean_archival_master` artifact: FFV1 RGB,
BT.709 SDR/full range, square pixels, no rotation and a zero-origin exact CFR
clock. Geometry and finite source/frame/pixel bounds must fit the existing
owners. Audio is the original accepted 48 kHz mono/stereo AAC-LC packet stream,
or an actually silent source. No trim, frame-rate conversion, audio reencoding,
implicit downmix or automatic transcription is selected.

Supply your SRT through the existing
[manual lyrics](manual-lyrics-cli.md) and
[reviewed lyrics delivery](recipe-lyrics-delivery.md) workflow.
The caption request names the exact accepted lyrics run and delivery;
an arbitrary loose SRT file does not replace their words/timing review.
The lyric delivery extent must equal the complete selected master interval.
The operator-declared lyrics/audio relationship remains separate from any
acoustic or singing-accuracy claim.

## Explicit v2 records

Use `aniflow.caption-request/v2` with the existing request fields:
`video_run_directory`, `artifact_id`, `lyrics_run_directory`,
`lyrics_delivery_directory` and `configuration`.
Configuration must be `aniflow.caption-configuration/v2`,
`mode: burn_in`, explicitly pinned native settings and an explicit
delivery-metadata policy. Paths are finite normalized absolute UTF-8 paths;
existing source/assets must remain canonical and symlink-free.
On macOS, canonicalizing paths matters because locations under `/var` can
have ancestral symlinks.

The existing style remains bounded:

| Selection | Scope |
| --- | --- |
| Font | One explicitly pinned static TTF/OTF, at most 16 MiB; no family discovery |
| Font size | 8..128 pixels |
| Bottom margin | At most 4,096 pixels and below frame height |
| Colors | Six hexadecimal foreground and box color digits |
| Box opacity | Integer 0..255 |
| Preview cue indices | Zero to eight unique selections within 0..63; empty uses first/middle/last |
| Lyrics | 1..64 plain cues, each at most 512 characters/four lines; no rich markup |

Existing exact millisecond-to-CFR ceiling mapping determines visible frame
intervals. Header/hash font admission proves neither glyph coverage, font
licensing, shaping, player behavior nor readability. Check the actual rendered
preview and complete final candidate.

## Preview, then supply an actual review

The existing CLI carries the new profile through its request schema.
Plan resolves current source/carrier/font/tool identities without rendering.
Run and resume use the existing native runtime. The example directories are
placeholders for canonical private paths; use the actual run directory returned
by each native command.

```bash
aniflow --output json video captions preview-plan --request master-caption.json
aniflow --output json video captions preview-run --request master-caption.json --output-directory /canonical/private/preview-runs
aniflow --output json video captions preview-status --run-directory /canonical/private/preview-runs/ACTUAL_RUN
```

Inspect those selected rendered frames. A supplied `ManualReview` must approve
their exact current context and subject hashes; keep its real reviewer and
decision separate from native acceptance. No command fabricates this approval.
A rejected, changed or stale declaration cannot authorize delivery.

```bash
aniflow --output json video captions delivery-plan --request master-caption.json --preview-run-directory /canonical/private/preview-runs/ACTUAL_RUN --declaration supplied-preview-review.json
aniflow --output json video captions delivery-run --request master-caption.json --preview-run-directory /canonical/private/preview-runs/ACTUAL_RUN --declaration supplied-preview-review.json --output-directory /canonical/private/caption-runs
aniflow --output json video captions delivery-status --run-directory /canonical/private/caption-runs/ACTUAL_RUN
aniflow --output json video captions delivery-resume --request master-caption.json --preview-run-directory /canonical/private/preview-runs/ACTUAL_RUN --declaration supplied-preview-review.json --run-directory /canonical/private/caption-runs/ACTUAL_RUN
```

Preview recovery uses `preview-resume --request ... --run-directory ...`.
Changed source, SRT, font, style, renderer, tools or review binding require
explicit reconciliation/new intent rather than stale accepted reuse.
Private native work and failed candidates remain retained. The existing
exclusive-writer/checkpoint discipline governs concurrency and recovery;
hard-crash locks or partial initialization can require deliberate review.
Reserve monitoring is cooperative, not a filesystem reservation, lifetime quota
or hard preemption of blocked I/O.

## Add the independent captioned variant

The [finite coordinator](finishing-coordinator.md) uses explicit
`aniflow.finishing-coordinator-request/v2` with
`project.schema: aniflow.finishing-variants-request/v2`.
Select role `captioned` and the exact project caption settings. Its new
`caption_review` object contains `preview_run_directory` and the supplied
`declaration: ManualReview`. Caption settings must match the project's native
delivery settings and use caption configuration v2. Text/share siblings can
remain independent descendants of that same accepted clean parent.

```bash
aniflow --output json video variants plan --request selected-variants-v2.json
aniflow --output json video variants run --request selected-variants-v2.json --run-directory /canonical/private/new-coordinator
aniflow --output json video variants status --run-directory /canonical/private/new-coordinator
aniflow --output json video variants resume --request selected-variants-v2.json --run-directory /canonical/private/new-coordinator
```

The coordinator binds the exact caption native plan, current accepted preview
and declaration before launch. Caption-specific changes affect its child
binding; unchanged accepted text/share children retain their own bindings.
Existing mapped bytes are never overwritten. Accepted downstream handles still
require current owner acceptance, exact mapped bytes and fresh reobservation.

Only the independent captioned role is added. Soft mux from the FFV1 master,
branded-captioned variants and caption-share combinations remain unsupported.
Legacy H.264 caption v1, including its selected soft-mux path, remains separate.
Its wire/schema fingerprints are not upgraded silently. Legacy finite-project
and finishing containers reject caption configuration v2; non-caption
coordinator v1 keeps the caption-review field absent.

## Observe exact acceptance

The public SDK retains `preview_plan/run/resume/status` and
`delivery_plan/run/resume`. `delivery_report` remains the legacy report API;
`master_delivery_report` returns
`aniflow.caption-master-delivery-report/v1`, containing delivery report v2
plus actual metadata/container evidence. `observe_delivery` selects the
existing report family without adding a tag to legacy serialized results.

The master profile uses the same selected range/geometry/caption program for
preview and the one final encode, exact video/movie timescales, original AAC
packets, full decode, metadata/MP4-container agreement and faststart gates.
The accepted `captioned_delivery` remains a destination-copy artifact.
A sampled preview decision authorizes candidate generation only; full-file
visual/audio review, publication and optional proof stages remain separate.

All new compiler, tests, formatting, Clippy, schema/continuity engines,
actual no-write, native/media/Mac and creative qualification are **NOT RUN**.
See the [source and qualification record](validation/aniflow-253-master-caption-composition.md).
