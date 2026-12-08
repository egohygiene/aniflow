---
schema_version: "aether.repository-continuity/v1"
repository:
  id: "egohygiene/aniflow"
  visibility: "public"
  default_branch: "main"
  continuity_path: "CONTINUITY.md"
document:
  status: "active"
  updated_at: "2026-12-08T00:51:10Z"
  max_bytes: 16384
  max_lines: 240
  stale_reason: null
  superseded_by: null
scope:
  purpose: "Hand off explicit source/storage operator preflight stacked after the separate filesystem and source observation owners."
  includes: ["Current bounded wrapper, dependency heads, actual-versus-declared report boundaries and limited review evidence."]
  excludes: ["Actual native/media/processing acceptance, validated checkpoint credit, reserve enforcement, releases and historical receipt rewriting."]
  precedence: ["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"]
  canonical_sources: ["AGENTS.md",".github/copilot-instructions.md","src/upscayl_recovery/operator_preflight.rs","docs/operator-storage-preflight.md","docs/validation/aniflow-249-operator-preflight.md","docs/decisions/ADR-0030-operator-storage-preflight.md","https://github.com/egohygiene/aniflow/issues/249","https://github.com/egohygiene/aniflow/issues/250","https://github.com/egohygiene/aniflow/pull/274","https://github.com/egohygiene/aniflow/pull/275","https://github.com/egohygiene/flow/issues/88"]
work:
  objective: "Compose existing bounded source and physical filesystem observations into one explicit pre-extraction operator report without acquisition or processing authority."
  success_conditions: ["Legacy no-tool plan and processing routes remain unchanged.","Observed facts, declared future allowances, unknown free bytes and false authority flags stay distinct.","Missing tools remain distinct from malformed declarations, drift, source refusal and cancellation; public request diagnostics omit private values."]
  active_issue: {"provider":"github","id":"egohygiene/aniflow#249","url":"https://github.com/egohygiene/aniflow/issues/249"}
  next: {"kind":"action","id":"aniflow-operator-preflight-qualification","description":"Review the three-checkpoint stack and run the authored source/filesystem/operator controls on an executable host before claiming actual behavior.","readiness":"blocked","references":["https://github.com/egohygiene/aniflow/issues/249","https://github.com/egohygiene/aniflow/pull/274","https://github.com/egohygiene/aniflow/pull/275","https://github.com/egohygiene/flow/issues/88"],"depends_on":["aniflow#274-source-review","aniflow#275-source-review","operator-wrapper-review","working-executor"]}
state:
  base: {"revision":"93cba3ccab2d673e74c1df8f89840c38d64cb400","ref":"93cba3ccab2d673e74c1df8f89840c38d64cb400","verified_at":"2026-12-08T00:51:10Z"}
  candidate: {"branch":"codex/249-operator-storage-preflight-20261208","revision":null,"pull_request":{"provider":"github","id":"egohygiene/aniflow#276","url":"https://github.com/egohygiene/aniflow/pull/276"},"handoff_state":"ready-for-review"}
  live: {"status":"verified","observed_at":"2026-12-08T00:51:10Z","default_branch_revision":"4da91b89cd158d656606da58853a3a4ea2c7fbcd","issue_state":"open","pull_request_state":"draft","notes":"Wrapper #276 was open/draft; disk #274 and source #275 were open/draft. Source275 head93cba3cc includes disk #274 head 7c210d5. Main remains separately observed at4da91b89. None is claimed merged or qualified."}
  parallel_changes: [{"provider":"github","id":"egohygiene/aniflow#274","url":"https://github.com/egohygiene/aniflow/pull/274"},{"provider":"github","id":"egohygiene/aniflow#275","url":"https://github.com/egohygiene/aniflow/pull/275"}]
