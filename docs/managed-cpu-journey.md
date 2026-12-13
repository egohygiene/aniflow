# Managed CPU operator journey

This is proposed source behavior. No build/schema/native/model/install command
was executed in this sprint, and no working Homebrew/CPU release is claimed.

## Select the backend explicitly

The existing managed-music-video/v1 configuration accepts spatial_backend:

    {
      "backend": "cpu_realesrgan",
      "selection": {
        "source": "managed",
        "catalog": "/absolute/reviewed-catalog.json",
        "catalog_sha256": "ACTUAL_CATALOG_SHA256",
        "package_id": "EXACT_REVIEWED_CPU_PACKAGE",
        "package_sha256": "ACTUAL_PACKAGE_DECLARATION_SHA256",
        "model": "realesrgan_x2plus"
      },
      "tile_size": 64
    }

This fragment belongs in spatial_backend; it is not a whole configuration.
For that model set output_scale=2, select the mandatory FFmpeg/ffprobe paths,
preserve any reviewed expected tool pins and leave inactive NCNN spatial role
settings at their defaults. Model x4plus_anime6b instead requires native4x.
An explicit upscale_target may execute only at the selected model's native scale;
an admitted already/above-target bypass skips CPU package lookup/acquisition.
Optional interpolation selects a separate managed RIFE configuration and device;
CPU spatial selection does not imply that RIFE can run without Vulkan.
The [schema](contracts/managed-cpu-selection-v1.schema.json) also defines exact
local prefix/interpreter/checkpoint pins when no managed package is available.

The compiled catalog still has no curated CPU archive. A real reviewed complete
runtime/model package with actual immutable assets/digests/licenses must exist
before managed acquisition is possible. Full-prefix/manual setup remains an
available explicit alternative. Catalog/member/receipt byte limits are finite;
oversized package metadata is refused before creating an unreadable receipt.

## Direct source CLI

The ordinary command now recognizes explicit CPU managed settings:

    aniflow --output json video music-video --source-video /absolute/original.mp4 --configuration /absolute/managed-cpu.json --plan

A plan with missing dependencies reports the existing source/dependency preview.
A byte-ready plan observes existing local/installed pins and lowers the native
configuration without taking a store writer, importing Python or acquiring
anything. No Vulkan lookup or fallback is performed.

During the final explicitly scheduled native pass, a normal --output-directory
run uses the existing preparation owner to check mandatory tools first,
acquire only the selected permitted package, freeze all dependencies/retention,
then run the ordinary source recipe. Offline/no_download requires currently
verified installed/cached data. Exact resume uses the retained native recipe
and its accepted native child checkpoints; do not rewrite a retained packet.

For Flow, keep dependency preparation and media approvals separate through
the existing prepare-source packet. The dependent Flow checkpoint carries the
same selector and exact schema snapshot; it does not choose a different model.

## Resource observation

Existing explicit source inspection/resource commands select a distinct CPU
operator/declaration profile, retaining the same bounded source and filesystem
owners. CPU2x/4x and Python prerequisites are explicit; legacy NCNN headers still
require their declared native4x. The CPU estimate is not an NCNN observation.

CPU prefix bytes stay outside each processing chunk and are recorded as declared
runtime bytes. Its checkpoint + one decoder + bounded job/script copies receive
the processing component allowance; selected package acquisition uses the
existing independent cache-demand owner. Current installed occupancy is not
subtracted from free space twice. Native CPU recovery uses the shared exact
candidate/copy/checkpoint disk formula. GPU id is null for CPU and selected tile
is the CPU tile.

These reports remain advisory and nonauthoritative: no Python import/inference,
measured tensor/RSS peak, true full native quality/ABI/license/offline qualification,
space reservation, output reuse or cleanup permission follows.
The actual CPU native run independently checks full frames, clocks, model/runtime
and conservative disk bounds.

## Current-run remaining capacity and temporal limits

The existing video prepare-source remaining command now selects a distinct CPU
report family from the exact retained preparation and current source run. It
reuses native accepted-checkpoint observation; only currently reusable CPU chunks
receive a single logical future-copy deduction. Native resume still revalidates
independently and may require its conservative fresh allowance. This is not
permission to adopt loose frames, clean retained bytes or reserve disk space.

CPU-to-RIFE uses the original clock with distinct CPU spatial bindings and a
versioned derived assembly carrier. Current full CPU and RIFE inputs/outputs are
reobserved before assembly. Combined RIFE fresh/remaining capacity is now
source-authored in distinct complete report families, including separate cache
policies and2x-frame assembly. Only spatial native chunks earn credit; full
future RIFE remains charged. These are logical declarations, not measured
capacity, native acceptance or retry/physical peak guarantees. See
[CPU RIFE source bridge](cpu-rife.md) and
[remaining capacity](cpu-remaining-resources.md).

The read-only [CPU package author](cpu-package-authoring.md) can describe an
already-supplied complete prefix/model layout and exactly matching ZIP. Byte
correspondence does not qualify a runtime or publish a curated bundle. Final
intended-host/Passionate testing, audit/refactor/polish and coordinated releases
stay at the end.

## Private package setup

The [CPU authoring guide](cpu-package-authoring.md#save-an-installable-local-catalog-packet)
now provides explicit cpu-package-prepare and local cpu-package-install commands.
They save exact catalog bytes and use the existing managed store for a supplied
current-host ZIP without public upload or network transport. Installation does
not execute Python/model code, activate a package or establish qualification.
The real complete licensed runtime/checkpoint remains a required input; no
curated archive or working Homebrew/CPU release is claimed.
