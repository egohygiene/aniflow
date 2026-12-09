# Visible creator PNG watermark

The image entry creates one branded H.264 MP4 from a current accepted clean
archival master. The clean FFV1 parent remains retained separately. This entry
does not create a second clean H.264 delivery.

Prepare a complete bounded [request](contracts/creator-image-request-v1.schema.json)
with the accepted source run/artifact ID, exact local FFmpeg/ffprobe pins,
explicit delivery metadata policy, current provider executable and selected PNG.
Request JSON is closed and at most 64 KiB; embedded paths are normalized absolute
local paths. Keep source, asset, tool and output locations disjoint.

```sh
aniflow --output json video watermark image-intent --request logo.json
aniflow --output json video watermark image-plan --request logo.json
aniflow video watermark image-run --request logo.json --output-directory /absolute/existing/output-parent
aniflow video watermark image-resume --request logo.json --run-directory /absolute/existing/logo-run
aniflow --output json video watermark image-status --run-directory /absolute/existing/logo-run
```

image-intent reads current accepted source evidence and checks the PNG's pinned
bytes, bounded structure and placement. image-plan also resolves the existing
native pipeline and exact components. Neither command renders, creates a run,
decodes the PNG or proves that the selected FFmpeg build supports the filters.
image-run creates a fresh native run beneath a separate existing canonical
output parent. Use the run location returned by execution for resume/status.
image-resume requires the same current source, PNG, placement, metadata and
processing profile. Changes require a new run. image-status reobserves current
accepted completion; an incomplete run or a retained report alone is insufficient.

## Prepare the PNG

Select one static, noninterlaced, 8-bit RGBA PNG with straight alpha, at most
16 MiB and 1..2048 pixels on each axis. Supply its exact file SHA-256 and exact
width/height. RGB-only, palette, grayscale, 16-bit and animated PNGs are outside
this profile. The bounded chunk allowlist also refuses unsupported metadata,
including ICC/text chunks, invalid CRCs/order, conflicting supported color
declarations and trailing data. This entry never rewrites the supplied asset.

Set color_intent to srgb and alpha_mode to straight. These are explicit input
declarations, not measured color truth. Compatible sRGB/gamma/chromaticity/cICP
and square-pixel declarations are checked when present; untagged samples still
need the explicit sRGB declaration. Native execution must decode one complete
RGBA picture and retain its exact decoded-byte identity before final encoding.

The public JSON request requires every style field. The Rust ImageStyle default
is a convenience for code constructing that complete style:

| Style field | Default | Supported selection |
| --- | --- | --- |
| position | bottom_right | bottom_right, bottom_left, top_right, top_left |
| width_basis_points | 2000, or 20% of video width | 100..5000, or 1..50% |
| margin_x_width_basis_points | 200, or 2% of video width | 0..2000 |
| margin_y_width_basis_points | 200, or 2% of video width | 0..2000 |
| opacity_basis_points | 10000, or 100% global opacity | 1..10000 |

Global opacity multiplies the PNG's existing per-pixel alpha. A default 100%
setting retains that transparency; it does not make transparent pixels opaque.
Logo width and both margins round down from video width. Height preserves the
declared PNG aspect ratio with nearest-integer rounding. The complete logo plus
the selected safe margins must fit the unchanged canvas; an oversized result
refuses instead of clipping. A 1920-pixel video with the default width selects
a 384-pixel logo width. Review actual visibility, edges and placement separately.

## Accepted source and output

The source is an existing assembly/recipe-owned clean FFV1 archival master,
with supported zero-origin constant frame clock, 1..100,000 frames, even admitted
geometry, square pixels, no rotation and full-range RGB/BT.709 properties.
Optional audio is exact 48 kHz AAC-LC mono or stereo; silent input remains silent.
Arbitrary raw MP4 adoption, recursive branded parents, audio conversion and
implicit source normalization are outside this entry.

The fixed private program scales the PNG with Lanczos, converts its declared
sRGB transfer into BT.709 and applies straight-alpha composition to the clean
master. Fixed private filenames and typed numeric choices keep user paths out
of filter grammar. The binding hashes the exact PNG, geometry and filter
program. No shell or caller-supplied filter expression is used.

The existing delivery owner performs one final H.264 CRF 18/medium encode with
yuv420p, BT.709, square pixels, zero orientation, faststart and the selected
metadata policy. Native acceptance requires complete picture clocks, exact
copied AAC packet/configuration/timing identity where present, scoped metadata/
container checks, full output decode and current source/output/asset bindings.
The pinned FFmpeg 8.0.1 build must provide the required format, zscale, scale,
colorchannelmixer and overlay filters and successfully decode the PNG. Missing
capabilities or failed media validation refuse; no renderer fallback is selected.

Private work uses the existing native owner's finite storage admission,
destination reserve checks, cancellation and retained attempts. These are
cooperative checks, not OS quotas or permanent storage reservations. Publish the
selected media rather than private requests/reports, which contain local asset
and source locators. Completion retains native-qualified false, creative review
awaiting and publication authority none.

## Scope and next steps

This is the standalone image API and CLI. Coordinator logo selection, logo/share
composition, combined caption/logo output and logo previews are not implemented
by this checkpoint. The separate [text entry](creator-text-watermark.md) retains
its existing v1 contracts, 4% text size, style and command behavior.

The public library is creator_watermark::image with intent/recheck,
bind/filter/recheck_binding, plan/run/resume, observe and completion.
See the [binding](contracts/creator-image-binding-v1.schema.json),
[intent](contracts/creator-image-intent-v1.schema.json),
[operation](contracts/creator-image-operation-v1.schema.json),
[report](contracts/creator-image-report-v1.schema.json) and
[validation limits](validation/aniflow-252-native-logo-overlay.md).

The implementation and controls are authored; compiler, tests, formatting,
schema engines, native/Mac/media/visual checks, CI and release qualification
remain NOT RUN. An accepted native technical result would still require genuine
full-candidate appearance and audio review before publishing.
