# aniflow public contracts

## Explicit sampled automatic SDR look preparation

The additive [automatic-color-v1 bundle](automatic-color-v1.schema.json) defines
closed request/plan/report/receipt/pin/inspection records. Actual native sampling
prepares a global candidate LUT and ordinary master-finishing request; it never
renders, approves or changes a default. Existing master/LUT wire contracts stay
unchanged. See [guide](../automatic-sdr-look.md); all executable/native/visual
checks remain NOT RUN and the remaining Flow171 A9 scope stays retained.

## Reviewed sampled vision (#257)

Explicit selected native PNG advice composes current reference/final-video
authority, supplied exact-image/deployment sharing declarations, bounded local
vision-capable model inputs and exact citations. Existing record-only v1
packets/templates/provider behavior remain unchanged. Ten new closed contracts:
[amv-vision-request-v1.schema.json](amv-vision-request-v1.schema.json),
[amv-vision-runtime-v1.schema.json](amv-vision-runtime-v1.schema.json),
[amv-vision-packet-v1.schema.json](amv-vision-packet-v1.schema.json),
[amv-vision-preparation-v1.schema.json](amv-vision-preparation-v1.schema.json),
[amv-vision-candidate-v1.schema.json](amv-vision-candidate-v1.schema.json),
[amv-vision-v1.schema.json](amv-vision-v1.schema.json),
[amv-vision-telemetry-v1.schema.json](amv-vision-telemetry-v1.schema.json),
[amv-vision-result-v1.schema.json](amv-vision-result-v1.schema.json),
[amv-vision-provider-v1.schema.json](amv-vision-provider-v1.schema.json),
[amv-ollama-vision-result-v1.schema.json](amv-ollama-vision-result-v1.schema.json).
Disabled [request](examples/amv-vision-request-v1.example.json) and
[runtime](examples/amv-vision-runtime-v1.example.json) templates grant no review
or model qualification. [Guide](../sampled-vision-advisory.md) and
[validation limits](../validation/aniflow-257-reviewed-sampled-vision.md);
all executable checks and model/service calls NOT RUN.

## Offline checker scope

`task contracts:check` runs the checker regressions and the existing public
contract check. Same-instance applicators inherit property declarations from
their ancestors; nested properties, items and definitions start new scopes.
Sibling branches and literal annotation data do not contribute declarations.
The undeclared-required check remains local to nodes with a `properties` map;
a bare `required` may refine a referenced schema without redeclaring its fields.
This structural check does not resolve arbitrary references or replace the
existing Draft 2020-12 schema/instance fixtures. See the
[scoped checker checkpoint](../validation/aniflow-212-contract-checker.md).

## Gain-candidate QC and selected video integration (#212)

Existing final-lossless-QC subjects can explicitly select a current accepted
gain run. [Video request](gain-video-request-v1.schema.json),
[operation](gain-video-operation-v1.schema.json) and
[report](gain-video-report-v1.schema.json) retain selected WAV QC, exact original
picture/audio clocks and ordinary native v3 authority. The ordinary final-video
handoff describes a new AAC candidate, requiring fresh encoded-file QC and human
review. Plain/burned 48 kHz mono/stereo is the initial subset; unsupported extra
tracks/clocks refuse. See [usage](../gain-video-integration.md). Contracts/cases
are authored and uncompiled/unrun.

## Selected fixed-gain audio candidates (#212)

[Request](audio-gain-request-v1.schema.json),
[configuration](audio-gain-configuration-v1.schema.json),
[operation](audio-gain-operation-v1.schema.json),
[plan](audio-gain-plan-v1.schema.json), [report](audio-gain-report-v1.schema.json)
and [completion](audio-gain-completion-v1.schema.json) bind current QC samples,
goals/headroom, fixed numeric gain and existing native v3 execution. Predictions
do not establish output goals; fresh QC and human review remain required. No
implicit limiter, resample, downmix or source rewrite. Cases/contracts are
authored and uncompiled/unrun. See [usage](../audio-gain-candidates.md).

## Current final-file audio policy checks (#212)

[Request](audio-policy-check-request-v1.schema.json) selects exact-final-file QC
and an explicit policy. [Assessment](audio-policy-assessment-v1.schema.json)
binds current owner/bytes and the [evaluation](audio-policy-evaluation-v1.schema.json).
Complete-channel typed values compare against the selected range/ceiling;
unavailable observations remain missing evidence. Recheck uses current owners,
not a trusted saved boolean. No adjustment or approval follows. Cases/contracts
are authored, uncompiled/unrun.

## Selected audio delivery policy (#212)

The [policy](audio-delivery-policy-v1.schema.json) binds explicit operator LUFS
goals/tolerance, a dBTP ceiling and supplied purpose. No universal platform
target, measurement, automatic adjustment or creative approval follows from
parsing it. See [usage](../audio-delivery-policy.md). Authored cases/contracts
are uncompiled/unrun; proposed ADR-0024 retains qualification boundaries.

## Selected spatial polish in the silent comparison (#212, retained #106)

