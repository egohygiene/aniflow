# Explicit device settings and a tiny native readiness probe

Managed settings accept `upscayl_gpu_id` (0–255, default0) and
`upscayl_tile_size` (32–4096, default32). Matching flags are
`--upscayl-gpu-id` and `--upscayl-tile-size` on managed source/preparation
commands. Higher-layer flags override project settings; default values are
omitted from serialization to retain the previous effective shape. Different
settings change the exact configuration and cannot rewrite a retained run.
The existing native contract, frame and chunk providers own these choices.

Upscayl's processor manifest now correctly declares GPU required; collection
remains GPU forbidden. There is no automatic GPU index, CPU, model or algorithm
fallback in this profile. Curated Mac sources require macOS14+ on Apple Silicon
or macOS13+ on Intel; explicit compatible manual tools remain their own choice.
Installed runtime/model files and a compiled host target are not GPU readiness.

After explicit dependency preparation, select its **exact native source recipe**
for this separately selected operation:

```sh
aniflow --output json video prepare-source gpu-probe --configuration /absolute/private/prepared/configuration.json --output-directory /absolute/private/new-gpu-probe --plan
aniflow --output json video prepare-source gpu-probe --configuration /absolute/private/prepared/configuration.json --output-directory /absolute/private/new-gpu-probe
```

Plan hashes current components and samples the prospective parent filesystem;
it creates no workspace and starts no program. The actual probe deliberately
runs inference and FFmpeg decoding, stages exact tool/model/runtime copies in
a fresh private directory, uses a generated16x16 RGB pattern and the same fixed
argv builder as frame/chunk processing, then validates and fully decodes the
selected32/48/64-pixel output. It uses no source video or download. It has a
shared finite deadline, bounded captures/PNG/report and declared scratch
allowance, storage guards, cancellation and before/after component identities.
Actual GPU/tensor/RSS memory is not measured or reserved.

The report's nested plan is the prelaunch snapshot; top-level
`native_process_started` and `probe_completed` record the completed attempt.
Only a fully checked result writes report.json. Failed work retains bounded
failure.json/evidence and is never adopted or automatically retried. Keep the
private folder: it includes dependency/model copies and local paths. No public
bundle or cleanup authority is granted. A failure's GPU/runtime/model cause
remains unproven; diagnostics give checks without inventing a device diagnosis.

A completed tiny test supports only those exact bytes/settings and that shape.
It does not identify a physical GPU, prove large-frame memory/performance,
qualify the source, establish perceptual improvement or authorize a production
run/release. Actual Mac/model controls remain deferred to Flow88.

The [CPU evaluation](work/171/CPU-ALTERNATIVE-20261210.md) retains a genuine
CPU-capable upstream candidate separately; it does not relabel Vulkan or register
an unavailable CPU backend. All code/controls here are authored, **NOT RUN**.
