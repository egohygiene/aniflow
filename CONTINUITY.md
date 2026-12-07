---
schema_version: "aether.repository-continuity/v1"
repository:
  id: "egohygiene/aniflow"
  visibility: "public"
  default_branch: "main"
  continuity_path: "CONTINUITY.md"
document:
  status: "active"
  updated_at: "2026-12-07T23:51:15Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: "Hand off declared pre-extraction storage planning after the reference-schema and finishing-plan integrations."
  includes: ["Model-free checked arithmetic, console-only request adapter, explicit uncertainty/authority limits and current merged/candidate source facts."]
  excludes: ["Actual source scanning, checkpoint validation, reserve enforcement, native/provider/media/release qualification and historical receipt rewriting."]
  precedence: ["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"]
  canonical_sources: ["AGENTS.md",".github/copilot-instructions.md","src/upscayl_recovery/storage_preflight.rs","docs/upscayl-storage-preflight.md","docs/validation/aniflow-250-declared-storage-preflight.md","docs/decisions/ADR-0027-declared-storage-preflight.md","docs/finishing-variants.md","https://github.com/egohygiene/aniflow/issues/250","https://github.com/egohygiene/aniflow/issues/249","https://github.com/egohygiene/aniflow/pull/273","https://github.com/egohygiene/flow/issues/88"]
work:
  objective: "Deliver a non-authoritative storage allowance before PNG extraction or model presence without changing existing processing/acceptance owners."
  success_conditions: ["Caller declarations never become observed media/free-space or validated reuse authority.","Keep primary fresh free-space comparisons independent of claimed reuse and preserve exact checked arithmetic/shared metadata policy.","Retain actual source-entry/native/executable gates and current integration ancestry."]
  active_issue:
    provider: "github"
    id: "egohygiene/aniflow#250"
    url: "https://github.com/egohygiene/aniflow/issues/250"
  next:
    kind: "issue"
    id: "egohygiene/aniflow#249"
    description: "After this source checkpoint integrates, wire existing source/media/filesystem/checkpoint observations into the operator journey and keep execution admission with existing owners."
    readiness: "blocked"
    references: ["https://github.com/egohygiene/aniflow/issues/249","https://github.com/egohygiene/aniflow/issues/250","https://github.com/egohygiene/aniflow/pull/273"]
    depends_on: ["egohygiene/aniflow#273-source-integration"]
state:
  base:
    revision: "bc7e946c977a04a88a2804fed3fa6491ca1624c6"
    ref: "bc7e946c977a04a88a2804fed3fa6491ca1624c6"
    verified_at: "2026-12-07T23:51:15Z"
  candidate:
    branch: "codex/250-declared-storage-preflight-20261207"
    revision: null
    pull_request:
      provider: "github"
      id: "egohygiene/aniflow#273"
      url: "https://github.com/egohygiene/aniflow/pull/273"
    handoff_state: "ready-for-review"
  live:
    status: "verified"
    observed_at: "2026-12-07T23:51:15Z"
    default_branch_revision: "bc7e946c977a04a88a2804fed3fa6491ca1624c6"
    issue_state: "open"
    pull_request_state: "draft"
    notes: "PR273 was open/draft at functional head40f22df1acfa3ade06afef5224fb3f78e92e07a1; this later ADR/handoff correction changes no functional Rust. PR271 merged3e0311b1; PR272 mergedbc7e946c after preserving original268 ancestry and GitHub marked268 merged. This candidate is source-only and unqualified."
  parallel_changes: []
review:
  status: "partial"
  reviewed_at: "2026-12-07T23:51:15Z"
  reviewed_by: "Codex"
  evidence: [{"command":"GitHub live issue/PR/ref/tree and independent checked-arithmetic/API/schema/CLI source review","outcome":"limited","observed_at":"2026-12-07T23:51:15Z","notes":"Primary fresh comparisons grant no claim credit. Peer-found positional/object-enum JSON and missing available_bytes-key mismatches were repaired; explicit null stays unknown. Current main and integrated271/272/268 were read back. Source inspection is not compiler/runtime qualification."},{"command":"Remote JSON parse, local schema-reference/source readback and continuity metadata/heading/budget inspection","outcome":"limited","observed_at":"2026-12-07T23:51:15Z","notes":"Request/report use absolute logical location IDs and local definitions; actual JSON/YAML/schema engines, git diff --check and released owner conformance remain unavailable."},{"command":"Current Cargo/format/Clippy/unit/parser/console/schema/native/media/no-write execution","outcome":"not-run","observed_at":"2026-12-07T23:51:15Z","notes":"Fourteen library, one parser and two console controls are authored. No executable environment was available for this checkpoint; no test pass or current native/media outcome is inferred."}]
  environment_limitations: ["Declared geometry/clock/count, free/allocated bytes and prerequisite states are not observed or authenticated.","PNG allowance and coexisting logical-byte summation are planning assumptions, not universal compressed-size/physical-allocation bounds or measured native memory.","Actual source-video dry run, validated resume credit, storage reserve enforcement and native Upscayl/Mac/GPU/full-video acceptance remain open under249/250/212.","Earlier alignment cancellation/start-marker receipts retain their original source/date and uncertain cause; no new result replaces them.","No hosted/paid dispatch, model/provider execution, release/tag, upload, publication or ADR ratification occurred."]
