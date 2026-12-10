# Select a target through managed settings

Set optional upscale_target in aniflow.managed-music-video/v1:

```json
{"schema":"aniflow.upscale-target-policy/v1","width":3840,"height":2160,"mode":"exact","force_reprocess":false}
```

Or select --target-width 3840 --target-height 2160 --target-mode exact, using a
space between each long option and its value. --force-reprocess takes explicit
true/false. --no-upscale-target clears an inherited target; it may be combined
with --output-scale 2 to return to fixed scaling. Target and fixed-scale flags
cannot silently override each other. Existing output_scale remains the native
template when a target is selected; omitted targets preserve the prior defaults
and serialized field set. Any target change invalidates old resume identity.

The existing target owner requires matching oriented aspect and chooses only
supported integer2x/3x/4x scales. Exact rejects a fractional resize; minimum can
overshoot and reports the actual dimensions. Already/above-target geometry
bypasses neural work unless explicitly forced. No downscale, crop, rotation,
stretch,1x neural pass or perceptual improvement is implied.

Pure/no-tool planning leaves source geometry pending. Explicit source/storage
inspection uses the same bounded observer and shared arithmetic to report
resolved dimensions. Geometry-only reports contain no invented frame/index
digests. Accepted-frame/native target decisions still occur in the existing
recipe. A bypass has no neural estimate; native resource review retains
extraction/import/assembly/validator costs and the original source remains.

Neural execution lowers into the established native target_resolution mode.
The [conditional preparation handoff](managed-target-bypass.md) now observes
source before neural selection and can freeze a policy-only target bypass, rechecked against actual accepted frames,
when the source already meets/exceeds the target, without model acquisition.
Source schema/CLI/math/storage controls are authored, NOT RUN. Actual Mac/
model/media/storage/quality acceptance remains in the final pass.
