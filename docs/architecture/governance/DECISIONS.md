---
schema: aether.architecture-document/v1
id: aniflow-decisions
title: aniflow Decisions
kind: architecture-document
version: 0.1.33
status: draft
owners:
  - egohygiene
created: 2026-08-13
updated: 2026-12-14
governed_by:
  - architecture-decisions
depends_on:
  - aniflow-principles
  - aniflow-foundations
  - aniflow-epistemology
  - aniflow-system
  - aniflow-architecture
related:
  - aniflow-methodology
  - aniflow-roadmap
supersedes: []
---

# aniflow Decisions

## Short-video watermark lab proposal

[ADR0065](../../decisions/ADR-0065-short-video-watermark-lab.md) proposes
bounded composition of the existing exact licensed frame algorithm and media
owners, with separate decode-only final-frame observations and private exact
retention. Source adoption does not ratify the ADR, qualify a native platform,
approve visual quality or establish creator identity.

## Cut-aware full-master temporal proposal

[ADR0064](../../decisions/ADR-0064-cut-aware-temporal-master.md) proposes
explicit shot-isolated deflicker/adaptive denoise and bounded SDR16 intermediate
arithmetic in the existing finishing/media/v3 owners. Old wire contracts remain
closed, Rust source migration is explicit and all genuine native/creative/host
acceptance remains unperformed. Source inclusion is not ADR ratification.

## Private packet admission continuation

Proposed ADR0063/0049 retain full plan-shape/resource checks before retained
frame operations and exact current final credential projections. Hash integrity,
validity/identity, native proof and actual approval remain separate. No proposal
is ratified and no compiler/native/crypto check is reported as passed.


## Explicit credential setup continuation

Proposed ADR0049 now records separately invoked encrypted generation/import,
owner-only storage and a self-declared public certificate/SPKI projection using
the same strict OpenSSL owner. No automatic media-workflow setup, keystore or
identity trust is added. Cryptographic/encryption/lifecycle/host qualification
remains actual final work; the proposal and public trust flags stay unchanged.


## Experimental invisible watermark selection

[Proposed ADR0063](../../decisions/ADR-0063-invisible-watermark-frame-lab.md)
selects one exact MIT DWT/DCT source for a bounded original-preserving frame lab
through existing process/PNG/prefix owners. No model, algorithm secret key,
authorship proof, universal robustness or qualified production integration is
inferred. Actual clip/encode/quality/native/host qualification remains open.


## Trusted-node OTS continuation

Proposed ADR0046 now records an explicit selected Bitcoin Core loopback adapter
over existing isolated execution and exact retained OTS/header mathematics.
Active-chain observations are bound to current public proof bytes and selected
node trust, not inferred from a header or Boolean. No credentials enter public
records, UTC/ownership is not certified, and actual node/native tests remain open.


## Encrypted-key continuation

Proposed ADR0049 now records additive encrypted existing-key signing with a
pinned private passphrase file, retaining the original unencrypted signing and
public verifier contracts. The existing strict crypto/receipt owners remain;
no secret values enter public/generic payloads or a new signer runtime. Actual
crypto/key-lifecycle/identity and host qualification remains unperformed.


## OCIO preparation continuation

Proposed ADR0050 now includes a fixed self-contained OCIO-to-CUBE preparation
through the existing isolated process and LUT admission owners. Exact binary
hashes and declared upstream source/version remain distinct from actual ABI,
loaded-library, native/visual/precision and release qualification. No ADR approval
or optional-feature waiver is inferred.


## Explicit sampled SDR preparation proposal

Proposed ADR0050 now includes bounded sampled gray-world/look preparation into
an ordinary pinned LUT request through the existing full-master/process owners.
No render, profile default, proposed approval, native/visual qualification or
remaining OCIO/temporal/precision disposition is inferred. The proposal and its
null approval remain unchanged.


## Imported master admission proposal

ADR0062 proposes native admission of foreign source videos into the existing complete-video master and finishing owners. Approval remains null; source implementation and PR merge do not certify imported history or establish native/creative/release qualification.


## Temporal resource composition proposal

ADR0061 includes shared RIFE declarations and complete temporal/cache/derived-assembly cost composition through existing owners. Its proposed status and null approval remain. Authored source controls do not establish native, schema or host qualification.


