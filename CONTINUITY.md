---
schema_version: "aether.repository-continuity/v1"
repository:
  id: "egohygiene/aniflow"
  visibility: "public"
  default_branch: "main"
  continuity_path: "CONTINUITY.md"
document:
  status: "active"
  updated_at: "2026-12-07T19:52:07Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: "Hand off the optional synthetic reviewed-reference experiment without changing production execution or qualification."
  includes: ["Checkout-only experiment, exact source/review/admission bindings, authored controls and current tracker state."]
  excludes: ["Real provider calls, uploads/spending, release/native qualification and historical receipt rewriting."]
  precedence: ["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"]
  canonical_sources: ["AGENTS.md",".github/copilot-instructions.md","docs/reference-frames.md","experiments/reference-frame-handoff/README.md","docs/validation/aniflow-267-reference-handoff.md","https://github.com/egohygiene/aniflow/issues/267","https://github.com/egohygiene/aniflow/issues/212","https://github.com/egohygiene/aniflow/pull/269"]
work:
  objective: "Hand off the optional synthetic reviewed-reference experiment without changing production execution or qualification."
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
    references: ["https://github.com/egohygiene/aniflow/pull/269","https://github.com/egohygiene/aniflow/issues/267"]
    depends_on: ["working-executor"]
state:
  base:
    revision: "52fe98da7abe986aa8cfec77d10c780b12f3c15d"
    ref: "52fe98da7abe986aa8cfec77d10c780b12f3c15d"
    verified_at: "2026-12-07T19:52:07Z"
  candidate:
    branch: "codex/267-reference-handoff-lab-20261207"
    revision: null
    pull_request:
      provider: "github"
      id: "egohygiene/aniflow#269"
      url: "https://github.com/egohygiene/aniflow/pull/269"
    handoff_state: "in-progress"
  live:
    status: "verified"
    observed_at: "2026-12-07T19:52:07Z"
    default_branch_revision: "c6ec54f2c9028886b0440b4ab91b61e57ccd3ada"
    issue_state: "open"
    pull_request_state: "draft"
    notes: "PR269 is an unmerged checkout-only experiment. PR268 remains a separate draft; no feature, native or publication completion is inferred."
  parallel_changes: [{"provider":"github","id":"egohygiene/aniflow#268","url":"https://github.com/egohygiene/aniflow/pull/268"}]
review:
  status: "partial"
  reviewed_at: "2026-12-07T19:52:07Z"
  reviewed_by: "Codex"
  evidence: [{"command":"Immutable source/API/JSON/reference/naming and independent static review","outcome":"limited","observed_at":"2026-12-07T19:52:07Z","notes":"Eleven source files and twelve synthetic tests are authored. Static review repaired frozen snapshot/admission/privacy and read-limit overflow bindings. Exact readback and 1421 unchanged baseline blobs apply to source head52fe98da, before this operational handoff."},{"command":"Current compiler/tests/schema/native-media execution","outcome":"not-run","observed_at":"2026-12-07T19:52:07Z","notes":"Managed executor failed startup. Authored controls and static inspection do not prove runtime behavior."}]
  environment_limitations: ["No current source compilation/test/schema-engine/media proof, hosted dispatch, real provider call, upload or paid execution.","Issue64 is closed; its deferral text in AGENTS is historical, not a new open gate. Existing actual native/release acceptance remains under current owner212 and related issues.","Earlier alignment cancellation/start-marker receipts and uncertain cause retain their original source and date. This experiment changes none of that evidence."]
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

Read AGENTS.md, Copilot instructions, reference-frame contract, lab guide and live #267/#269. Verify newer main/PR heads.

## Current objective and success conditions

Prepare the optional synthetic reviewed-frame handoff as a checkout experiment, preserving production ownership and private data.

## State snapshot

Main remains c6ec54f2c9028886b0440b4ab91b61e57ccd3ada. PR269 is a draft; PR268 is separate.
The lab is excluded from the published package and creates no production command or provider router.

## Completed and material changes

The lab carries frozen reference/review bindings, private bounded request state, a synthetic durable submission lookup,
portable results and actual existing-owner clip admission. It preserves originals and treats interrupted/ambiguous states explicitly.
Twelve synthetic tests and five experimental schemas are authored; no real cloud request or approval is invented.

## Validation and review evidence

Static peers repaired retained snapshot mutation, admission/report privacy binding and read-limit overflow.
Source52fe98da has eleven new files, exact readbacks and 1421 preserved baseline blobs. This separate checkpoint refresh changes
only current CONTINUITY.md. All compiler/test/schema/native/media checks remain NOT RUN.

## Blockers, risks, unknowns, and deferred work

The execution environment failed startup. Existing release/native/GPU/final acceptance remains with #212 and related owners.
The earlier #64 is closed. Current implementation-first instructions do not turn historical receipts into new execution evidence.
PR268 also has a separate observed ADR-0025 identity collision with main; no source in that draft is repaired or qualified here.

## Next dependency-ready work

Execute the experiment and its synthetic/privacy/retry/admission checks on a working executor; capture exact inputs and fix failures.

## Parallel changes and reconciliation

PR268 owns finishing work; the eleven new lab files have no overlap. Inspect newer main changes before integration.
Preserve the source-only boundary; Flow owns actual external execution and future provider selection.

## Privacy and redaction

Keep prompts, account/provider identifiers and local paths private. Public results contain only validated necessary references/evidence.
Only public source identities, bounded findings and limitations appear here.

## Handoff update protocol

Refresh after actual source checks and live reconciliation. Current field/heading/budget inspection is limited;
YAML/schema-engine and official conformance are unavailable. Do not promote source preparation into supported behavior.

## Compaction and supersession

Keep below 240 lines/16,384 bytes. The [prior immutable handoff](https://github.com/egohygiene/aniflow/blob/c6ec54f2c9028886b0440b4ab91b61e57ccd3ada/CONTINUITY.md)
retains dated historical context; original validation receipts and all other source files remain unchanged.