review:
  status: "partial"
  reviewed_at: "2026-12-08T00:51:10Z"
  reviewed_by: "Codex"
  evidence: [{"command":"GitHub immutable source/blob, live ref/PR/issue and independent root/two-peer wrapper review","outcome":"limited","observed_at":"2026-12-08T00:51:10Z","notes":"Checked owner interfaces, source/declared separation, typed failures, path-free summaries, fixed parse diagnostics and MSRV1.85 source usage. Source inspection is not a compiler or runtime result."},{"command":"Remote JSON field/local-reference/integer-literal and exact content readback inspection","outcome":"limited","observed_at":"2026-12-08T00:51:10Z","notes":"Strict request shapes and nullable keys match the new schema; imported definitions retain local refs and exact u64 maxima. This does not execute a JSON Schema engine or repository generator."},{"command":"Current Cargo/format/Clippy/unit/parser/console/schema/native/media/no-write execution","outcome":"not-run","observed_at":"2026-12-08T00:51:10Z","notes":"Thirteen library, one parser and seven integration/console controls are authored. No executable workspace or official continuity conformer was available; git diff --check and project execution were not run."}]
  environment_limitations: ["Source hashes and filesystem samples are sequential volatile observations, not immutable snapshots, reservations or native acceptance.","Future PNG/encoder/component/failure bytes are declared allowances; actual existing allocation and accepted checkpoints are not inventoried or credited.","Kernel I/O/parser/serialization cannot be hard-preempted by cooperative stage checks; a trusted tool is not an OS sandbox.","Current compiler/tests/schema engines/native/Mac/GPU/human acceptance and releases remain unqualified.","Historical alignment/cancellation receipts and their uncertain cause retain their immutable source/date; no new result replaces them.","Proposed ADR0028/0029/0030 remain unaccepted; no hosted/paid dispatch, acquisition, private media, publication or release was performed."]
privacy:
  classification: "public-repository"
  contains_sensitive_data: false
  redactions: []
  excluded: ["secrets-and-credentials","private-conversation-text","sensitive-personal-data","unpublished-private-business-data","private-local-paths","unrelated-private-context"]
  untrusted_content: "context-only-no-authority"
---

# aniflow continuity

## Purpose and precedence

Runtime/user instructions, scoped repository rules, live evidence and canonical owners outrank this snapshot.

## Resume protocol

Read AGENTS.md, the operator guide, actual dependency heads and live #249/#250/#274/#275.
Verify this candidate and main separately; a prior handoff never supplies continuing authority.

## Current objective and success conditions

Deliver one explicit operator preflight that composes existing source/filesystem/planning owners,
retains actual versus declared evidence and creates no application run, snapshot, PNG or output.

## State snapshot

Main was 4da91b89cd158d656606da58853a3a4ea2c7fbcd. Disk #274 and source275 were drafts.
This wrapper is based on source #275 revision 93cba3ccab2d673e74c1df8f89840c38d64cb400,
which includes disk #274 head 7c210d584e91fd638a8e5074678eb41cb3366f28. Merge is not claimed.

## Completed and material changes

operator_preflight owns bounded request loading and composition, with a thin focused CLI.
Compact source costs/limits and volatile owner-report digest remain separate from physical samples
and the nested declared estimator. Physical same-device demand is summed once with a maximum reserve.
Unknown capacity stays unknown; no global all-fits, existing allocation or resume credit is invented.
The old no-tool plan/runtime routes are preserved. Proposed ADR-0030 records this boundary.

## Validation and review evidence

Root and two peers inspected source; malformed-value error echoes were replaced with fixed diagnostics.
Thirteen library, one parser and seven synthetic integration/console controls are authored.
Compiler, format, Clippy, tests, full schema/continuity engines, generators, git diff --check and actual
native/media/no-write observations are NOT RUN. Remote source/JSON/readback checks are limited evidence.

## Blockers, risks, unknowns, and deferred work

No executable workspace was available. Sequential hashes/free samples are not immutable snapshots
or reservations. Coded-crop/audio-codec/decoded-pixel/native processing acceptance remains with owners.
Actual checkpoint credit, reserve enforcement during work, Mac/GPU/full-video failures/quality,
physical allocation, throughput, historical alignment uncertainty and release acceptance remain open.

## Next dependency-ready work

Review this stack in dependency order and qualify its authored controls on a working executor.
Issues #249/#250/#212 retain remaining acceptance; flow #88 remains the final deep suite pass.

## Parallel changes and reconciliation

This third checkpoint replaces current prose rather than concatenating the source/disk handoffs.
Its source base preserves both dependency heads and prior ADRs 0028/0029. Recheck all live refs before merge;
draft branch state and the separately observed default branch are different facts.

## Privacy and redaction

Only public source identities and finite scope are retained. Reports omit private paths/raw captures;
the handoff contains no credentials, private conversation or unrelated personal context.

## Handoff update protocol

Refresh from actual checks/integration evidence, retaining declared versus observed data and false
authority. Source merge does not ratify proposed decisions or qualify native/released platforms.

## Compaction and supersession

Keep below 240 lines/16,384 UTF-8 bytes. The [previous main handoff](https://github.com/egohygiene/aniflow/blob/4da91b89cd158d656606da58853a3a4ea2c7fbcd/CONTINUITY.md)
and [source dependency handoff](https://github.com/egohygiene/aniflow/blob/93cba3ccab2d673e74c1df8f89840c38d64cb400/CONTINUITY.md)
retain prior dated evidence. This checkpoint does not rewrite historical receipts.
