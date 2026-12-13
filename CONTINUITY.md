---
schema_version: aether.repository-continuity/v1
repository:
  id: egohygiene/aniflow
  visibility: public
  default_branch: main
  continuity_path: CONTINUITY.md
document:
  status: active
  updated_at: '2026-12-13T00:51:38Z'
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: Integrate the authorized managed CPU source stack and repair legacy fixture declarations.
  includes:
  - "PR332 \u2192333 \u2192334 \u2192335 followed by Flow176; source-only integration under December13\
    \ session authorization."
  - 'Two legacy Vulkan ManagedPackage fixtures now explicitly omit CPU metadata with cpu_profile: None.'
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
work:
  objective: Integrate the managed CPU source checkpoints with explicit deferred qualification and no
    fabricated native availability.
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
    description: "Merge332 \u2192333 \u2192334 \u2192335 and then Flow176 with exact-head guards; retain\
      \ Flow171/88 and Aniflow302 acceptance for the final audit."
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
    revision: 33e895d9041de450a2fd035af0b303aa0c249996
    ref: refs/heads/main
    verified_at: '2026-12-13T00:51:38Z'
  candidate:
    branch: codex/171-managed-cpu-package-contract-20261212
    revision: null
    pull_request:
      provider: github
      id: egohygiene/aniflow#332
      url: https://github.com/egohygiene/aniflow/pull/332
    handoff_state: review-reference-recorded
  live:
    status: verified
    observed_at: '2026-12-13T00:51:38Z'
    default_branch_revision: 33e895d9041de450a2fd035af0b303aa0c249996
    issue_state: open
    pull_request_state: open
    notes: The four native CPU drafts and Flow176 were observed open. The current user expressly authorized
      merging all open PRs. This checkpoint precedes those merges; verify actual provider outcomes on
      resume.
  parallel_changes: []
review:
  status: partial
  reviewed_at: '2026-12-13T00:51:38Z'
  reviewed_by: Codex
  evidence:
  - command: Static source inspection and Git diff readback
    outcome: limited
    observed_at: '2026-12-13T00:51:38Z'
    notes: 'Both legacy complete ManagedPackage literals now supply cpu_profile: None; no compiler or
      validator execution is claimed.'
  - command: Compiler/build/tests/fmt/lint/schema/native/model/host/CI/install/release
    outcome: not-run
    observed_at: '2026-12-13T00:51:38Z'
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

# Managed CPU integration handoff

## Purpose and precedence

User/runtime instructions and scoped source guidance govern. This operational checkpoint cannot authorize policy ratification, publication or native effects.

## Resume protocol

Read AGENTS, canonical architecture/decisions, Flow171/88 and Aniflow302. Recheck main and current PR heads before mutation.

## Current objective and success conditions

Integrate the authorized managed CPU source stack and repair two legacy fixture declarations while retaining the implementation-first qualification deferral.

## State snapshot

At 2026-12-13T00:51:38Z, main33e895d and source drafts332–335 plus Flow176 were observed. The current session authorizes integration. This containing revision is intentionally null; merge outcomes require provider confirmation.

## Completed and material changes

The two existing Vulkan fixtures explicitly set cpu_profile: None for the added ManagedPackage field. No JSON representation, native CPU selection, production algorithm or proposed ADR disposition changes. Managed layouts, indexed/source recipes, explicit preparation and resource profiles remain their reviewed source checkpoints.

## Validation and review evidence

Static source/Git readback is limited evidence. All compiler/build/tests/fmt/lint/schema engines/native/model/host/CI/install/tag/release work remains NOT RUN by the implementation-first instruction. Authored synthetic controls are not passing controls.

## Blockers, risks, unknowns, and deferred work

The known alignment-cancellation failure and original Flow171 P/A/B scope remain. Actual sealed-prefix closure, ABI/system libraries, relocation, license/redistribution, offline execution, RSS/performance, intended-video quality, CPU target/RIFE/remaining-credit and physical/cache lifetime acceptance are unproved. No curated CPU bundle or working published install is inferred.

## Next dependency-ready work

Integrate332 →333 →334 →335, then Flow176. Continue independent source work and preserve final fresh-clone/operator testing, audit/refactor/fix/polish and coordinated release gates. The foundation closeout roadmap also retains this source-debt follow-up.

## Parallel changes and reconciliation

The current source branches form an explicit stack. Preserve exact pinned schema/blob identities and record revised heads rather than treating old source receipts as fresh execution. Re-query before retargeting or merging.

## Privacy and redaction

Only public source identities and synthetic fixture details are retained. No private media, credentials, machine paths or conversation text is embedded.

## Handoff update protocol

Refresh after authorized source work, preserving twelve sections and the16KiB/240-line budget. Source readback does not establish schema-engine, compiler, native or release conformance.

## Compaction and supersession

Git and canonical owner issues retain history. This supersedes stale327–331 navigation, not original requirements or human dispositions. ADR not required: a routine fixture compatibility repair and integration handoff within the existing managed CPU proposal.
