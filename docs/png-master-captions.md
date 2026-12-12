# PNG logo plus supplied captions

This is the explicit caption request v4 / operation v4 / master-report v3
profile. It extends the existing caption owner and native media adapters.
Its source, contracts and ten focused controls are authored; compilation,
schema engines, tests and native rendering are **NOT RUN** for this checkpoint.

Select a currently accepted clean FFV1 RGB/BT709 archival master, a reviewed
SRT delivery from the existing manual-lyrics owner, one exact TrueType/OpenType
font file and one pinned static RGBA8 PNG. No lyric detection, font discovery,
image generation or automatic approval occurs. Original video and the independent
clean master remain unchanged.

[Closed synthetic request](contracts/examples/caption-request-v4.example.json)
shows all selected settings. Replace synthetic paths/digests with your actual
accepted subjects. PNG and caption settings must select identical pinned
FFmpeg/ffprobe tools, CRF18/medium and an explicit metadata policy. Logo corners
are initially top-left/top-right; captions are bounded single-line bottom cues.
Static glyph/global-metric allowances and a 16-pixel minimum gap reject oversize
or overlapping layouts. They do not prove shaping, appearance or readability.

Use the existing long-form command family:

```text
aniflow video captions preview-plan --request png-captions.json
aniflow video captions preview-run --request png-captions.json --output-directory /absolute/separate/previews
aniflow video captions preview-status --run-directory /absolute/actual/preview-run
```

The run command reports its actual run directory; use that directory for status.
Inspect the generated combined PNG samples. Create your manual declaration
using the existing [caption review instructions](caption-delivery.md) and the
actual returned context/subject digests. Selected frames authorize candidate
generation only. A plain-caption, text-branding or stale PNG preview supplies
no authority for this profile.

```text
aniflow video captions delivery-plan --request png-captions.json --preview-run-directory /absolute/actual/preview-run --declaration my-preview-review.json
aniflow video captions delivery-run --request png-captions.json --preview-run-directory /absolute/actual/preview-run --declaration my-preview-review.json --output-directory /absolute/separate/deliveries
aniflow video captions delivery-status --run-directory /absolute/actual/delivery-run
```

The existing preview-resume/delivery-resume commands require the same requests,
subjects and review. Planning creates no render/approval. It still reads and
hashes current accepted source, SRT, font, logo and native tool identities.

Both native paths use source input 0, source metadata/optional copied AAC input
1 and the bounded decoded PNG input 2. They use the same fixed overlay/color/
caption graph. Cues live in private UTF-8 files with expansion disabled; caller
text and paths never become filter grammar. Preview adds only a selected-frame
sink; final delivery performs one H264 encode directly from the master.
It preserves an actually silent source or the exact admitted AAC identity.
Native final source/clock/audio/full-decode/container/metadata checks remain
required by their existing owners, with no claim of lossless pixel identity.

Coordinator request v7 / project v6 selects `watermarked_captioned`
with `creator_image` and a genuine combined caption review. Optional independent
PNG-only, clean and clean-share siblings reuse the same accepted parent.
The reviewed source/asset/tool/preview bindings remain mandatory. Existing
coordinator v1–v6 and caption v1–v3 cannot contain the new extension, even null.

This checkpoint does not admit PNG-caption sharing through legacy share v2.
Image-share is a separate following checkpoint. Multiline reflow, bottom-logo
collision solving, arbitrary filters, soft-track player qualification, final
creative/audio/platform approval and broader packaging remain in #299/#302.
No current release, native host compatibility or visual approval is established.

The explicit [v9 coordinator](png-caption-share-coordinator.md) also authors
combined PNG-caption sharing with independently selected existing native
siblings. Legacy profiles and their genuine review bindings remain unchanged;
all new native/compiler/creative qualification remains deferred.