## Purpose

This is the canonical index for significant aniflow decisions. Accepted
records preserve why durable boundaries and trade-offs exist without
duplicating their complete rationale. Proposed records are listed separately
and do not establish accepted policy.

## Decision governance

Use indexed ADR mode. Record a decision when it changes temporal semantics,
system ownership, dependency direction, public compatibility, processor or
checkpoint contracts, security posture, or another expensive-to-reverse
boundary. Implementation tasks remain in issues and PRs. A proposed ADR may
be indexed separately while awaiting explicit maintainer acceptance;
implementation or merge of feature code alone does not establish that
acceptance.

Merging an ADR pull request is the normal acceptance authority. The initial
records also reflect maintainer-approved architectural direction established on
2026-08-13. Later outcomes append to records rather than rewriting their
original context.

## Status model

Use `proposed`, `accepted`, `deprecated`, `superseded`, `rejected`, `withdrawn`,
or `historical`. Proposed records have no acceptance date and remain proposals
until the maintainer explicitly accepts the decision through normal ADR
review. Supersession links must exist in both directions and superseded
records remain discoverable.

## Decision index

| ID | Decision | Status | Accepted | Review trigger |
| --- | --- | --- | --- | --- |
| [aniflow-ADR-0001](decisions/ADR-0001-library-first-thin-cli.md) | Expose a public library behind a thin CLI | Accepted | 2026-08-13 | Independent package boundaries become necessary |
| [aniflow-ADR-0002](decisions/ADR-0002-polyrepo-independence.md) | Preserve polyrepo independence and move cross-tool orchestration to flow | Accepted | 2026-08-13 | A capability cannot be composed without domain leakage |
| [aniflow-ADR-0003](decisions/ADR-0003-typed-external-tool-ports.md) | Isolate external tools behind typed ports | Accepted | 2026-08-13 | A supported capability cannot fit the port safely |
| [aniflow-ADR-0004](decisions/ADR-0004-versioned-public-contracts.md) | Version public machine contracts | Accepted | 2026-08-13 | Compatibility costs materially exceed benefits |
| [aniflow-ADR-0005](decisions/ADR-0005-temporal-truth.md) | Model temporal truth instead of average-rate convenience | Accepted | 2026-08-13 | Fixtures show the target model cannot represent supported media |

## Proposed decisions

