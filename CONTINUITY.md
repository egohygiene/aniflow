---
schema_version: "aether.repository-continuity/v1"
repository:
  id: "egohygiene/aniflow"
  visibility: "public"
  default_branch: "main"
  continuity_path: "CONTINUITY.md"
document:
  status: "active"
  updated_at: "2026-12-07T22:44:18Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: "Reconcile the merged reviewed-reference experiment, current execution owners and a bounded documentation follow-up."
  includes: ["Merged checkout-only experiment, exact source/review/admission bindings, authored controls and current tracker ownership."]
  excludes: ["Real provider calls, uploads/spending, release/native qualification and historical receipt rewriting."]
  precedence: ["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"]
  canonical_sources: ["AGENTS.md",".github/copilot-instructions.md","docs/reference-frames.md","experiments/reference-frame-handoff/README.md","docs/validation/aniflow-267-reference-handoff.md","https://github.com/egohygiene/aniflow/issues/267","https://github.com/egohygiene/aniflow/issues/212","https://github.com/egohygiene/aniflow/pull/269","https://github.com/egohygiene/flow/issues/88","https://github.com/egohygiene/aniflow/pull/270"]
work:
  objective: "Keep merged source, current execution/acceptance ownership and unrun qualification separate."
  success_conditions: ["Keep the lab source-only and preserve existing production paths and all historical evidence.","Bind portable state to frozen reviewed references and actual retained admission evidence.","Record unexecuted checks and use a working executor for the synthetic/media proof."]
  active_issue:
    provider: "github"
    id: "egohygiene/aniflow#267"
    url: "https://github.com/egohygiene/aniflow/issues/267"
  next:
    kind: "action"
    id: "aniflow-267-execute-synthetic-handoff"
    description: "Compile and exercise the synthetic handoff, interruption/retry/privacy controls and existing-owner returned-clip admission; fix observed failures."
    readiness: "blocked"
    references: ["https://github.com/egohygiene/aniflow/pull/269","https://github.com/egohygiene/aniflow/issues/267","https://github.com/egohygiene/aniflow/pull/270"]
    depends_on: ["working-executor"]
state:
  base:
    revision: "c0e3a3e83c526ce9f90516305fff2d5c264ae97d"
    ref: "c0e3a3e83c526ce9f90516305fff2d5c264ae97d"
    verified_at: "2026-12-07T22:44:18Z"
  candidate:
    branch: "codex/267-postmerge-reconciliation-20261207"
    revision: null
    pull_request:
      provider: "github"
      id: "egohygiene/aniflow#270"
      url: "https://github.com/egohygiene/aniflow/pull/270"
    handoff_state: "in-progress"
  live:
    status: "verified"
    observed_at: "2026-12-07T22:44:18Z"
    default_branch_revision: "c0e3a3e83c526ce9f90516305fff2d5c264ae97d"
    issue_state: "open"
    pull_request_state: "draft"
    notes: "PR #269 merged as c0e3a3e83c526ce9f90516305fff2d5c264ae97d with the exact delivered tree. PR #270 is the bounded documentation draft; PR #268 remains separate. Issue #267 execution/evaluation is still pending."
  parallel_changes: [{"provider":"github","id":"egohygiene/aniflow#268","url":"https://github.com/egohygiene/aniflow/pull/268"}]
review:
  status: "partial"
  reviewed_at: "2026-12-07T22:44:18Z"
  reviewed_by: "Codex"
  evidence: [{"command":"Immutable source/API/JSON/reference/naming and independent static review","outcome":"limited","observed_at":"2026-12-07T19:52:07Z","notes":"Eleven source files and twelve synthetic tests are authored. Static review repaired frozen snapshot/admission/privacy and read-limit overflow bindings. Exact readback and 1421 unchanged baseline blobs apply to source head52fe98da, before this operational handoff."},{"command":"Current compiler/tests/schema/native-media execution","outcome":"not-run","observed_at":"2026-12-07T19:52:07Z","notes":"Managed executor failed startup. Authored controls and static inspection do not prove runtime behavior."},{"command":"Live issue/PR/main reconciliation and exact tree readback","outcome":"limited","observed_at":"2026-12-07T22:44:18Z","notes":"Issue #64 is closed as superseded by flow #88; issue #212 and experiment267 are open. PR #269 merged at c0e3a3e83c526ce9f90516305fff2d5c264ae97d/tree101567f4032abc6dd159182932d3bf871003bfd1. Draft #270 corrects only two active documentation pointers and this handoff. No executable result is added."}]
  environment_limitations: ["No current source compilation/test/schema-engine/media proof, hosted dispatch, real provider call, upload or paid execution.","Issue #64 closed as superseded by flow #88; its text in AGENTS is historical. Issue #267 owns this experiment evaluation and issue #212 retains actual Aniflow acceptance.","Earlier alignment cancellation/start-marker receipts and uncertain cause retain their original source and date. This reconciliation changes none of that evidence."]
