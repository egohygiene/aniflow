# Explicit self-contained OCIO SDR LUT preparation

Flow171 A9 source continuation, December14,2026. Optional; clean export and the
existing numeric/pinned-LUT finishing profiles retain their behavior.

The public `master_finishing::ocio` SDK prepares a native OpenColorIO LUT and
returns an ordinary `master_finishing::lut::CubeLut`. Rendering stays in the
existing full-master finishing v2 pipeline, preserving original master/bypass,
complete frame/audio clocks and independent candidate/native/creative review.
This operation does not render or modify source media.

## Selected upstream and license

The fixed CLI profile was inspected from OpenColorIO **2.3.2**, immutable commit
[`fa521922c96644c375e82ef76a9712229761999c`](https://github.com/AcademySoftwareFoundation/OpenColorIO/tree/fa521922c96644c375e82ef76a9712229761999c).
The [ociobakelut source](https://github.com/AcademySoftwareFoundation/OpenColorIO/blob/fa521922c96644c375e82ef76a9712229761999c/src/apps/ociobakelut/main.cpp)
and [BSD-3-Clause license](https://github.com/AcademySoftwareFoundation/OpenColorIO/blob/fa521922c96644c375e82ef76a9712229761999c/LICENSE)
were read, not compiled or executed. No upstream source is copied into Aniflow.
No tool/library/asset is downloaded, bundled, installed or implicitly selected.

Select an actual independently prepared binary with exact bytes and declared
2.3.2 identity. The source CLI has no fixed version-query operation in this
profile, so `native_version_verified` remains false. Binary/config pins do not
attest loaded dynamic libraries, ABI/license closure or a working Mac package.

## Request and commands

The [closed request schema](contracts/ocio-bake-request-v1.schema.json) requires
the exact tool pin; current config file/hash/byte count; explicit input/output
space names; a declared encoded unit-SDR boundary; timeout at most120seconds;
working allowance at most1GiB; and selected minimum free space.

```sh
aniflow --output json video master-finish ocio-plan --request /absolute/private/ocio.json
aniflow --output json video master-finish ocio-bake --request /absolute/private/ocio.json --output-directory /absolute/private/new-ocio-result
aniflow --output json video master-finish ocio-status --pin /absolute/private/ocio-pin.json
```

The bake result is a pin object; retain that exact object, not the CLI envelope,
as `ocio-pin.json` for status. Plan reads only selected bytes. Bake explicitly
creates a new private output, copies config/tool snapshots, runs fixed direct
arguments and writes the acceptance receipt last. Existing or partial directories
are never adopted/retried. The existing isolated process owner supplies bounded
stdout/stderr, shared remaining deadline, cancellation and process handling.
Storage allowances are logical accounting plus minimum-free checks, not a quota
or hard RSS guarantee; cooperative checks cannot preempt blocked kernel I/O.

The actual argv is:

```text
--iconfig input.ocio --inputspace SELECTED_INPUT --outputspace SELECTED_OUTPUT --format iridas_cube --cubesize 17 --stdout
```

## Compatible scope

Config is at most64KiB, ASCII YAML profile2 with at most64 color spaces,
32 levels and8192 nodes. Color-space names use bounded ASCII names, including
spaces. A finite non-file transform set is admitted: ColorSpace/View/Rule,
Matrix, Exponent, Group, Range, Log/LogAffine/LogCamera, ExponentWithLinear,
FixedFunction and Builtin transforms. Native OCIO owns actual color semantics.
External/file/unknown transforms, nonempty search paths/environment, context
substitution, anchors/aliases and unsupported root properties are refused.
The profile can therefore bake compatible self-contained SDR configurations;
it does not claim arbitrary external OCIO project support.

The existing CUBE parser requires a17-cubed, finite unit-domain/unit-range
3D RGB result, red varying fastest. Unsupported shapers, over-range data,
diagnostics or a different grid fail without clamping or fallback.
The declared spaces do not prove perceptual intent or scene-linear/HDR fidelity.
Other precisions and temporal/full-color evaluation remain retained work.

Status reads exact receipt, payload, config/tool snapshots and LUT relationships,
without a new native call or requiring the original config/tool to remain at
their old external locations. It does not refresh ABI, runtime/color or creative
qualification. Use the returned LUT in an explicit normal master-finishing v2
request; the original clean master remains the control candidate.

Four admission/argument/contract controls are authored, **NOT RUN**. Compiler,
schema engine, native bake, known-color/bypass/quality, host/ABI, dependency and
release qualification all remain required in the final pass.
