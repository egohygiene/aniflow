# Finish an existing MP4

An ordinary MP4 can enter the finishing path through an explicit native import.
It does not need frame extraction, upscaling, RIFE or a model. The source remains
unchanged. Aniflow creates a retained FFV1 RGB8 MP4 intermediate, then the ordinary
finishing coordinator can create clean H264, creator-text/PNG, manual-SRT and
share variants. FFV1 is an archival intermediate; use a selected H264 destination
or share copy for ordinary playback.

This is authored source awaiting the deferred automated/native/Mac sweep.

## Request and finite admission

Copy [the inert example](contracts/examples/source-video-import-request-v1.example.json)
to a private local request. Replace the source, native Aniflow executable and
FFmpeg/ffprobe8.0.1 paths and hashes with real values. The example hashes are
synthetic, not downloadable artifacts. Select `aac_stream1` or `no_audio`;
supply an explicit metadata policy and realistic disk/time/output bounds.

Initial native scope: H264 YUV420p8, limited BT709 with declared primaries/transfer/
matrix/range, progressive square unrotated display, even dimensions2..8192,
zero-origin exact CFR1..100000frames, video stream0 and optional AAC-LC48k
mono/stereo stream1. Unknown color, HDR/10-bit/VFR, unexpected tracks/chapters/
programs and unsupported orientation refuse. Existing H264 coded padding is
checked against actual displayed frames. No new crop, trim, frame-rate conversion,
audio normalization or AAC encode is performed.

YUV-to-RGB8 conversion is explicit and can round. FFV1 preserves that converted
RGB8 result; it does not restore original quality. Every source RGB8 frame under
the fixed conversion must match the new master's decoded RGB8 frame. AAC packet
payload/configuration/timing and complete video/audio clocks must match.

## Commands for the later verification session

```sh
aniflow video import-source intent --request /absolute/private/import.json
aniflow video import-source plan --request /absolute/private/import.json
aniflow video import-source run --request /absolute/private/import.json --output-directory /absolute/private/imports
aniflow video import-source status --run-directory /absolute/private/imports/ACTUAL_RUN
aniflow video completion /absolute/private/imports/ACTUAL_RUN
```

Use the actual run directory printed by the native runtime. If interrupted,
resume that directory with the same exact source/settings/tools:

```sh
aniflow video import-source resume --request /absolute/private/import.json --run-directory /absolute/private/imports/ACTUAL_RUN
```

Intent and plan inspect local identities without launching FFmpeg. Run performs
the native observations and retains private recovery evidence on refusal.
Status rechecks current native plan, source/tools, outputs, report, checkpoint and
acceptance. An authored JSON report or copied raw MP4 cannot substitute for them.

## Continue into finishing

Use [finishing from an export](finishing-from-export.md) with the accepted import
run as `exported_run_directory`, `imported_archival_master` as
`exported_artifact_id`, and `source_video` as `original_source_id`.
Keep clean delivery, branding/caption/share selections explicit. The existing
4%-of-width creator-text defaults and strict less-than105000000byte share policy
remain with their respective owners. Caption review is against the exact imported
master, SRT, font and configuration; import never manufactures that approval.

Clean here means no newly added finishing. A watermark or caption already baked
into the source remains in every derivative. The raw source's history, rights,
creative quality, ownership and proof are not certified by native admission.