The [profile](spatial-polish-v1.schema.json) adds closed numeric denoise,
deband and sharpen choices to the existing optional comparison
[configuration](deflicker-comparison-request-v1.schema.json). At least one
stage is selected; fixed ordering follows deflicker and precedes the shared
RGB display conversion. Omitted profiles retain the original JSON/filter.
Changed settings change existing context/provider/review identities. Source
schemas/cases are authored and unvalidated/unrun; requested filters do not
establish native compatibility, visual improvement or full-video approval.
See [usage](../deflicker-comparison.md#optional-spatial-cleanup).

## Fresh manual lyric revisions (#108)

[Request](manual-lyrics-revision-request-v1.schema.json),
[plan](manual-lyrics-revision-plan-v1.schema.json),
[receipt](manual-lyrics-revision-receipt-v1.schema.json) and
[status](manual-lyrics-revision-status-v1.schema.json) bind current prior
worksheet/history and exact new wire content, then initialize a fresh ordinary
lyric owner. Both words/timing reviews start unapproved; current new-owner
decisions remain separately observable through the
[manual status](manual-lyrics-status-v1.schema.json). See
[usage](../manual-lyric-revisions.md). No ASR/alignment/approval is generated;
contracts/cases are authored and unvalidated/unrun.

## Detached candidate restoration (#82)

[Request](detached-proof-restore-request-v1.schema.json),
[plan](detached-proof-restore-plan-v1.schema.json) and
[result](detached-proof-restoration-v1.schema.json) restore exact retained
opaque subject/proof candidates against the existing external-pin byte checker.
The [candidate receipt](detached-proof-candidate-v1.schema.json) and
[retention request](detached-proof-retention-request-v1.schema.json) preserve
unknown/unverified proof semantics. No OTS parser, trusted time or ownership
follows. See [usage](../detached-proof-restoration.md). Source/contracts/cases
are authored and unvalidated/unrun; qualification remains deferred.

## Recovered recipe release entry (#107)

[Request](release-stages-recovered-entry-request-v1.schema.json) explicitly
selects recovered v1 or optional-RIFE v2 and exact existing intent/output.
[Status](release-stages-recovered-entry-status-v1.schema.json) binds current
owner/native state and reaches a release tail only after current complete
accepted assembly. It never executes, imports or approves work. Existing
source/indexed entry contracts are unchanged. See [usage](../recovered-release-entry.md).
Contracts/cases are authored and unvalidated/unrun; ADR-0023 stays proposed.

## Local inert workflow package (#38)

[Manifest](toolchain-workflow-bundle-v1.schema.json) binds exact private selected
configuration/request/preparation bytes; [readback](toolchain-workflow-bundle-readback-v1.schema.json)
requires an external manifest pin and separates retained integrity from optional
current dependency comparison. It grants no install, registration, native
qualification or execution authority. See [usage](../toolchain-workflow-bundle.md).
Contracts/cases are authored and unvalidated/unrun.

## Recorded recovery progress (#37)

[Historical selection preparation](historical-import-preparation-request-v1.schema.json)
turns explicit ordinal/file entries into a
[prepared ordinary import request/review subject](historical-import-preparation-v1.schema.json).
It grants no past processing, native acceptance or import approval. See
[usage](../historical-import-preparation.md); existing native import remains owner.

[Inventory](upscayl-recovery-inventory-v1.schema.json) preserves recorded unit
states and no reuse authority. [Progress](upscayl-recovery-progress-v1.schema.json)
adds exact checkpoint/report-bound timing samples and a conditional serial-work
estimate. No positive measured throughput yields an unavailable estimate;
collection/validation/retries and a completion deadline are excluded. Rust owns
current plan/provider/evidence bindings. See [usage](../recovery-progress.md).
Contracts/cases are authored, unvalidated and unrun; qualification stays deferred.

## Recovered-frame continuation (#35)

[Request](recovered-music-video-request-v1.schema.json),
[intent](recovered-music-video-intent-v1.schema.json),
[plan](recovered-music-video-plan-v1.schema.json) and
[status](recovered-music-video-status-v1.schema.json) freeze current accepted
selections and run only explicitly missing original ordinals through existing
native children. [Sparse request](selected-spatial-recovery-request-v1.schema.json),
[frame operation v2](../../providers/upscayl-recovery/frame-operation-v2.schema.json)
and [report v2](upscayl-frame-report-v2.schema.json) preserve large original
ordinals in bounded 128-frame runs. The
[recovered assembly operation](../../providers/video-assembly/operation-recovered.schema.json)
admits the complete carrier explicitly; old v1 schema bytes retain their meaning.
No shape grants native completion, historical model attribution or review.
See [usage](../recovered-music-video.md). All execution/validation remains deferred.

## Complete recovered spatial carrier (#37)

[Request](spatial-carrier-request-v1.schema.json),
[selection inventory](spatial-selection-plan-v1.schema.json) and
[complete carrier](complete-spatial-carrier-v1.schema.json) compose explicitly
selected current native/import origins with one original source clock. Full
unique coverage, uniform geometry, fresh accepted checkpoints and exact copied
bytes remain Rust owner checks. Unknown historical processing stays distinct;
the carrier grants no new media/creative acceptance. See
[usage](../complete-spatial-carrier.md). All cases/contracts authored only;
execution and qualification stay deferred to flow #88, scheduled last.

## Fixed native-video publishing continuation (#107)

[Request](publishing-request-v1.schema.json),
[immutable intent](publishing-intent-v1.schema.json),
[plan](publishing-plan-v1.schema.json),
[current status](publishing-status-v1.schema.json),
[next-action advice](publishing-next-action-v1.schema.json) and
[unsealed retention handoff](publishing-retention-handoff-v1.schema.json) compose
existing selected export, exact-final-file QC, preflight, supplied final review
and copy-only manual package owners in fixed order. All actual native authority
stays with those owners. Future hashes/decisions are not invented; typed missing
evidence, rejected/stale reviews and partial initialization cannot be bypassed.
See [usage](../publishing-recipe.md). Contracts/tests are authored only, with
validation and native qualification deferred to flow #88, scheduled last.

## Accepted soft subtitles through metadata-only remux (#112)

[Operation v2](metadata-remux-operation-v2.schema.json) explicitly binds one
current native soft-caption completion and selected timed-text document. The
existing private report adds optional preserved-subtitle packet/config/time and
complete-text evidence. Rust also rechecks native source and output acceptance;
shape alone never establishes preservation. Old v1 operation bytes/schema are
unchanged and cannot acquire the v2 track semantics implicitly. See
[remux delivery](../metadata-remux-cli.md) and [finishing](../recipe-finishing.md).
Source/tests/contracts authored only; native/schema execution remains deferred.

## Exact final-video audio QC (#35/#83)

[Request](final-audio-qc-request-v1.schema.json) and
[private receipt](final-audio-qc-v1.schema.json) describe the fixed current final
video → complete native float32 decode → accepted signal child composition.
The separately pinned native loudness meter remains unqualified. Rust readback
requires the external receipt digest, unchanged final bytes/producer, tools,
complete retained PCM and current native child acceptance. Preflight's additive
`accepted_video_with_qc` / `video_with_qc` variants retain this private evidence;
old variants keep their meaning. Shapes alone establish no execution, approval
or publication authority. See [usage](../final-video-audio-qc.md). All schema and
native validation remain deferred to flow #88, scheduled last.

## Source video to indexed frames

The [extraction guide](../video-frame-extraction.md) describes a standalone ordinary
Pipeline v3 stage that produces a complete RGB8 PNG directory, an original
`aniflow.rife-frame-index/v1` and an extraction report. Accepted artifacts can
feed the existing indexed-input recipe; extraction does not add a second
recipe coordinator or an automatically enabled processing phase.

- [Caller settings](../../providers/frame-extraction/configuration.schema.json)
  bind exact local FFmpeg/ffprobe 8.0.1 pins, stream selection and finite source,
  frame, count, capture, time and working-data ceilings. There are no arbitrary
  filter arguments, downloads or silent geometry/clock normalization.
- [Effective operation](../../providers/frame-extraction/operation.schema.json)
  binds all materialized settings and the source digest/byte count. Plans use
  the existing v3 plan contract, read and hash source/tool bytes, and leave
  native profile, geometry, count and temporal observations pending until run.
- [Extraction report](frame-extraction-report-v1.schema.json) binds the source,
  provider/configuration/tools, original index and complete PNG directory to
  contemporaneous temporal and decoded RGB24 observations. All ordered decoded
  frame hashes must agree between the explicit source conversion and the PNG
  output. Native observations precede the existing runtime acceptance gate.

The source profile remains zero-origin CFR, even square unrotated opaque8-bit
BT.709 SDR with supported selected AAC-LC or no audio. Extraction preserves the
original clock in the index and leaves original audio in the untouched source
video for later verified assembly. YUV-to-RGB conversion is explicit and can
round; lossless PNG compression does not make that conversion mathematically
lossless. Source history, visual approval and broad backend qualification are
not inferred. `native_qualified` remains `false`.

`video_extract_frames` uses the existing machine envelope, v3 plan/outcome and
run recovery locator. Explicit resume requires compatible source, tools,
configuration and accepted output evidence; loose PNGs or a report alone cannot
authorize reuse. All execution qualification remains deferred under #64.

## One-command source-entry music-video recipe

`video music-video` also accepts an original source video and the separate
[source settings](../../providers/music-video-recipe/source-configuration.schema.json).
The settings contain the existing extraction configuration and indexed recipe;
source entry takes no caller-supplied frames directory or frame index. The
public library exposes `SourceMusicVideoRequest`, `plan_source`, `run_source`,
`resume_source` and `status_source`. Indexed-input APIs and v1 schemas retain
their existing shape.

- The [source plan](source-music-video-plan-v1.schema.json) contains one exact
  extraction child plan. Final width, height and target decision are `null`;
  planning does not probe native media or invent extracted frame identities.
- The [source intent](source-music-video-intent-v1.schema.json) binds exactly
  one source input, the complete configuration, initial extraction plan and
  mandatory selected components. Target-resolution neural pins are retained
  in configuration, but their files are required only if accepted extraction
  geometry selects neural execution. An unconditional Upscayl selection keeps
  its up-front component admission.
- The [source status](source-music-video-status-v1.schema.json) and
  [source outcome](source-music-video-outcome-v1.schema.json) report extraction,
  preparation, upscale and assembly in fixed order. Geometry stays unresolved
  until accepted extraction supplies the existing original index and PNG set.
  Missing acceptance, incomplete initialization and unexpected child locations
  cannot authorize downstream work or completion.

One root owns `intent.json` and `children/extract_frames`, followed by the same
`children/prepare_frames`, `children/upscale` and `children/assembly` locations
used by the shared indexed tail. There is no nested recipe root, second persisted
intent, mutable completion database or loose-artifact adoption. Source changes,
changed selected components or changed settings refuse resume. Native execution,
visual approval and backend qualification remain deferred under #64.

Both entry modes retain `video_music_video` and `video_music_video_status` in
the existing machine envelope. The result schema identifies the entry mode;
`video music-video-status` dispatches from the bounded immutable root intent.
The existing recipe recovery locator identifies either root without claiming
acceptance.

## Indexed-input fixed music-video recipe

The indexed entry in the [recipe guide](../music-video-recipe.md) combines
existing v3 child runs in a fixed order: prepare indexed frames, optionally
upscale, then assemble the
verified master and delivery. Preparation always performs immutable import;
explicit named allenk repair includes that importer in its own child run.
Repair and upscale each require either their selected configuration or an
explicit disabled reason. Assembly remains mandatory.

- [Caller settings](../../providers/music-video-recipe/configuration.schema.json)
  reuse the existing import, named repair, Upscayl and assembly settings. No
  arbitrary steps, generic repair command, ignored root importer, provider
  fallback or implicit optional-step choice is introduced.
- [Recipe plan](music-video-plan-v1.schema.json) contains the exact initial
  child v3 plan and declared final geometry. Later child plans remain `null`
  until accepted predecessor outputs exist; an explicit target bypass has no
  child plan. Future output hashes and child plans are never invented during
  initial planning.
- [Immutable intent](music-video-intent-v1.schema.json) binds the complete
  selected configuration, skip reasons, input locators and identities, selected
  component bytes, and initial child plan. It contains no mutable phase state,
  completion flags or acceptance authority.
- [Read-only status](music-video-status-v1.schema.json) derives phase state from
  the fixed child locations and existing validated v3 manifests. Its `complete`
  field is a contemporary observation, not an additional persisted state
  machine. The [outcome](music-video-outcome-v1.schema.json) exposes accepted
  final assembly outputs; the [recovery locator](music-video-recovery-v1.schema.json)
  identifies a recipe directory without claiming that any child completed.

The caller supplies the original indexed frame set and source video. Required
tools/models, source identity, settings, manual ranges and predicted downstream
geometry are admitted up front. Plans read and hash inputs without launching
native tools or creating a recipe. Each later child plan uses the actual
accepted predecessor bytes and performs fresh resource and compatibility
admission; future output sizes are not guessed or reserved. Fixed child
directories are `children/prepare_frames`,
`children/upscale` and `children/assembly`; a directory or loose output alone
cannot authorize the next child. Execution and explicit resume retain the
existing v3 checkpoint, validation, cancellation and publication owners.

Changed intent, source or selected dependencies cannot silently adopt an old
recipe. Partial child initialization, conflicting child plans and absent
acceptance evidence remain visible refusals. This recipe does not add arbitrary
workflow scheduling, original-video frame extraction, interpolation, visual
approval, frame-history verification or a broader media profile. The assembly
and upstream provider qualification limits still apply. Synthetic regressions
are authored only; all execution remains deferred under #64.

## Explicit target resolution and excerpt preview

The recipe's opt-in `target_resolution` upscale mode uses the
[closed target policy](../../providers/upscayl-recovery/target-policy.schema.json)
over both dimensions and the current frame identities. `exact` selects a
supported integer 2x, 3x or 4x result at the target; `minimum` selects the smallest
supported factor reaching both dimensions and reports any overshoot. The aspect
ratio must match. There is no implicit crop, stretch, letterbox or fractional
resize. Landscape 3840×2160 and portrait 2160×3840 are distinct targets;
3840×1080 satisfies neither.

- [Target decisions](upscale-target-decision-v1.schema.json) bind input and
  policy digests, effective geometry and `disabled`, `already_target`,
  `above_target` or `execute`. A bypass preserves the exact current input
  identity and creates no Upscayl child, model report or quality claim. Required
  neural components are empty; import and assembly retain their dependencies.
- [Resource observations](upscale-target-resources-v1.schema.json) distinguish
  geometric RGB byte arithmetic from configured PNG/working-data ceilings.
  They are not measured usage, a reservation or an enforced memory limit.
  Neural-specific fields are `null` on bypass. When executing, the resolved
  target factor replaces the settings template's `output_scale`; model-native
  scale, model pins and all other settings retain their existing owners.
- [Preview settings](../../providers/upscayl-recovery/preview-configuration.schema.json)
  require a target rule and the same neural settings. The
  [preview plan](upscayl-preview-plan-v1.schema.json) and
  [preview outcome](upscayl-preview-outcome-v1.schema.json) limit scope to
  `selected_indexed_pngs_only`, at most 256 original indexed frames and ten
  exact source seconds. A no-change target refuses a needless neural preview.
  Preview acceptance or human approval cannot authorize the unprocessed
  remainder, a complete spatial output index or final audiovisual output.

Same-aspect input already at or above the target is retained without downscale.
Explicit `force_reprocess` forbids bypass: minimum can choose a larger supported
integer result; exact refuses when reaching the target would require 1x or
downscale. Destination downscaling remains separate work.

Initial recipe evidence is labelled `original_input`; after preparation, the
decision is recomputed over `prepared_frames` and bound to accepted identities.
PNG structure observations do not invent native SAR, rotation or historical
processing evidence. The recipe retains separate native source/profile
admission, while PNG-only preview makes no original-video/audio admission claim.
Optional `target_resolution` fields are omitted from legacy recipe serialization.
The explicit importer pixel ceiling is 33,554,432 with its 8,400,000 default
unchanged; this does not qualify native high-resolution processing. Updated
schema digests remain part of exact provider-lock and resume compatibility.
Synthetic checks remain authored and unrun under #64.

## Observed frame assembly and delivery

The [assembly guide](../video-assembly.md) describes #35's two ordered Pipeline
v3 stages: `assemble_master` writes a full RGB FFV1 MP4, then `encode_delivery`
writes a lossy H264/yuv420p MP4 from that accepted master. Both use faststart and
preserve the selected AAC-LC audio packets. This is a closed FFmpeg/ffprobe
8.0.1 source interface, with native qualification still deferred under #64.

- [Caller settings](../../providers/video-assembly/configuration.schema.json)
  require exact executable paths, versions and SHA-256 pins, with finite source,
  frame, output, capture, working-data and timeout bounds. Delivery CRF/preset
  are explicit; arbitrary argv, audio reencoding, timestamp normalization and
  container fallback are not part of this profile.
- [Effective operation](../../providers/video-assembly/operation.schema.json)
  binds all materialized defaults, stage kind, source bytes and stream
  selection, exact input-index digest, frame count and actual output geometry.
  Its settings definitions are local so the schema digest covers their shape.
- [Assembly report](video-assembly-report-v1.schema.json) binds the exact
  provider/configuration/source/index/tool/output identities to contemporary
  observations. The master records the digest of the complete ordered decoded
  RGB24 frame hashes. The delivery's decoded-pixel digest is `null`, preserving
  its lossy status. Both retain full temporal inspections and matching selected
  AAC packet, timing and priming observations.

Admission accepts the original `aniflow.rife-frame-index/v1` or the spatial
`aniflow.upscayl-output-index/v1` view. Upscaled geometry comes from the actual
output declaration; the embedded original source geometry and clock remain
unchanged. The profile requires zero-origin CFR, square unrotated SDR BT.709
frames, even delivery dimensions, and either no selected audio or one supported
AAC-LC track. Unsupported clocks, codecs, color/geometry, incomplete frame
membership or unrepresentable timing are refused; process success alone cannot
accept an output. Full output decoding, rational timeline comparison, complete
master pixel comparison, AAC packet/priming comparison and MP4 atom inspection
remain separate observations.

Planning reads and hashes immutable inputs without launching native tools or
creating a run. Execution and explicit resume use the existing v3 checkpoint,
validation and publication owners. A compatible accepted master can be reused
when delivery is retried; loose media or reports do not grant reuse authority.
Resource admission is not a filesystem reservation or a process memory quota.

`source_relationship: declared_not_verified` and `historical_processing: unknown`
do not claim the supplied frames were extracted from the declared source.
`backend_qualification: invocation_observed_not_backend_qualified` and
`native_qualified: false` distinguish a particular invocation's observations
from general backend support. Deserialization, a matching schema or this
authored implementation is not native qualification, visual approval or release
evidence. Synthetic regressions are authored only; all execution remains
deferred under #64.

## Bounded Upscayl recovery

The [recovery guide](../upscayl-recovery.md) describes #37's explicit serial
per-frame and bounded native-chunk modes over existing Pipeline v3 stage
checkpoints. Machine command `video_upscale_frames` keeps the existing
plan/run-outcome contracts for planning, fresh runs and explicit resume.
Per-frame mode admits at most 1,024 independent frame stages. Chunk mode admits
at most 100,000 frames and 1,024 independent chunks of 2–256 frames, followed
by the exact complete-set collector. The final chunk may be smaller. There is
no alternate partial-checkpoint runtime or global cache prerequisite.

- [Caller settings](../../providers/upscayl-recovery/configuration.schema.json)
  bind Upscayl/FFmpeg pins, model files, separate native/requested scales,
  tile/device/thread/TTA settings and finite resource bounds. Optional
  `execution` explicitly selects `per_frame` or `bounded_chunk`; chunk size,
  native timeout and finite output capture participate in identity. Omission
  preserves per-frame behavior. Chunk capture defaults to 16 MiB per stream,
  bounded from 1 KiB through 64 MiB, without widening decoder capture.
- [Frame operation](../../providers/upscayl-recovery/frame-operation.schema.json)
  and [frame collector](../../providers/upscayl-recovery/collect-operation.schema.json)
  retain their existing effective serialized shape and schema digests.
- [Chunk operation](../../providers/upscayl-recovery/chunk-operation.schema.json)
  and [chunk collector](../../providers/upscayl-recovery/chunk-collect-operation.schema.json)
  bind the complete materialized settings and source-index/frame declarations.
  Their nested definitions are local so schema digests bind their full shape.
- [Frame report](upscayl-frame-report-v1.schema.json) and
  [chunk report](upscayl-chunk-report-v1.schema.json) record exact input/output
  mappings and byte/decode observations. A chunk's elapsed time describes its
  single native invocation; it is not invented per-frame timing.
- [Spatial output index](upscayl-output-index-v1.schema.json) retains the original
  source index and clock unchanged, with scaled output geometry and PNG digests.
  It admits up to 100,000 frames; per-mode limits remain authoritative. It is
  not automatically interchangeable with the RIFE input contract.
- [Frame recovery report](upscayl-recovery-report-v1.schema.json) and
  [chunk recovery report](upscayl-chunk-recovery-report-v1.schema.json) collect
  the complete same-run set through declared accepted dependencies.

Compatible validated frame or whole-chunk checkpoints can be reused. A chunk
is accepted only when every required output passes validation; an interrupted
unaccepted chunk retries in full, once per explicit call. Loose preexisting
PNGs and reports cannot grant reuse. Changed source/configuration/binary/model
inputs require a new run. Runtime failure evidence, writer ownership,
immutable publication and read-only status keep their existing owners. Frame
progress and measured-throughput estimates are presentation, not checkpoint
authority; chunk progress advances by its frame count after acceptance.

The source relationship stays `declared_not_verified`, historical processing
stays `unknown`, and `backend_qualification` stays `unqualified`. Exact pins do
not prove cross-GPU bitwise determinism, installed native support or visual
quality. Tests, builds, schema checks and native execution remain unrun under
#64. Historical-output adoption, the full fault matrix, native qualification
and downstream assembly remain separate work; see the
[handoff](../validation/aniflow-37-checkpoint.md).

## Observed selective frame repair

The [repair guide](../frame-repair.md) describes the next #36 checkpoint:
fresh immutable import and explicit manual-range repair in one ordered
Pipeline v3 run. Machine command `video_repair_frames` retains the existing
plan and run-outcome contracts. The native repair provider emits a complete
separate PNG directory, the existing RIFE frame-index shape with selected
digests updated, and
[`frame-repair-report-v1.schema.json`](frame-repair-report-v1.schema.json).

[Caller settings](../../providers/frame-repair/configuration.schema.json) bind
an explicit direct-image processor, literal argv and import/resource policy.
The [effective operation](../../providers/frame-repair/provider-configuration.schema.json)
also binds sorted manual ranges and all materialized defaults. Reordering the
same caller range list preserves its operation configuration identity. The report binds the
same-run import dependency and exact provider/configuration/tool identities,
preserves count/order/times/cuts, and distinguishes selection from observed byte
changes. Selected outputs fully decode; unselected files retain the same-run
import's decoded identity through observed byte equality.

Processor version/profile remain declared, external model/environment evidence
is `unobserved`, historical processing is `unknown`, and the source relationship
is `declared_not_verified`. Neither byte changes nor process success establish
visual repair success. A loose import report is not accepted-stage authority;
JSON Schema/deserialization does not establish these runtime relationships.
The generic profile introduces no named-provider alias, hidden model identity,
new checkpoint owner or native qualification. Each generic repair command starts
a fresh run.
`resume_v3` refuses exact capability `aniflow/frame-repair` version `1.0.0`
before progress, a durable resume transition or provider launch, including
forced reruns; unobserved model/environment identity cannot support checkpoint
reuse. Read-only `status_v3` remains available. Tests, schemas and native execution remain unrun
under #64; see the [handoff](../validation/aniflow-36-repair-checkpoint.md).

## Named allenk repair and resume

The separate [allenk caller configuration](../../providers/frame-repair-allenk/configuration.schema.json)
selects the image-only `allenk/GeminiWatermarkTool` interface pinned at
`7c6a99f2c3df97eb3c430ef87a0c962aea5cb80e`. Its distinct
`aniflow/frame-repair-allenk` capability uses
[closed effective settings](../../providers/frame-repair-allenk/provider-configuration.schema.json),
with an explicit `current_v2` or `legacy_v1` visible-overlay profile. An arbitrary
generic processor profile string cannot enable this authority. GargantuaX/gwr
remains a different interface and is not substituted or aliased.

`detection_threshold_percent` defaults to 25 and admits whole percentages from
0 through 100. The wrapper generates fixed decimal threshold arguments, disables
implicit legacy fallback for `current_v2`, and omits denoise options so the pinned
basic image path keeps denoising disabled. No caller argv, force mode, region,
snap, fallback region or external model selection is admitted. A skipped
single-image invocation is a failure, not an accepted successful repair.

The provider emits
[`allenk-frame-repair-report-v1.schema.json`](allenk-frame-repair-report-v1.schema.json).
It wraps the complete existing repair observations and adds the source interface
revision, observed installed processor version, explicit profile/threshold,
`embedded_in_pinned_executable` profile-asset evidence, disabled denoising,
`unobserved` host-runtime evidence and `unqualified` backend status. The source
revision identifies the inspected interface, not verified provenance of the
installed build. Neither executable identity nor an observed version establishes
all dynamic-library dependencies, native suitability or perceptual quality.
Historical processing remains unknown and the source relationship remains declared.

The same `video_repair_frames` machine command retains existing plan/run-outcome
contracts and accepts explicit resume only for the named configuration. Resume
rebuilds the exact plan, rechecks actual executable/decoder pins, and requires the
exact same-run importer and its matching configuration and artifact bindings.
The existing runtime remains the checkpoint owner. A completed compatible import
or repair stage can be reused; interruption inside repair retries that entire
stage. No per-frame checkpoint or loose-report adoption is inferred. The generic
capability's resume refusal remains unchanged. These are authored source
contracts; executable/schema/native qualification remains deferred under #64.

## Observed immutable frame import

The [frame-import guide](../frame-import.md) describes the next #36 checkpoint.
Machine command `video_import_frames` uses the existing Pipeline v3 plan when
`--plan` is selected and the existing run-outcome contract on successful
execution. Its native provider emits
[`frame-import-report-v1.schema.json`](frame-import-report-v1.schema.json)
alongside a byte-preserved complete frame directory.

The report binds source bytes, the complete existing RIFE frame index,
current provider/configuration/decoder identities, original PNG digests and
full decoded RGB24 frame hashes/counts. `historical_processing: unknown` and
`source_relationship: declared_not_verified` keep contemporary observations
separate from unproven extraction or previous processing. The
[closed configuration](../../providers/frame-import/configuration.schema.json)
materializes caller defaults before provider identity is hashed. This adds no
second input frame manifest or alternate checkpoint owner. Tests, schemas and
native execution remain unrun under #64; deserializing this report is not
runtime acceptance, visual approval or release qualification.

## Explicit frame-selection preview

The [selection guide](../frame-selection.md) describes the first read-only #36
checkpoint. `video_frame_selection_plan` adapts the existing complete
`aniflow.rife-frame-index/v1` declaration into
[`frame-selection-plan-v1.schema.json`](frame-selection-plan-v1.schema.json).
One-based inclusive user ranges become ordered half-open ordinals and exact
source-time spans. Selected/unselected counts describe intent, not observed
preservation. Index-only evidence and unknown historical processing remain
explicit; this is not accepted import, image decoding or repair. No RIFE tool
configuration is required. Tests and schemas remain unrun under #64.

## Bounded RIFE frame interpolation

The [interpolation guide](../video-interpolation.md) describes the first #110
checkpoint (#114): an optional, serial midpoint-only 2x PNG-frame provider and
read-only machine command `video_interpolation_plan`. This slice does not accept
MP4 directly or assemble/remux a final video. Broader rates, cut detection and
native host/device qualification remain parent #110 work.

- [`rife-frame-index-v1.schema.json`](rife-frame-index-v1.schema.json): imported
  temporal observations, source geometry, ordered PNG identities and explicit
  cut boundaries.
- [`rife-plan-v1.schema.json`](rife-plan-v1.schema.json): exact rational clocks,
  source/index/configuration bindings and resource-admission evidence.
- [`rife-output-index-v1.schema.json`](rife-output-index-v1.schema.json): exact
  output-frame digests and source/midpoint/cut-hold/endpoint-hold lineage.
- [Caller settings](../../providers/rife/configuration.schema.json) and
  [provider wrapper](../../providers/rife/provider-configuration.schema.json):
  closed optional CPU/explicit-Vulkan profile with pinned tool/model bytes.

JSON Schema defines structure. Rust additionally recomputes temporal support,
ordered cuts and filenames, canonical digests, resource arithmetic and exact
output mapping. `RifeOutputIndex::from_json_slice` reads the bounded closed
document and `validate_against` binds it to the recomputed source/configuration
plan. Effective provider settings require all materialized defaults before
their raw values are hashed. Imported color/temporal declarations are not independent native
inspection of the original video. Tool version remains declared, not proven by
a native version probe. Resource estimates are uncalibrated admission heuristics;
`memory_limit_enforced` and `native_qualified` are false. Synthetic schema tests
are authored in `tests/rife_schema.py`; all checks remain unrun under #64.

## Selected image-repair and Upscayl setup

The closed
[`toolchain-media-setup-v1.schema.json`](toolchain-media-setup-v1.schema.json)
request selects one profile capability and explicitly maps its decoder,
processor and, for Upscayl, two model dependencies. The selected capability's
`effective_settings` is the sole source of operation options; its closed
allenk or Upscayl option shape is documented in the request schema's definitions.
Rust resolves the capability ID and checks that shape, exact dependency kinds
and sets, side effects, backend, scales and mandatory adapter requirements.
Other profile capabilities retain their independent option shapes.

Machine command `toolchain_prepare_media` returns
[`toolchain-media-setup-preparation-v1.schema.json`](toolchain-media-setup-preparation-v1.schema.json).
A ready result contains one `configuration.json` document using the existing
[allenk caller contract](../../providers/frame-repair-allenk/configuration.schema.json)
or [Upscayl recovery caller contract](../../providers/upscayl-recovery/configuration.schema.json),
plus its canonical JSON digest. Missing, incompatible or unverified selected
dependencies retain diagnostic evidence and no files. The CLI preserves that
result inside a dependency-error envelope.

Preparation only observes explicitly selected local dependency files. It does
not read source media, write the returned configuration, launch tools, register
providers, download models or discover replacements. `ready` means fresh local
byte and supplied-observation consistency; `native_qualification` remains false
and `host_runtime_evidence` remains `unobserved`. A retained report cannot replace
the existing source-bound planning, exact provider locks and runtime checks.
The request is bounded to one MiB and canonical results to eight MiB. Schemas
and synthetic coverage are authored and unrun under #64.

## Explicit audio registration preparation

The [registration guide](../toolchain-registration.md) describes checkpoint
[#104](https://github.com/egohygiene/aniflow/issues/104): a closed
[`toolchain-audio-inspection-registration-v1.schema.json`](toolchain-audio-inspection-registration-v1.schema.json)
request and an inert
[`toolchain-registration-preparation-v1.schema.json`](toolchain-registration-preparation-v1.schema.json)
result. Machine command `toolchain_prepare_registration` derives four existing
registration/configuration/manifest/preflight documents from one explicit native-v2
audio binding and fresh bounded local file observations. An unready request
retains diagnostic evidence and no generated files. No file is written, provider
registered or process launched by preparation.

The adapter's observed digest is preparation-time evidence. The unchanged
registration format does not pin that digest: compare it with the first plan's
implementation digest and reprepare on drift. Source identity remains a caller
declaration. Result deserialization grants neither readiness nor execution
authority. These schemas, examples and tests are authored and unrun under #64.

## Bound audio toolchain preflight

The [preflight guide](../toolchain-preflight.md) introduces the closed
[`toolchain-preflight-v1.schema.json`](toolchain-preflight-v1.schema.json) and
[`toolchain-preflight-report-v1.schema.json`](toolchain-preflight-report-v1.schema.json)
contracts. They explicitly connect selected profile/inventory dependencies to
native-v2 audio-inspection stages and registrations. No registration is created
and no provider is selected by the preflight document.

Resolved plan v1 gains optional `payload.toolchain_preflight_sha256`. Absent
fields preserve historical serialized bytes and hashes; explicit null is
invalid. New guarded plans fail closed in older strict consumers. Current
run/resume require the exact document and fresh readiness before source
rebinding, cache access or provider launch. Provider-lock v1 is unchanged.
Bindings cover only the named stages. Reports do not grant execution authority
or native qualification. These #103 contracts and coverage remain unrun under #64.

## Offline toolchain setup evidence

The separately invoked [probe operation](../toolchain-probes.md) adds
[`toolchain-probe-configuration-v1.schema.json`](toolchain-probe-configuration-v1.schema.json)
and [`toolchain-probe-report-v1.schema.json`](toolchain-probe-report-v1.schema.json)
for explicit pinned FFmpeg/ffprobe diagnostic queries. Machine command
`toolchain_probe` retains process/capture/parser evidence, including incomplete
outcomes. It does not change the offline doctor/plan contracts below. Compiled
hardware backends do not establish usable devices; native qualification stays
false. These #101 contracts and tests are authored and unrun under #64.

The [toolchain guide](../toolchain-profiles.md) describes the explicit setup
boundary introduced by the first #38 checkpoint:

- [`toolchain-profile-v1.schema.json`](toolchain-profile-v1.schema.json) maps
  selected capabilities to dependency, platform, backend and settings policy.
- [`toolchain-inventory-v1.schema.json`](toolchain-inventory-v1.schema.json)
  supplies explicit local paths/digest pins and attributed observations.
- [`toolchain-report-v1.schema.json`](toolchain-report-v1.schema.json) retains
  independent facts, setup actions and pending native qualification.

Machine commands `toolchain_doctor` and `toolchain_plan` return the same report
shape. Doctor retains the report on dependency failure. `ready` describes
inventory consistency, not executable/adapter/platform qualification. Examples
are synthetic shape fixtures. Schema and Rust tests are authored but unrun
under #64. Runtime semantic validation additionally checks cross-references,
selection isolation and identity/scale relationships. These records never
grant registration, installation, processing or network authority.

## Layered validation and acceptance

The [layered validation guide](../layered-validation.md) defines explicit
provider-backed gates and component/stage/candidate-master/delivery acceptance
for Pipeline v3. These contracts and synthetic examples are authored under #33;
compilation, schema checks, tests and platform qualification remain unrun under
#64. JSON Schema describes shape; Rust and runtime checks establish cross-record
relationships and supported temporal semantics.

- [`validation-context-v1.schema.json`](validation-context-v1.schema.json):
  immutable plan, producer, validator, artifact and input authority.
- [`validator-observation-v1.schema.json`](validator-observation-v1.schema.json):
  provider observations, including explicit nonpass dispositions.
- [`validation-report-v1.schema.json`](validation-report-v1.schema.json):
  retained context, raw/normalized observation and exact execution reference.
- [`acceptance-record-v1.schema.json`](acceptance-record-v1.schema.json): all
  four acceptance layers with `aniflow.layered-acceptance/v1` semantics.
- [`validation-diagnostic-v1.schema.json`](validation-diagnostic-v1.schema.json):
  typed optional `error.validation` refusal.
- [`native-validation-configuration-v1.schema.json`](native-validation-configuration-v1.schema.json):
  explicit pinned FFmpeg/FFprobe and resource limits.

The existing v1 checkpoint, run-manifest and outcome schemas gain optional
`acceptance`/`delivery` references to preserve historical readability. Current
execution and status require the new graph for accepted completion; optional
transport fields are not permission to omit runtime evidence. Pipeline v2
retains its compatibility boundary.

## Exact temporal observations and source bindings

The [temporal guide](../temporal-correctness.md) describes explicit stream
selection, exact rational clocks, typed support/refusal and compatibility.
`temporal_inspect` is a machine-envelope command whose successful result can
still report `processing.supported=false`. Temporal errors retain the optional
`error.temporal` diagnostic. These schemas are authored for #32; execution and
qualification are deferred to #64.

- [`temporal-inspection-v1.schema.json`](temporal-inspection-v1.schema.json)
- [`temporal-artifact-index-v1.schema.json`](temporal-artifact-index-v1.schema.json)
- [`segment-plan-v2.schema.json`](segment-plan-v2.schema.json)
- [`segment-manifest-v2.schema.json`](segment-manifest-v2.schema.json)
- [`reconstruction-report-v2.schema.json`](reconstruction-report-v2.schema.json)

New short-segment records use v2 and bind exact source stream intervals. V1
schemas below remain historical; old segment state and Pipeline v2 state without
exact temporal evidence are refused for resume rather than silently upgraded.
JSON Schema describes structural shape. Reduced rational values and cross-field
clock, selection, identity, ordering and tolerance invariants require Rust.

This directory defines the machine boundary intended for scripts, `flow`, and
other independent consumers. Human console text is presentation and is not a
compatibility contract.

## Audio-analysis foundation

[`audio-analysis-v1.schema.json`](audio-analysis-v1.schema.json) defines the
closed `aniflow.audio-analysis/v1` source, observation, timing and evidence
boundary. The public Rust parser performs additional cross-field semantic
validation; JSON Schema validation alone does not establish a valid audio
analysis. See the [audio-analysis guide](../audio-analysis.md) for the exact
supported audio-only subset, compatibility policy and existing Pipeline v3
artifact/resume relationship.

This contract is the foundation checkpoint under
[#13](https://github.com/egohygiene/aniflow/issues/13), not an executable analyzer
or general validation gate. Family payloads and adapters belong to the
subsequent child issues.

## Audio technical-inspection evidence

[`audio-technical-inspection-v2.schema.json`](audio-technical-inspection-v2.schema.json)
defines the native companion emitted by the
[bounded offline audio inspector](../audio-inspection.md): classic RIFF PCM16,
packed PCM24 or finite float32. It retains exact source and native-width decode
digests, codec/sample format, frame clock and representation-aware bitrate.
Provider and runtime capability `2.0.0` use source-bound
[`provider-configuration/v2`](../../providers/audio-inspection/provider-configuration-v2.schema.json);
the authored pinned-tool settings remain `/v1`.

The frozen [technical v1 schema](audio-technical-inspection-v1.schema.json)
remains PCM16/provider `1.0.0`. `AudioTechnicalInspection::from_json_slice`
validates both versions using their own format, provider and exact-command
invariants; readable history is not an upgrade of old run locks. The normalized
`aniflow.audio-analysis/v1` envelope is unchanged. Synthetic
[PCM24](examples/audio-technical-inspection-v2-pcm24.example.json) and
[float32](examples/audio-technical-inspection-v2-float32.example.json) examples
illustrate the new contract without claiming a real tool execution.

[`audio-inspection-preflight-v1.schema.json`](audio-inspection-preflight-v1.schema.json)
retains tool-readiness observations and structured dependency refusals. A ready
preflight does not establish source-profile acceptance or successful decoding.
The inspector uses existing Pipeline v3 artifact/checkpoint/acceptance contracts;
a valid companion cannot independently prove the identity or processing of bytes.

## Audio signal-measurement evidence

Native [signal v3](audio-signal-measurements-v3.schema.json) uses explicit
[source-amplitude settings v2](../../providers/audio-signal/configuration-native.schema.json)
and [source-bound provider configuration v2](../../providers/audio-signal/provider-configuration-native.schema.json).
`NativeAudioSignalMeasurements::from_json_slice` retains `source_format`
(`pcm16`, `pcm24`, `float32`), the full-scale reference and
`aniflow.native-sample-statistics/v1` method, per-channel peak/RMS/crest,
source-frame regions and upstream identities. Finite float32 overs remain
representable. Provider/runtime capability `3.0.0` is selected explicitly;
settings v1 do not silently opt into it.

Every native integrated/short-term loudness, loudness-range and true-peak
quantity is unavailable with `unsupported_native_signal_profile`. The sample
statistics stage emits no external meter command evidence. Its synthetic
[PCM24](examples/audio-signal-measurements-v3-pcm24.example.json) and
[float32](examples/audio-signal-measurements-v3-float32.example.json) examples
are authored contract fixtures, not qualification receipts.

The legacy PCM16 [signal v2 schema](audio-signal-measurements-v2.schema.json)
retains its ≤48 kHz `ebur128` true-peak policy, four explicit high-rate SWR
profiles and unsupported rates. The [v2 example](examples/audio-signal-measurements-v2.example.json)
uses synthetic identities. [Signal v1](audio-signal-measurements-v1.schema.json)
and its [example](examples/audio-signal-measurements-v1.example.json) remain
frozen with their original ≤48 kHz policy. `AudioSignalMeasurements` reads
v1/v2 according to each method/command/provider invariant. Legacy settings v1
select provider/runtime capability `2.0.0` and report v2; historical v1
checkpoints are not silently upgraded.

The normalized `aniflow.audio-analysis/v1` envelope and its `1.0.0` signal-family
vocabulary are unchanged. That semantic family version is distinct from the
runtime capability and report versions. Signal execution composes inspection
and measurement through existing Pipeline v3 checkpoints. See the
[signal guide](../audio-signal-analysis.md) for each exact support profile.

The #80 schemas, examples and synthetic tests are authored. Tests, builds,
formatting, lint, schema, native-tool and hosted qualification remain **unrun
under #64**. Earlier PCM16 receipts do not establish native-format meter
support, actual-media results, native-host qualification or EBU compliance.

## Audio stem-lineage evidence

[`audio-stem-lineage-v1.schema.json`](audio-stem-lineage-v1.schema.json) defines
the provider-neutral relationship companion for
[whole-stem analysis](../audio-stem-lineage.md). It binds original-mix and stem
identities, declared stage/output roles, full channel/range selection, exact
duration tolerance, retained authority-file hashes and source/provider evidence.
Its timing basis is `zero_origin_duration_only`, not proof of onset or phase
alignment. Provider-authored separation JSON remains opaque to the importer.
The [canonical example](examples/audio-stem-lineage-v1.example.json) uses
generated PCM clocks and synthetic authority markers to illustrate the shape;
it does not claim an actual separation run or model execution.

The public `AudioStemLineageReport` parser adds cross-field semantic checks;
parsing a report alone does not verify media bytes or authenticate a retained
run. The source-bound
[provider configuration](../../providers/audio-stem/configuration.schema.json)
is `aniflow.audio-stem.configuration/v1`. Native provider
`org.egohygiene.aniflow.audio-stem` and capability `aniflow/audio-stem-lineage`
are both version `1.0.0`.

An ordinary final lineage stage produces this companion and an unchanged
`aniflow.audio-analysis/v1` envelope with explicit `source.stem` and matching
scopes. Raw technical/signal reports keep their existing contracts. The import
retains an accepted-history snapshot after checking the latest complete source
run; it is not continuous source-workspace locking, a general validation gate
or automatic cross-run reuse.

## Audio musical-estimate evidence

[`audio-musical-analysis-v1.schema.json`](audio-musical-analysis-v1.schema.json)
defines the companion for [bounded musical analysis](../audio-musical-analysis.md).
It retains source/stem scope, exact provider/runtime identities, raw observations,
per-family availability, competing tempo/key candidates, ordered beat positions,
uncalibrated scores and the explicitly unsupported wider families. Estimates
have heuristic provenance and unavailable calibrated confidence.
The [canonical example](examples/audio-musical-analysis-v1.example.json) uses
generated PCM and synthetic runtime/provider markers to illustrate competing
observations; it does not claim that an analyzer measured them.

[`audio-musical-observation-v1.schema.json`](audio-musical-observation-v1.schema.json)
defines the raw adapter's 44.1 kHz observation shape.
[`audio-musical-probe-v1.schema.json`](audio-musical-probe-v1.schema.json) defines
the local dependency inventory, package/build versions and retained license
metadata identities. These transports are distinct from the normalized final
`aniflow.audio-analysis/v1` document and do not establish musical accuracy.

The public `AudioMusicalAnalysis`, `AudioMusicalObservation` and
`AudioMusicalProbe` parsers add semantic validation to their strict schemas.
`MusicalAnalysisConfiguration` uses the authored
[settings schema](../../providers/audio-musical/configuration.schema.json);
the facade binds it to source/tools/upstream analysis through the separate
[provider schema](../../providers/audio-musical/provider-configuration.schema.json).
Native provider `org.egohygiene.aniflow.audio-musical` and runtime/normalized
capability `aniflow/audio-musical-structure` use version `1.0.0`.

The ordinary `analyze_musical` stage follows inspection and optional stem
lineage. It preserves upstream evidence and produces the final normalized
analysis. Missing family estimates stay unavailable or partial; malformed
observations, dependency failures and cancelled execution do not become facts.
Provider-owned evidence remains separate from general Pipeline v3 completion
gates and release qualification.

## Observed audio-transcription evidence

[`audio-transcription-v1.schema.json`](audio-transcription-v1.schema.json)
defines the companion for [bounded offline transcription](../audio-transcription.md).
It retains original source/stem scope, exact tool/model/configuration identities,
probabilistic provenance, segment observations and explicitly unavailable word
timing/confidence. Results distinguish observed, empty and unavailable outcomes.
Only nonempty observations carry an embedded `aniflow.timed-text/v1` document;
it must preserve the observed producer, text, timing and source binding exactly.
No observation or export gains reviewed-lyrics authority.

The raw captured JSON has a digest and byte size, not a persisted artifact-path
promise. The [canonical example](examples/audio-transcription-v1.example.json)
uses synthetic protocol evidence and is not an executed real-model transcript.
[`audio-transcription-preflight-v1.schema.json`](audio-transcription-preflight-v1.schema.json)
and its [example](examples/audio-transcription-preflight-v1.example.json) define
dependency readiness/refusal independently from source acceptance or successful
inference.

Public `AudioTranscriptionReport` and `AudioTranscriptionPreflight` parsers add
semantic checks beyond schema shape. Supplied asset pins and licensing URLs
remain identity/declaration evidence rather than authenticated origin or a
verified native dependency closure. The authored
[settings schema](../../providers/audio-transcription/configuration.schema.json)
is separate from the source/tool-bound
[provider wrapper](../../providers/audio-transcription/provider-configuration.schema.json).
Provider `org.egohygiene.aniflow.audio-transcription` and capability
`aniflow/audio-transcription` use version `1.0.0`; the normalized audio foundation
is unchanged.

The ordinary `analyze_transcription` stage follows inspection and optional
lineage under existing Pipeline v3 execution and run-local checkpoints. Export
reuses the timed-text conversion boundary, retaining separate original-report
and extracted-document identities. Synthetic provider conformance does not
qualify real model accuracy, native platforms or the general completion gate.

## Reviewed-lyrics alignment evidence

[`audio-alignment-v1.schema.json`](audio-alignment-v1.schema.json) defines the
companion for [reviewed-lyrics alignment](../audio-lyrics-alignment.md). It retains
the exact reviewed JSON identity and parsed document, supplied review evidence,
source/stem binding, provider/configuration identities and conservative token
mapping. The original reviewed text remains unchanged; proposed timing has
probabilistic provenance and unavailable calibrated confidence. A supplied
review assertion is not independently authenticated, and forced alignment does
not establish that the supplied words occur in the audio.

Word outcomes distinguish candidate, unmatched and ambiguous timing; cue
outcomes additionally distinguish partial timing. Derived timed text retains
all authored cues, leaving incomplete cues untimed. Loss-aware export can retain
those cues in normalized JSON or plain text; an interval carrier refuses a cue
without complete timing instead of dropping text or inventing boundaries. The
export outcome keeps its original alignment-report identity and explicitly
identifies timing as candidate.

[`audio-alignment-preflight-v1.schema.json`](audio-alignment-preflight-v1.schema.json)
records dependency readiness separately from source-profile acceptance and
successful alignment. The configured PocketSphinx `5.1.1` version is a supplied
profile declaration, not an observed version probe. Local tool, acoustic-model
and dictionary hashes bind supplied byte identities without authenticating
origin, model quality or licensing. The authored
[settings schema](../../providers/audio-alignment/configuration.schema.json)
and source/text/tool-bound
[provider wrapper](../../providers/audio-alignment/provider-configuration.schema.json)
remain separate contracts.

Public `AudioAlignmentReport`, `AudioAlignmentPreflight` and `ReviewedLyrics`
parsers add semantic checks beyond schema shape, including exact text/timing
relationships. Provider `org.egohygiene.aniflow.audio-alignment` and capability
`aniflow/audio-lyrics-alignment` use version `1.0.0`. The ordinary
`analyze_alignment` stage follows inspection and optional stem lineage under
existing Pipeline v3 execution and run-local checkpoints. The normalized
`aniflow.audio-analysis/v1` foundation is unchanged; this evidence does not become
a general completion gate or qualify real-model accuracy.

## Probabilistic MIDI candidate evidence

[`audio-midi-v1.schema.json`](audio-midi-v1.schema.json) defines the companion
for [local MIDI candidates](../audio-midi.md). It retains the source/stem clock,
exact tool/model/configuration identities, note timing, pitch and native mean
activation. Candidate provenance remains probabilistic and calibrated confidence
is explicitly unavailable. Activation strength and derived MIDI velocity do
not establish score truth, measured loudness or instrument identity.

[`audio-midi-preflight-v1.schema.json`](audio-midi-preflight-v1.schema.json)
records dependency readiness separately from source acceptance and successful
inference. The authored [settings](../../providers/audio-midi/configuration.schema.json)
and source/tool-bound
[provider wrapper](../../providers/audio-midi/provider-configuration.schema.json)
remain separate. Caller-supplied pins and installed package observations bind
identity without authenticating publisher origin or every native dependency.

The [native observation](audio-midi-observation-v1.schema.json) and
[dependency probe](audio-midi-probe-v1.schema.json) are strict adapter contracts,
separate from the accepted normalized report. Provider
`org.egohygiene.aniflow.audio-midi` and capability `aniflow/audio-midi-extraction`
use version `1.0.0`.

Public report parsers add source bounds, ordering and cross-field validation
beyond schema shape. Technical inspection and optional stem lineage precede the
ordinary `analyze_midi` stage under existing Pipeline v3 execution and run-local
checkpoints. Extraction produces candidate evidence and normalized analysis;
Standard MIDI File creation requires a separate explicit export.

[`audio-midi-export-v1.schema.json`](audio-midi-export-v1.schema.json) describes
the immutable export package evidence. The bounded type-0, single-track subset
uses a constant 120 BPM serialization clock and PPQ 960; this is not inferred
musical tempo. Evidence records native-time and tick quantization, velocity
mapping and placeholder channel/program assignment. Independent MIDI read-back
checks pairing, order and agreement with the candidate before completion.
Unsupported features and collapsed note intervals are refused rather than
silently rewritten. Export never replaces an authored MIDI file.

[`audio-midi-notes-v1.schema.json`](audio-midi-notes-v1.schema.json) defines the
untagged normalized `notes.json` companion. Its version is bound by the export
report and the declared export profile; the candidate report remains the source
of note provenance and uncertainty.

Synthetic examples and adapter/refusal tests do not qualify actual model
inference, musical accuracy, native platforms or release readiness. The
normalized audio-analysis foundation is unchanged; candidate evidence does not
become a general completion gate or a cross-run cache.

## Lyrics and timed-text interchange

The [timed-text guide](../timed-text.md) defines the explicit plain lyrics, LRC,
SRT, WebVTT and TTML read/write subsets plus normalized JSON transport. Conversion
preserves source bytes, does not read audio or execute a model, and never invents
timing or review authority.

| Contract | Purpose | Synthetic example |
| --- | --- | --- |
| [`timed-text-v1.schema.json`](timed-text-v1.schema.json) | Normalized Unicode cues, exact timing, source identity, supplied provenance and optional audio binding | [Document](examples/timed-text-v1.example.json) |
| [`timed-text-context-v1.schema.json`](timed-text-context-v1.schema.json) | Explicit import provenance, language, overlap policy and optional audio-source declaration | [Context](examples/timed-text-context-v1.example.json) |
| [`timed-text-conversion-v1.schema.json`](timed-text-conversion-v1.schema.json) | Input/output identities, normalized-document hashes, allowed/reported losses, lexical facts and carrier omissions | [Conversion](examples/timed-text-conversion-v1.example.json) |
| [`timed-text-registry-v1.schema.json`](timed-text-registry-v1.schema.json) | Versioned list of registered format subsets and normalized transport | [Registry](examples/timed-text-registry-v1.example.json) |

The public Rust validators additionally enforce millisecond rational time,
cue ordering/overlap, source bounds and provenance relationships. Schema shape
alone does not verify artifact bytes, media synchronization or a reviewer's
identity. Reviewed-lyrics authority remains supplied evidence; a successful
conversion never promotes observed transcription to reviewed lyrics.

The new output package retains both normalized documents and a conversion
report beside the payload; the report is an atomic completion marker published
last, not an atomic rename of the whole directory. Known semantic loss requires
the specific explicit allowlist; unsupported syntax refuses. Carrier omissions separately identify
evidence that a standalone text file cannot represent. These utility contracts
do not change `aniflow.audio-analysis/v1` or introduce a provider execution,
Pipeline v3 checkpoint or general validation gate.

## Temporal provider contracts

The first-party [offline Demucs profile](../offline-demucs.md) specializes
these provider/Pipeline v3 contracts. Its closed
[`demucs-separation-v1.schema.json`](demucs-separation-v1.schema.json) describes
accepted PCM integrity/duration evidence, separate from the host checkpoint.
Its provider-owned configuration schema lives with the executable under
[`providers/demucs`](../../providers/demucs/configuration.schema.json).

The provider-native contract set covers declarations, compatibility,
standalone resolution authority, lifecycle observations, and execution evidence:

- [`provider-manifest-v1.schema.json`](provider-manifest-v1.schema.json) defines
  identity, temporal capabilities, typed immutable ports, requirements,
  behavior, lifecycle support, side effects, and provenance promises.
- [`provider-configuration-v1.schema.json`](provider-configuration-v1.schema.json)
  binds effective values to exact provider, capability, and provider-owned
  configuration-schema identities.
- [`compatibility-fingerprint-v1.schema.json`](compatibility-fingerprint-v1.schema.json)
  binds input, configuration, provider, tool, codec, model, and validated-output
  evidence through a self-validating canonical SHA-256 digest.
- [`provider-lock-v1.schema.json`](provider-lock-v1.schema.json) binds the exact
  local selection, implementation digest, components, authorized effects, and
  offline state.
- [`provider-event-v1.schema.json`](provider-event-v1.schema.json) defines
  ordered lifecycle observations for one lock.
- [`provider-execution-report-v1.schema.json`](provider-execution-report-v1.schema.json)
  retains applied bounds, termination, redacted captures, validated outputs,
  events, and a self-validating report digest.
- [`provider-execution-report-v2.schema.json`](provider-execution-report-v2.schema.json)
  retains that closed shape with explicit repeated-port member identity,
  all-or-none output evidence and a digest over canonical `{schema, payload}`.
  V1 keeps its original payload-only digest.
- [`pipeline-v2-processor-configuration-v1.schema.json`](pipeline-v2-processor-configuration-v1.schema.json)
  defines the provider-owned normalized configuration used by pipeline v2's
  frame, batch, audio, and whole-video compatibility adapters.

Canonical synthetic examples live in [`examples/`](examples/). The public Rust
types expose constructors and parsers for the same shapes. See the
[temporal provider contract](../provider-contract.md) for invariants, canonical
hashing, deterministic resolution, bounded runtime behavior, output acceptance,
flow mapping, and explicit isolation limits. Provider implementers should use
the [authoring guide](../provider-authoring.md) and coherent runnable
[`provider-v1` conformance bundle](../../conformance/provider-v1/README.md).

Files in [`examples/`](examples/) are synthetic contract-shape fixtures, not a
directory-relative executable provider distribution. The provider manifest,
configuration, and invocation examples align where they share identity and port
claims, but placeholder digests, paths, and executables still make the
collection non-runnable. The conformance bundle is the complete cross-document
integration example.

The v2 [invocation](examples/provider-invocation-v2.example.json) and
[report](examples/provider-execution-report-v2.example.json) illustrate two
members on one output port. They require a matching `one_or_more` or `many`
manifest instead of the original v1 example's `one` declaration. These new
examples and schemas are authored; validation execution is deferred under #64.

## Pipeline v3 planning contracts

Pipeline v3 has four independently versioned public planning documents:

- [`pipeline-v3-configuration-v1.schema.json`](pipeline-v3-configuration-v1.schema.json)
  defines strict authored `aniflow.pipeline/v3` intent.
- [`provider-registration-v1.schema.json`](provider-registration-v1.schema.json)
  defines an explicit `aniflow.provider-registration/v1` local locator for a
  manifest, effective configuration, executable, implementation, and observed
  components.
- [`pipeline-v3-plan-v1.schema.json`](pipeline-v3-plan-v1.schema.json) defines
  the self-validating `aniflow.pipeline-plan/v1` result.
- [`pipeline-v3-planning-failure-v1.schema.json`](pipeline-v3-planning-failure-v1.schema.json)
  defines typed `aniflow.pipeline-planning-failure/v1` diagnostics.

Matching canonical examples are published in [`examples/`](examples/). The
public Rust file boundary is `plan_v3`; callers with an already constructed
`PipelineV3Configuration` and `ProviderRegistry` can use the lower-level
`resolve_pipeline_v3`. The thin process boundary is `plan-v3`, which delegates
to the file facade.

The plan contains ordered stages, dependencies, port/artifact bindings,
expected artifacts, validations, requested capability declarations,
replacement/primary/fallback policy, deterministic resolution attempts, and
exact provider locks. It carries `algorithm: sha256` and
`canonicalization: aniflow.canonical-json/v1`; `plan_sha256` covers only the
`payload` serialized under that encoding. Object keys are recursively sorted,
arrays retain their declared order, insignificant whitespace is omitted, and
scalar encoding follows `serde_json`. Parsing recomputes the digest and rejects
tampering.

Local input and registration-locator paths are never canonical identity.
Observed input content identity, caller-declared input type and roles, the full
supplied host observation, and provider, capability, configuration,
implementation/executable, tool, codec, model, authorization, offline,
artifact, and validation identity are covered. Timestamps, run IDs, temporary
roots, the authored pipeline description, human diagnostic prose, logs, and
telemetry are excluded.

Planning itself is read-only. It uses only explicitly supplied `ID=PATH`
inputs, registration documents, host-resource observations, side-effect
grants, and offline state. It performs no implicit discovery, process launch,
network access, workspace creation, or output write. Pipeline v3 execution and
resume are separate APIs and commands that consume the exact resulting plan.
Pipeline v2 `plan`, `run`, and `resume` retain their existing contracts. The
closed v3 configuration rejects the deprecated v2 renderflow handoff.

## Pipeline v3 execution and recovery contracts

The bounded Pipeline v3 executor adds independently versioned documents:

- [`provider-invocation-v1.schema.json`](provider-invocation-v1.schema.json)
  defines the closed `aniflow.provider-invocation/v1` request passed as
  `<executable> --aniflow-invocation <request-path>`.
- [`provider-invocation-v2.schema.json`](provider-invocation-v2.schema.json)
  defines the same direct-argument shape with direct-argv/v2 semantics and
  explicitly planned multiple members per output port.
- [`pipeline-run-v1.schema.json`](pipeline-run-v1.schema.json) defines one
  self-validating `aniflow.pipeline-run/v1` revision in an append-only run
  history.
- [`stage-checkpoint-v1.schema.json`](stage-checkpoint-v1.schema.json) defines
  immutable `aniflow.stage-checkpoint/v1` evidence for one accepted stage
  attempt.
- [`pipeline-run-outcome-v1.schema.json`](pipeline-run-outcome-v1.schema.json)
  defines the successful `aniflow.pipeline-run-outcome/v1` command result.
- [`pipeline-run-recovery-v1.schema.json`](pipeline-run-recovery-v1.schema.json)
  defines the durable `aniflow.pipeline-run-recovery/v1` locator returned after
  execution starts but cannot complete.

Matching canonical examples live in [`examples/`](examples/). The invocation
document is ephemeral operational data: it carries effective configuration and
typed file-or-directory input/output paths, while runtime paths are excluded
from durable checkpoint compatibility identity. Providers receive only the
fixed direct-argument invocation shape; aniflow never synthesizes a shell
command.

The run manifest references the immutable plan, retains ordered stage states
and compatibility decisions, and chains each revision to its predecessor.
Every checkpoint binds the relevant stage-plan identity, invocation and
execution semantics, exact provider lock, ordered input/dependency evidence,
provider execution report, observed outputs, and required validation results.
Parsing recomputes the canonical SHA-256 digest and rejects tampering.

Before an initial run or resume mutates a workspace, aniflow rebuilds the
registry only from explicit registration documents, re-resolves each selected
provider, and requires its full lock to equal the plan. Resume re-observes the
explicit inputs and verifies accepted output content. Compatible checkpoints
are reused; changed or missing accepted output invalidates the affected stage
and its downstream consumers. Changed source identity, changed provider
authority, unsupported or tampered state, and a different plan fail closed.
There is no fallback after execution starts and no cross-run checkpoint import.
The generic selective frame-repair v1 capability remains excluded from resume,
including forced reruns, because its external model/environment identity is
unobserved; use a fresh generic repair run and read-only status instead. The
distinct named allenk capability follows the exact dependency/topology checks
described above and reuses only complete compatible stage checkpoints.

The executable subset is intentionally closed: every output port is explicitly
nonempty, with exactly one artifact for `one` and one or more for `one_or_more`
or `many`. Every member has a unique artifact ID, explicit file/directory kind
and disjoint exact path. Optional/unbound output ports and zero-output stages
remain refused. Stages declaring `one_or_more` or `many` select invocation and
report v2; all-`one` stages keep v1. ABI and report revision are part of reuse
identity. Runtime reports preserve all members, ordered by `(port,
relative_path)` in v2, and the plan maps each member to its exact artifact ID.
Full-set integrity and all authored gates must pass before checkpoint
publication; there is no discovered or partially accepted member set.

Ordered stages retain mandatory `aniflow.validation/artifact-integrity/v1`
and explicit [provider-backed gates](../layered-validation.md). Unsupported
validation contracts, lifecycle-observer stages, and publish authority fail
before workspace creation or provider launch. `status_v3` is read-only.
Pipeline v2 state, resume, and completion markers do not consume or emulate
these contracts.

An artifact-validator capability can run within this subset as an ordinary
stage that emits immutable validation evidence. Its output is not a
provider-backed Pipeline v3 completion gate; an explicit resolved validation
obligation is required to participate in layered acceptance. The
reference conformance bundle demonstrates that distinction as well as frame,
audio, and whole-video process profiles.

## Machine envelope v1

Every command accepts `--output json` and emits one
`aniflow.machine-envelope/v1`-equivalent JSON document:

- successful documents are written to standard output;
- failed documents are written to standard error;
- `schema_version` is currently `1`;
- `command` identifies the invoked operation;
- `status` is either `success` or `error`;
- `result` contains the command-specific public result on success;
- `error.category` and `error.message` describe failure without requiring prose
  parsing.

Consumers must reject unsupported `schema_version` values. The Rust
`MachineEnvelope::from_json_slice` helper performs that check.

Short-segment operations use the same envelope with the command names
`segment_plan`, `segment_run`, `segment_resume`, and `segment_reconstruct`.
Their durable result documents are independently versioned as
`aniflow.segment-plan/v1`, `aniflow.segment-manifest/v1`, and
`aniflow.reconstruction-report/v1`.

- [`segment-plan-v1.schema.json`](segment-plan-v1.schema.json)
- [`segment-manifest-v1.schema.json`](segment-manifest-v1.schema.json)
- [`reconstruction-report-v1.schema.json`](reconstruction-report-v1.schema.json)

Pipeline v3 planning uses command name `plan_v3`. On success, `result` is the
resolved `aniflow.pipeline-plan/v1` document. A planning failure may include an
`aniflow.pipeline-planning-failure/v1` result alongside the normal envelope
error, retaining the stage and ordered provider-resolution attempts without
requiring message parsing.

Pipeline v3 execution uses command names `run_v3`, `resume_v3`, and
`status_v3`. Successful run and resume results use
[`aniflow.pipeline-run-outcome/v1`](pipeline-run-outcome-v1.schema.json) and
retain the run directory, plan digest,
latest manifest locator, outputs, and executed/reused stage IDs. A successful
status result is the newest validated `aniflow.pipeline-run/v1` manifest.
Failures keep the normal typed envelope category. Once durable execution has
started, a run or resume failure also carries an
[`aniflow.pipeline-run-recovery/v1`](pipeline-run-recovery-v1.schema.json)
result containing the run directory and an optional latest validated manifest
locator. The manifest field is omitted if current state cannot be validated;
failures before workspace startup retain no result. `resume_v3` requires fresh
explicit input and registration authority. `status_v3` requires only the run
directory and never repairs or creates state.

The generic envelope shape is described by
[`machine-envelope-v1.schema.json`](machine-envelope-v1.schema.json). Result
schemas remain tied to the `0.3.x` public Rust types until independently
versioned command-result schemas are justified by real `flow` integration.
The Pipeline v3 plan, planning-failure, run-outcome, run-recovery,
run-manifest, and stage-checkpoint values above are already versioned
exceptions.

## Exit codes

| Code | Meaning |
| ---: | --- |
| `0` | success |
| `2` | CLI usage or argument parsing failure |
| `3` | invalid or missing input |
| `4` | invalid or unsupported configuration |
| `5` | missing or unusable dependency |
| `6` | media inspection or interpretation failure |
| `7` | pipeline execution failure |
| `8` | invalid or incompatible run state |
| `9` | filesystem or other I/O failure |
| `70` | internal serialization or invariant failure |

The public `ErrorCategory::exit_code` mapping and CLI contract tests enforce
these values.

## Naming and compatibility

- Product names are lowercase: `aniflow`, `flow`, `optiflow`, and `renderflow`.
- New CLI options use complete long-form names.
- The former `run --output-dir` spelling remains a visible compatibility alias
  for `--output-directory` throughout `0.3.x`.
- The former `inspect --json` spelling retains its raw v0.2 inspection object
  throughout `0.3.x`; new integrations use the versioned `--output json`
  envelope.
- Additive result fields are permitted in `0.3.x`; removing or changing the
  meaning of fields requires a schema or SemVer change.
- Paths are serialized using Rust path serialization for the host platform.
- Unknown envelope versions are rejected rather than interpreted loosely.
- Canonical JSON v1 sorts object keys recursively and preserves array order;
  changing these rules requires a new contract revision.

Breaking compatibility requires an ADR update, migration notes, and contract
fixtures demonstrating both rejection and the supported replacement.

## Cache contracts (#34)

Closed v1 schemas and shape examples cover `cache-policy`, `cache-entry`,
`cache-inspection`, `cache-operation`, `cache-decision` and `cache-diagnostic`.
Entry examples are synthetic shapes; placeholder digests are not accepted cache
proof. Runtime lookup verifies the sealed inventory and origin acceptance.
Run outcomes add optional nonempty `cache_decisions`; manifest stage records add
optional pending-rerun/excluded-checkpoint fields. Machine errors add optional
`cache` diagnostics. Older documents omit these fields; explicit false/empty
rerun fields are not the normalized representation. Changes require current
consumers of these closed contracts. See [cache operations](../cache-reuse.md).
No schema or runtime checks were executed during the #34 implementation pass.

Publishing dependency preparation extends the existing selected media setup
with final-video audio QC, metadata-only remux (explicit optional accepted
subtitle preservation), and lossless WAV/FLAC export. The bounded
[whole selected request](toolchain-publishing-setup-v1.schema.json) and
[preparation report](toolchain-publishing-setup-preparation-v1.schema.json)
compose current selected readiness without tool launch, source-media reads,
configuration writes or native/provider/publication authority. See the
[publishing prerequisite guide](../toolchain-media-setup.md#publishing-prerequisites-38).
Source cases are authored, uncompiled/unrun; flow #88 remains last.

Exact final native WAV/FLAC QC has separate closed
[request](final-lossless-audio-qc-request-v1.schema.json),
[intent](final-lossless-audio-qc-intent-v1.schema.json) and externally pinned
[report](final-lossless-audio-qc-v1.schema.json) contracts. The separately
versioned [native meter v2](native-pcm-loudness-v2.schema.json) admits unchanged
48 kHz native integer/float samples and remains unqualified. Explicit final QC
can be selected in destination preflight; original meters cannot replace
unavailable final quantities. See [the guide](../final-lossless-audio-qc.md).
All source cases are authored, uncompiled/unrun; qualification remains deferred.

The separate fixed audio publishing entry has closed
[request](audio-publishing-request-v1.schema.json),
[intent](audio-publishing-intent-v1.schema.json),
[plan](audio-publishing-plan-v1.schema.json),
[status](audio-publishing-status-v1.schema.json) and
[QC binding](audio-publishing-qc-binding-v1.schema.json) contracts. It selects
current native PCM/lossless subjects, optional existing native export/final QC,
supplied dated manual SoundCloud/DistroKid requirements, exact whole-file/public-
metadata review, manual package and optional unsealed retention handoff.
Original video publishing wire meanings remain unchanged. See the
[audio guide](../audio-publishing-recipe.md); source cases remain uncompiled/unrun.

[Core media setup](toolchain-core-media-setup-v1.schema.json) and its
[preparation report](toolchain-core-media-setup-preparation-v1.schema.json)
compose explicit inert extraction/clean-master-delivery mappings over the same
selected media setup owner. See [the core guide](../core-media-setup.md).
No media/process/model/configuration write or qualification is implied.

Recovered-frame RIFE uses separate
[request](recovered-rife-request-v1.schema.json),
[configuration](recovered-rife-configuration-v1.schema.json),
[input lineage](recovered-rife-input-v1.schema.json) and
[output](rife-recovered-output-index-v1.schema.json) contracts. The
[v2 assembly carrier](rife-assembly-index-v2.schema.json) preserves original
inspection and explicit recovered history. Old v1 schemas remain unchanged.
See [the guide](../recovered-rife.md); all cases remain uncompiled/unrun.

Optional RIFE in the recovered recipe has separate v2
[request](recovered-music-video-request-v2.schema.json),
[intent](recovered-music-video-intent-v2.schema.json),
[plan](recovered-music-video-plan-v2.schema.json) and
[status](recovered-music-video-status-v2.schema.json) contracts. Bypass requires
no RIFE/model identities; selected plans await actual accepted predecessors.
See [the versioned recipe guide](../recovered-rife-recipe.md). V1 stays intact;
source cases remain uncompiled/unrun.

Explicit native 44.1 kHz final QC has separate v2
[request](final-lossless-audio-qc-request-v2.schema.json),
[intent](final-lossless-audio-qc-intent-v2.schema.json) and
[report](final-lossless-audio-qc-v2.schema.json) contracts, using the unqualified
[native meter v3](native-pcm-loudness-v3.schema.json) at the original rate.
V1 final-QC and native meter v1/v2 meanings remain unchanged; no old unavailable
observation is upgraded. No sample conversion or qualification is implied.

Recognized resumable final audio QC has separate v1
[request](resumable-final-audio-qc-request-v1.schema.json),
[intent](resumable-final-audio-qc-intent-v1.schema.json),
[capture](resumable-final-audio-qc-capture-v1.schema.json),
[decoded-subject](resumable-final-audio-qc-decoded-v1.schema.json),
[meter](resumable-final-audio-qc-meter-v1.schema.json) and
[status](resumable-final-audio-qc-status-v1.schema.json) documents. It explicitly
wraps final-QC v2 and retains ordinary native acceptance in one fixed signal
child. Partial/legacy roots are not upgraded; status executes no tool processes.
The final externally pinned receipt remains final-QC v2.

Audio publishing explicitly selects it with v2
[request](audio-publishing-request-v2.schema.json),
[intent](audio-publishing-intent-v2.schema.json),
[plan](audio-publishing-plan-v2.schema.json),
[status](audio-publishing-status-v2.schema.json) and
[QC binding](audio-publishing-qc-binding-v2.schema.json). V1 behavior remains
unchanged. Parent completion needs exact current native evidence and separate
supplied review. See the [QC guide](../final-lossless-audio-qc.md) and
[audio publishing guide](../audio-publishing-recipe.md). Source cases and schemas
remain authored, uncompiled/unrun/unvalidated; no qualification is inferred.

Whole selected workflow readiness uses separate
[request](toolchain-workflow-setup-v1.schema.json) and
[preparation](toolchain-workflow-setup-preparation-v1.schema.json) contracts.
Existing typed per-domain mappings retain authority; omitted roles are explicit
and require no neural models. Readiness grants no execution/native qualification.

Recognized final-video audio QC has separate
[request](resumable-final-video-audio-qc-request-v1.schema.json),
[intent](resumable-final-video-audio-qc-intent-v1.schema.json),
[capture](resumable-final-video-audio-qc-capture-v1.schema.json),
[decoded](resumable-final-video-audio-qc-decoded-v1.schema.json),
[meter](resumable-final-video-audio-qc-meter-v1.schema.json) and
[status](resumable-final-video-audio-qc-status-v1.schema.json) contracts. Current
accepted final video, complete native audio clock and ordinary signal checkpoints
remain authoritative. Final report/receipt meanings and the fresh-only API stay
unchanged. Unknown or unmarked partial state is not adopted. These schemas and
source cases remain unvalidated/uncompiled/unrun; see the
[guide](../final-video-audio-qc.md).


Explicit short deflicker comparison has closed
[request](deflicker-comparison-request-v1.schema.json),
[operation](deflicker-comparison-operation-v1.schema.json),
[plan](deflicker-comparison-plan-v1.schema.json),
[report](deflicker-comparison-report-v1.schema.json) and
[status](deflicker-comparison-status-v1.schema.json) contracts. A null selection
is a tool-free bypass. Selected work retains exact original source frames/time,
before/after PNG/full-decode observations and one ordinary native child. Supplied
excerpt review never approves the complete video. See the
[guide](../deflicker-comparison.md); schemas/cases remain unvalidated/unrun.

Video publishing v2 uses separate [request](publishing-request-v2.schema.json),
[intent](publishing-intent-v2.schema.json), [plan](publishing-plan-v2.schema.json),
[status](publishing-status-v2.schema.json) and
[QC binding](publishing-audio-qc-binding-v2.schema.json) contracts. Recognized
final-video audio QC resumes only exact current native boundaries; a missing
parent binding can be completed only from its exact recognized complete child.
V1 remains unchanged. Final review/package/retention semantics stay separate.
Source cases/schemas remain uncompiled/unrun/unvalidated.

## Explicit recovered RIFE chunks (#110)

[Request](chunked-recovered-rife-request-v1.schema.json), [operation](rife-chunk-operation-v1.schema.json), [partial output](rife-chunk-output-v1.schema.json), [producer report](rife-chunk-report-v1.schema.json), [intent](chunked-recovered-rife-intent-v1.schema.json) and [status](chunked-recovered-rife-status-v1.schema.json) describe the exact complete native chunk graph. Current producer acceptance and complete PNG mapping remain Rust checks. See [usage](../chunked-recovered-rife.md). Authored/unvalidated.

## Evidence-only AMV advisory (#116)

[Request](amv-advisory-request-v1.schema.json), [packet](amv-evidence-packet-v1.schema.json), [preparation](amv-advisory-preparation-v1.schema.json), [supplied candidate](amv-advisory-candidate-v1.schema.json) and [sidecar](amv-advisory-v1.schema.json) keep exact host facts and unverified suggestions distinct. Current final-video acceptance and human review remain their owners. See [usage](../amv-advisory.md). Authored/unvalidated; no model/media execution.

### Explicit local AMV notes runtime (#116)

[Private deployment](amv-local-runtime-v1.schema.json), [provider values](amv-local-provider-v1.schema.json),
[content-free telemetry](amv-local-telemetry-v1.schema.json) and [private result](amv-local-result-v1.schema.json)
add one selected local record-evidence call through the existing provider runtime.
The original advisory v1 retains supplied-candidate semantics; the outer result
provides separate observed process facts. Loopback is networking, not offline
qualification. Service identity and tokens are reported, not actual weight proof.
All contracts/cases are authored/unvalidated; execution remains deferred.

## Fixed selectable release-stage journey (#107)

[Request](release-stages-request-v1.schema.json), [status](release-stages-status-v1.schema.json)
and [handoff](release-stage-handoff-v1.schema.json) expose closed ordered mode
intent over current final-video, lyrics, finishing, publishing and retention
owners. Exact review/source/configuration/clock binding remains in those owners.
Unavailable hooks never become complete; optional skips retain reasons. See
[usage and limits](../release-stages.md). Authored/unvalidated; no new executor,
media acceptance, actual human review or publication authority.

The [manual change](release-stage-manual-change-v1.schema.json) and
[private receipt](release-stage-manual-receipt-v1.schema.json) require the current
journey intent/context and explicit import/export/review data. Existing writers
retain snapshots and exact declarations. These contracts grant no native,
provider, approval-generation, signing or publication authority.

The separate source-entry [request](release-stages-entry-request-v1.schema.json),
[status](release-stages-entry-status-v1.schema.json) and
[supplied decision](release-stages-entry-decision-v1.schema.json) expose the
existing recipe and prepared-frame review gate before assembly completes. No
native work or final/release identity is inferred before its actual owner
accepts it. The older accepted-master release-stage contracts are unchanged.
Authored/unvalidated; all execution qualification remains deferred.

The accepted RIFE preview movie [request](rife-preview-movie-request-v1.schema.json),
[operation](rife-preview-movie-operation-v1.schema.json),
[report](rife-preview-movie-report-v1.schema.json) and
[completion](rife-preview-movie-completion-v1.schema.json) bind a silent MP4
intermediate to exact current PNG-preview acceptance and the original index.
The report preserves global frame/time mapping alongside explicit local-zero
movie intervals. Native v3 owns lifecycle and byte acceptance; no full-run,
assembly, perceptual or publication approval follows. See [usage](../rife-preview-movies.md).
Authored/unvalidated; tools, native execution and deep qualification are deferred.

The [OTS commitment inspection](ots-proof-inspection-v1.schema.json) report
separates parsed local SHA-256 relationships, mismatches and unsupported
profiles from unperformed Bitcoin/calendar verification. It grants no trusted
time, ownership or publication authority. See [scope](../ots-commitment-inspection.md).
Authored/unvalidated; actual subject-file observation belongs to the caller.

The [retained OTS inspection](retained-ots-inspection-v1.schema.json) report
binds that interpretation to observed copied bytes under an external candidate
receipt pin. The old opaque receipt stays unchanged; a matched subject is not
verified Bitcoin time. See [usage](../retained-ots-inspection.md).

The evidence handoff [request](release-evidence-handoff-request-v1.schema.json),
[private plan](release-evidence-handoff-plan-v1.schema.json),
[public contract](release-evidence-handoff-v1.schema.json),
[private receipt](release-evidence-handoff-receipt-v1.schema.json) and
[current status](release-evidence-handoff-status-v1.schema.json) expose selected
public subject identities/lineage and optional matched per-file OTS metadata.
Only the public contract is portable; current private readback and portable
pinned-byte readback grant different scopes, with no signature/time/native/
ownership/publication authority. See [usage](../release-evidence-handoff.md).
Authored/unvalidated; no actual disclosure or sibling invocation is performed.

## Finite explicit finishing variants (#251)

The [request](finishing-variants-request-v1.schema.json) and
[private plan](finishing-variants-plan-v1.schema.json) retain exact current
original/master bindings, explicit selected roles, separate media/output
identities, compatible encode-intent groups and pending owner/review/resource
requirements. No runtime state or native acceptance follows from these plans.
See [scope](../finishing-variants.md). Authored; execution/schema qualification
must be reported separately.


The [declared storage request](upscayl-storage-preflight-request-v1.schema.json)
and [report](upscayl-storage-preflight-report-v1.schema.json) expose model-free
pre-extraction arithmetic through a pure library API and console adapter.
Supplied geometry/free space/reuse counts are not observations; primary free
comparisons grant no reuse credit. Existing source/recovery owners retain
execution and acceptance. See [scope](../upscayl-storage-preflight.md).
Authored/unvalidated; source scan, physical allocation and native proof remain open.

## Read-only placement filesystem observations (#250)

[Observation](filesystem-storage-observation-v1.schema.json) and
[conditional comparison](filesystem-storage-comparison-v1.schema.json) are
path-free output contracts owned by
`upscayl_recovery::storage_preflight::filesystem`. Prospective workspace/output
directories are observed without creation, and aliases share one logical
filesystem capacity. Fresh allowances sum; the maximum remaining-headroom
reserve applies once per observed filesystem. Unknown/unsupported paths carry
no zero-capacity fallback or processing authority. Existing declared report
labels and native flags are unchanged.
See [scope and limits](../filesystem-storage-observation.md). Schema engines
and native behavior remain unqualified until executed evidence is retained.


The [read-only source report](read-only-source-inspection-v1.schema.json)
records bounded MOV-family in-place observation before PNGs/models. It reuses
the temporal contract and exposes source/tool hashes, clock/geometry and cost
without paths/raw captures. Matching before/after identities are volatile;
the report grants no snapshot, processing, output reuse or native acceptance.
Its `$defs/limits` owns the explicit source-observer limits. See
[scope](../read-only-source-inspection.md). Authored/unvalidated.

## Explicit operator source/storage preflight

The closed [request](upscayl-operator-preflight-request-v1.schema.json) and
[outer report](upscayl-operator-preflight-report-v1.schema.json) compose the
existing source/filesystem owners and declared planner. Actual observations,
volatile source summary and declared allowances remain separate. No acquisition,
processing, checkpoint or native authority is granted. See
[operator scope](../operator-storage-preflight.md).

## Managed source storage preflight (#249)

The closed [result](managed-source-storage-preflight-v1.schema.json) adds path-free
managed selection, unchanged effective-policy digest and explicit future allowances
over the existing operator report. Normal managed recipe flags select the input;
no extra request JSON, acquisition, run output or processing authority is introduced.
Cache acquisition costs remain separate from workspace capacity. See
[usage and limits](../managed-source-storage-preflight.md). Authored; execution
and schema engines remain NOT RUN.

## Owner-validated remaining storage (#250)

The separate closed [request](upscayl-storage-remaining-request-v1.schema.json)
and [report](upscayl-storage-remaining-report-v1.schema.json) use current pinned
recovery configuration and existing runtime accepted-checkpoint evidence.
Opaque owner-derived PNG credit is capped at one accepted copy. Fresh declarations
stay intact; actual accepted logical bytes, capped credit and additional demand
are distinct. Filesystem assignment remains conditional declared role placement,
not an observed output-device mapping. No processing/reuse/native authority is
granted. See [usage and limits](../upscayl-remaining-storage.md). All controls and
schema-engine qualification are NOT RUN.

## Selected creator text watermark (#252)

The closed [request](creator-text-request-v1.schema.json),
[intent](creator-text-intent-v1.schema.json),
[operation](creator-text-operation-v1.schema.json),
[text binding](creator-text-binding-v1.schema.json) and
[private native report](creator-text-report-v1.schema.json) bind one current
accepted clean master, typed visible text, exact font/text/filter identities
and a distinct branded candidate. They preserve the existing destination-copy
variant with a separate `watermarked_delivery` artifact ID; no new clean
encode or creative/publication authority follows. See
[scope and commands](../creator-text-watermark.md). Compiler/schema/native
qualification remains unrun; source inclusion is not support qualification.

## Complete share video (#254)

The closed [request](share-video-request-v1.schema.json),
[operation](share-video-operation-v1.schema.json) and
[private native report](share-video-report-v1.schema.json) bind a complete
accepted clean master, exact rational byte budget, isolated two-pass identity
and bounded retry observations. The default exclusive decimal cap admits at
most 104,999,999 final bytes. Accepted AAC packets or silence are preserved;
optional creator text is applied identically in both passes directly from the
clean master. Full decode, clock/audio/metadata and final-size acceptance stay
with the existing native/runtime owners. See [usage and limits](../share-video.md).
Source/registration is not compiler, schema-engine, native or release proof.

## Finite native finishing coordination (#251)

The closed [request](finishing-coordinator-request-v1.schema.json),
[plan](finishing-coordinator-plan-v1.schema.json) and
[private status](finishing-coordinator-status-v1.schema.json) coordinate only
explicit text/share descendants from a current accepted clean master.
Per-binding native children retain acceptance/reuse authority; saved phase
labels never grant it. Exact mapped copies use no-replace publication and
current owner/byte reobservation. The opaque accepted selection has no public
constructor/deserializer. See [commands and limits](../finishing-coordinator.md).
Compiler, tests, schema engines and native/platform qualification are NOT RUN.

## Explicit archival-master captions and coordination v2 (#253)

[caption-configuration-v2](caption-configuration-v2.schema.json), [caption-request-v2](caption-request-v2.schema.json), [caption-operation-v2](caption-operation-v2.schema.json), [caption-preview-report-v2](caption-preview-report-v2.schema.json), [caption-preview-completion-v2](caption-preview-completion-v2.schema.json), [caption-delivery-report-v2](caption-delivery-report-v2.schema.json), [caption-master-delivery-report-v1](caption-master-delivery-report-v1.schema.json), [finishing-variants-request-v2](finishing-variants-request-v2.schema.json), [finishing-variants-plan-v2](finishing-variants-plan-v2.schema.json), [finishing-coordinator-request-v2](finishing-coordinator-request-v2.schema.json), [finishing-coordinator-plan-v2](finishing-coordinator-plan-v2.schema.json), [finishing-coordinator-status-v2](finishing-coordinator-status-v2.schema.json) compose the existing reviewed-SRT/font/preview/delivery owners with a distinct archival-master burn-in profile. New v2 request/configuration/operation and project/coordinator documents keep legacy v1 schemas and serialized values unchanged. The required metadata-bearing master report wraps v2 delivery observations; standard accepted completion remains captioned_delivery. No supplied JSON, preview-only declaration or persisted status grants current native acceptance or full creative/publication authority. See [scope](../master-caption-composition.md). All authored controls and executable/schema/native qualification remain NOT RUN.

## Selected accepted local media bundle (#255)

The closed [request](media-bundle-request-v1.schema.json),
[plan](media-bundle-plan-v1.schema.json),
[manifest](media-bundle-manifest-v1.schema.json) and
[status](media-bundle-status-v1.schema.json) compose opaque current finishing
acceptance with a new private local packet. Only the explicit accepted H.264
subset is copied; the clean archival parent stays at its original source.
Share only public/: private request/QC pointers remain local. Actual relative
member hashes, media clocks, accepted native bindings and optional complete-file
audio observations stay separate from pending destination goals, genuine
creative review and publication. The manifest is an atomic completion marker
after exact copy/membership/current-owner checks. No caller accepted flag,
measurement, proof adoption or upload is added. See
[operator guide](../media-bundle.md). Authored; runtime/schema engines NOT RUN.

## Explicit clean-delivery coordination v3 (#251)

The closed [request](finishing-coordinator-request-v3.schema.json),
[plan](finishing-coordinator-plan-v3.schema.json) and
[status](finishing-coordinator-status-v3.schema.json) add an explicitly selected
clean H264 derivative through the existing destination-video owner. Matching
project tools and current accepted FFV1/same-geometry source remain required;
the archival master stays separate. Legacy v1/v2 schema bytes and omitted-field
serialization remain unchanged. Current native request/plan/final-video
acceptance and mapped bytes, not declared labels, supply opaque accepted media.
See [usage and compatibility](../clean-delivery-coordinator.md).
All compiler, tests, official schema engines and native qualification are NOT RUN.

## Explicit combined master captions and coordination v4 (#253)

[caption-request-v3](caption-request-v3.schema.json), [caption-operation-v3](caption-operation-v3.schema.json), [caption-preview-report-v3](caption-preview-report-v3.schema.json), [caption-preview-completion-v3](caption-preview-completion-v3.schema.json), [caption-delivery-report-v3](caption-delivery-report-v3.schema.json), [caption-master-delivery-report-v2](caption-master-delivery-report-v2.schema.json), [finishing-variants-request-v3](finishing-variants-request-v3.schema.json), [finishing-variants-plan-v3](finishing-variants-plan-v3.schema.json), [finishing-coordinator-request-v4](finishing-coordinator-request-v4.schema.json), [finishing-coordinator-plan-v4](finishing-coordinator-plan-v4.schema.json), [finishing-coordinator-status-v4](finishing-coordinator-status-v4.schema.json)
compose the existing direct-master caption owner with exact selected creator
text/font and static caption metric bindings. Native caption configuration
remains v2; old schema files are preserved. Finite-project v3 and coordinator
v4 require a combined caption role and its genuine current combined preview
declaration, with optional independent Clean only when selected. One review
does not authorize both plain and combined caption families.

The [synthetic request example](examples/caption-request-v3.example.json) shows
only closed field shape; its paths/digests do not identify accepted media or
renderable/redistributable fonts. Replace them with actual current local
evidence, inspect the combined preview and supply a genuine declaration.
See the [operator guide](../branded-master-captions.md). Thirteen controls are
authored; all executable/schema/native checks remain NOT RUN.

## Explicit accepted archive and reviewed SRT bundle v2 (#255)

The closed [request](media-bundle-request-v2.schema.json),
[plan](media-bundle-plan-v2.schema.json),
[manifest](media-bundle-manifest-v2.schema.json) and
[status](media-bundle-status-v2.schema.json) add explicitly selected current
clean FFV1 master and reviewed recipe-SRT membership. Zero derivative IDs are
allowed only under this v2 profile with an archive or SRT selection; no invalid
empty v1 record is embedded. Opaque current coordinator parent and exact
recipe/audio/assembly/review/export joins remain authority. Private locators and
native records stay local; selected SRT words intentionally enter public/.
The [guide](../archive-media-bundle.md) describes the additive archive CLI and
fixed members. All four v1 schema blobs and legacy commands remain unchanged.
Integrity, metadata scope, genuine review and publication stay separate.
Authored controls and all executable/schema-engine/native checks are NOT RUN.

## Retained OTS verification against a selected header (#260)

The closed [request](ots-selected-header-request-v1.schema.json) and
[report](ots-selected-header-verification-v1.schema.json) join actual retained
subject/proof bytes, the existing evaluated OTS path, a selected raw Bitcoin
header, its Merkle root and expected double-SHA256 block identity. An actual
match is conditional on that selected header; it does not authenticate chain
membership, height, confirmations, UTC, creator identity or ownership.
Pending/unsupported/mismatched/unselected states remain explicit and no trust
flag exists. No network, process, key or clock is used. See
[the guide](../ots-selected-header-verification.md). Authored controls and all
compiler/schema-engine/native qualification remain NOT RUN.

## Selected managed recovered RIFE chunks (#248/#250/#256)

The closed [managed request](managed-recovered-rife-chunks-request-v1.schema.json)
and [read-only selection plan](managed-recovered-rife-chunks-plan-v1.schema.json)
compose existing source observations and selected RIFE package availability.
Planning never resolves or installs, even when dependencies are ready; native
planning remains pending. Only explicit run may acquire permitted missing roles.
The [synthetic example](examples/managed-recovered-rife-chunks-request-v1.example.json)
shows shape, not actual native/media evidence or observed host memory.

Explicit native [request v2](chunked-recovered-rife-request-v2.schema.json),
[intent v2](chunked-recovered-rife-intent-v2.schema.json),
[status v2](chunked-recovered-rife-status-v2.schema.json),
[operation v2](rife-chunk-operation-v2.schema.json) and
[report v2](rife-chunk-report-v2.schema.json) freeze exact managed pins without
widening the five original v1 schemas or pixel/clock output contracts.
Resume uses retained native pins only. See the [guide](../managed-recovered-rife-chunks.md).
All authored controls and executable/schema/native qualification are NOT RUN.

## Selected final-audio and destination goals in bundle v3 (#255)

The closed [request](media-bundle-request-v3.schema.json),
[plan](media-bundle-plan-v3.schema.json),
[manifest](media-bundle-manifest-v3.schema.json) and
[status](media-bundle-status-v3.schema.json) compose valid old member selections
with explicitly selected current final-QC, numeric audio-policy and dated
supplied destination checks. Native child/completion/full-artifact/current
configuration joins remain required; the presented view covers the complete
accepted audio interval, never an arbitrary excerpt. Pending/unavailable/outside
results are inspectable and never grant approval. Private purpose/checker/native
records stay local; only safe outcomes/digests enter the public goal list.
Existing v1/v2 schemas and commands remain unchanged. See
[guide](../bundle-goals.md); all executable/schema/native checks are NOT RUN.

## Selected creator PNG logo (#252)

The closed [request](creator-image-request-v1.schema.json), [intent](creator-image-intent-v1.schema.json),
[operation](creator-image-operation-v1.schema.json), [binding](creator-image-binding-v1.schema.json)
and [private report](creator-image-report-v1.schema.json) add an explicit pinned static RGBA8 PNG profile.
The [synthetic request](examples/creator-image-request-v1.example.json) uses placeholder paths/digests,
not accepted source or tool evidence. See [commands and limits](../creator-image-watermark.md).
Straight PNG alpha, declared sRGB-to-BT709 conversion and exact native decode/filter identity remain
separate from visual approval; the clean archival parent remains retained. Text-v1 contracts and
4% text defaults are unchanged. No image coordinator, share, combined-caption or publication profile
is introduced. Compiler, schema-engine and native qualification remain NOT RUN.

## Reviewed direct-master caption sharing (#254)

[share-video-request-v2](share-video-request-v2.schema.json), [share-video-operation-v2](share-video-operation-v2.schema.json), [share-video-intent-v2](share-video-intent-v2.schema.json), [share-video-report-v2](share-video-report-v2.schema.json), [share-video-status-v2](share-video-status-v2.schema.json), [finishing-variants-request-v4](finishing-variants-request-v4.schema.json), [finishing-variants-plan-v4](finishing-variants-plan-v4.schema.json), [finishing-coordinator-request-v5](finishing-coordinator-request-v5.schema.json), [finishing-coordinator-plan-v5](finishing-coordinator-plan-v5.schema.json), [finishing-coordinator-status-v5](finishing-coordinator-status-v5.schema.json)
add the explicit native share v2 and finite project v4/coordinator v5 profiles.
They bind current supplied caption preview/review, source/SRT/font and complete
native share evidence; two passes and every retry use the identical existing
compositor directly from FFV1. Initial combined top/single-line limits remain.
The exclusive cap is at most 105000000 bytes. One review does not authorize
mixed plain/combined programs. Old schemas/absent fields stay unchanged.

The [synthetic v2 request](examples/share-video-request-v2.example.json) is field
shape only; its dummy declaration is not a genuine approval. See the
[operator guide](../reviewed-caption-share.md). Fifteen authored controls and
all executable/schema/native qualification remain NOT RUN.

## Actual full-master restoration/color candidate (#256)

Closed [request](master-finishing-request-v1.schema.json),
[intent](master-finishing-intent-v1.schema.json),
[operation](master-finishing-operation-v1.schema.json),
[report](master-finishing-report-v1.schema.json) and
[current observation](master-finishing-observation-v1.schema.json) describe an explicit complete
accepted-master to FFV1 candidate through existing assembly/native owners.
Required fixed 8-bit BT709 precision binds existing denoise/deband/sharpen plus
bounded numeric color in fixed order. Exact clocks, copied AAC, metadata,
complete decode and native checkpoints remain required. The actual accepted
candidate path/hash/full private report is distinct from original clean approval;
old FinalVideoHandoff schemas/variants stay unchanged. Unknown LUT/OCIO/auto/
temporal/precision selectors refuse. The unchanged original is the bypass.
The [synthetic example](examples/master-finishing-request-v1.example.json) is shape
only. See [commands, native evidence and explicit new-source downstream admission](../master-finishing.md).
All executable/schema/native qualification and authored controls are NOT RUN.

## Explicit PNG finishing coordination (#251/#252)

The closed [project request v5](finishing-variants-request-v5.schema.json) and
[read-only project plan v5](finishing-variants-plan-v5.schema.json), plus
[coordinator request v6](finishing-coordinator-request-v6.schema.json),
[plan v6](finishing-coordinator-plan-v6.schema.json) and
[status v6](finishing-coordinator-status-v6.schema.json), select the existing
pinned PNG creator owner through a distinct creator_image record. The existing
generic watermarked role stays valid for current selected-member bundle v1/v2/v3
consumers; exact private owner/native bindings distinguish its image profile.

Project v5 requires explicit nullable captions/share records, one watermarked
selection and an exact typed image-configuration digest. Coordinator v6 allows
independent watermarked, clean and clean_share children only; text branding,
caption combinations and image-marked share output require separate compositor
profiles and refuse here. Current original/master/image/tool/native acceptance
and no-replace mapped copies remain authoritative; declaring a phase never
creates ready media or creative approval. Legacy v1-v5 coordinator wires and all
old contract blobs stay unchanged.

The synthetic [project](examples/finishing-variants-request-v5.example.json)
and [coordinator](examples/finishing-coordinator-request-v6.example.json)
examples include complete selected tool/configuration fields and a matching
static configuration digest. Paths, asset/tool pins and source identifiers are
placeholders, never accepted media or native evidence. See the
[operator guide](../png-finishing-coordinator.md). Ten focused controls are
authored; compiler, schema engines, tests and native/operator qualification
remain NOT RUN.

## Explicit bounded OTS calendar candidates (#260)

The closed [request](ots-calendar-request-v1.schema.json),
[intent](ots-calendar-intent-v1.schema.json), [private report](ots-calendar-report-v1.schema.json)
and [allowlisted summary](ots-calendar-summary-v1.schema.json) bind one explicit
stamp/upgrade profile to exact sealed or retained subject/proof bytes. Existing
v3 process, provider-lock, integrity and checkpoint owners remain authoritative.
Normal client exits and actual new proof paths never grant independently trusted
chain/time, identity, ownership or publication. Existing receipts stay unchanged.
Selected calendar argv is not OS network confinement; native behavior remains
unqualified. See [the guide](../ots-selected-calendar-lifecycle.md). All compiler,
tests, schema-engine/native/network qualification are NOT RUN.

## Public creator signature verification (#258)

See [usage](../creator-signature-verification.md) and [source validation scope](../validation/aniflow-258-creator-signature.md). Nine closed local contracts preserve all existing schema blobs. Structural validity is not independent signature or identity verification.

- [aniflow.creator-signature-prepare-request/v1](creator-signature-prepare-request-v1.schema.json)
- [aniflow.creator-signature-statement/v1](creator-signature-statement-v1.schema.json)
- [aniflow.creator-signature-prepare-plan/v1](creator-signature-prepare-plan-v1.schema.json)
- [aniflow.creator-signature-denylist/v1](creator-signature-denylist-v1.schema.json)
- [aniflow.creator-signature-request/v1](creator-signature-request-v1.schema.json)
- [aniflow.creator-signature-operation/v1](creator-signature-operation-v1.schema.json)
- [aniflow.creator-signature-verification/v1](creator-signature-verification-v1.schema.json)
- [aniflow.creator-signature-report/v1](creator-signature-report-v1.schema.json)
- [aniflow.creator-signature-status/v1](creator-signature-status-v1.schema.json)

Synthetic examples: [prepare](examples/creator-signature-prepare-request-v1.example.json), [statement](examples/creator-signature-statement-v1.example.json), [verify](examples/creator-signature-request-v1.example.json). All hashes and files are placeholders; no key, certificate, signature or native acceptance is supplied.

## First-group source contracts — December10,2026

Explicit master LUT uses separate v2
[request](master-finishing-request-v2.schema.json),
[intent](master-finishing-intent-v2.schema.json),
[operation](master-finishing-operation-v2.schema.json),
[report](master-finishing-report-v2.schema.json) and
[observation](master-finishing-observation-v2.schema.json) contracts; v1 bytes
remain unchanged. Existing-key signing has separate private
[request](creator-signing-request-v1.schema.json) and public
[result](creator-signing-result-v1.schema.json) contracts.

The side-effect-free release-contract inventory hashes these exact embedded
source schemas. Discovery establishes no installed/native/model/key/crypto or
release qualification. The private signing request has no Serialize/Debug
implementation and is never a public manifest or generic provider payload.

## Existing MP4 admission and local CPU setup

The closed source-video-import
[request](source-video-import-request-v1.schema.json),
[intent](source-video-import-intent-v1.schema.json),
[operation](source-video-import-operation-v1.schema.json),
[report](source-video-import-report-v1.schema.json) and
[observation](source-video-import-observation-v1.schema.json) contracts define the
finite ordinary-MP4 admission path. Every newly converted RGB8 source frame must
match the decoded retained FFV1 master, with native complete clock/AAC/metadata
acceptance. Original bytes and unattested history remain independent. Only current
native completion emits the imported master for ordinary finishing; schema shape
or a copied report is insufficient. See the [operator guide](../source-video-import.md).

The machine envelope retains its v1 identity with additive
video_source_import_intent/plan/run/resume/status command names. Existing command
names and payload identities remain unchanged.

The [prepared CPU packet](managed-cpu-package-prepared-v1.schema.json) records exact
catalog/request/package/archive identities without qualification or installation.
Explicit local CPU installation uses the existing managed archive/store/receipt
owner and has no network transport, Python/model execution, activation or implicit
repair. A complete real reviewed runtime and checkpoint remain required inputs.
See the [local setup guide](../cpu-package-authoring.md).

All new compiler/test/schema/native/media/model/host/install/CI/release execution
remains NOT RUN under the final-sweep deferral. These interfaces are source,
not an available curated CPU bundle, Homebrew release or green qualification.
