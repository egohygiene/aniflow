# Plan a finite set of finishing variants

`music_video_recipe::finishing::variants` adds the read-only #251 planning
foundation over one currently accepted clean archival master. It creates no
media or run directory and does not launch extraction, Upscayl, RIFE, native
tools, acquisition, sample renders or downstream tools.

```sh
aniflow video finishing plan-variants --request project.json
aniflow --output json video finishing plan-variants --request project.json
```

The versioned `aniflow.finishing-variants-request/v1` declares a finite list of
1..16 outputs. The CLI uses the same library planner; it has no run, resume,
approval or force switch. Existing standalone finishing, caption, metadata and
destination commands remain independent.

## Select exactly the wanted outputs

The request selects `video_run_directory`, `original_source_id` and
`master_artifact_id` from current native final-video acceptance. The selected
original must be a nonempty single video input; the independent master must
have the `clean_archival_master` role. An arbitrary file or authored handoff
cannot supply acceptance. The original lineage and exact master/checkpoint
identity remain in the private plan. Neither is an output variant.

Use an independent absolute `output_directory` outside the accepted run.
Each selected output has a stable lower-case ID, role, required/optional flag,
relative `.mp4` path, explicit audio policy and selected destinations.
Paths use portable ASCII components; traversal, reserved device names,
case-insensitive collisions, file/directory collisions, existing targets and
noncanonical existing ancestors are refused. Planning reserves no path;
execution will still need the native owner's no-overwrite checks.

The finite roles select these combinations only when explicitly listed:

| Role | Visible branding | Captions | Share budget |
| --- | --- | --- | --- |
| `clean` | off | off | off |
| `watermarked` | selected | off | off |
| `captioned` | off | selected | off |
| `watermarked_captioned` | selected | selected | off |
| `clean_share` | off | off | selected |
| `watermarked_share` | selected | off | selected |
| `captioned_share` | off | selected | selected |
| `watermarked_captioned_share` | selected | selected | selected |

There is no Cartesian expansion. For example, an explicit list may contain
clean + watermarked, clean-share + watermarked-share, one standalone
`rooted-share.mp4`, or only clean. Multiple roles cannot map to the same path.
Global preset settings do not enable an omitted role or read its font/lyrics.

This synthetic configuration illustrates clean + watermarked-share selection.
Replace paths and tool pins with current accepted/pinned inputs. The watermark
and share configuration digests are declared future-owner references, not
admitted settings or a claim that #252/#254 can execute today.

```json
{
  "schema": "aniflow.finishing-variants-request/v1",
  "video_run_directory": "/private/project/accepted-recipe",
  "original_source_id": "source_video",
  "master_artifact_id": "lossless_master",
  "output_directory": "/private/project/variants",
  "delivery": {
    "schema": "aniflow.video-assembly-configuration/v1",
    "ffmpeg": {
      "executable": "/private/tools/ffmpeg",
      "version": "8.0.1",
      "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    },
    "ffprobe": {
      "executable": "/private/tools/ffprobe",
      "version": "8.0.1",
      "sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    },
    "delivery_crf": 18,
    "preset": "slow"
  },
  "watermark_owner_configuration_sha256": "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
  "share": {
    "owner_configuration_sha256": "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
    "exclusive_maximum_bytes": 105000000
  },
  "variants": [
    {
      "id": "clean-delivery",
      "role": "clean",
      "required": true,
      "output_path": "rooted-clean.mp4",
      "destinations": [],
      "audio": "preserve_exact"
    },
    {
      "id": "branded-share",
      "role": "watermarked_share",
      "required": false,
      "output_path": "rooted-watermarked-share.mp4",
      "destinations": ["tiktok"],
      "audio": "preserve_exact"
    }
  ]
}
```

Delivery quality, exact tool pins and configured byte/resource envelopes reuse
`AssemblyConfiguration`. Selected captions reuse `FinishingCaptions` and
`CaptionConfiguration`, with current reviewed-lyrics, complete interval and
pinned-font observations. Native caption previews and separately supplied
decisions remain required. Existing captions accept H.264 delivery inputs;
this planner does not conceal an extra lossy encode to adapt a clean master.

The initial audio choices preserve exact accepted audio or require an already
silent source. They never silently drop, resample, downmix or reencode audio.
Only the existing manual TikTok video destination identifier is admitted;
audio destinations and live platform qualification are separate owners.
An empty destination list supports a standalone derivative intent.

## Shared work and invalidation

The plan retains one exact accepted master and requests no extraction or
upscaling. It keeps three identities separate:

- The project digest covers the complete selected inventory and observations.
- A media binding covers the common original/master and only that variant's
  selected filters, encode/audio policy, share settings and final metadata.
- The output/review binding additionally covers its stable ID, required status,
  output mapping and destination selections.

Branding identity changes affect branded media bindings. Caption/font/reviewed
lyrics changes affect captioned bindings. Share budget/policy changes affect
share bindings. Original source/master/checkpoint or common encoding changes
affect their descendants. Changing an output mapping leaves encode identity
stable. These identities describe compatible intent; they are not accepted
checkpoint reuse or permission to adopt a loose file.

Compatible encode groups omit output paths/IDs and final metadata remux. They
describe where one final encode could serve separately owned outputs. The
fixed operation order is selected branding, captions, color/invisible-mark
preparation, one final encode, selected metadata mux, omitted credentials,
final validation and separate final-file review. Share roles declare two passes
with the same filter-chain identity in both. A jointly branded share never
plans an intermediate branded H.264 generation; an explicitly selected branded
standalone sibling remains its own requested output.

## Honest pending work

Every output retains required/optional status, ordered owner/review needs and a
retained-output upper bound. Share bounds are exclusive: a 105,000,000-byte cap
permits at most 104,999,999 final bytes. Actual final bytes/hash remain null.
Peak working space, pass logs, retries, candidates and measured free-space
admission remain pending the native finishing owners; configured limits and
retained-output sums are not measured resource admission.

This read-only planner supplies no variant runner or accepted state. The
separate [finite coordinator](finishing-coordinator.md) now composes the supported
text/share native owners while preserving this planner's original wire contract. #252 owns actual visible branding and portable font/capability admission;
#254 owns share-rate budgeting, two-pass/retry argv and complete-file cap
acceptance. The coordinator's bounded text/share composition, cancellation/resume,
selective accepted-child reuse, required-failure aggregation and exact mapped
copy evidence are authored source. Master-to-caption fusion, broader combinations
and executed native/consumer qualification remain #251/#253 follow-up work. Color, invisible
marks and credentials are explicitly omitted, with reasons, rather than
silently enabled or qualified. Existing successful siblings must remain native
owner evidence when those continuations are implemented.

An already admitted exported-video entry remains future finishing-owner scope;
this first planner requires current original/clean-master acceptance and never
requires a new upscale run merely to plan siblings from that master.
flow owns cross-tool orchestration and publishing. This module invokes no sibling
source, creates no approval, chooses no license/key, and processes no real media.

The authored Rust/parser/schema checks are source evidence until actually run.
[#64](https://github.com/egohygiene/aniflow/issues/64) is closed as superseded;
[#251](https://github.com/egohygiene/aniflow/issues/251) retains this workflow,
[#212](https://github.com/egohygiene/aniflow/issues/212) retains aniflow acceptance,
and [flow #88](https://github.com/egohygiene/flow/issues/88) owns the final suite pass.
Native/consumer acceptance, real tool/device/GPU/media qualification and
the known alignment cancellation/start-marker failure remain explicit. No
release, signing, upload, publication or actual operator decision follows.