| ID | Proposal | Status | Review trigger |
| --- | --- | --- | --- |
| [ADR-0064](../../decisions/ADR-0064-cut-aware-temporal-master.md) | Reset explicitly selected full-master temporal filters at declared cuts | Proposed; no acceptance recorded | Exact cut/clock/audio, endpoint, native resource/perceptual and public API review |
| [ADR-0062](../../decisions/ADR-0062-imported-video-master.md) | Admit explicit foreign MP4 into a current accepted RGB8 master before ordinary finishing | Proposed; no acceptance recorded | Native decoded identity, clock/audio, metadata, host/quality and release review |
| [ADR-0061](../../decisions/ADR-0061-cpu-target-temporal-recovery.md) | Compose explicit CPU targets, temporal handoff and exact remaining-resource observations through existing owners | Proposed; no acceptance recorded | Native target/clock/recovery, runtime/host/license/quality and release review |
| [ADR-0060](../../decisions/ADR-0060-managed-cpu-source.md) | Select explicit CPU archives and lower frozen source recipes through existing owners | Proposed; no acceptance recorded | Full runtime/model licensing, native ABI/offline/host/quality and release review |
| [ADR-0059](../../decisions/ADR-0059-explicit-cpu-spatial.md) | Compose explicit pinned CPU/FP32 chunks with existing native acceptance and original-clock assembly | Proposed; no acceptance recorded | Actual runtime/checkpoint/license/host/quality and managed integration review |
| [ADR-0028](../../decisions/ADR-0028-read-only-source-observation.md) | Observe a bounded volatile MOV source without application scratch | Proposed; no acceptance recorded | Review with #249 before broader formats, new effects or observation becomes processing/reuse authority |
| [ADR-0027](../../decisions/ADR-0027-declared-storage-preflight.md) | Keep declared pre-extraction storage allowances outside execution/reuse authority | Proposed; no acceptance recorded | Review with #250 before estimates become admission, calibration, cleanup or observed host/model claims |
| [aniflow-adr-0025](decisions/ADR-0025-managed-selected-toolchain.md) | Acquire selected verified external tool/model closures before existing pinned media setup | Proposed; no acceptance recorded | Review with #248 before external catalog trust, system installation, provider fallback or broader lifecycle ownership |
| [aniflow-ADR-0006](decisions/ADR-0006-audio-analysis-foundation.md) | Bound normalized audio analysis to explicit source-relative evidence; #47 records loss-aware text conversion; #80 records native source-format inspection and signal evidence | Proposed; no acceptance recorded | Review with #42/#47; revisit before a later checkpoint expands payload, timing or review-authority semantics |
| [aniflow-ADR-0007](decisions/ADR-0007-provider-neutral-stem-import.md) | Import declared stem lineage through accepted provider evidence | Proposed; no acceptance recorded | Review with #45; revisit before partial selection, transformed mix mappings or relaxed import authority |
| [aniflow-ADR-0008](decisions/ADR-0008-layered-validation-acceptance.md) | Keep provider observations separate from component/stage/candidate-master/delivery acceptance, including #69's bounded member sets | Proposed; no acceptance recorded | Review #33/#69 together; revisit before new timing profiles, dynamic/optional membership or changes to cross-run reuse |
| [aniflow-ADR-0009](decisions/ADR-0009-owned-stage-cache.md) | Reuse owned stage outputs through current acceptance | Proposed; no acceptance recorded | Review with #34; revisit before shared caches, finer locks or validator reuse |
| [aniflow-ADR-0010](decisions/ADR-0010-plan-bound-toolchain-preflight.md) | Bind optional typed toolchain preflight to immutable plans and require it on resume | Proposed; no acceptance recorded | Review with #103; revisit before new adapter mappings, automatic setup or guard portability |
| [aniflow-ADR-0011](decisions/ADR-0011-serial-rife-derived-clock.md) | Bound RIFE interpolation with serial pairs, explicit resource admission and a derived clock | Proposed; no acceptance recorded | Review with #114/#110 before broader rates, parallel execution, fine checkpoints or final-video assembly |
| [aniflow-ADR-0012](decisions/ADR-0012-fixed-indexed-music-video-recipe.md) | Compose the fixed indexed music-video recipe through existing child runs, immutable intent and honest pending downstream plans | Proposed; no acceptance recorded | Review with #35/#107 before broader phases, mutable intent, concurrency, cross-recipe reuse or review/approval authority |

| [aniflow-ADR-0014](decisions/ADR-0014-reviewed-caption-candidates.md) | Bind selected SRT caption candidates to current rendered subset declarations while separating full creative review | Proposed; no acceptance recorded | Review with #108 before rich text, player typography, clocks or automated approval |
| [aniflow-ADR-0015](decisions/ADR-0015-detached-proof-candidates.md) | Retain opaque detached candidates and exact selected subjects in separate immutable roots | Proposed; no acceptance recorded | Review with #82 before proof parsing, network submission, upgrades or trusted verification |

| [aniflow-ADR-0018](decisions/ADR-0018-complete-spatial-carrier.md) | Compose complete spatial frames from current accepted historical/native origins without inventing history | Proposed; no acceptance recorded | Review with #37/#35 before mixed-carrier assembly, selected missing work or broader clock semantics |

## Evidence gaps and open questions

[ADR-0017](decisions/ADR-0017-selected-destination-video.md) proposes selected
destination geometry/encoding over current native acceptance, retaining original
clock/audio/master and separate quality/platform decisions. Proposed; no
acceptance recorded. Review before alternate codecs, audio transforms or clocks.

[ADR-0016](decisions/ADR-0016-historical-spatial-import.md) proposes current
native validation of selected historical spatial frames with a distinct
subset/schema and supplied import decision. Proposed; no acceptance recorded.
Review before mixed native/imported collection or automatic checkpoint adoption.

[ADR-0015](decisions/ADR-0015-detached-proof-candidates.md) proposes separate
offline retention of opaque detached candidates and exact retained subjects.
It is **Proposed; no acceptance recorded**. Review before network submission,
proof parsing/upgrades, trusted verification or stronger authenticity claims.

