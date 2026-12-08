# Visible creator text watermark

The creator watermark entry makes one H.264 MP4 delivery with selected visible
text, while retaining the accepted clean archival parent. It uses ordinary
Pipeline v3 execution, native media validation and accepted checkpoints. The
watermarked delivery is a separate artifact; this entry does not create a second
clean H.264 encode.

Prepare a bounded JSON [request](contracts/creator-text-request-v1.schema.json)
with the accepted source run and exact artifact ID, pinned FFmpeg/FFprobe,
explicit delivery metadata policy, pinned static font and selected text. Paths
are explicit normalized absolute local paths. The request document is at most
64 KiB. Select the current executable as provider_executable.

```sh
aniflow --output json video watermark intent --request watermark.json
aniflow --output json video watermark plan --request watermark.json
aniflow video watermark run --request watermark.json --output-directory /absolute/existing/output-parent
aniflow video watermark resume --request watermark.json --run-directory /absolute/existing/watermark-run
aniflow --output json video watermark status --run-directory /absolute/existing/watermark-run
```

intent reads current accepted source evidence and the pinned font. plan also
checks current component identity and resolves the ordinary native pipeline.
Neither renders, creates a run nor proves drawtext availability. run requires a
separate existing canonical output parent, admits configured working-space and
free-space reserves, and creates a new run. resume requires the same exact
source, font, text, style, metadata policy and pinned processing profile;
changed intent needs a new run. status reobserves accepted completion rather
than treating a retained report or a Complete count alone as authority.

The initial source is an accepted clean archival FFV1 master owned by the
existing assembly/recipe handoff. It must have a supported zero-origin constant
frame clock, 1..100,000 frames, even dimensions in the existing 2..8192 profile,
square pixels, zero orientation and full-range RGB/BT.709 properties. Optional
audio must be 48 kHz AAC-LC mono or stereo and is copied with exact packet,
configuration and timing identity checks. Arbitrary raw MP4 adoption, recursive
watermark parents, implicit audio conversion and alternate social-video profiles
are outside this source profile.

The default text helper selects Incompris at the bottom right. Size uses 400
basis points of output width, or 4 percent, rounded down: a 1920-pixel-wide
video resolves to 76 pixels. The earlier 350-basis-point reference is retained
as history. Both horizontal and vertical margins use 200 basis points of width,
or 2 percent. Foreground is white at 4500 opacity basis points, or 0.45; box and
outline are disabled by default. The four corners, bounded size/margins,
opacity, colors, box and outline settings are explicit typed options. Resolved
font size must remain within 8..512 pixels and the font-metric planning
allowance must fit the selected safe area.

Supply a pinned single-face static TTF or OTF font of at most 16 MiB. Text is one
nonempty line with nonzero selected foreground opacity, at most 512 UTF-8 bytes and 128 Unicode characters.
Control characters and Unicode line/paragraph separators are refused. Font
inspection checks consistent selected cmap format 4/12 mappings and global
metrics. These are planning checks; they do not establish shaping, language
coverage, actual glyph placement or visual approval. Review the actual rendered
candidate separately. Font-family discovery, image overlays and automatic
font redistribution are not part of this entry.

Rendering uses a fixed drawtext program, fixed private font/text filenames,
literal UTF-8 text files and expansion=none. Caller text and font paths never
become filter grammar. The filter identity includes the program, exact font
and text identities, and geometry; a downstream share encode can bind the same
frozen overlay across both passes.

The current native output profile is H.264 CRF 18, medium, yuv420p, BT.709,
square pixels, zero orientation and faststart MP4 with an explicit metadata
policy. The pinned FFmpeg build must provide drawtext; native execution probes
that capability and refuses an incompatible build. Output completion requires
current source/output identity, exact clock and optional audio packet
preservation, metadata/container checks, full decode, filter/asset identity and
ordinary layered acceptance. Private provider work uses the actual work
filesystem for storage admission and periodic reserve checks. Cancellation,
low space, drift or failed media validation preserves completed accepted work;
retained attempt work is separate from a successfully accepted delivery.

Intent, operation and private evidence contain local paths, selected text and
font facts. Publish the selected media artifact rather than these working
documents. The report keeps creative review awaiting and publication authority
none. A visible creator label does not establish authorship, cryptographic
provenance, Identity adoption, upload approval or a tool release.

See the [intent](contracts/creator-text-intent-v1.schema.json),
[operation](contracts/creator-text-operation-v1.schema.json),
[report](contracts/creator-text-report-v1.schema.json) and
[validation limits](validation/aniflow-252-creator-text-watermark.md).
Compiler, tests, schema engines and native Mac/GPU/media/visual qualification
remain NOT RUN in this checkpoint. Source inclusion is not native qualification.
