# Select a clean delivery alongside finishing variants

Coordinator v3 creates an explicitly selected unbranded H264 MP4 delivery from
the same current accepted clean FFV1 archival master used by its text, share
and independent caption siblings. It delegates to the existing destination::video
owner; there is no new encoder, process runtime or acceptance database.
Keeping an archival master and creating a new delivery are different operations.

## Explicit request

Use schema aniflow.finishing-coordinator-request/v3, retain the existing project,
explicit nullable creator_text/share settings and pinned provider, and add the
required clean_delivery object. Its type is existing VideoExportConfiguration:

| Field | Selection |
| --- | --- |
| schema | aniflow.destination-video-configuration/v1 |
| tools | Exactly the same full AssemblyConfiguration as project.delivery |
| geometry | exact_aspect mode; width and height equal to the accepted master |
| allow_upscale | false |
| profile | The explicitly supplied existing manual-video destination profile |
| evaluated_on | An explicit date within the profile's declared evidence interval |

Select a project variant with role clean, a stable ID such as clean, an
independent relative output path such as clean.mp4, its required/optional
selection and explicit audio policy. Destination publication selections remain
empty in this coordinator profile. A profile is an operator-supplied requirement
declaration, not authenticated live platform policy or permission to post.

Version3 requires at least one clean selection and its exact configuration.
Without captions, retain finite-project v1 and omit caption_review. With an
independent captioned sibling, retain finite-project v2, exact caption v2
settings and the genuine accepted preview declaration described in
[master captions](master-caption-composition.md). Captions are neither generated
nor approved automatically. Combined branded-caption/share roles remain
unsupported by this version.

```bash
aniflow --output json video variants plan --request clean-variants-v3.json
aniflow --output json video variants run --request clean-variants-v3.json --run-directory /canonical/private/new-coordinator
aniflow --output json video variants status --run-directory /canonical/private/new-coordinator
aniflow --output json video variants resume --request clean-variants-v3.json --run-directory /canonical/private/new-coordinator
```

The output directory must already exist at its canonical absolute path.
The new coordinator root must be absent and disjoint from inputs, tools,
assets and mapped outputs. Planning remains read-only; run/resume delegate
only the explicitly selected native children.

## Source and output scope

The shared parent remains an accepted clean_archival_master with FFV1 RGB,
the exact requested dimensions, BT709 SDR/full range, square pixels, no
rotation, zero-origin exact CFR and existing finite source/frame/pixel bounds.
Audio remains the accepted 48 kHz mono/stereo AAC-LC packet stream or actual
source silence. No loose MP4 admission, resize, crop, padding, interpolation,
frame-rate conversion, resampling, downmix or extra lossy parent is selected.

The existing owner creates one final H264/yuv420p BT709 limited-range delivery,
with exact clock/full decode, original AAC packet preservation, faststart,
bounded metadata/container checks and its selected native/profile requirements.
Changing clean profile settings creates a new native binding; unchanged
text/share/caption child requests retain their exact previous identities.

Old requests and retained outputs are preserved. All v1/v2 JSON contracts and
serialized values remain unchanged: they omit clean_delivery and reject even
an explicitly null occurrence. Existing legacy Rust struct literals supply
clean_delivery: None. The new field is skipped during serialization when None.
Existing schemas are neither widened nor silently upgraded.

## Current acceptance and retained copies

The coordinator reobserves the actual destination native report and exact
request/plan, then uses the existing final_video handoff for destination_video.
An accepted-looking label, hash, caller declaration or file presence grants no
acceptance. The unchanged opaque AcceptedVariant API can expose role Clean only
after current native acceptance and its mapped-copy receipt/bytes both agree.

Copied mappings remain no-replace. A changed clean policy needs a fresh mapping
if the previous output is occupied; previous accepted siblings and the original
master remain retained. Existing per-variant required/optional status,
cancellation, checkpoints, exact resume and storage guards apply. Cooperative
guards are not filesystem quotas or hard preemption guarantees.

The [local media bundle](media-bundle.md) can select this accepted H264 clean
member like another finishing derivative. Integrity and native technical
acceptance remain separate from destination audio goals, genuine complete-file
visual/audio review and publication. No keys, signatures, upload, model/tool
acquisition or software release is introduced.

Eight new synthetic controls are authored. Compiler, tests, formatting, Clippy,
official schema engines, CLI/native/Mac/media/no-write and release checks are
**NOT RUN**. See the [qualification record](validation/aniflow-251-clean-delivery.md)
and [proposed ADR0039](decisions/ADR-0039-clean-delivery-coordinator.md).