[ADR-0013](decisions/ADR-0013-local-destination-preparation.md) proposes local
destination preflight over accepted temporal-media facts and explicit requirement
declarations. It remains proposed, with no acceptance date; review with #83/#82
before adding transforms, platform calls, automatic approval or proof authority.

Crate decomposition beyond one library and binary, the exact timeline model,
and shared suite-contract adaptation remain intentionally undecided. They need
consumer or fixture evidence before new ADRs are accepted.

## Validation

Every index entry resolves to one canonical record with stable identity,
status, authority, context, decision, rationale, trade-offs, consequences,
review triggers, and lineage.

- [ADR-0019 — Exact final lossless audio QC](decisions/ADR-0019-final-lossless-audio-qc.md)
  remains proposed. It composes exact final native WAV/FLAC measurements over
  existing signal and meter owners without changing sample identity or granting
  musical/publication authority. The explicit resumable boundary and audio
  publishing v2 extension retain ordinary native checkpoint authority.
  Source inclusion is not ratification.

- [ADR-0020 — Recovered RIFE lineage](decisions/ADR-0020-recovered-rife-lineage.md)
  remains proposed. It binds complete recovered origins to the existing serial
  RIFE owner and distinct assembly carrier without relabeling historical work.

- [ADR-0021 — Explicit short deflicker comparison](decisions/ADR-0021-deflicker-comparison.md)
  remains proposed. Native preview integrity, supplied excerpt review and full
  creative/publication approval remain separate. Source merge is not ratification.

- [ADR-0022 — AMV evidence advisory](decisions/ADR-0022-amv-evidence-advisory.md) remains proposed. Record facts, unverified suggestions, current acceptance and human approval keep separate authority.

- [ADR-0023 — Fixed selectable release stages](decisions/ADR-0023-fixed-release-stages.md)
  remains proposed. Existing domain owners retain execution and acceptance;
  unavailable hooks never satisfy completion or downstream inputs.

- [ADR-0024 — Explicit audio goals and candidate review](decisions/ADR-0024-audio-delivery-goals.md) — proposed; source inclusion is not ratification.

- [ADR-0025 — Selected managed toolchain acquisition](decisions/ADR-0025-managed-selected-toolchain.md)
  remains proposed; source inclusion is not ratification.

- [ADR-0026 — Finite finishing variants](../../decisions/ADR-0026-finite-finishing-variants.md)
  remains proposed. Fixed selected output intent reuses current original/master
  acceptance while native owners retain execution, reuse and final evidence.
  Review before adding runtime coordination or shared physical encodes.

- [ADR-0030: Operator source/storage preflight](../../decisions/ADR-0030-operator-storage-preflight.md) — proposed, 2026-12-07; no approval or native acceptance.

- [ADR-0031 — Managed source storage preflight](../../decisions/ADR-0031-managed-source-storage-preflight.md)
  remains proposed. Normal recipe flags compose existing read-only owners without
  acquisition, processing compatibility or authority. Source inclusion is not ratification.

- [ADR-0032 — Owner-validated remaining storage](../../decisions/ADR-0032-validated-remaining-storage.md)
  remains proposed with null approval. Same-run retained acceptance and actual PNG
  bytes earn only a capped single-copy planning credit; execution/reuse authority,
  native qualification and physically observed placement are not granted.

- [ADR-0033: Runtime storage reserve guard](../../decisions/ADR-0033-runtime-storage-reserve-guard.md) - proposed, 2026-12-07; no approval or native acceptance.

- [ADR-0037 — Direct-master supplied-caption composition](../../decisions/ADR-0037-master-caption-composition.md)
  remains proposed. Explicit versioned master burn-in composes current native and
  genuine preview/review owners without changing legacy v1 identities or
  granting full creative/publication approval. Source inclusion is not ratification.

- [ADR-0038 — Selected media bundle integrity](../../decisions/ADR-0038-selected-media-bundle.md)
  remains proposed with null approval. Opaque current native acceptance supplies
  only the explicit copied subset; public relative hashes and optional current
  final-audio observations grant no destination, creative or publication approval.

- [ADR-0039 — Explicit clean-delivery coordination](../../decisions/ADR-0039-clean-delivery-coordinator.md)
  remains proposed with null approval. Versioned clean H264 selection delegates
  to existing native destination acceptance, preserving archival originals and
  legacy child identities without granting creative or publication authority.

