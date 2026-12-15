# ADR-0064 — Keep full-master temporal candidates shot-isolated

- Status: Proposed; accepted_at: null; source integration is not ratification.
- Date: 2026-12-14
- Owners: Flow171 A9, inherited Aniflow300/256/106.
- Scope: Existing master-finishing, media process and pipeline-v3 owners.

Select bounded FFmpeg8.0.1 deflicker and/or atadenoise explicitly.
The caller declares strictly increasing cut ordinals. Each shot runs serially
through a fresh native filter instance; temporal state never crosses a declared
cut. Shots shorter than the selected maximum window refuse rather than inventing
a bypass. An undeclared cut is not detected or certified by this profile.

Retain the exact clean parent unchanged. Snapshot ordinary source/tools/LUT and
profile identities; charge a finite aggregate segment-byte cap plus existing
master work. A conservative two-window buffer calculation is admission only,
not total RSS enforcement. Existing per-tool timeout and cancellation/storage
guards remain; bounded serial work does not claim syscall preemption.
No arbitrary filter/shell, output-path, model/cloud or unrequested fallback.

Use explicit eight-bit or sixteen-bit YUV444 SDR intermediate arithmetic.
Both start from RGB8/full BT709 and finish as FFV1 RGB8. Sixteen-bit filtering
cannot create missing source precision, approve color, enable HDR/linear-light,
or silently route through an eight-bit-only filter. That branch excludes
spatial/numeric-color effects; an optional already-compatible pinned CUBE can
still follow the temporal transforms.

Full-duration reassembly uses existing exact clock/audio/geometry/metadata/
decode/MP4 owners. A fixed typed clock expression restores the already-admitted
zero-origin CFR grid after private shot trims; independent final observation
must match every original frame interval and original AAC packets. No rate,
duration, cut index, interpolation, audio filter or clean-master promotion occurs.
Per-segment hashes record native-time observations; later accepted status checks
the final media/report/current parent, not fresh segment execution.

V1/v2 wire forms/schema bytes and ordinary operations keep their meanings.
V3 explicitly selects temporal and its precision. Rust struct literals for
public Profile and Report need temporal: None / temporal_evidence: None when
retaining old behavior; this source migration is not called Rust source compatible.
No package version or stable release is invented.

Actual endpoint/motion/hold/pulse/linework/skin/color/audio/resource/native/host/
cancellation/resume and current tool-filter qualification remain unperformed.
Proposed status grants no creative approval or optional-feature waiver.
