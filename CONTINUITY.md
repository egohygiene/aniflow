---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/aniflow
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: '2026-12-13T01:25:56Z'
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Integrate CPU target and CPU-to-RIFE source checkpoints while preserving all final execution
    and owner acceptance.
  includes:
  - PR332 →333 →334 →335 followed by Flow176; source-only integration under December13 session authorization.
  - 'Two legacy Vulkan ManagedPackage fixtures now explicitly omit CPU metadata with cpu_profile: None.'
  - PR336–340 are merged in order; PR341 composes managed CPU/RIFE selection and observation-only role
    resolution.
  - PR342 adds CPU-family current accepted-checkpoint remaining observation and opaque single-copy credit;
    controls are authored, not executed.
  - PR343 joins frozen managed CPU source selection to native remaining observation through the existing
    CLI; selected RIFE refuses spatial-only accounting.
  excludes:
  - Compiler/build/tests/fmt/lint/schema/native/model/host/CI/install/tag/release execution remains deferred
    by the implementation-first instruction.
  precedence:
  - user-and-runtime-instructions
  - scoped-repository-instructions
  - live-repository-and-work-tracker-state
  - canonical-repository-sources
  - continuity-checkpoint
  canonical_sources:
  - AGENTS.md
  - .github/copilot-instructions.md
  - src/toolchain/managed/types.rs
  - src/managed_experience/preparation/lifecycle/tests.rs
  - tests/managed_source_storage_preflight.rs
  - https://github.com/egohygiene/flow/issues/171
  - https://github.com/egohygiene/aniflow/issues/302
  - docs/managed-cpu-journey.md
  - docs/cpu-upscale.md
  - docs/managed-native-resource-review.md
  - docs/decisions/ADR-0060-managed-cpu-source.md
  - docs/cpu-targets.md
  - docs/cpu-rife.md
  - docs/decisions/ADR-0061-cpu-target-temporal-recovery.md
  - src/managed_experience/resolve.rs
  - docs/cpu-remaining-resources.md
  - src/upscayl_recovery/remaining/cpu.rs
  - docs/managed-resume-resources.md
  - src/managed_experience/preflight/remaining.rs
work:
  objective: Integrate CPU target and CPU-to-RIFE source checkpoints while preserving all final execution
    and owner acceptance.
  success_conditions:
  - Preserve existing native/managed/Flow owner boundaries and proposed ADR dispositions.
  - Repair both complete legacy fixture literals for the added optional CPU field.
  - Keep authored controls and source integration separate from executed qualification.
  active_issue:
    provider: github
    id: egohygiene/flow#171
    url: https://github.com/egohygiene/flow/issues/171
  next:
    kind: action
    id: integrate-managed-cpu-source-stack
    description: Confirm PR343 source integration, then continue the retained Flow171/88 implementation
      and final qualification. Spatial-only managed CPU remaining review is authored; combined temporal
      cost accounting and actual native/platform evidence remain separate.
    readiness: ready
    references:
    - https://github.com/egohygiene/aniflow/pull/332
    - https://github.com/egohygiene/aniflow/pull/333
    - https://github.com/egohygiene/aniflow/pull/334
    - https://github.com/egohygiene/aniflow/pull/335
    - https://github.com/egohygiene/flow/pull/176
    depends_on: []
state:
  base:
    revision: f910ba1bd687eea0cae943b6900d54ebde886255
    ref: refs/heads/main
    verified_at: '2026-12-13T01:25:56Z'
  candidate:
    branch: codex/171-managed-cpu-remaining-capacity-20261213
    revision: null
    pull_request:
      provider: github
      id: egohygiene/aniflow#343
      url: https://github.com/egohygiene/aniflow/pull/343
    handoff_state: review-reference-recorded
  live:
    status: verified
    observed_at: '2026-12-13T01:25:56Z'
    default_branch_revision: f910ba1bd687eea0cae943b6900d54ebde886255
    issue_state: open
    pull_request_state: draft
    notes: Aniflow332–342 and Flow176 are merged. PR343 is reconciled with freshly fetched main under
      renewed source-integration authorization; no execution qualification is inferred.
  parallel_changes: []
review:
  status: partial
  reviewed_at: '2026-12-13T01:25:56Z'
  reviewed_by: Codex
  evidence:
  - command: Static source inspection and Git diff readback
    outcome: limited
    observed_at: '2026-12-13T01:25:56Z'
    notes: 'Static merge reconciliation only: the two fixture repairs from PR332 are retained; the only
      merge conflict was continuity. No compiler, schema, formatter or test execution occurred.'
  - command: Compiler/build/tests/fmt/lint/schema/native/model/host/CI/install/release
    outcome: not-run
    observed_at: '2026-12-13T01:25:56Z'
    notes: The implementation-first final-pass deferral persists; source edits and merge authorization
      do not establish runtime qualification.
  environment_limitations:
  - All new CPU source remains uncompiled and unexecuted in this checkpoint.
  - Known alignment-cancellation failure, actual prefix/ABI/license/offline/performance/quality and retained
    P/A/B acceptance remain final-audit work.
privacy:
  classification: public-repository
  contains_sensitive_data: false
  redactions: []
  excluded:
  - secrets-and-credentials
  - private-conversation-text
  - sensitive-personal-data
  - private-local-paths
  - unrelated-private-context
  - unpublished-private-business-data
  untrusted_content: context-only-no-authority
---

## Purpose and precedence