- [ADR-0040 — Branded master captions](../../decisions/ADR-0040-branded-master-captions.md)
  remains proposed with null approval. Explicit combined preview/review binds
  one master-to-H264 creator/caption program; static font admission and native
  output do not grant genuine final creative or publication approval.

- [ADR-0041 — Accepted archival and reviewed sidecar membership](../../decisions/ADR-0041-archive-reviewed-sidecar-membership.md)
  remains proposed with null approval. Explicit v2 native parent and exact recipe/
  assembly/audio/word/timing/SRT joins supply only selected local integrity;
  old v1 boundaries and separate creative/metadata/publication gates remain.

- [ADR-0046 — Conditional selected-header OTS verification](../../decisions/ADR-0046-selected-header-ots-verification.md)
  remains proposed/null. Exact retained subject/operation/Merkle/header/hash
  joins verify only against selected bytes; chain, UTC, identity and ownership
  authority remain unestablished. No process/network/clock owner is added.

- [ADR-0045 — Managed recovered RIFE chunks](../../decisions/ADR-0045-managed-recovered-rife-chunks.md)
  remains proposed with null approval. Read-only managed selection never installs;
  selected run freezes native v2 pins and current native owners retain acceptance.
  Old v1 identities, exact clocks and separate native/release qualification remain.

- [ADR-0044 — Selected bundle goals](../../decisions/ADR-0044-selected-bundle-goals.md)
  remains proposed with null approval. Current complete final-QC and exact native
  subject joins compose existing numeric policy/dated destination owners; goal
  observations grant no new meter, creative, platform or publishing authority.

- [ADR-0042 — Explicit native creator PNG overlay](../../decisions/ADR-0042-native-creator-png-overlay.md)
  remains proposed with null approval. A separate pinned static RGBA8/sRGB/
  straight-alpha profile shares existing native creator acceptance while the
  clean parent and text-v1 behavior remain retained. Source, structure and
  native technical evidence do not grant visual, authorship or publication approval.

- [ADR-0043 — Reviewed caption sharing](../../decisions/ADR-0043-reviewed-caption-share.md)
  remains proposed with null approval. The current genuine compositor is
  frozen across all bounded share passes/retries directly from the accepted
  master. Actual bytes/native evidence remain separate from final creative
  quality and publication authority.

- [ADR-0050 — Full-master restoration and numeric color](../../decisions/ADR-0050-full-master-restoration-color.md)
  remains proposed with null approval. Actual full-duration FFV1 candidates use
  existing native media/checkpoint owners and explicit 8-bit scope; originals stay
  the bypass. Candidate/native acceptance does not grant creative or publication
  approval or silently widen old clean-parent handoff contracts.

- [ADR-0047 — Explicit pinned PNG finishing coordination](../../decisions/ADR-0047-png-finishing-coordination.md)
  remains proposed with null approval. Versioned image selection composes the
  existing exact native creator owner, independent clean/share siblings and
  generic selected-member bundle consumption without widening old contracts
  or granting native, creative, authorship or publication approval.

- [ADR-0048 — Explicit selected-calendar OTS candidates](../../decisions/ADR-0048-selected-ots-calendar-lifecycle.md)
  remains proposed/null. Exact copied subject/proof, bounded explicit client argv
  and existing v3 checkpoints retain pending/attested candidates only; no trusted
  chain/time/identity/ownership or publication state follows from client exits.

- [ADR-0051 — Reviewed sampled-image advisory](../../decisions/ADR-0051-reviewed-sampled-vision.md)
  remains proposed/null. Exact current native reference samples and supplied
  review select bounded image advice through the existing local runtime;
  sparse model notes establish no full-media, privacy or creative qualification.

## Public creator signature verification (#258)

[ADR-0049](../../decisions/ADR-0049-creator-signature-verification.md) is proposed with null approval. The fixed public-only verifier signs no bytes itself and independently reexecutes actual OpenSSL verification; self-declared identity, chain trust, local revocation policy and signing time remain distinct. Nine contracts/20 controls are authored; all executable qualification is deferred. See [usage](../../creator-signature-verification.md) and [validation scope](../../validation/aniflow-258-creator-signature.md).

## PNG master-caption composition (#299)

