# Explicit managed CPU source preparation

Set spatial_backend to a closed record with backend cpu_realesrgan, selection,
and optional tile_size (default64). Omission retains Vulkan defaults and existing
serialized request identities. Explicit upscayl_vulkan is also available.
No backend changes after a failure.

Selection source local carries exact python executable/version/SHA-256, complete
runtime prefix fingerprint/site-packages, supported model, local weights path
and SHA-256. Selection source managed instead carries a pinned local catalog,
catalog SHA-256, exact package id/package SHA-256 and supported model. The
existing managed store owns all actual permitted artifact acquisition,
verification, receipt, cache and retention; no pip/package manager is invoked.

CPU requires output_scale equal to its selected native2x/4x model, tile32..512,
finite native CPU resources, and no conflicting upscayl/rife role settings, GPU,
target-resolution policy or interpolation. The latter combinations remain
explicit follow-through. Never keep stale NCNN settings while selecting CPU.

## Preparation and readback

Use the existing video prepare-source plan/run/status interface and
managed-source-preparation-request/v1. The ordinary request's configuration is
the updated managed-music-video/v1 family. Planning reads/hashes selected local
policy/files and reports byte readiness; it never creates a store or runs a
Python/model/media process.

Explicit preparation checks mandatory FFmpeg/ffprobe8.0.1 first, freezes default
paths/cache, resolves only the selected CPU dependency set, and lowers an ordinary
source-music-video-recipe/v1 with upscale.mode=cpu_realesrgan. Actual
network/cache writes remain controlled by allow_download, offline/no_download
and the existing acquisition cancellation/limits. A source-only preparation is
not a media approval.

The immutable prepared packet carries an optional CPU resolved binding. Legacy
packets omit that field. Readback reobserves the exact catalog/package receipt,
full runtime membership/content, interpreter, checkpoint, original video,
mandatory tools and resulting native configuration. It never reselects today's
default model/cache/paths or performs transport. Managed packages retain the same
configuration-scoped reference; lifecycle checks are read-only and do not
authorize cleanup.

CPU output/protection covers the full runtime prefix, checkpoint, selected
catalog and managed roots. A changed dependency, mixed CPU/NCNN binding, forged
ownership, source or prepared configuration refuses reuse.

The direct managed music-video convenience route is added by the next dependent
checkpoint; the frozen native configuration already uses the established native
source recipe. No curated CPU package/asset/checksum is invented. Real ABI/
relocation/license/offline/native/performance/RSS/quality and release checks
remain final existing gates. All builds/tests/schema/native/install execution
in this sprint remains NOT RUN.

## Portable schema closure

Managed settings now inline the existing exact mandatory-tool pin definition.
Previously its tool_pins reference required an additional prerequisites schema
that the two-resource Flow snapshot did not register. CPU selection definitions
are also local. The only other resource required by the settings snapshot stays
the existing temporal selection schema; no hidden network schema load is added.
This is source reference alignment, not an executed schema-engine pass.