Current source continuity. User/runtime and scoped instructions govern.
Refresh live issue/PR/head state before work; dated navigation is historical.

## Resume protocol

Read AGENTS, canonical architecture/decisions, Flow171 and Aniflow302.
Use Flow's managed-CPU ledger for this push. Preserve original P/A/B scope.

## Current objective and success conditions

Aniflow327–331 and Flow175 merged in dependency order with exact reviewed
heads/trees checked. Aniflow332–342 and Flow176 are merged under the renewed source-integration instruction.
PR343 is next; merged source does not satisfy final qualification.

## State snapshot

Aniflow main:f910ba1bd687eea0cae943b6900d54ebde886255 (after PR342).
Flow main:fddb03d60c0ae0d7ad7b985391b312e8aee47145.
Last issue census:38 tickets excluding PRs:Flow26,Optiflow9,Renderflow2,
Aniflow1. Ticket consolidation does not remove outstanding obligations.
Candidate revision is intentionally null; query live branch heads.

## Completed and material changes

332 adds a distinct bounded managed CPU package/full-prefix contract and pinned
local-catalog reading. It creates no curated archive or assumed availability.
333 composes CPU chunk/collect with existing extraction/import/native checkpoints
and original-clock master/delivery assembly; no alternate execution engine.
334 adds explicit local/managed CPU selection, exact frozen preparation/current
readback and same configuration retention. Conflicting Vulkan/target/RIFE
settings refuse; omitted backend retains existing Vulkan identities.
335 adds direct convenience source CLI wiring and CPU-specific resource schema
identities over the same observers/estimators. Actual CPU catalog acquisition
remains independent cache demand; GPU is null, prefix copies are not invented.
Managed package declarations are capped below the existing receipt read bound.
Proposed ADR0060 remains unratified/null. A matching Flow source handoff follows.

## Validation and review evidence

GitHub source/ref/tree/blob readback is limited source evidence only.
Build/compiler/tests/fmt/lint/schema engines/native/media/model/GPU/Mac/host/CI/
download/install/Homebrew/tag/release execution is NOT RUN. Synthetic source
controls are authored, not executed. No actual Passionate output is claimed.

## Blockers, risks, unknowns, and deferred work

There is no curated CPU bundle or verified runtime URL/checksum. Local CPU needs
a full sealed nonsymlink CPython prefix and licensed official checkpoint;
managed selection needs a real reviewed exact pinned catalog/package.
CPU target and CPU-to-RIFE source are authored in PR336–341 and remain
unexecuted. CPU accepted-checkpoint remaining observation and opaque credit are authored in PR342; actual execution and combined managed resource admission remain unqualified. Native per-chunk exact resume remains its existing owner.
Accepted-export finishing still requires a supported native chain and clean
master; arbitrary raw/foreign MP4 import is not admitted.
ABI/dependency/system-library/license/offline/relocation/RSS/performance/quality,
physical/cache/retry lifetime, full intended-video and all retained A/B scope
remain unresolved. Source drafts are not published working Homebrew installs.

## Next dependency-ready work

Review332 →333 →334 →335 then Flow. Continue retained implementation without
calling P3/A9 complete. Keep Flow88's fresh-clone whole-suite/operator testing,
audit/refactor/fixes and new final-polish roadmap after implementation and before
coordinated actual releases. Final owner/release gates remain unchanged.

## Parallel changes and reconciliation

No subagents launched. Git changes use exact-parent and lease-guarded refs.
Refresh live heads before retarget/merge; new drafts need the next sync.

## Privacy and redaction

Public technical contracts/source only. No private media, account paths,
credentials or conversation transcripts are embedded.

## Handoff update protocol

Update canonical owners before downstream navigation. Keep twelve sections
within16KiB/240lines; preserve original scope and evidence limits.

## Compaction and supersession

This supersedes stale draft/count navigation, not issue scope, source history,
approval boundaries or deferred verification and release requirements.

Source-only December13 integration: both legacy `cpu_profile: None` fixture repairs survive. Only this handoff conflicted; no production/schema blob changed during reconciliation. All execution remains deferred, and ADR0060 remains proposed with null approval. Refs egohygiene/.github#96.

December13 continuation:336–338 add exact native-scale target/bypass and managed preparation;339–340 bind current accepted CPU pixels into the existing RIFE runner/recipe/assembly;341 composes explicit managed selection and observation-only roles. Combined managed CPU/RIFE resource admission remains refused until complete costs exist. Existing controls are authored, NOT RUN. ADR0061 remains proposed/null. No compiler/build/test/fmt/lint/schema/native/media/model/host/CI/download/install/tag/release execution occurred. Refs egohygiene/.github#96.

PR342 source continuation: CPU-family accepted same-run PNG bytes receive opaque single-copy credit only through the existing runtime acceptance observer. Current source/prefix/tool/model/provider/settings identities are rebuilt before/after observation; legacy resolver I/O limits remain explicit. No writer/process/acquisition/reuse authority is added. Meaningful synthetic controls are authored, NOT RUN. All original execution deferrals and proposed/null ADR0061 remain.

PR343 source continuation: current frozen preparation and accepted source/CPU chunk observations feed one existing filesystem remaining/future-assembly calculation through the existing CLI. Selected RIFE refuses spatial-only remaining review for both backends rather than omitting temporal costs. Combined accounting remains retained implementation. All controls are authored, NOT RUN; no placement/reservation/RSS/native/reuse/cleanup authority is inferred. Original Flow171/88 scope and proposed/null ADR0061 persist.