privacy:
  classification: "public-repository"
  contains_sensitive_data: false
  redactions: []
  excluded: ["secrets-and-credentials","private-conversation-text","sensitive-personal-data","unpublished-private-business-data","private-local-paths","unrelated-private-context"]
  untrusted_content: "context-only-no-authority"
---

# aniflow continuity

## Purpose and precedence

User/runtime instructions, scoped instructions, live state and canonical owners outrank this operational snapshot.

## Resume protocol

Read AGENTS.md, the storage guide, source API and live #250/#249/#273. Recheck main and current heads;
the linked exact-source records remain evidence with their own limits, not continuing authority.

## Current objective and success conditions

Provide declared-input arithmetic before models/PNGs exist while keeping observation, hard admission,
compatible checkpoints and actual processing with the existing source/recovery/assembly owners.

## State snapshot

Main was bc7e946c977a04a88a2804fed3fa6491ca1624c6 after #271 schema repair and #272 finishing integration.
Original #268 was integrated through #272 and GitHub records it merged. Candidate #273 remained a draft.
Functional snapshot40f22df1 adds declared storage; this later ADR/handoff correction does not change its Rust.

## Completed and material changes

The candidate exposes storage_preflight::estimate and a console-only bounded nonsymlink JSON request.
Fresh and conditional allowances, already allocated logical bytes, filesystem placement, reserves, exact
rational declared clock and native4x/requested2x geometry stay separate. Existing metadata math is shared.
No supplied claim grants measured availability, validated reuse or processing authority. The proposed
new ADR0027 uses the current canonical record format; all legacy decisions and proposed0026 are preserved.

## Validation and review evidence

Independent source inspection repaired JSON positional/object-enum and available-key mismatches.
Fourteen library, one parser and two console controls are authored; all compiler/test/format/Clippy/
schema-engine/native/media/no-write execution is NOT RUN. Remote JSON/ref/source/metadata inspection
is limited; official owner conformance and git diff --check are unavailable. Merge is not qualification.

## Blockers, risks, unknowns, and deferred work

No executable workspace was available for this checkpoint. The estimate does not scan a video,
observe filesystem identity/free space, validate claimed checkpoints or enforce a reserve during work.
Physical allocation, actual PNG distribution, native/GPU/RSS/fault/quality and release acceptance remain.
Historical alignment observations and their unproven cause are unchanged; proposed ADRs stay unaccepted.

## Next dependency-ready work

After #273 source integration, #249 can compose existing source/media/storage/checkpoint owners over
this API. Keep all original #250 native/full-video and #212 acceptance open. Flow #88 remains last.

## Parallel changes and reconciliation

The branch preserves #271/#272 through nonforce two-parent reconciliation. Shared contract, envelope,
contract-checker and documentation edits retain the integrated finishing planner/ADR0026/schema IDs.
Only this candidate was observed open. Recheck before merge; this timestamped draft does not promise integration.

## Privacy and redaction

Only public source identities, finite findings and explicit limits are retained. Private paths, prompts,
credentials, conversation text and unrelated context remain excluded.

## Handoff update protocol

Refresh after actual checks, integration or owner observations. Preserve declared versus observed data
and the non-authoritative conditional scenario. No source merge ratifies ADR0026/0027 or qualifies releases.

## Compaction and supersession

Keep below 240 lines/16,384 UTF-8 bytes. The [prior operational snapshot](https://github.com/egohygiene/aniflow/blob/bc7e946c977a04a88a2804fed3fa6491ca1624c6/CONTINUITY.md)
and [earlier historical handoff](https://github.com/egohygiene/aniflow/blob/c6ec54f2c9028886b0440b4ab91b61e57ccd3ada/CONTINUITY.md)
retain original receipts and uncertainty. This current handoff does not rewrite those dated records.
