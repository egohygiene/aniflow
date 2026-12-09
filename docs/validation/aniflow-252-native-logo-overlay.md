# #252 native creator PNG overlay source checkpoint

This record describes functional source at
[c3d5f328d0ec5fc439504e22f1c76cdf818697eb](https://github.com/egohygiene/aniflow/commit/c3d5f328d0ec5fc439504e22f1c76cdf818697eb),
based on cf7e25321fa5f173a534480bb55de03307b3e6a9. It is a source checkpoint,
not executed native evidence. Later registration/examples/control inventory
must retain its own actual revision rather than be attributed to this pin.

The additive creator_watermark::image API and video watermark image-intent,
image-plan, image-run, image-resume and image-status commands reuse the existing
creator/native Pipeline v3 owner. New image request/binding/intent/operation/
report v1 documents remain distinct from the existing text family. A private
concrete text/image enum selects existing or image-specific behavior without a
new public polymorphic operation wrapper.

Source inspection covers:

- Exact current assembly/recipe-owned clean FFV1 RGB/BT.709 parent, unchanged
  canvas/full rational frame clock and optional copied 48 kHz AAC-LC mono/stereo.
  Arbitrary raw media and recursive branded parents refuse.
- Exact regular local PNG bytes, declared dimensions, bounded CRC/order/color
  chunk inspection, static noninterlaced RGBA8 admission, 16 MiB and 2048-axis
  limits. The explicit sRGB/straight-alpha intent does not prove measured color.
- Mandatory complete request style; Rust default width 20%, width-relative
  margins 2%, bottom-right placement and 100% global opacity. Per-pixel alpha
  remains active. No-clipping safe-area admission preserves the master canvas.
- Fixed private PNG/raw-RGBA filenames and a frozen typed scale/color/alpha
  filter program. Paths and asset contents never become caller filter grammar.
- Native complete one-picture PNG decode with exact RGBA dimensions, byte count
  and SHA-256; private snapshot and decoded bytes rechecked around encoding.
- Required pinned FFmpeg version/filter support and decoder success, one final
  H.264 encode, exact picture/audio timing and packets, explicit metadata/
  container policy, faststart, full output decode and ordinary native acceptance.
- Source/asset/component/configuration/native-plan freshness before resume and
  accepted readback; current completion derived through the existing final-video
  owner rather than a filename, Complete count or supplied accepted flag.
- Existing actual-private-work filesystem admission, reserve monitoring,
  cancellation and retained partial attempts; original clean master retained.
- Separate text v1 wire/style/argv selection. The existing 4% text default is
  preserved; image defaults do not alter it.

Relevant immutable source:
[image API](https://github.com/egohygiene/aniflow/blob/c3d5f328d0ec5fc439504e22f1c76cdf818697eb/src/creator_watermark/image.rs),
[asset binding/filter](https://github.com/egohygiene/aniflow/blob/c3d5f328d0ec5fc439504e22f1c76cdf818697eb/src/creator_watermark/image/asset.rs),
[clean-parent intent](https://github.com/egohygiene/aniflow/blob/c3d5f328d0ec5fc439504e22f1c76cdf818697eb/src/creator_watermark/image/intent.rs),
[shared concrete selection](https://github.com/egohygiene/aniflow/blob/c3d5f328d0ec5fc439504e22f1c76cdf818697eb/src/creator_watermark/native.rs),
and [native media path](https://github.com/egohygiene/aniflow/blob/c3d5f328d0ec5fc439504e22f1c76cdf818697eb/src/video_assembly/media/creator_watermark.rs).

**NOT RUN:** Rust compiler, rustfmt, Clippy, unit/integration/CLI controls,
official JSON Schema/continuity engines, actual FFmpeg/ffprobe/PNG/media
execution, native Mac/platform checks, appearance/audio review, CI and
release qualification. No source-control count or static inspection is a passing
test. The later source inventory adds thirteen authored controls: eight image
asset/request/source controls, two CLI parser controls, one fixed image argv
control and two legacy text-selection wire/configuration/manifest controls.
All thirteen remain NOT RUN. Five new closed image contracts are registered,
with one synthetic request example and additive machine command names.
Bounded JSON/local-reference inspection resolves 258 local references,
retains exact i64 literal text and canonical root IDs; no schema engine ran.
The initial c3d5f functional pin predates these controls/registration and the
exact-owner window definition repair. The actual assembled revision is
[bc81adebe5ddbef03007f1a43b998188066ec22f](https://github.com/egohygiene/aniflow/commit/bc81adebe5ddbef03007f1a43b998188066ec22f)
(tree94da93a7d664387712f9c0f166d932146f3d724f), on open
[draft291](https://github.com/egohygiene/aniflow/pull/291). Root inspected its
source/helper/control/contract delta with no definite blocker in that limited
static scope. All30 assembled files matched exact immutable blob readbacks;
fifteen additions/fifteen modifications preserve1607 unrelated main blobs and
all existing schema bytes except the additive machine command envelope.
This later metadata-only update records actual PR and source evidence.

Future qualification needs real supported PNG/filter/decoder success, alpha/
edge/placement/color inspection on representative master sizes, complete
clock/AAC/metadata fidelity, changed or malformed asset refusal, unsupported
build refusal, interruption/resume and storage behavior. Generated PNG structures,
substitute executables or fabricated reports can establish only their specific
test seam after execution; they do not prove native rendering or visual quality.

The structural PNG reader does not decompress IDAT during intent/plan. A valid
header/CRC/hash is not a successful decoder observation. Complete decoded RGBA
hashes establish exact bytes observed by that native path, not source color
truth, authorship, asset rights or aesthetic approval. Metadata acceptance keeps
its actual inspected scope; signal marks and credential authenticity are not
newly proven.

Resource limits remain cooperative, with no hard kernel-I/O preemption, OS
quota, global retained-history bound or native-quality guarantee. Technical
acceptance and saved evidence remain subject to current producer/asset checks.
Creative review stays awaiting and publication authority stays none.

[Issue #252](https://github.com/egohygiene/aniflow/issues/252) remains open for
integration and actual operator/native/visual acceptance. Coordinator logo
selection, logo share variants, caption/logo combination and logo previews
remain unsupported here. #251/#253/#254 retain their own composition profiles;
#212 and [flow #88](https://github.com/egohygiene/flow/issues/88) retain complete
pilot/suite qualification. ADR-0042 remains proposed with null approval. No
download, private-media operation, key use, upload, tag or release is performed
by this source documentation.
