# Compose creator text and captions in one master encode

The explicit branded caption profile combines a reviewed supplied-SRT caption
program and selected creator text directly from the accepted clean FFV1 master.
The existing caption/media/runtime owners keep the same source, clock, AAC,
metadata, decode and native acceptance gates. It creates one H264 delivery,
without consuming an earlier branded or captioned lossy encode.

## Select the combined request

Start from the [synthetic field-shape example](contracts/examples/caption-request-v3.example.json),
then replace every synthetic path and digest with actual current local evidence.
The example is not accepted media, a usable font or a review declaration.

Use aniflow.caption-request/v3. Its caption configuration remains the existing
aniflow.caption-configuration/v2 BurnIn profile with pinned font/style/native
tools. Add creator_text using the existing closed creator-watermark
Configuration. Its tools must exactly equal the caption settings; the current
creator profile requires H264 CRF18/medium and explicit metadata policy.

Choose top_left or top_right creator placement explicitly. The normal bottom-right
Incompris preset is unchanged for ordinary branding; this combined profile
refuses it instead of silently moving it above the captions. Creator text,
font, opacity, margins and style remain explicit existing typed selections.
No arbitrary FFmpeg filter, font-family discovery or automatic transcription
is added.

The two exact static SFNT font files must fit the existing bounded inspector;
they are pinned separately and remain private native inputs. Header/cmap/global-metric inspection is finite source admission,
not font licensing, shaping or visual qualification.

## Supported layout and current review

The initial profile requires one line per cue, with the existing supplied-word,
authored-timing and full-source extent bindings. It does not wrap, clip, reflow,
offset or truncate cues to force them to fit.

Static font allowances keep creator text at the selected top side and captions
at the bottom. Admission requires mapped codepoints, supported static cmap
formats 4/12, bounded global metrics, room for the declared outline/box and a
gap of at least 16 pixels. A rejected layout needs explicit smaller selected
text or differently authored cues. Static bounds do not establish final glyph
shaping, readability or a complete-file creative decision.

Use the existing preview-plan/run/status commands with the combined request.
Inspect the rendered combined preview, then supply a genuine ManualReview
bound to its exact current subject/context. Plain-caption or creator-only
preview approval does not approve this different combined image.

```bash
aniflow --output json video captions preview-plan --request combined-caption-v3.json
aniflow --output json video captions preview-run --request combined-caption-v3.json --output-directory /canonical/private/previews
aniflow --output json video captions preview-status --run-directory /canonical/private/previews/ACTUAL_RUN
aniflow --output json video captions delivery-plan --request combined-caption-v3.json --preview-run-directory /canonical/private/previews/ACTUAL_RUN --declaration supplied-combined-review.json
aniflow --output json video captions delivery-run --request combined-caption-v3.json --preview-run-directory /canonical/private/previews/ACTUAL_RUN --declaration supplied-combined-review.json --output-directory /canonical/private/deliveries
```

Use the actual native run paths returned by the commands. Source, lyrics, either
font, text, style, layout, tools or review changes require current compatible
evidence. No declaration is synthesized to authorize delivery.

The same selected program handles both preview and final delivery:
existing master range/geometry conversion, creator text, then captions,
followed by the existing single H264 encode and final native checks.
Original FFV1/master bytes and selected AAC packets stay retained.

## Finite variants and downstream observation

Coordinator v4 with finite-project v3 explicitly selects watermarked_captioned.
Supply the exact caption settings, creator configuration identity and combined
caption_review. Independent clean, creator-only and share siblings remain
separate selected outputs of the same master. Select clean_delivery only when
the clean role is requested.

One combined review is not reused for a plain-caption sibling in this initial
profile; select that independent workflow separately. Caption-share, combined
branded-caption-share and master soft mux remain unsupported.

The public branded_delivery_report API observes
aniflow.caption-master-delivery-report/v2 containing caption delivery v3 and
actual scoped metadata evidence. observe_delivery selects the report family.
The coordinator's unchanged opaque accepted-variant handle still requires
current native request/preview/declaration/plan and exact mapped output bytes.

## Versioned contracts

The new repository-local records are caption request/operation/preview report/
preview completion/delivery report v3, metadata-bearing master delivery wrapper
v2, finite project request/plan v3, and coordinator request/plan/status v4.
The caption configuration remains v2. Old schema bytes are not rewritten.
See the [contract index](contracts/README.md) for the exact registered resources.

## Compatibility and acceptance limits

Legacy caption request/operation fields omit creator_text when absent and reject
its presence even null. Existing v1/v2 schemas, configuration fingerprints,
preview contexts and unselected provider ports remain unchanged. Previous
coordinator v1/v2/v3 behavior remains explicit; the clean-delivery v3 profile is
not silently widened.

Native technical acceptance, copied-file integrity, genuine complete-file
visual/audio review and publication authority remain separate. Current static
source/JSON/readback inspection does not qualify a host, font or encoded video.
Compiler, tests, formatting, Clippy, official schema/continuity engines,
CLI/native/Mac/media/operator and release checks are **NOT RUN**.

See the [source and qualification record](validation/aniflow-253-branded-master-captions.md)
and [proposed ADR0040](decisions/ADR-0040-branded-master-captions.md).
