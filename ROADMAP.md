---
schema: aether.architecture-document/v1
id: aniflow-roadmap
title: aniflow Roadmap
kind: architecture-document
version: 0.1.43
status: draft
owners:
  - egohygiene
created: 2026-08-13
updated: 2026-12-15
governed_by:
  - architecture-roadmap
depends_on:
  - aniflow-vision
  - aniflow-principles
  - aniflow-pillars
  - aniflow-foundations
  - aniflow-system
  - aniflow-architecture
  - aniflow-methodology
related:
  - aniflow-decisions
supersedes: []
---

# aniflow Roadmap

## Final boss-session owner — December15,2026

The maintainer requested one remaining Flow-suite tracker:
[Flow88](https://github.com/egohygiene/flow/issues/88). This repo's remaining open tracker scope transfers there for
independent source closeout, later hands-on checks/decisions, audit/repairs and
qualified release readiness. See the immutable [full issue/comment intake](https://github.com/egohygiene/flow/blob/cdd01b9b4f3afc065c2f68ae8c13b552f6ac62a8/docs/work/88/source-intake-20261215/README.md)
and [boss-session guide](https://github.com/egohygiene/flow/blob/cdd01b9b4f3afc065c2f68ae8c13b552f6ac62a8/docs/work/88/BOSS-SESSION-20261215.md).

Closing a superseded tracker changes ownership, not implementation or acceptance.
Every original body/comment/predecessor criterion, genuine human decision,
known failure, provider/release/consumer dependency and current execution
deferral remains active under the final owner. Unfinished implementation stays
a blocker. No compiler/tests/native/model/host/CI/install/release ran, and no
green support matrix or working Homebrew installation is inferred.
Earlier dated issue navigation below remains historical source context.


## Active consolidated roadmap — December 9, 2026

The maintainer-requested consolidation leaves **four open Aniflow issues**. They inherit all remaining requirements from the previous 18 issues, including 208 original unchecked criteria, narrative references, concrete workflow packets, comments and the complete predecessor ledger. The older issues are administratively closed with replacement links; their closure is not implementation, qualification or an approved feature disposition.

| Order | Active issue | Scope | Superseded issue ownership |
| --- | --- | --- | --- |
| 1 | [#299 — Production workflow](https://github.com/egohygiene/aniflow/issues/299) | Managed setup/recovery, independent clean/branded/captioned/share finishing, audio/destination QC and publishing bundle | #248–255 |
| Parallel optional work | [#300 — Quality and AI](https://github.com/egohygiene/aniflow/issues/300) | RIFE/restoration/color, selected model/advice profiles and the scoped reviewed-reference handoff | #256, #257, #267 |
| Parallel optional work | [#301 — Creator provenance](https://github.com/egohygiene/aniflow/issues/301) | Private signing/key lifecycle, invisible watermark research and independent OTS trust/interoperability | #258–260 |
| Final readiness | [#302 — Audit, installation and releases](https://github.com/egohygiene/aniflow/issues/302) | Real pilot/reviews, deep audit/fixes/checks, native compatibility/installer coverage, governance and software releases | #212, #261–263 |

Prioritize concrete production implementation under #299. #300/#301 can proceed independently where no real profile, human decision or selected execution is required. Optional unselected AI/proofs do not block a clean manual-SRT/offline export. The reference-handoff acceptance permits the existing synthetic/fake-producer boundary; it does not require a production generator.

Full software releases remain at the end after the Flow suite reaches the agreed readiness point. Final host/pilot/audit/compatibility/channel and actual version/tag/artifact/checksum/release obligations live in #302, coordinated with the existing [Flow #88](https://github.com/egohygiene/flow/issues/88) final sweep. A reduced issue count does not establish readiness.

## Latest merged implementation source

Drafts #288–298 were merged in numerical order. The implementation integration pin before this documentation refresh is [`4067fb25`](https://github.com/egohygiene/aniflow/commit/4067fb25cb5cac5131696325e104aa65023681c6), tree `ab3b331c9797a660bcbb92f1e0ad83286d20b8ac`. Every merge tree exactly matched its reviewed head.

| PR | Source checkpoint | Verified merge |
| --- | --- | --- |
| [#288](https://github.com/egohygiene/aniflow/pull/288) | feat(proof): verify retained OTS against a selected header | [`f1112e4f`](https://github.com/egohygiene/aniflow/commit/f1112e4f6ef7dc6c8e55569c199f1a05fbac989f) |
| [#289](https://github.com/egohygiene/aniflow/pull/289) | feat(rife): select managed dependencies for recovered chunks | [`ec7de443`](https://github.com/egohygiene/aniflow/commit/ec7de4437332dad19f558b6ba5eca88aeee3b015) |
| [#290](https://github.com/egohygiene/aniflow/pull/290) | feat(bundle): compose selected current audio and destination goals | [`3c02ad61`](https://github.com/egohygiene/aniflow/commit/3c02ad6124e7a0b9a4f9922f228ccaa7e9c70f37) |
| [#291](https://github.com/egohygiene/aniflow/pull/291) | feat(watermark): add pinned static PNG creator overlay | [`d1f785ab`](https://github.com/egohygiene/aniflow/commit/d1f785ab4f066537839ce766438517dc66122a70) |
| [#292](https://github.com/egohygiene/aniflow/pull/292) | feat(share): encode reviewed captions directly under the size cap | [`6b93429d`](https://github.com/egohygiene/aniflow/commit/6b93429d4ceb03f7f885b85208181c6290c23834) |
| [#293](https://github.com/egohygiene/aniflow/pull/293) | feat(video): execute full-master restoration and color candidates | [`4278f173`](https://github.com/egohygiene/aniflow/commit/4278f1733fda84d3b8ea1170b947aaa315b3875c) |
| [#294](https://github.com/egohygiene/aniflow/pull/294) | feat(finishing): coordinate pinned PNG creator variants | [`8ef09ffe`](https://github.com/egohygiene/aniflow/commit/8ef09ffeeb9fe8f5d245d95a40d021e6313cb491) |
| [#295](https://github.com/egohygiene/aniflow/pull/295) | feat(provenance): add bounded selected-calendar OTS candidates | [`9344add9`](https://github.com/egohygiene/aniflow/commit/9344add9ba8ee2c62fa8c5be4e8dd27b2610ac10) |
| [#296](https://github.com/egohygiene/aniflow/pull/296) | fix(advisory): admit the complete text-provider provenance contract | [`6542560a`](https://github.com/egohygiene/aniflow/commit/6542560a4110f93884ef1ac6542f71c1183d454f) |
| [#297](https://github.com/egohygiene/aniflow/pull/297) | feat(advisory): add reviewed sparse PNG vision notes | [`ec55643f`](https://github.com/egohygiene/aniflow/commit/ec55643f54591f48e280051a76d8508626a45c2c) |
| [#298](https://github.com/egohygiene/aniflow/pull/298) | feat(provenance): verify public creator signatures over exact statement bytes | [`4067fb25`](https://github.com/egohygiene/aniflow/commit/4067fb25cb5cac5131696325e104aa65023681c6) |

[The frozen source review packet](docs/validation/aniflow-source-sprint-2026-12-08.md) retains implemented profile boundaries, fixes, authored controls and evidence limits. Its earlier open/draft counts are historical; the four issues above are current task ownership.

Compiler/build/tests/format/lint, official schema engines and actual native/media/model/OpenSSL/OTS/host qualification remain **NOT RUN** for the newly integrated sources. Existing historical receipts retain their exact dated scope; source merge and GitHub metadata do not promote them. No tag/release is created by this documentation update.

## Historical roadmap snapshots

The material below is preserved as dated source/design history. Older “current,” “open,” “draft,” version or qualification statements do not override the active issues and independently observed repository state above. Full documentation reconciliation remains in #302.


> November 6, 2026 #113 source checkpoint: read-only final-video completion
> projection, exact accepted-byte recheck and public-safe view are authored.
> Flow owns downstream invocation; native qualification and released integration
> remain open. [Guide](docs/final-video-handoff.md).

> November 6, 2026 #112 source checkpoint: selected MP4 delivery metadata
> policy, closed release allowlist, private receipts/public-safe summary and
> reinspection gates are authored. Opaque/container qualification and accepted
> standalone remux remain open. [Guide](docs/delivery-metadata.md).

> November 6, 2026 #35 audio checkpoint: selected exact audio extents flow
> through source extraction, assembly and validation; rational tail/offset
> receipts and a read-only #13 signal view are authored. Automatic video-bound
> metering and native qualification remain open. [Handoff](docs/validation/aniflow-35-audio-checkpoint.md).

> November 6, 2026 source checkpoint: prior accepted Upscayl output ports now
> enter the indexed recipe through an explicit run directory, unchanged clock
> and target bypass. [Handoff](docs/validation/aniflow-111-spatial-checkpoint.md).
> #111 remains open for qualification; #64 check deferral and known failure remain.



> December 6, 2026 #251 source checkpoint: a bounded read-only finite finishing
> variant contract is authored under the existing finishing owner. Exact
> original/master, selected siblings, separate media/output identities and
> pending native/review/resource needs are explicit. Runtime composition,
> #252/#254 execution and native/consumer qualification remain open.
> [Guide](docs/finishing-variants.md).

## October 28 source and work order (historical)

The requested #24 hands-on demo continuation is saved in
[draft PR #135](https://github.com/egohygiene/aniflow/pull/135) on
`codex/24-synthetic-video-demo`, above saved source-entry draft #134 at
`1b09f835351800a45d570233f4981fdadf7aae99`. It adds watchable synthetic
landscape/portrait MP4 generation, local recipe configurations and a
[fresh-checkout walkthrough](docs/video-demo.md). Generation, aniflow trials
and automated qualification remain separately invoked. No checks or media
generation have been executed for this checkpoint; see its
[handoff](docs/validation/aniflow-24-video-demo-checkpoint.md).
The existing #24 catalog and broader sprint order remain unchanged.
Five pure regressions remain unrun. Review corrected demo-specific resource
bounds and malformed-observation refusal. First implementation save:
`7dcb367a9541294a31ec0fa85ef2e7f343199338`, tree
`1a4709ba04253847d4b8adbb0d8a761560a8afca`; all nine blobs/tree matched the
reviewed local snapshot. PR #135 was created 2026-10-28 at 08:58:34Z (UTC).
All three drafts remain unmerged; query their live heads before continuation.

Reconciled on 2026-10-28 against main
`e1634df58fa32feda23021565b032a83c5a30d66`. The maintainer-authorized stack
merged in dependency order:

| PR | Included source | Merge commit |
| --- | --- | --- |
| [#130](https://github.com/egohygiene/aniflow/pull/130) | Verified indexed-frame assembly | `41d1706f5484218df4ac8f8e0a94548976ef8869` |
| [#131](https://github.com/egohygiene/aniflow/pull/131) | Fixed indexed music-video recipe | `822c6582a8bdcf410bff0d1f1b755618249ba978` |
| [#132](https://github.com/egohygiene/aniflow/pull/132) | Target-resolution rule and bounded preview | `e1634df58fa32feda23021565b032a83c5a30d66` |

The merged tree `f70ffe58fc2b225c498feffc566baaff70203f36` matches the saved
#132 tree. Earlier first-save/source-review receipts remain in the dated
handoffs and historical snapshot below. Merge establishes source inclusion,
not passed execution checks, native qualification or ADR acceptance.
**Source package 0.3.0 remains unreleased.**

[Draft PR #133](https://github.com/egohygiene/aniflow/pull/133) retains
standalone [source-video extraction](docs/video-frame-extraction.md). Its saved
head `9e05b05574ad03cb94137f90e3525cbf51a5ebed`, tree
`ab6c2d0b4cfb0cee7d81bc2ccc30e20a055385a7`, is the base of the current
`codex/35-source-music-video-recipe` checkpoint. PR #133 remains open; this
continuation does not merge it. Its dated first-save receipt remains in the
[extraction handoff](docs/validation/aniflow-35-source-extraction-checkpoint.md).

The current source checkpoint adds
[one-command source entry](docs/music-video-recipe.md#start-with-a-source-video)
with extraction, preparation, optional upscale and assembly in one recipe root.
One immutable source intent owns fixed ordinary v3 child runs. The indexed v1
entry remains unchanged, and the accepted extraction output supplies the shared
indexed tail in memory. Initial source plans bind only extraction exactly;
geometry and target decisions await accepted extracted bytes. Target-mode
neural files are required only after that decision selects execution.
Root and independent source review found no remaining concrete blocker. The
checkpoint is saved as [draft PR #134](https://github.com/egohygiene/aniflow/pull/134),
created on 2026-10-28 at 05:53:28Z (UTC) and targeting the extraction branch. First
saved head: `55a0ba322ec914b486dd233e00c4166b1d40f2bb`; tree:
`e84c2383a7b4dc7d0ea54d88901e037c1573281a`. All 25 published blobs and the
exact tree matched reviewed local source. These first-save receipts do not pin
later documentation edits; query the PR live head before continuing. See the
[new handoff](docs/validation/aniflow-35-source-recipe-checkpoint.md).

| Capability | Current source boundary | Remaining work |
| --- | --- | --- |
| Timing and acceptance | Exact reduced clocks, explicit streams/discards, planned output sets and layered v3 acceptance are merged | Broader temporal profiles and native/platform qualification |
| Setup | Selected diagnostics, audio preparation and allenk/Upscayl configuration preparation are merged | #38: other mappings, complete environment/device identity, model discovery and qualification |
| Frame import and repair | Immutable import, generic selective repair and typed allenk repair are merged | #36: external migration, other providers/clip behavior, detection and qualification |
| Upscayl recovery | Per-frame and bounded native chunks with complete-set collection are merged | #37: historical-output adoption, full failure matrix and native/NCNN qualification |
| Source extraction | Open draft PR #133 authors a bounded source-to-original-index/PNG stage with explicit conversion observations | Broader media/audio-tail profiles and qualification |
| Verified assembly | Merged PR #130 supplies FFV1/bgr0 MP4 master, H.264/yuv420p delivery and original AAC verification | #35: broader media/tail/derived-clock handling, loudness/metadata and qualification |
| Fixed recipe | Merged PR #131 coordinates indexed input; the current stacked source checkpoint adds extraction in one root and reuses the same tail | #35 broader profile/finishing/qualification work; #107 broader manual/review modes |
| Target resolution | Merged PR #132 supplies exact/minimum targets, unchanged neural bypass and bounded same-settings preview; source entry defers geometry decisions until accepted extraction | #111: prior Upscayl spatial-index recipe entry and qualification |
| Optional RIFE | Serial 2x indexed frame output and exact derived clocks are authored | #110: derived-clock finishing/audio, broader profiles, resource evidence, recovery and qualification |
| Release | Existing source package remains unreleased | #64 qualification, Egolint #29 and #10 release-policy/native/publication gates |

The source-only composition slice is saved in open draft PR #134; PR #133
and #134 remain unmerged. It reuses the existing extraction and indexed recipe
owners without adding a
second runtime, checkpoint database or nested recipe root. Review the saved
checkpoint and sync before choosing the next scope. #35 still retains broader
source profiles, audio/tails, loudness/metadata and complete workflow qualification.
#111's prior-upscaled recipe entry remains a concrete integration follow-up;
no remaining parent scope is silently closed by source entry.

[#117](https://github.com/egohygiene/aniflow/issues/117) remains the complete
retained work ledger. #35/#111 and the other parent issues stay open.
Destination copies #83, optional exact-byte proofs #82, RIFE/finishing,
creator marks and research remain independently selected. The first core
release does not require every optional lane; #14 and #17 retain their gates.

All tests/compiler/build/dependency resolution, lint/format,
schema/naming/drift/docs validators, native/provider/CLI/media/model,
smoke/package and hosted qualification remain deferred under #64. No Actions
are dispatched or polled. The known alignment cancellation/start-marker failure
remains unresolved, cause unproven. Seventeen new source-entry regressions are
authored and unrun: ten public facade cases, five CLI cases and two exact-child
cases, with existing CLI mode/recovery coverage extended. Source review resolved
the extraction output-port handoff, root intent re-read before extraction and
shared accepted tail status reuse. The extraction handoff retains its separate
dated 13-case receipt. No passed-check result is claimed. Old successful receipts
do not qualify this source. ADR-0012 and the other proposed decisions retain
their recorded status.

## 2026-10-28 source-entry recipe authored

`SourceMusicVideoConfiguration` combines extraction and the existing recipe
configuration; the same CLI command accepts it without frame arguments.
Separate source intent/plan/status/outcome contracts preserve indexed v1 shapes.
Status dispatches by the saved intent schema. A completed compatible root
reuses accepted children without another native source probe or extraction.
Partial or incompatible child state is retained for explicit reconciliation.

Only accepted extraction provides downstream frame identities and geometry.
Conditional neural dependencies stay unrequired until the target decision
selects execution; bypass passes accepted frames unchanged. Existing source,
color, clock, audio, resource and evidence limits remain. ADR-0012 includes a
proposed source-entry extension without changing its historical proposal or
recording acceptance. See the [handoff](docs/validation/aniflow-35-source-recipe-checkpoint.md).

## 2026-10-28 source-frame extraction authored

This dated standalone-extraction snapshot is retained as history. Its next-work
claims are superseded by the source-entry checkpoint above.

The selected #35 checkpoint adds `frame_extraction` and `video extract-frames`
with plan/run/resume over one fixed native extraction stage. The existing
assembly source observer and temporal owner provide the strict original-clock
FFmpeg/ffprobe 8.0.1 profile. The complete RGB PNG output and original RIFE
input index bind source identity, exact clocks and observed decoded conversion
rather than inferred filenames or hand-authored timing. PNG storage is lossless
for converted RGB values; YUV-to-RGB rounding remains an explicit conversion.

The ordinary v3 plan, source snapshots, exact locks, accepted output sets,
writer ownership and whole-stage resume remain authoritative. Partial frames
cannot become accepted checkpoints. The unchanged indexed recipe consumes the
accepted directory and index in a separate command; source-only recipe
composition remains subsequent #35 scope. See the
[guide](docs/video-frame-extraction.md) and
[handoff](docs/validation/aniflow-35-source-extraction-checkpoint.md).

## Retained source/work-order snapshot — 2026-10-27

The following dated snapshot is retained as history. Its open-draft and next-work
claims are superseded by the active section above.

Reconciled on 2026-10-27 against main
`8cb00a323b1829de1e4b958236b6aa8529eb7045`. PR #125's generic selective repair
and PR #126's per-frame Upscayl recovery are merged. Named repair
[PR #128](https://github.com/egohygiene/aniflow/pull/128) merged at
`52d84f237baafae7cdde36bff40ad2ccf745d9df`; selected media setup
[PR #129](https://github.com/egohygiene/aniflow/pull/129) merged at
`e71a59ca35340c3beda0efab7838cfbc8718e4e1`; bounded native chunks
[PR #127](https://github.com/egohygiene/aniflow/pull/127) merged at the current
main pin. Branch `codex/35-verified-frame-assembly` publishes the selected
#35 assembly checkpoint as [draft PR #130](https://github.com/egohygiene/aniflow/pull/130),
observed open on 2026-10-27 at 17:49:28Z. Its first implementation receipt is
`ca37e01be4d366c3262391f6405e06aebf4683c2`; see the
[handoff](docs/validation/aniflow-35-assembly-checkpoint.md) for the matching
tree, source review and unrun coverage. Its saved head
`1893bfb994d79e75b08d32739ed61aa23e58cde9` is the base of the current
`codex/35-music-video-recipe` checkpoint, published as stacked
[draft PR #131](https://github.com/egohygiene/aniflow/pull/131) targeting the
assembly branch on 2026-10-27 at 18:20:11Z. Its first saved implementation is
`913e2e03b1b135043079dc88b259e15b6a69b690`; the
[recipe handoff](docs/validation/aniflow-35-recipe-checkpoint.md) retains the
matching tree and source-review receipt. Both drafts remain open and main
unchanged; these are first-save receipts, not candidate self-pins. Recipe head
`31352771bcb6e6d043bf1f19bd57b87be3853e20` is the base for the authorized
`codex/111-target-resolution` checkpoint, published as
[draft PR #132](https://github.com/egohygiene/aniflow/pull/132) on 2026-10-27
at 23:07:51Z, targeting the recipe branch. Its first saved implementation is
`586dddf0bc0b04bfe657b0ef65615f7b7da8925f`; the
[handoff](docs/validation/aniflow-111-target-resolution-checkpoint.md) records
the matching tree, source review and 17 new authored-unrun regressions.
All three drafts remain open; main and the parent heads are unchanged.
**Source package 0.3.0 remains unreleased.** This section
is the current entry point; [#117](https://github.com/egohygiene/aniflow/issues/117)
is the complete retained work ledger; focused documentation repair #118 is now
closed, while #119/#120 retain their own scope.
Re-query that ledger before selecting work rather than deriving today's queue
from the dated history below.

| Capability | Source boundary | Remaining work |
| --- | --- | --- |
| Exact timing and streams | #32 records reduced rational clocks, input-global selection, explicit discards and zero-origin CFR processing; unsupported profiles are refused | Native/platform qualification; broader temporal profiles need their own explicit policy |
| Artifact sets and acceptance | #33/#69 add layered validation and exact nonempty planned output sets; multi-artifact stages use invocation/report v2 | Optional/empty/dynamic ports remain refused; no arbitrary DAG or inferred output discovery |
| Toolchain setup | Core Linux/macOS probes, selected audio preflight, #104 registration preparation and PR #129 typed allenk/Upscayl configuration preparation are merged | #38: other typed mappings, complete environment/device identity, model locators and qualification |
| RIFE interpolation | #114 authors serial 2x RGB8/SDR frame/index output with exact derived clocks and explicit cut/endpoint holds | #110: final-video assembly/audio and derived-clock acceptance, broader rates, fresh resource evidence, finer recovery and native qualification |
| Frame import and repair | Selection, immutable import and generic direct-image repair are merged. PR #128 adds a distinct typed allenk image profile with exact same-run import dependencies and whole-stage resume | #36: pinned external migration, GWR integration, clip-only limits/seams, optional detection and native qualification |
| Upscayl recovery | Merged PR #126/#127 add per-frame and bounded native-chunk checkpoints using existing immutable stages and complete-set collection | Explicit historical-output adoption, full failure matrix and native/NCNN qualification |
| Verified assembly | Open draft PR #130 authors an FFV1/bgr0 MP4 master, H.264/yuv420p MP4 delivery and original AAC packet verification through two existing v3 stages | Broader media/tail/derived-clock profiles, qualification and remaining parent #35 acceptance |
| Fixed music-video recipe | Open stacked draft PR #131 coordinates existing indexed inputs, optional named repair, optional Upscayl and assembly through existing child v3 runs | Initial extraction, broader profiles, loudness/metadata and qualification remain #35 work; #107 retains broader manual/review recipes |
| Target resolution | Open stacked draft PR #132 authors a closed recipe rule with exact/minimum geometry, unchanged neural bypass and bounded same-settings excerpt preview | #111 retains qualification and residual integration, including broader recipe entry forms; no quality claim follows from dimensions |
| Release | Manual candidate/publication workflow source exists; no GitHub release observed | #64 qualification and #10's release-policy, version, native install/signature and publication gates |

Selected media setup retains the per-frame Upscayl default; chunk mode remains
an explicit recovery configuration choice.

PR [#105](https://github.com/egohygiene/aniflow/pull/105) merged at
`fc1cbc0cc02b4b416de4c088bf59fa562f05779b`; checkpoint #104 is closed.
PR [#115](https://github.com/egohygiene/aniflow/pull/115) merged at
`5376c48c532513aa8cd5ca6f10ff8a3b16ec58a2`; checkpoint #114 is closed.
PR [#122](https://github.com/egohygiene/aniflow/pull/122) merged at
`9c969161542fcd95592f7ca3f02cf9266c00479f`. Documentation PR #123 merged at
`97076e5cb90a88dcbcc6cc7c32598850bb70da6b`, closing #118; immutable import
PR #124 merged at `a717935b49fccf87151124a6e20efeb4281ff11c`.
PR #125 merged at `7b3aa0fc671d853518e382d74f717945940be337`; PR #126 merged at
`2add9a6b230aaf415288e6c128bcf276dc05681c`. PR #128/#129 merge receipts are
recorded above. Parents #36, #37 and #38 retain their remaining scope.
Merge establishes source inclusion, not execution qualification or ADR ratification.

The authorized #35 assembly checkpoint is saved in draft PR #130. It preserves the
existing strict original-clock CFR/SDR profile and rejects unsupported audio,
long tails, offsets and derived RIFE clocks. Open stacked draft PR #131
adds the [fixed music-video recipe](docs/music-video-recipe.md) for already
indexed inputs. Exact downstream plans wait for accepted predecessor outputs;
existing child runs retain checkpoint and validation authority. #107 keeps
broader manual/review recipes.
#36 keeps migration, other provider/clip, detection and qualification work;
#37 keeps historical-output adoption and qualification; #38 keeps other mappings,
optional probes, model discovery and complete environment/native qualification.
The opt-in [target-resolution policy](docs/target-resolution.md) under #111 is
saved in draft PR #132, stacked on PR #131. It reuses existing Upscayl recovery
and child acceptance without adding a conditional workflow engine. Next is
reviewing the published stack and syncing on the remaining useful #35 path;
no next issue has started. Parent #35 retains initial extraction, broader
media profiles, loudness/metadata and qualification. Destination copies (#83),
optional source-bound proofs (#82), RIFE/finishing, creator marks and research
remain independently selected. The first core release does not require every
optional lane; #14 and #17 retain their existing gates.

All tests/compiler/build, lint/format, naming/schema/drift, smoke/package,
native/provider/CLI and hosted qualification remain deferred under #64. The
known alignment cancellation/start-marker failure is unresolved and its cause
unproven. Old successful receipts cannot qualify this source. No product
qualification criterion is promoted by this source checkpoint. See
[the target-resolution handoff](docs/validation/aniflow-111-target-resolution-checkpoint.md),
[the recipe handoff](docs/validation/aniflow-35-recipe-checkpoint.md),
[the assembly handoff](docs/validation/aniflow-35-assembly-checkpoint.md),
[the chunk handoff](docs/validation/aniflow-37-chunks-checkpoint.md) for PR #127,
[the selected setup handoff](docs/validation/aniflow-38-media-setup-checkpoint.md)
for PR #129, [the named repair handoff](docs/validation/aniflow-36-allenk-checkpoint.md)
for PR #128 and [the per-frame handoff](docs/validation/aniflow-37-checkpoint.md)
for PR #126. Their dated draft-state receipts remain preserved history.

## 2026-10-27 opt-in target resolution authored

The selected #111 checkpoint adds a closed target-resolution rule to the fixed
music-video recipe. Explicit landscape/portrait dimensions, exact or minimum
target intent, and a separate force choice determine whether the actual stage
input needs neural processing. Both dimensions and aspect matter; a wide but
short frame is not treated as UHD merely because one axis or pixel count is
large enough. Unsupported aspect, orientation, non-square pixels or model/output
scale combinations are refused rather than silently resized, cropped or padded.

A bypass forwards the unchanged accepted input identity and records the reason,
geometry and policy identity. It does not load the neural tool/model, create a
model execution report or claim improved quality. Required import, source
preflight and assembly validation remain in force. Executing work delegates to
existing Upscayl per-frame/chunk recovery with exact selected dependencies.
See the [guide](docs/target-resolution.md) and
[handoff](docs/validation/aniflow-111-target-resolution-checkpoint.md) for the
separate 256-frame/ten-source-second preview, explicit importer pixel-ceiling
opt-in and remaining integration limits. #111 remains open; all execution
qualification remains deferred to #64.

## 2026-10-27 fixed music-video recipe authored

The selected #35 recipe starts from an existing original source video and a
complete indexed PNG workspace. Its order is fixed: frame preparation,
optional Upscayl, then the existing verified assembly profile. Named allenk
repair includes import; disabled repair selects standalone immutable import. Disabled
optional steps retain an explicit reason. Each enabled step delegates to its
existing v3 child run, with the same source, tool, configuration, accepted
output and resume requirements. Immutable recipe intent and fixed child
paths connect the steps; they do not introduce new checkpoints or a general
workflow engine.

Read-only planning exposes an exact first child plan when its inputs exist;
downstream plans remain honestly pending until accepted output bytes and the
matching updated index are available. Execution materializes those plans in
order. The [guide](docs/music-video-recipe.md) covers the configuration,
fixed-order behavior and continuation. Parent #35 remains open for broader
assembly acceptance and qualification; #107 retains general manual/review
recipes. No extraction, review automation, native qualification or release is
claimed by this source checkpoint.

## 2026-10-27 verified assembly authored

The selected #35 source checkpoint adds `video_assembly` and the thin
`video assemble-frames` CLI. Original `aniflow.rife-frame-index/v1` and
Upscayl spatial output indices retain source geometry and clocks while selecting
the actual output geometry. Two fixed ordinary Pipeline v3 stages build a full
audiovisual FFV1/bgr0 MP4 master and then an H.264/yuv420p/faststart MP4 delivery.
Both preserve admitted original AAC packets when present. FFmpeg/ffprobe 8.0.1
pins and observed interfaces, decoded master pixels, exact stream/frame clocks, and
AAC payload/timestamp/extradata/priming observations govern acceptance.

The profile does not silently pad, trim, stretch, normalize offsets, transcode
unsupported audio or accept a derived RIFE clock. Imported source/PNG lineage
remains declared, and earlier processing remains unknown. Existing v3 plan,
provider locks, run/resume/status, immutable checkpoints and acceptance remain
the authority; there is no new scheduler, runtime or mux service.

The [guide](docs/video-assembly.md) connects existing repair/upscale artifacts
to assembly explicitly. It is not an automated complete recipe. Parent #35
remains open for broader assembly and workflow acceptance. All execution
qualification remains deferred under #64; source-supported FFmpeg arguments
are not evidence that an installed native build has passed this profile.

## 2026-10-27 bounded native chunks authored

[Draft PR #127](https://github.com/egohygiene/aniflow/pull/127) adds explicit
`execution.mode: bounded_chunk` while
keeping the default per-frame policy. One native directory process handles each
bounded chunk; one ordinary v3 stage owns its complete accepted directory and
report. At 64 frames per chunk, a 5,602-frame workspace uses 88 chunk stages and
a final collector. Frame, chunk, plan and storage limits still apply.

Compatible accepted chunks are reusable. An interrupted or invalid chunk stays
pending as a whole and receives one new attempt on explicit resume; its loose
partial files cannot become checkpoints. Source mappings, model/binary/settings
pins, chunk boundaries, timeout and complete-set collection remain explicit.
Progress counts accepted/reused frame cardinalities at chunk boundaries. No
provider-local checkpoint store or alternate process runtime is introduced.

Dedicated native timeout and capture bounds leave FFmpeg/audio limits unchanged.
Metadata admission conservatively accounts for repeated stage records and the complete
frame mappings in plans/reports;
retained PNG copies still need substantial disk space. See the
[guide](docs/upscayl-recovery.md) for a longer-video configuration and storage
example. Native/failure qualification and explicit historical-output adoption
remain open. This section records authored source, not passing execution.

The dated per-frame and repair entries below preserve their original checkpoint
state; the merge facts and active work order above supersede their draft labels.

## 2026-10-27 selected media setup authored

`toolchain prepare-media` maps one explicit selected capability and dependency
inventory into the existing allenk repair or Upscayl recovery configuration.
Closed typed options come from the selected capability's `effective_settings`;
there is no duplicate options document or implicit capability discovery.
Bounded local observation and exact mapping requirements produce one inert
`configuration.json` or retain actionable unready diagnostics without files.
Preparation reads no source media, launches no tool, writes no configuration,
registers no provider and installs/downloads nothing. Existing media facades
retain source-bound registration, exact locks, processing preflight and resume.

The selected profile keeps native/requested scales, model files, version/package
claims and backend observations separate. The shared Upscayl model-name guard
also covers the pinned interface's 8x/16x inference cases. Native qualification
remains false and complete host/runtime identity remains unobserved. Other
adapters, optional live probes, model discovery and platform qualification stay
under #38. See the [setup guide](docs/toolchain-media-setup.md) and
[handoff](docs/validation/aniflow-38-media-setup-checkpoint.md).

## 2026-10-27 named allenk repair authored

The separate typed allenk profile pins one current or legacy visible-overlay
family, fixed direct-image argv, threshold, executable and decoder. It omits
optional denoising and automatic cross-profile fallback. Its distinct capability
can resume compatible whole import/repair stages; the generic arbitrary-argv
capability remains fresh-run only. Generic v3 entry points recheck selected
component files and require the exact same-run importer and configuration before
reuse. An interrupted repair stage retries all selected frames once; partial
candidate files never become accepted checkpoints.

Existing immutable import, unselected-byte preservation, exact source timing,
PNG structure/CRC and full decode owners remain unchanged. The named report
separates observed binary/version and compiled-profile bindings from unobserved
shared-library/host identity and native qualification. Source-derived interface
support is not proof of visual repair or complete environment identity. See
[the guide](docs/frame-repair.md) and
[handoff](docs/validation/aniflow-36-allenk-checkpoint.md).

## 2026-10-27 bounded Upscayl recovery authored

[Draft PR #126](https://github.com/egohygiene/aniflow/pull/126), stacked on
still-open repair draft #125, saves the #37 checkpoint. It uses one existing
Pipeline v3 stage per frame and a final
collector. Frame stages are independent of each other, so retrying a missing or
invalid frame does not discard compatible later frames. Complete output assembly
still requires every frame. A finite input bound prevents accidental expansion
into an unbounded number of stages; repeated manifest records have a storage
cost even though this creates no new execution or checkpoint owner.

The explicit binary, model pair, input bytes, exact timing and settings bind each
checkpoint. Native model scale and requested output scale remain separate;
successful processing requires observed output geometry and full decode.
The spatial output index retains original source timing and records new geometry
separately; it does not rewrite historical inspection or imply RIFE compatibility.
Each explicit run/resume attempts pending work once. This adds no automatic
unbounded retry, model switch, imported-history inference or global cache.
Generic v3 entry points also recheck current component files and require the
collector's expected same-run frame producers. Resume does not charge a second
fresh-run allocation for already retained frames; each new operation still
checks available storage.
Existing native directory-batch behavior remains available. Source-derived
interface support is separate from actual Apple Silicon/NCNN qualification.
See [the guide](docs/upscayl-recovery.md).

## 2026-10-27 selective direct-image repair authored

The [draft PR #125](https://github.com/egohygiene/aniflow/pull/125) checkpoint
for #36 adds a public repair facade and thin CLI over two existing
ordered stages: immutable import, then explicit selected-frame processing.
Output names, ordinals, timing and total cardinality remain complete; every
unselected frame is byte-preserved. Current processor/decoder observations do
not invent historical processing or certify that a visual repair succeeded.
It adds no new scheduler or retained-stage adoption path. The profile is generic
direct-image processing with fresh runs only; generic resume is explicitly
refused until external identity is sufficient. Named providers, clip splitting,
external manifest migration and native qualification keep their own remaining scope.

## Reading the retained history

The dated checkpoints below, the managed execution snapshot and the original
version horizons retain the state observed when they were written. Their
`current`, `next`, `draft`, completion and test claims are historical, not the
active queue. In particular, old mentions of open #104/#114, first-stream or
average-rate constraints, single-output-only execution and absent cache support
must not override the current source summary above. Historical validation
receipts and issue/PR histories remain unchanged.

## 2026-10-26 explicit frame-selection preview authored

The first bounded [#36](https://github.com/egohygiene/aniflow/issues/36)
checkpoint adds a read-only public library and machine CLI preview. Existing
exact frame-index declarations supply the clock/mapping; one-based inclusive
user ranges become sorted half-open ordinals and rational source-time spans.
Complete mapping/count checks reject duplicates, missing declarations,
out-of-bounds/overlapping selections and declared 299-to-240 truncation.
Selected/unselected cardinality is intent, not observed untouched-byte evidence.
No second frame manifest, RIFE tool/configuration, provider launch, image decode
or import-stage acceptance is introduced. Historical processing remains unknown.

The [guide](docs/frame-selection.md) and
[handoff](docs/validation/aniflow-36-checkpoint.md) record the exact remaining
immutable import, decoded-image, `video-frames/1` migration and selective repair
boundaries. Ten focused regressions and the additive plan schema are authored;
tests, compiler/build, lint/format, schema, native/provider/CLI and CI execution
remain deferred under #64. Parent #36 stays open. This source checkpoint does
not qualify a release or close the retained full roadmap [#117](https://github.com/egohygiene/aniflow/issues/117).

## 2026-10-14 serial RIFE interpolation authored; qualification deferred

Checkpoint #114 starts #110's configurable interpolation lane independently
of draft PR #105. A typed frame-directory provider, read-only planner, exact
2x rational clocks and cut/endpoint holds reuse existing Pipeline v3 authority
and process execution. CPU is explicit by default; one active pair and `1:1:1`
workers avoid directory queue amplification. Automatic Apple Silicon policy
uses padded-1080p admission; larger settings require declared memory headroom.
Heuristic memory/storage admission does not reserve resources or enforce a
RAM/VRAM quota. Source review addresses a reported laptop crash without
claiming its cause or native safety.

All checks remain unrun under #64. Parent #110 stays open for final-video
assembly, derived-clock acceptance, broader rates, cut/import ergonomics,
fresh resource/device observations, pair checkpoint recovery and native
qualification. See the [RIFE guide](docs/video-interpolation.md). Optional
upscale #111, metadata #112 and final handoff #113 remain future lanes under
#107/#35; #81 owns creator marks. Existing release/qualification gates and the
separate #104 draft are unchanged.

## 2026-10-05 audio toolchain processing guard authored

Checkpoint #103 extends draft PR #100 with explicit selected-stage bindings
between profile/inventory evidence and the existing native-v2 audio-inspection
adapter. Exact tool paths, pins and observed versions must agree with closed
adapter settings and resolved provider-lock components. The plan binds the
preflight document digest, which run/resume require and freshly check before
source rebinding, cache access or launch. Historical unguarded plans remain
readable. This does not create registrations or install dependencies.

All execution checks remain unrun under #64. Parent #38 retains further typed
adapter mappings, complete environment identity, optional tool/device probes,
model discovery, setup materialization and qualification. The broader lane
remains #36 → #37 → #35 → #83 → #82. See the
[preflight guide](docs/toolchain-preflight.md) for the bounded first integration.

## 2026-10-04 macOS core probe adapter authored

Checkpoint #102 extends draft PR #100 with macOS support for the existing
explicit FFmpeg/ffprobe diagnostic profiles. The host adapter observes exit
without reaping the leader until process-group cleanup is finished; shared
capture, deadline, hash, cancellation and report semantics remain intact.
Focused synthetic lifecycle coverage is authored, with all execution checks
and actual macOS qualification deferred under #64.

Next under #38: connect selected toolchain evidence to explicit adapter setup
and processing preflight, then continue optional tool/device probes and model
discovery. Parent #38 remains open. The broader implementation lane remains
#36 → #37 → #35 → #83 → #82; actual Flow integration still requires the
qualified immutable release and downstream adapter work.

## 2026-10-04 bounded core probes authored

Checkpoint #101 extends the still-open toolchain draft PR #100 with a separate
`toolchain probe` library/CLI operation. It runs only fixed diagnostic queries
against explicitly pinned FFmpeg/ffprobe executables, retaining process outcomes,
bounded captures and parsed version/option/codec/filter/compiled-backend facts.
Offline doctor/plan remain unchanged. Compiled hardware support is separate
from device availability; native qualification remains false.
The first live adapter targets Linux excluding uClibc; macOS live probing needs
a safe cleanup adapter. Offline planning retains its existing host behavior.

All probe execution, synthetic tests, compiler/build, format/lint, schema and
native/hosted qualification are unrun under #64. #38 still owns other tool and
device probes, complete environment/adapter identity, explicit registration
setup, processing-preflight integration, model discovery and native evidence.
See [probe guidance](docs/toolchain-probes.md). The following implementation lane
remains #36 → #37 → #35 → #83 → #82 after the remaining #38 work.


## 2026-10-04 toolchain planning checkpoint; parent remains open

PR #96 merged native audio #80 into main
`0e5773062a7a3d2d07e05d47d698a38002bd670b`; no pending Aniflow PRs were
observed when this work started. #38 now has an authored first checkpoint:
#97 profile/evidence contracts, #98 offline doctor/setup plans and #99 examples,
upstream notices and deferred qualification. See the
[toolchain guide](docs/toolchain-profiles.md).

Profiles select capabilities explicitly, retain local byte identity separately
from supplied version/build/backend observations, and record native/requested
model scales separately. Plans do not execute or install dependencies or
register native CLIs as Pipeline v3 providers. #38 stays open for bounded live
probes, complete adapter/registration preparation, processing-preflight
integration, model-location discovery and actual platform evidence. All checks
remain unrun under #64, including the unchanged alignment cancellation failure.

After the remaining #38 work: #36 → #37 → #35 → #83 → #82. Flow #78 preserves
the AMV preset proposal. Release gates remain #64/Egolint #29 → actual #10
publication → Flow #51, with #40/Flow #75 for the later music-video profile.


## 2026-10-03 native audio authored; qualification deferred

PR #92 merged #69 and checkpoints #89–#91 into main
`cb19cdba8b1f8be1dcc2192cab12947aba3995d7`. Issue #80 now has authored
native technical inspection (#93), format-aware signal measurements (#94), and
contracts/synthetic coverage/handoff (#95). The bounded classic RIFF profile adds
PCM24 and finite float32 without quantizing the original; report and settings
versions retain historical PCM16 semantics. Native loudness/true-peak remain
explicitly unavailable. See [the handoff](docs/validation/aniflow-80-checkpoint.md).

All checks remain unrun under #64; broader corpus ownership remains #24 and
actual native tool/platform support requires later evidence. Next suggested
implementation: #38 toolchain profiles, then #36 workspace import/selective
repair, #37 Upscayl recovery, #35 composition, #83 exports and #82 provenance.
Optional #81 creator marks and #39 experiments do not block ordinary delivery.
[Flow #78](https://github.com/egohygiene/flow/issues/78) captures a reusable AMV
preset on top of the released adapter/profile; it is not implemented here.
The first release still requires Egolint #29 and #64 qualification before actual
#10 publication and Flow #51. The later music-video release uses #40 and Flow #75.


## 2026-10-02 exact output sets authored; qualification deferred

[#69](https://github.com/egohygiene/aniflow/issues/69) is implemented through
#89 (versioned identities), #90 (execution/acceptance/recovery), and #91
(synthetic coverage and consumer handoff). Providers with `one_or_more` or
`many` output ports use explicit v2 invocation/report contracts for a finite,
nonempty set of named artifacts. Existing `one` ports retain v1 behavior.
Optional, unbound and empty output sets remain refused; no output discovery or
arbitrary DAG execution is introduced.

Each artifact keeps its own identity, lineage and component evidence. The
complete planned set and all stage gates must accept before a checkpoint or
cache entry can establish completion. Synthetic interruption, sibling tampering,
missing/extra outputs, report downgrade and reuse coverage is authored, not run.
See [the implementation handoff](docs/validation/aniflow-69-checkpoint.md).

Main includes PR #88's release tooling and PR #84's manual media guidance at
`be2833185c0737e5e955e5a34cabd773bc6d3f5f`. #64 still owns accumulated
qualification and the known alignment cancellation failure. #80 is the next
suggested implementation checkpoint; #10 still requires Egolint #29,
qualification and a real immutable release before Flow #51 consumption.

## 2026-10-02 Rust release implementation; qualification and publication pending

The bounded #24 checkpoint merged in [PR #78](https://github.com/egohygiene/aniflow/pull/78)
at `b0a346c8705927bb5db07333609c55ea0551bf7b`, closing #75–#77. Parent #24
retains broader corpus coverage; #64 retains execution and the known alignment
cancellation failure. The #10 implementation merged in
[PR #88](https://github.com/egohygiene/aniflow/pull/88) at
`15a948aae16d2c85e175a69096fc567e5a6832ff`, closing #85 (authority and
preparation), #86 (native bundles/evidence), and #87 (manual Relay handoff).

See [release guidance](docs/releases.md) and [the current handoff](CONTINUITY.md).
Cargo remains 0.3.0; no release was selected, tagged or published. Authored checks
and a Linux x86-64/macOS arm64 candidate matrix are not passing evidence.
Aether #61, Hygiene #27 and Relay #47 are closed; Egolint #29 is still open.
#10 stays open until qualification, reviewed version/changelog preparation and
the first immutable release are observed. Flow #51 remains gated by that release.
#69 is a separate multi-artifact-output feature; #84 captures the manual-media
workflow below and is not part of this release implementation.

## 2026-10-02 manual audio/video release-preparation capture

[#79](https://github.com/egohygiene/aniflow/issues/79) captures the evolving manual
workflow with **Akashic as the first pilot**, extending #35–#40 rather than
duplicating video repair/upscale, provider runtimes or shared timing/validation.
The [exploratory spec](docs/specs/media-release-preparation.md),
[operator runbook](docs/media-release-preparation.md) and
[private receipt template](docs/templates/media-release-receipt.md) preserve the
branches, optional experiments, exact-byte evidence and restart instructions.

Bounded follow-ups: [#80](https://github.com/egohygiene/aniflow/issues/80) native
PCM24/float32 audio inspection; [#81](https://github.com/egohygiene/aniflow/issues/81)
optional creator watermark qualification; [#82](https://github.com/egohygiene/aniflow/issues/82)
provenance/OTS handoff; [#83](https://github.com/egohygiene/aniflow/issues/83)
destination exports/preflight. Trusted C2PA and invisible-cleanup experiments
remain optional; no visible branding is introduced by this capture.

This documentation/roadmap checkpoint performs no media processing, watermark
embedding, proof verification, signing, rights filing or publication. Native
float32 baseline analysis remains unsupported by the existing PCM16-only audio
profile. The next pilot action is recover actual sources and inspect them without
changing their bytes. #64's deferred qualification and the active
#24 → #10 → Flow #51 product lane remain unchanged.

## 2026-10-02 bounded corpus implementation; execution deferred

#34 and #71–#73 landed via [PR #74](https://github.com/egohygiene/aniflow/pull/74)
at `48ea034897d27438fbec526e01d7e65a98104955`. #24 is implemented through
#75 (identities/recipes), #76 (public-contract and native consumers), and #77
(drift gates, bounded tiers and handoff). See the [corpus guide](docs/adversarial-corpus.md)
and [catalog](conformance/temporal-v1/catalog.json).

The bounded checkpoint contains 86 deterministic cases, five tool-bound native
profiles and source-pinned locators for existing audio, temporal, provider,
recovery, acceptance and cache tests. Authored expectations and source digests
do not establish passing tests or platform support. #24 remains the corpus
parent with its original acceptance and explicit expansion areas; #64 owns
accumulated qualification and the known alignment cancellation failure.
The ordered product lane can proceed after review to #10, subject to its open
Egolint #29 dependency, then Flow #51. #69 remains separate.

## 2026-10-02 cache reuse implementation; qualification deferred

#33 and #66–#68 closed via [PR #70](https://github.com/egohygiene/aniflow/pull/70),
merged at `6a63bdbe6dd294e549a5addf2413ac4d264edd14`. The historical publication
blocker below is resolved. #34 now has authored implementation in checkpoints
#71 (contracts/ownership), #72 (reuse/reruns) and #73 (operations/docs/coverage).
See the [cache guide](docs/cache-reuse.md) and [spec](docs/specs/content-addressed-reuse.md).

This pass adds opt-in owned stage caches, current acceptance after materialization,
explicit rerun frontiers, atomic publication, storage preflight, writer locks,
read-only inspection and explicit invalidation/pruning. Tests and broader checks
remain unrun under #64; original requirements are not claimed as qualified.
#69 stays open for multi-artifact ports. After review and merge, the ordered
product lane continues with bounded #24 corpus work, #10 release conventions and
Flow #51, subject to live dependencies. No later issue is implemented here.

## 2026-10-01 layered validation authored; publication and checks pending

[#32](https://github.com/egohygiene/aniflow/issues/32) merged via
[PR #65](https://github.com/egohygiene/aniflow/pull/65) at
`1ef234f8186f311dfa7cc889855993844739f227`. The maintainer then authorized #33.
This section supersedes the historical draft ordering below.

[#33](https://github.com/egohygiene/aniflow/issues/33) is authored locally on
`feat/aniflow-33-layered-validation`: exact inline validator planning,
component/stage/candidate-master/delivery evidence, runtime/resume/status gates,
a pinned native temporal adapter, schemas and synthetic coverage. Checkpoints
are tracked in #66, #67 and #68; multi-artifact ports remain bounded follow-up
#69. See the [guide](docs/layered-validation.md) and
[handoff](docs/validation/aniflow-33-checkpoint.md).

No #33 test, build, lint, formatting, schema, smoke, package or CI qualification
has run. The maintainer's #64 deferral remains in force. Automatic approval
review blocked the checkpoint push for lacking explicit authorization to
publish newly authored code to GitHub; the completed local branch awaits that
authorization before a draft PR can be opened. No #33 merge is authorized.

Next after review and merge: #34 content-addressed reuse and operational
controls, then the bounded #24 corpus, #10 release and flow #51 integration.
No #34 implementation has started.

## 2026-10-01 exact temporal implementation; checks deferred

[#13](https://github.com/egohygiene/aniflow/issues/13) and
[#51](https://github.com/egohygiene/aniflow/issues/51) closed when maintainer-authorized
[PR #63](https://github.com/egohygiene/aniflow/pull/63) merged at
`1b1d8c778d9eac04bb1c1e2376ac577ef35537dc`. The known hosted alignment cancellation
failure remains open in [#64](https://github.com/egohygiene/aniflow/issues/64).
This section supersedes historical draft/pause ordering below.

[#32](https://github.com/egohygiene/aniflow/issues/32) is authored in
[draft PR #65](https://github.com/egohygiene/aniflow/pull/65): exact rational
frame/packet clocks, explicit input-global selection/discards, typed unsupported
profiles, source-time bindings and v2 segment/reconstruction records. See the
[temporal guide](docs/temporal-correctness.md) and
[implementation receipt](docs/validation/aniflow-32-implementation.json).
Thirty protocol fixtures and fourteen Rust regression tests are authored.

The maintainer requested deferring test/check runs and CI/refactoring polish to a
later deep audit of aniflow, optiflow, renderflow and flow. No local test, build,
compiler/check, schema, smoke, docs/package qualification or hosted-CI polling
is claimed for #32. Original requirements and test assertions remain intact.
Source-media safety and honest unsupported/refusal behavior remain required.
Do not treat this implementation pass as model/platform or release qualification.

Next after PR #65 merges: **#33 layered validation and evidence-rich delivery**,
then #34 cross-run reuse → bounded #24 corpus → #10 release → flow #51.
The maintainer reviews/merges each bounded draft; no dependent implementation
has started in this checkpoint. #64 owns later accumulated validation debt.

## 2026-10-01 integrated audio reconciliation locally validated draft

The live [#13 mini roadmap](https://github.com/egohygiene/aniflow/issues/13)
remains the parent for ten bounded audio checkpoints. This section supersedes
older execution ordering below. User-authorized
[PR #62](https://github.com/egohygiene/aniflow/pull/62) merged at
`e0b63d2e3650efed1f4239a286db7970d8e354a5`; fresh main and all closed
#42–#50 prerequisites were rechecked before starting #51 in
[draft PR #63](https://github.com/egohygiene/aniflow/pull/63), now locally
validated for maintainer review and kept draft at the user's request.
Implementation, synthetic validation and a feature merge remain distinct from
model accuracy, native-platform support and release qualification.

| Checkpoint | Current state | Merged prerequisites |
| --- | --- | --- |
| [#42](https://github.com/egohygiene/aniflow/issues/42) | Normalized analysis contract; merged via [#52](https://github.com/egohygiene/aniflow/pull/52) | None; #8 is merged |
| [#43](https://github.com/egohygiene/aniflow/issues/43) | Offline technical inspection; merged via [#53](https://github.com/egohygiene/aniflow/pull/53) | #42 |
| [#44](https://github.com/egohygiene/aniflow/issues/44) | Loudness, peaks, silence and clipping; merged via [#54](https://github.com/egohygiene/aniflow/pull/54) | #42, #43 |
| [#45](https://github.com/egohygiene/aniflow/issues/45) | Provider-neutral stem lineage; merged via [#57](https://github.com/egohygiene/aniflow/pull/57) | #42, #43, #8 |
| [#46](https://github.com/egohygiene/aniflow/issues/46) | Tempo, beat and key estimates; merged via [#58](https://github.com/egohygiene/aniflow/pull/58) | #42, #43 |
| [#47](https://github.com/egohygiene/aniflow/issues/47) | Loss-aware lyrics and timed-text conversion; merged via [#59](https://github.com/egohygiene/aniflow/pull/59) | #42 |
| [#48](https://github.com/egohygiene/aniflow/issues/48) | Offline timestamped transcription; merged via [#60](https://github.com/egohygiene/aniflow/pull/60) | #42, #43, #47 |
| [#49](https://github.com/egohygiene/aniflow/issues/49) | Reviewed-lyrics alignment; merged via [PR #61](https://github.com/egohygiene/aniflow/pull/61) | #42, #43, #47 |
| [#50](https://github.com/egohygiene/aniflow/issues/50) | Probabilistic MIDI candidates; merged via [PR #62](https://github.com/egohygiene/aniflow/pull/62) | #42, #43 |
| [#51](https://github.com/egohygiene/aniflow/issues/51) | Integrated workflow and consumer closeout; local checks complete in [draft PR #63](https://github.com/egohygiene/aniflow/pull/63), retained draft for maintainer review | #42–#50 |

The merged features retain their own exact scope and local evidence:

- [Foundation](docs/audio-analysis.md) and [#42 receipt](docs/validation/aniflow-42-local.json).
- [Technical inspection](docs/audio-inspection.md) and [#43 receipt](docs/validation/aniflow-43-local.json).
- [Signal analysis](docs/audio-signal-analysis.md), [#44 receipt](docs/validation/aniflow-44-local.json) and the separately merged [#55 high-rate receipt](docs/validation/aniflow-55-local.json). PR #56 added only four qualified high-rate true-peak profiles; historical v1 evidence remains readable.
- [Stem lineage](docs/audio-stem-lineage.md) and [#45 receipt](docs/validation/aniflow-45-local.json), building on the merged [offline Demucs profile](docs/offline-demucs.md). Exact duration comparison does not prove onset or phase alignment.
- [Musical estimates](docs/audio-musical-analysis.md) and [#46 receipt](docs/validation/aniflow-46-local.json), with retained heuristic uncertainty and separately recorded synthetic real-analyzer observations.
- [Timed-text conversion](docs/timed-text.md) and [#47 receipt](docs/validation/aniflow-47-local.json), with supplied timing, explicit losses and unchanged review authority.

The merged [transcription guide](docs/audio-transcription.md) and
[#48 receipt](docs/validation/aniflow-48-local.json) retain the exact synthetic
checks, earlier validation failures and follow-up results. Actual whisper.cpp
inference and recognition quality remain unverified; a feature merge does not
supply that evidence.

The merged [alignment guide](docs/audio-lyrics-alignment.md) describes #49's
optional pinned local PocketSphinx profile. It preserves the original reviewed
text and its supplied provenance while proposing separate candidate word/cue
timing. Native forced alignment does not establish that the words were spoken,
that the timing is accurate, or that the supplied reviewer is authentic.
The [recovery checkpoint](docs/validation/aniflow-49-checkpoint.md) and
[local receipt](docs/validation/aniflow-49-local.json) record the pushed
savepoints, 328 Rust tests, 29 focused MSRV tests, schema/docs/package and
synthetic smoke checks, development corrections and remaining gates. Local synthetic contract
and refusal checks do not qualify real forced alignment, singing accuracy,
native-platform support or release readiness. Parent #13 remains open; only the
reconciled #51 closeout owns its completion.

The current [MIDI guide](docs/audio-midi.md) describes #50's optional pinned
Basic Pitch 0.4.0 CPU profile. It produces probabilistic note candidates and
a bounded Standard MIDI File export with normalized evidence. Native activation
strength is not calibrated confidence, an instrument assignment or score truth.
The [recovery checkpoint](docs/validation/aniflow-50-checkpoint.md) and
[local receipt](docs/validation/aniflow-50-local.json) record pushed savepoints,
364 Rust tests, 36 focused MSRV tests, adapter/schema/Task checks, full synthetic
smoke, independent captured-document and MIDI read-back checks, strict docs and
source-package verification. Actual model inference/accuracy, native-platform
support and release qualification require separate evidence.

The [integrated synthetic workflow](docs/audio-workflow.md),
[support matrix](docs/audio-support-matrix.md),
[consumer guide](docs/audio-consumers.md) and
[recovery checkpoint](docs/validation/aniflow-51-checkpoint.md) reconcile all
original parent acceptance items and eight delivered capability families.
Different admitted input profiles retain their own source clocks; synthetic
stem lineage does not prove waveform/onset correspondence. Concrete renderflow
Sonic DNA ingestion remains renderflow #397 and the released flow adapter
remains flow #51 after aniflow #10.

The [historical progress receipt](docs/validation/aniflow-51-progress.json)
retains the first complete smoke's unexpected musical snapshot sibling and
passing local checks. The final receipt supersedes its pending blocker after
complete qualification outside synchronized scratch. Evidence strongly supports
an external sync writer, without syscall attribution; no product fix, retry loop
or weaker artifact assertion was introduced. PR #63 remains draft at the user's
request.

The [#51 local receipt](docs/validation/aniflow-51-local.json) pins implementation
`70ef699ac681194efa768d72367e7b2a97b0068a` and records 364 Rust tests,
35 focused conformance/tampering tests, 93 family schema tests, strict lint/docs,
compiled package, actual Task checks and complete repository synthetic smoke.
The final integrated slice passed 28 cases across 11 runs, retaining 423 documents,
44 outputs and 20 upstream links with independent schema/digest/semantic checks
and external MIDI read-back. The support matrix reconciles all 14 parent items;
the fixture index contributes 148 bounded cases to #24. Original CI wording is
retained under the accepted local-check disposition; hosted CI remains unverified.

Parent #13 remains open until PR #63's final evidence is reviewed and merged.
Then #32 is the next gate, followed by #33 → #34 → bounded #24 → #10 → flow #51.
Preserve draft and validation checkpoints, record local evidence and keep
unsupported/model/platform/release dispositions explicit. The maintainer owns
review and merge for #51; do not wait for hosted CI.

The downstream product order remains #13 → #32 → #33 → #34 → bounded #24
closeout → #10 → [flow #51](https://github.com/egohygiene/flow/issues/51).
Generalized stream timing belongs to #32, layered completion gates to #33,
and cross-run reuse to #34. Provider-owned analysis evidence is not any of those
gates. Provider audit #17 and ADR-history reconciliation #14 remain separate
later lanes. No aniflow release is created by this checkpoint.

## 2026-09-25 live suite handoff

> [!IMPORTANT]
> This section supersedes older current-gate ordering below where it conflicts.
> The newer decomposition recorded in #24 is the near-term execution authority.
> Re-query live issue, release, and CI state before starting a branch.

### Immediate aniflow chain

```text
#8 → #13 → #32 → #33 → #34 → bounded #24 closeout → #10 → flow #51
```

1. [#8](https://github.com/egohygiene/aniflow/issues/8) — integrate the
   offline-first Demucs vocal-stem workflow through aniflow's bounded provider
   model.
2. [#13](https://github.com/egohygiene/aniflow/issues/13) — add typed,
   time-indexed audio feature, lyrics/timed-text, and MIDI candidate analysis.
3. [#32](https://github.com/egohygiene/aniflow/issues/32) — finish
   stream-aware temporal correctness: rational time, explicit stream identity,
   timestamp semantics, synchronization, and source-time provenance.
4. [#33](https://github.com/egohygiene/aniflow/issues/33) — make layered
   validation and evidence-rich delivery a real completion gate.
5. [#34](https://github.com/egohygiene/aniflow/issues/34) — add explainable
   content-addressed cross-run reuse and operational controls.
6. Close the remaining bounded fixture families under
   [#24](https://github.com/egohygiene/aniflow/issues/24) without turning the
   corpus into one giant blocking implementation issue.
7. [#10](https://github.com/egohygiene/aniflow/issues/10) — publish the first
   immutable independently installable aniflow release after re-checking its
   external release-convention dependencies.
8. Hand that immutable release to
   [flow #51](https://github.com/egohygiene/flow/issues/51).

The provider SDK/runtime/Pipeline-v3 planning, execution, resume, and conformance
foundation is already landed. The current lane should build temporal/audio
capability and release truth on top of those contracts rather than inventing a
second execution system.

[#14](https://github.com/egohygiene/aniflow/issues/14) remains the ADR-history
lane, and [#17](https://github.com/egohygiene/aniflow/issues/17) remains the
post-roadmap repository/backlog/Identity audit. Neither should silently replace
the active product sequence above.

> **Historical managed snapshot (September 2026).** Preserved without rewriting
> its embedded manifest or step records. Its states and issue-generation
> language do not authorize current work; use the current entry point and #117.

<!-- BEGIN ROADMAP EXECUTION SNAPSHOT -->
<!-- roadmap-manifest
schema: hygiene.roadmap/v1alpha1
repository: egohygiene/aniflow
visibility: public
publication: central
route: /roadmap/aniflow/
updated: 2026-09-25
-->
## 2026-09-20 execution snapshot

> This evidence-reconciled snapshot is the issue-generation and visual-roadmap handoff. The longer-horizon strategy below remains canonical context; generated HTML, JSON, progress, issue plans, and commit lists are projections.

**Lifecycle:** functional Rust alpha  
**Current gate:** Publish the first verified release in #10 while provider
capabilities and adversarial-corpus work continue in #8, #13, and #24.
**North-star outcome:** A bounded, resumable, temporally correct offline media-analysis pipeline with explicit library and provider contracts.

### Visual roadmap publication

**Mode:** `central`  
**Route:** `/roadmap/aniflow/`  
**Current publication evidence:** Source-only Rust library and CLI; no GitHub release or Pages publication observed.

Publish the public-safe projection through egohygiene.io at /roadmap/aniflow/. This repository owns intent and acceptance evidence; it does not add a second site deployment.

### Quest line

<!-- roadmap-step
id: ANI-Q01
status: complete
depends_on: []
issues: [3, 4, 5, 7]
-->
#### ANI-Q01 — Build the Rust pipeline foundation

**State:** `complete`  
**Depends on:** None

**Outcome:** Library extraction, contracts, and architecture graph form a functional alpha.

**Exit criteria:**

- [x] The library and CLI compile on supported platforms.
- [x] Core contract and architecture artifacts are present.

**Current evidence:**

- Issues #3, #4, #5, and #7 correspond to landed architecture, extraction, contracts, and graph work.
- Latest audited merge 66368c7a61124a46944df79d7c77b17f5c2a11a4 landed on 2026-08-20.

<!-- roadmap-step
id: ANI-Q02
status: active
depends_on: [ANI-Q01]
issues: [10]
-->
#### ANI-Q02 — Restore CI and release truth

**State:** `active`
**Depends on:** `ANI-Q01`

**Outcome:** All required workflows are green and the documented version matches a published artifact.

**Exit criteria:**

- [x] The lowercase checker accepts the corrected personal-model title.
- [ ] A tagged release backs the documented version or the version claim is removed.

**Current evidence:**

- PR #16 corrected the personal-model title; main at
  e036ca23c3ee81ea1bd962c7a066012a0d74d887 passes Linux stable, MSRV,
  macOS, and repository validation.
- Issue #10 remains the release-publication checkpoint; no release is claimed
  by this roadmap.

<!-- roadmap-step
id: ANI-Q03
status: complete
depends_on: [ANI-Q01]
issues: [18, 20, 22, 25, 27, 29]
-->
#### ANI-Q03 — Bound runtime and make Pipeline v3 resumable

**State:** `complete`
**Depends on:** `ANI-Q01`

**Outcome:** Long-running work has explicit resource limits, checkpoints, and deterministic resume behavior.

**Exit criteria:**

- [x] Required host CPU, memory, and storage are preflighted, while time,
  capture, artifact, and cancellation bounds are enforced in hermetic fixtures.
- [x] Interrupted work resumes without duplicating accepted outputs.

**Current evidence:**

- Issue #18 established the provider manifest, effective-configuration, and
  compatibility-fingerprint foundation.
- Issue #20 established explicit local registration, deterministic resolution, exact
  provider locks, declared host-resource preflight, process time and capture
  bounds, process-tree cancellation, artifact limits, and strict output
  validation.
- Issue #22 adapted pipeline v2 frame, batch, audio, and whole-video processors
  to that registry/runtime while retaining processor-specific validation and
  invocation evidence.
- Issue #25 and merged PR #26 established deterministic, read-only Pipeline v3
  planning and capability resolution.
- Issue #27 and merged PR #28 established bounded Pipeline v3 execution and
  deterministic resume: typed direct-argument invocation, exact-lock
  re-resolution, append-only run manifests, and immutable content-aware stage
  checkpoints.
- Issue #29 and merged PR #30 delivered the provider-conformance and authoring
  checkpoint: one coherent local bundle proves frame, audio, whole-video, and
  validator-evidence stages through registration, resolution, execution,
  checkpoint, status, and reuse. Issue #24 retains the exhaustive adversarial
  corpus.
- Kernel CPU/memory quotas, cross-run content-addressed reuse, multi-artifact
  output ports, and general validator-provider selection remain roadmap gaps.

<!-- roadmap-step
id: ANI-Q04
status: ready
depends_on: [ANI-Q03]
issues: [6]
-->
#### ANI-Q04 — Guarantee temporal correctness

**State:** `ready`  
**Depends on:** `ANI-Q03`

**Outcome:** Issue #6 handles short segments and boundary conditions without timestamp drift.

**Exit criteria:**

- [ ] Short, overlapping, and boundary-segment fixtures pass.
- [ ] Every derived artifact retains source-time provenance.

**Current evidence:**

- Issue #6 opened on 2026-08-19.

<!-- roadmap-step
id: ANI-Q05
status: planned
depends_on: [ANI-Q03, ANI-Q04]
issues: [8]
-->
#### ANI-Q05 — Add offline Demucs and publish v1

**State:** `planned`  
**Depends on:** `ANI-Q03`, `ANI-Q04`

**Outcome:** Issue #8 provides an optional offline separation path within a stable v1 pipeline.

**Exit criteria:**

- [ ] Demucs assets, licensing, resource bounds, and fallback behavior are documented and tested.
- [ ] A tagged v1 release passes the complete supported-platform matrix.

**Current evidence:**

- Issue #8 opened on 2026-08-22.
- No GitHub release was observed.

### Roadmap-to-issue handoff

- A step is complete only when its exit criteria and required evidence are satisfied; commit count never determines progress.
- Ready steps without an issue are candidates for the private, duplicate-aware roadmap.issue-plan.json dry run. Planned steps remain preview-only unless a reviewer explicitly opts them in with issue_policy: propose.
- Issue creation or reconciliation requires human approval or an explicitly authorized Pace operation and returns issue references through a reviewable roadmap pull request.
- Pull requests and commits should include Roadmap-Step: <ID>; historical evidence may be linked through existing issue and pull-request relationships.
- Public rendering uses only allowlisted build-time evidence and never places a GitHub token or private issue plan in the browser artifact.

<!-- END ROADMAP EXECUTION SNAPSHOT -->

> **Original version horizons.** The strategy below is retained design history,
> including its then-current implementation notes. Version waypoints are not
> published releases or today's issue order. The current table above reconciles
> landed temporal, validation, cache, artifact-set and provider work.

## Strategic context

aniflow v0.2.0 proves a real end-to-end music-video path: inspect, extract,
process ordered frame sets, reconstruct, restore audio, apply subtitles, and
emit a master and manifest. The next evolution preserves that working vertical
slice while replacing the contracts that currently limit reuse, temporal
correctness, recovery, and publication.

The v1 destination is a reusable Rust library and standalone CLI for inspecting,
decomposing, processing, validating, reconstructing, and resuming temporally
ordered video workflows. aniflow remains independent of sibling tools; flow
owns cross-tool orchestration.

Horizons advance when their exit evidence exists, not when a date arrives.

## Now — Establish the v1 contract

### PR 1 — Architecture and roadmap

Define identity, canonical language, system ownership, inward dependency
direction, operating method, accepted boundaries, and strategic evolution.
Correct documentation that treats the optional renderflow handoff or binary-
only structure as the target architecture.

**Exit evidence:** the architecture graph is complete and acyclic; current
constraints differ visibly from target invariants; all accepted decisions have
review triggers; no runtime behavior changes.

## Next — Become a dependable reusable product

### PR 2 — Library extraction

Expose a deliberately small public Rust facade while reducing the binary to
delivery concerns. Preserve current behavior and pipeline compatibility.

**Exit evidence:** an independent Rust example can inspect, plan, run, resume,
and query status without invoking the CLI parser.

### PR 3 — Stable human and machine contracts

Give commands consistent structured output, typed error categories, documented
exit behavior, long-form naming, compatibility policy, and contract tests.
Establish the supported Rust baseline and broaden core CI evidence.

**Exit evidence:** scripts consume every supported command without parsing
human prose, and library and CLI results remain semantically equivalent.

**Milestone:** publish a `0.3.0` library preview so an external consumer can
exercise the boundary before v1 freezes it.

## Next — Make execution and recovery trustworthy

### PR 4 — Observable process runtime

Introduce the common lifecycle for safe direct execution, independent logs,
events, capability discovery, resource bounds, cancellation, and diagnostic
redaction.

**Exit evidence:** failure, timeout, interruption, malformed output, and missing
artifacts retain truthful state and actionable evidence.

### PR 5 — Typed processor model

Formalize processor identity, capabilities, configuration, declared artifacts,
and result validation. Place first-party integrations and the generic command
escape hatch behind the same bounded runtime semantics.

**Exit evidence:** processors are replaceable adapters rather than orchestration
special cases, and none can establish completion through exit status alone.

**Current checkpoint:** issues #18 and #20 provide provider-native declarations,
configuration identity, compatibility fingerprints, exact standalone
resolution, locks, and bounded local execution. Issue #22 applies those
facilities to the existing pipeline v2 processor families without removing the
deprecated renderflow compatibility handoff ahead of Pipeline v3.

### PR 6 — Deterministic Pipeline v3 planning

Normalize configuration into a serializable execution plan with a stable
digest, schema artifacts, capability resolution, typed argument expansion, and
actionable migration. Remove cross-holon selection from the new schema.

**Exit evidence:** identical resolved intent produces identical plans and
digests; unsupported capabilities and versions fail before expensive work.

**Current checkpoint:** issue #25 owns the read-only, versioned configuration,
resolved-plan, typed-diagnostic, migration, and library/CLI parity boundary;
merged PR #26 supplies its implementation evidence. Provider conformance
corpus work remains separately tracked by issue #24.

### PR 7 — Content-aware run state and resume

Replace blind completion markers with atomic, versioned stage evidence and
explainable compatibility decisions. Separate read-only inspection from
workspace mutation and represent complete lifecycle states.

**Exit evidence:** changing any relevant input, timeline, configuration,
processor, implementation, or validated output deterministically invalidates
the affected stage.

**Current checkpoint:** issue #27 and merged PR #28 add a bounded Pipeline v3 executor with
separate run, resume, and read-only status boundaries. It re-resolves every
selected provider to the exact plan lock, invokes it through a typed
direct-argument request, and publishes an immutable checkpoint only after the
declared output and built-in artifact-integrity validation pass. Append-only
run-manifest revisions explain compatible reuse and affected/downstream
invalidation. Pipeline v2 behavior remains unchanged.

This checkpoint deliberately supports one artifact per output port and only
`aniflow.validation/artifact-integrity/v1`. Unsupported cardinality,
validation contracts, and replay-unsafe effects such as publish fail before
workspace mutation or provider launch. Cross-run reuse and arbitrary DAG
execution remain later work.

Issue #29 and merged PR #30 published the first coherent provider conformance
bundle and extension-authoring guide. Its four profiles prove the supported
direct process boundary for frame, audio, whole-video, and evidence-producing
artifact validator stages. Provider-backed validation gates, broader platform
evidence, and the exhaustive malicious-provider corpus remain later work;
issue #24 owns that corpus.

**Milestone:** publish `0.5.0` with reusable planning, execution, and recovery
contracts.

## Next — Fulfill the temporal domain promise

### PR 8 — Stream-aware temporal correctness

Represent rational time, timestamps, stream identity, selection, and
synchronization explicitly. Preserve supported variable-frame-rate behavior and
define exact handling or rejection for multiple video, audio, and subtitle
streams.

**Exit evidence:** redistribution-safe CFR, VFR, audio-less, subtitle, and
multi-stream fixtures are correctly processed or rejected before expensive work
with an exact reason.

### PR 9 — Layered validation and evidence-rich delivery

Validate components, intermediates, candidate masters, and delivered artifacts
against declared structural and temporal contracts. Emit a versioned artifact
and observation record suitable for external composition without overstating
authenticity.

**Exit evidence:** aniflow cannot report success until the master passes its
declared stream, timing, synchronization, decodability, and checksum checks.

**Milestone:** publish `0.8.0` as the v1 release candidate for real-world flow
consumer testing.

## Later — Improve efficiency without weakening proof

### PR 10 — Content-addressed reuse and operational controls

Add opt-in cross-run reuse, targeted reruns, explicit invalidation, cache
inspection and pruning, storage preflight, retention policy, and concurrent-
writer protection using the trusted identities established earlier.

**Exit evidence:** fresh and reused execution produce equivalent validated
results, corrupted entries are detected, and every reuse decision is explained.

## Release — Publish a supportable v1

### PR 11 — Portability, documentation, packaging, and v1 publication

Complete the supported platform matrix, failure-injection coverage, public API
documentation, installation path, release artifacts, checksums, software bill
of materials, migration guides, and compatibility process.

**Exit evidence:** a clean Rust consumer uses the released crate; a clean
supported machine installs the CLI and completes the documented synthetic
workflow; flow consumes a released version rather than a source revision.

**Milestone:** publish `1.0.0` and begin normal SemVer governance.

## Maybe

- Scene- or segment-aware targeted invalidation after the timeline model proves
  a stable concept.
- An arbitrary temporal DAG only when real branching or fan-in cannot be
  expressed safely through ordered chains.
- Remote or distributed processor execution with explicit privacy, residency,
  cancellation, and artifact-transfer policy.
- Real-time or interactive processing after offline correctness and recovery
  are mature.
- Perceptual continuity analysis when methods can report calibrated limits
  instead of presenting heuristics as proof.

These are possibilities rather than v1 commitments.

## Dependencies and risks

| Risk | Strategic response |
| --- | --- |
| Public API freezes internal mistakes | Keep the pre-1.0 facade small and test it from a real consumer |
| External tools behave inconsistently | Probe capabilities, isolate adapters, retain raw evidence, and validate artifacts |
| Temporal model expands uncontrollably | Drive it from representative fixtures and explicit support policy |
| Resume reuses incompatible work | Bind reuse to complete stage identity and verified output observations |
| Machine schemas churn | Version contracts and test migrations and unknown-version rejection |
| Cross-tool convenience recreates coupling | Keep sibling dependencies forbidden and integrate through flow |
| Large runs exhaust local resources | Bound concurrency and add storage-aware preflight before cross-run caching |
| Watermark features imply unauthorized use | Preserve explicit authorization language and avoid authenticity-bypass claims |

## Assumptions and open questions

The target versions are compatibility waypoints rather than calendar promises.
The exact public facade, timeline representation, platform matrix, and cache
retention defaults remain subject to evidence from their respective increments.

## Validation

Roadmap changes remain aligned with Purpose, Vision, Principles, Pillars, and
accepted ADRs. Tactical work is derived into pull requests or issues without
turning this document into a backlog.
