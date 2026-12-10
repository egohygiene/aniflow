# Selected SDR .cube master finishing

A master-finishing request v2 (top-level schema
`aniflow.master-finishing-request/v2`, configuration schema
`aniflow.master-finishing-configuration/v2`) can explicitly select profile
`aniflow.master-finishing-profile/v2`, precision
`bt709_sdr_yuv444p8_lut_gbrp16_to_bgr0`, and a required `lut3d` record:

```json
{
  "schema": "aniflow.master-finishing-profile/v2",
  "processing_precision": "bt709_sdr_yuv444p8_lut_gbrp16_to_bgr0",
  "lut3d": {
    "file": "/absolute/private/look.cube",
    "sha256": "<actual SHA256 of the supplied file>",
    "byte_count": 1234,
    "size": 17
  }
}
```

The placeholder digest and byte count must be replaced with observations.
The optional existing `spatial` and `color` records retain their fixed order:
denoise/deband/sharpen, numeric color, then supplied LUT. There is no automatic
look selection. A v2 profile requires a LUT; legacy v1 refuses any LUT field,
including null. Its serialized shape, filter and original contract bytes remain unchanged.
LUT intent/operation/report/observation envelopes use v2 and a separate
configuration-schema identity; legacy native locks keep their v1 reference.

The asset must be a regular nonsymlink file, at most4MiB, static ASCII3Dcube
grid2..33, exactly N³ RGB triples with values0..1. Optional domain headers
must state0..1. A1Dshaper, HDR/over-range/custom domain, unknown directive,
extra/missing sample or nonfinite value is refused. This is a finite SDR
subset. Supply assets whose license permits your intended use.

Intent reads/hashes/parses exact selected bytes without launching FFmpeg.
Execution snapshots the file as private `look.cube` and uses fixed
`lut3d` arguments. Paths and caller filter programs never enter that graph.
The original and copy are reobserved before and after rendering; existing
status/resume binds the same request and current original. Keep the selected
LUT available while retaining a resumable run.

Source admission remains8-bit BT709 SDR. Restoration and numeric color use
the existing YUV444P8 step; the LUT uses full-range GBRP16 tetrahedral
interpolation, then existing RGB8 FFV1 output. This does not restore source
precision or establish linear-light/OCIO/HDR support. Original AAC payload,
channels, packet clock and complete video clock retain existing acceptance.

This is authored source, **NOT RUN**. Parser/asset/filter/version controls are
authored; compiler/native/FFmpeg/host/color-usefulness/cancellation/recovery
qualification and genuine candidate review remain pending. See
[master finishing](master-finishing.md) and the [proposal](decisions/ADR-0056-pinned-master-lut.md).
