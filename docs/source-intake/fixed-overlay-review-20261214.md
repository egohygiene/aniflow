# Fixed-overlay prototype: private source review

Owner: Flow #171 A19, retaining former Aniflow #304. Reviewed December 14, 2026.
The owner-held original package was inspected privately, including every Python
module, packaging metadata, README and calibration provenance. No source, image,
video, audio, calibration coordinates or private archive locator is copied here.

## Exact inspected subject

The preserved v0.1.0 package is 30749 bytes, SHA-256
`cabf6354878d31e34f143c658c40ebdd02b917e71cff3ba39a5510a8e9ae7e89`. Nested ZIP members were decoded in memory with
bounded member/expanded-size checks and CRC verification. Source-file identities
are retained in [the technical inventory](fixed-overlay-source-inventory.json).
This identifies the reviewed bytes; it is not a result of running that code.

The package contains five Python modules, a pyproject, README and two calibration
assets. It contains **no dependency lockfile, LICENSE, COPYING or NOTICE file**.
Packaging declares Python >=3.10, setuptools >=68, NumPy >=1.26,<3 and
Pillow >=10,<13. FFmpeg/ffprobe and libx264 are discovered from ambient PATH.
Those declarations are not an exact resolved environment or redistribution grant.

## What it adds beyond existing processors

The unique behavior is finite multi-scale signed-edge template correlation and
inverse blending under a stationary translucent-white overlay assumption.
The generic frame/whole-video processor boundaries provide execution and output
ownership; they do not supply this detector or inverse-blend algorithm.

The prototype separates a similarity score from attempted reconstruction, allows
an explicit region and opacity strength, rejects near-opaque unstable inversion,
streams RGB8 frames and refuses an existing final output. These are useful
experimental references. A similarity score is not a probability or authorship
decision; compression, non-white foregrounds, shadows, gamma, scaling, motion and
changing opacity invalidate its calibration.

Its video path deliberately resamples to nominal CFR, encodes RGB8-derived
H264/YUV420p, keeps at most one original audio stream and limits it to rendered
duration. It does not preserve arbitrary VFR/HDR/high precision, extra streams,
chapters or all metadata. Tool versions/content are unpinned; decode/capture,
working-space and whole-run budgets do not match the production owner contract.
The source contains direct-child cleanup, not evidence of universal descendant
reaping or bounded blocked-pipe/kernel behavior. No post-publication independent
complete media acceptance is supplied by this package.

## Intake disposition

**Retain this exact prototype as a private experimental reference; do not copy or
install it as a supported Aniflow provider.** This closes the source-inspection
question for A19, not a retained restoration or creator-watermark feature.

The concrete reasons are missing explicit source/calibration redistribution
terms and lock, source-specific calibration, documented residual artifacts, and
a video path incompatible with the production timing/audio/precision contract.
No separate processing engine or dependency is justified by this intake.
The generic processor boundary remains available if a separately scoped,
licensed and qualified adapter is later selected. That would require exact
source/tool/template/settings identities, synthetic control/bypass candidates,
finite resources/cancellation, full original clock/audio acceptance and real
visual review. It is not silently adopted or enabled here.

The archived README's earlier numerical and preview results remain historical
claims of their original subjects. No installation, dependency resolution,
Python execution, probe, media processing, model call or current visual check
was performed. Originals and every archive byte remain unchanged.
