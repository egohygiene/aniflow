# Check managed source prerequisites

Run this explicit observer before preparing models or processing a video:

```sh
aniflow --output json video prepare-source doctor --request /absolute/private/request.json
```

The request and optional user/project/explicit flags use the same resolution
as preparation. The source path must have the required absolute shape but the
video, models and cache need not exist. Select exact tools with
`--ffmpeg-executable` and `--ffprobe-executable`; bad explicit paths never fall
back to PATH. Both tools must report exactly 8.0.1, matching current native
admission. A floating Homebrew `ffmpeg` installation may provide another
version. This observer neither installs FFmpeg nor claims a published tap.

The versioned report has exactly two tool observations: unavailable,
probe_failed, version_mismatch or compatible. Inspect `all_tools_compatible`;
receiving a report is not a claim that its tools are compatible. A pin declares
required version 8.0.1; `observed_version` is the separately parsed actual
banner. Unknown/malformed banners remain mismatches. No raw tool output is
copied into diagnostics. The result includes local paths and is private.

Only direct `-version` calls use the existing capture owner, with a shared
30-second cooperative deadline and 64 KiB per stdout/stderr stream. It checks
pins before/after calls, cancellation and capture bounds, clears ambient
runtime settings and creates no application scratch. Selected executables are
trusted code. There is no source decoding, download, service start, model/GPU
probe, recipe execution or qualification. Ordinary `resolve`, `plan`, status
and lifecycle keep their read/hash-only behavior.

Matching versions do not prove native libraries, supported codecs/filters,
Vulkan devices, selected source admission, available disk or successful
outputs. The actual managed source run and final Mac acceptance still check
those domains separately. CPU fallback is not implemented for the curated
Upscayl Vulkan profile. RIFE is a separately selected optional stage.

Source and synthetic protocol controls are authored, **NOT RUN**. Compiler,
tests, native host/media/model and release checks remain deferred to Flow #88.

## Automatic prerequisite gate on execution

Explicit managed preparation and source-entry execution now invoke the same
observer before any managed asset acquisition. The later native recipe is
checked against those exact pins; replacing either executable during model
preparation refuses instead of accepting its new hash with a stale banner.
Ordinary plans and retained status/lifecycle never invoke this gate. The
native runtime still checks actual tool versions and media on execution.

An optional [explicit tool binding](ffmpeg-tool-binding.md) now supplies expected
byte pins in managed settings. A changed bound executable reports
`pin_mismatch` before that changed code is launched; deliberate rebind/clear is
separate from normal discovery. Legacy/default settings omit the guard and
retain their existing shape. All new executable/native controls remain NOT RUN.
