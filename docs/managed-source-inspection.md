# Inspect a source before expensive upscaling

```sh
aniflow --output json video prepare-source inspect --request /absolute/private/request.json --output-directory /absolute/project/.cache/aniflow/runs --output-scale 2
```

This is explicit native FFprobe observation through the existing bounded
source/storage owner. It reads/hashes the source and observes prospective
workspace filesystems; it creates no application run directory, acquires no
models and starts no extraction, upscale or encoding. The output's nearest
existing parent must be accessible. Scan defaults are 120 seconds and 64 MiB
aggregate capture; select finite `--preflight-timeout-milliseconds` and
`--preflight-capture-bytes` when necessary. RIFE remains outside this storage
profile and refuses rather than disappearing from the calculation.

The new wrapper preserves the existing v1 storage report in `storage` and
adds separate `advice`. It binds the exact managed settings/report digests.
Findings explain requested dimensions, per-frame and full-frame-set PNG
allowances, grouped filesystem shortfalls, pending dependencies and the
per-generated-video output cap. The library exposes the same pure projection
as `managed_experience::preflight::advice::assess`.

The RGB24 full-video number is a reference, **not a prediction or bound for
FFV1/H.264 output**. A 512 MiB cap below that number is a warning; actual
compression may fit or exceed the cap. PNG arithmetic is also a planning
allowance, not measured PNG bytes. No finding changes scale, compression,
audio, model or limits automatically. Review `--maximum-video-output-bytes`,
`--maximum-output-frame-bytes`, `--maximum-total-frame-bytes`,
`--maximum-output-pixels` and `--maximum-working-bytes` together with capacity.
A larger cap can substantially increase declared storage demand.

Timing/storage observations do not establish full native source compatibility.
The supported extraction profile still requires current MP4/MOV clock/audio,
even unrotated progressive square-pixel geometry and explicitly tagged opaque
8-bit BT.709 SDR. A color tag is not proof of actual mastering; never relabel
HDR or other unsupported source bytes to bypass admission. Unsupported cases
need a separately chosen conversion and review, preserving the original.

Use the [exact-tool doctor](managed-source-prerequisites.md) for version checks.
Curated Upscayl needs a working Vulkan GPU, with no automatic CPU fallback.
Installed files and this report do not prove device/codec/filter compatibility.
Managed cache costs, optional finishing and repeated retained failures remain
separate; observations reserve no disk and grant no cleanup/reuse permission.

Ordinary plan and `--storage-preflight` v1 behavior remain unchanged. No source
snapshot, decoded-pixel/media acceptance or native qualification is created.
All new controls are authored, **NOT RUN**, pending the final suite sweep.