privacy:
  classification: "public-repository"
  contains_sensitive_data: false
  redactions: []
  excluded: ["secrets-and-credentials","private-conversation-text","sensitive-personal-data","unpublished-private-business-data","private-local-paths","unrelated-private-context"]
  untrusted_content: "context-only-no-authority"
---

# aniflow continuity

## Purpose and precedence

User/runtime instructions, scoped instructions, verified live state and canonical source owners outrank this handoff.

## Resume protocol

Read AGENTS.md, Copilot instructions, the reference-frame contract, lab guide and live #267/#270.
Verify newer main and separate #268 heads before choosing work.

## Current objective and success conditions

Keep the merged optional synthetic reviewed-frame experiment separate from actual execution/evaluation and release acceptance.
Correct active owner pointers without rewriting historical receipts or changing production execution.

## State snapshot

PR #269 merged as c0e3a3e83c526ce9f90516305fff2d5c264ae97d, with exact tree
101567f4032abc6dd159182932d3bf871003bfd1 matching its delivered source. Main is at that merge.
Draft #270 changes only the two lab documentation files and this operational handoff.
PR #268 remains a separate finishing draft at f181b84271cfcb39dbd521dc14c1714fbe5e0b49.

## Completed and material changes

The merged checkout-only lab binds exact reviewed references, private finite request state, synthetic durable submission lookup
and actual existing-owner clip admission. It adds no installed production command or provider router.
Active guide/validation pointers now distinguish closed/superseded #64, current experiment #267, Aniflow acceptance #212
and the final suite pass flow #88. Historical source and validation receipts retain their original bytes and limits.

## Validation and review evidence

Source `52fe98da`'s eleven new files, twelve authored controls and static repairs remain historical source evidence.
The merged tree equals the delivered source tree. Current review checks live ownership and scoped documentation readback only.
All compiler/test/format/schema-engine/native/media checks remain NOT RUN; source integration is not runtime acceptance.

## Blockers, risks, unknowns, and deferred work

The execution environment remains unavailable. Actual synthetic handoff/retry/privacy controls and returned-clip admission
must execute before resolving #267's evaluation. Aniflow native/release/human acceptance remains with #212 and related owners;
flow #88 retains final suite validation and stays last.
PR #268 has a separate observed ADR-0025 identity collision with main; this draft does not repair or qualify it.

## Next dependency-ready work

Use a working executor for the experiment and existing-owner native admission, retain exact inputs/results and fix actual failures.
Keep future real provider selection, uploads and spending within flow/manual ownership and explicit effect limits.

## Parallel changes and reconciliation

PR #268 owns finishing work; this draft does not modify that branch. Inspect newer changes before integrating Draft #270.
The lab remains excluded from the published package; no cross-holon source dependency is introduced.

## Privacy and redaction

Keep prompts, account/provider identifiers and local paths private. Public results retain validated necessary references/evidence.
This handoff contains public source identities, finite findings and limitations only.

## Handoff update protocol

Refresh after actual source checks or live reconciliation. Current field/heading/budget inspection is limited;
YAML/schema-engine and official conformance remain NOT RUN. Do not infer qualification or ADR acceptance from merge.

## Compaction and supersession

Keep below 240 lines/16,384 bytes. The [pre-reconciliation handoff](https://github.com/egohygiene/aniflow/blob/c0e3a3e83c526ce9f90516305fff2d5c264ae97d/CONTINUITY.md)
retains the exact earlier operational record. The [prior historical handoff](https://github.com/egohygiene/aniflow/blob/c6ec54f2c9028886b0440b4ab91b61e57ccd3ada/CONTINUITY.md)
retains older receipts and uncertainty; dated validation receipts retain their original bytes.