[ADR-0052](../../decisions/ADR-0052-png-master-captions.md) remains proposed with
null approval. New versioned finite profiles reuse the existing logo and caption
owners with one exact combined preview and one master-derived encode. No native,
creative, source-identity or publishing approval follows from source changes.

## PNG share composition (#299)

[ADR-0053](../../decisions/ADR-0053-png-share-video.md) remains proposed/null.
PNG-native input/decode records join the existing fixed share graph and final
exclusive-byte owner through explicit versions. All execution remains deferred;
source integration gives no native matrix, final review or publication authority.

## Frozen managed source preparation (#299)

[ADR-0054](../../decisions/ADR-0054-frozen-managed-source-preparation.md) remains
proposed with null approval. Managed resolution freezes ordinary native source
settings before an independently approved run; source preparation has no native,
creative, release or publication authority. All execution remains deferred.

## Homebrew adapter (#302)

[ADR-0055](../../decisions/ADR-0055-homebrew-release-adapter.md) remains proposed
with null approval. A reviewed adapter consumes the existing verified signed
release bundle; source generation does not publish, qualify native/runtime
requirements or grant another channel's authority.

## Pinned SDR master LUT proposal (#300)

[ADR-0056](../../decisions/ADR-0056-pinned-master-lut.md) is proposed with null
approval. Explicit profile v2 reuses existing native acceptance and exact
timing/audio owners. Source authoring does not establish LUT/color usefulness,
compiler/native qualification, creative approval or publication authority.

## Existing-key signing proposal (#301)

[ADR-0057](../../decisions/ADR-0057-existing-key-signing.md) remains proposed
with null approval. The explicit private caller request reuses the independent
public verifier and fixed tool owner; no credential setup, native/key/crypto
qualification, trusted identity/time or publication approval is inferred.

## Managed readiness proposal (Flow171 P1–P4)

[ADR-0058](../../decisions/ADR-0058-managed-source-readiness.md) is proposed with
null approval. Explicit full source/native-resource/tiny-inference observations
reuse existing owners; source-build assets establish no installation, host,
quality or release readiness. The selected codec build carries separate GPL
requirements. Source integration does not ratify the proposal or finish the
retained CPU candidate and native acceptance requirements.

## Reviewed PNG-caption share composition (Flow171 A4/A5)

ADR-0053 remains proposed/null. Explicit share v4 composes the existing reviewed
PNG-caption program with the existing native share/final-exclusive-byte owner;
no new processing engine, automatic review, fallback or publication authority
is introduced. Compiler/native/media/quality evidence remains deferred.

## Accepted-export finishing navigation (Flow171 A4)

The existing finite-finishing boundary in proposed ADR-0036 is extended with
read-only native-parent navigation and a fresh ordinary request packet. It
creates no acceptance/adoption engine, media replay, automatic review or release
claim. The proposal remains unratified/null; execution stays deferred.

## PNG-caption share coordination and selected bundles (Flow171 A4/A5)

Proposed ADR-0047/0053 remain unratified/null. Explicit coordinator v9/project v8
join existing reviewed PNG-caption/share owners and the existing opaque selected
variant/bundle boundary. Independent siblings retain their own identities and
current native/QC/byte acceptance; no creative review or release is inferred.

## Expected mandatory-tool identities and source finishing libraries (Flow171 P2)

Proposed ADR-0058 remains unratified/null. Explicit tool binding uses existing
bounded version/hash owners and immutable private request delivery. Optional
expected pins do not change legacy default bytes, and replacement is deliberate.
The pinned source recipe includes actual finishing-library prerequisites and
license choices; authoring neither runs/qualifies the build nor publishes it.

## Explicit CPU spatial proposal (Flow171 P3/A9)

ADR-0059 remains proposed with null approval. Source implements a finite native
CPU profile through the existing checkpoint/process/decoder owners; code, schema,
plan or report does not establish native/platform/quality acceptance or a working
managed CPU install. Remaining integration and final execution gates are retained.

## Offline CPU publisher production

Proposed ADR-0060 remains unratified/null. Separate source-authored publisher
production assembles pinned local ingredients and emits an ordinary catalog draft
request. Runtime preparation/store/media owners are unchanged. No package or
native/platform/license/release qualification has been executed or inferred.
