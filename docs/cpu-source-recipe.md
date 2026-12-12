# CPU source-video recipe

Explicit native recipe upscale mode cpu_realesrgan now composes the existing
fixed extraction → accepted import/repair → native CPU chunks → original-clock
assembly chain. There is no second workflow/checkpoint engine, automatic backend
fallback, fabricated NCNN evidence or completion file.

Use the ordinary source-music-video-recipe/v1 document. Its indexed recipe
selects upscale.mode=cpu_realesrgan with the exact cpu-upscale-configuration/v1
settings. CPU import pins and bounds must match the preparation importer.
The source continues to use the existing FFmpeg/ffprobe8.0.1 extraction and
assembly settings. The checkpoint/runtime/model prefix remains explicit.

Proposed source command shapes, **not executed in this sprint**:

    aniflow --output json video music-video --source-video /absolute/original.mp4 --configuration /absolute/cpu-source.json --plan
    aniflow --output json video music-video --source-video /absolute/original.mp4 --configuration /absolute/cpu-source.json --output-directory /absolute/private-runs
    aniflow --output json video music-video --source-video /absolute/original.mp4 --configuration /absolute/cpu-source.json --resume-run-directory /absolute/exact-recipe-run
    aniflow --output json video music-video-status /absolute/exact-recipe-run

Planning reads/hashes existing selected files and leaves downstream plans
pending until predecessors have current native acceptance. It never imports
Python, runs FFmpeg, installs a package or creates a media run.

Each native CPU child uses the existing exact-plan new-run/resume API, fixed
same-run chunks/collector and full decoded PNG checks. The recipe binds CPU's
own cpu_frames/cpu_index ports and each original ordinal/digest before ordinary
assembly. Current source/config/runtime/model changes refuse reuse. Partial,
foreign or loose frames/reports do not become acceptance.

The final assembly is the established lossless master + separate H264 delivery
with original rational clock and selected AAC/silence policy. Existing native
source completion, finishing navigation and selected variant owners consume
that master through current recipe/assembly acceptance.

CPU-to-RIFE and CPU target-resolution policy are deliberately not inferred by
this profile. Select no interpolation. The existing NCNN remaining-storage
credit adapter explicitly refuses CPU; native CPU chunk status/resume and
its conservative disk admission remain available. CPU-specific remaining credit,
temporal bridge, actual ABI/host/quality/offline/performance and final package/
license/release qualification remain retained Flow171 work.

All compiler/build/tests/fmt/lint/schema/native/model/media/host/CI/install/
release execution remains deferred and NOT RUN. Proposed ADR0060 is unratified.
