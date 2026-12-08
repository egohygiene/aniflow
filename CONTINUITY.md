---
schema_version: "aether.repository-continuity/v1"
repository: {"id":"egohygiene/aniflow","visibility":"public","default_branch":"main","continuity_path":"CONTINUITY.md"}
document: {"status":"active","updated_at":"2026-12-08T04:04:52Z","max_bytes":16384,"max_lines":240,"stale_reason":null,"superseded_by":null}
scope: {"purpose":"Hand off owner-validated remaining storage credit stacked after the normal managed source preflight draft.","includes":["Current stack dependency, opaque accepted-PNG credit, actual/declared boundaries and deferred execution."],"excludes":["Native/operator acceptance, processing, releases, full historical receipts and broader roadmap copies."],"precedence":["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"],"canonical_sources":["AGENTS.md",".github/copilot-instructions.md","src/managed_experience/preflight.rs","docs/managed-source-storage-preflight.md","docs/validation/aniflow-249-managed-source-preflight.md","docs/decisions/ADR-0031-managed-source-storage-preflight.md","src/upscayl_recovery/operator_preflight.rs","https://github.com/egohygiene/aniflow/issues/249","https://github.com/egohygiene/aniflow/issues/250","https://github.com/egohygiene/flow/issues/88","src/upscayl_recovery/remaining.rs","src/run_v3/reuse_observation.rs","docs/upscayl-remaining-storage.md","docs/validation/aniflow-250-remaining-credit.md","docs/decisions/ADR-0032-validated-remaining-storage.md"]}
work: {"objective":"Expose finite read-only remaining storage estimates from existing runtime-validated same-run PNG outputs.","success_conditions":["Current source/model/provider/settings and retained layered acceptance remain owner-validated.","Only one actual/capped accepted PNG-copy credit reduces additional demand; no double subtraction.","No extra providers/models/validators, acquisition, writer/cache session or state publication."],"active_issue":{"provider":"github","id":"egohygiene/aniflow#250","url":"https://github.com/egohygiene/aniflow/issues/250"},"next":{"kind":"action","id":"aniflow-credit-review-and-reserve-stack","description":"Review draft #278 after #277, then stack live reserve enforcement without native acceptance.","readiness":"ready","references":["https://github.com/egohygiene/aniflow/pull/277","https://github.com/egohygiene/aniflow/pull/278"],"depends_on":["aniflow-draft-277"]}}
state: {"base":{"revision":"bee2d366c6a765d6810d851c1c7fe3946d7f4071","ref":"codex/249-managed-source-preflight-20261208","verified_at":"2026-12-08T04:04:52Z"},"candidate":{"branch":"codex/250-validated-storage-credit-20261208","revision":null,"pull_request":{"provider":"github","id":"egohygiene/aniflow#278","url":"https://github.com/egohygiene/aniflow/pull/278"},"handoff_state":"ready-for-review"},"live":{"status":"verified","observed_at":"2026-12-08T04:04:52Z","default_branch_revision":"d5290bef8ec77901010ac9e69be541fc122c21ac","issue_state":"open","pull_request_state":"draft","notes":"Draft #278 targets frozen draft #277 at bee2d366. Main remains d5290bef; neither draft is merged or qualified. No later draft is assumed."},"parallel_changes":[{"provider":"github","id":"egohygiene/aniflow#250","url":"https://github.com/egohygiene/aniflow/issues/250"},{"provider":"github","id":"egohygiene/aniflow#252","url":"https://github.com/egohygiene/aniflow/issues/252"},{"provider":"github","id":"egohygiene/aniflow#254","url":"https://github.com/egohygiene/aniflow/issues/254"}]}
review: {"status":"partial","reviewed_at":"2026-12-08T04:04:52Z","reviewed_by":"Codex","evidence":[{"command":"GitHub immutable source/diff/API and independent peer review","outcome":"limited","observed_at":"2026-12-08T04:04:52Z","notes":"Owner acceptance, current bindings, frontier, controlled evidence/hash reads and declaration accounting inspected. Repaired missing signature comma, lib inner docs placement, legacy child wrappers and nested validator-read budget seam. This is not executed behavior."},{"command":"Authored arithmetic/frame/chunk/wire/console controls","outcome":"not-run","observed_at":"2026-12-08T04:04:52Z","notes":"Tests cover actual accepted bytes/counts, collector exclusion, no extra fake launches/no writes, output/acceptance/source/model/settings drift, cancellation/exhaustion, caps/no double subtraction and private parse errors. Substitute fixture evidence is not native qualification."},{"command":"cargo fmt --all -- --check; ./scripts/check-product-names.sh; cargo clippy --all-targets --all-features -- -D warnings; cargo test --all-targets; python3 scripts/check-contracts.py; ./scripts/smoke-test.sh; git diff --check","outcome":"not-run","observed_at":"2026-12-08T04:04:52Z","notes":"Execution environment unavailable. Compiler, schema/continuity engines, native/Mac/GPU/full-video, no-write execution and release checks NOT RUN."}],"environment_limitations":["Checkpoint byte/file/evidence counters exclude legacy source/component preparation resolver rereads. Elapsed time includes both passes; cooperative checks cannot preempt kernel I/O.","Output-role placement and available bytes are declarations; no actual accepted-output device identity, allocation blocks or free space are measured.","Credit is volatile, non-deserializable and single-use, not a snapshot, reuse permission or execution admission.","No extraction/master/delivery credit. Invalid/missing output or excluded/rerun/dependency frontier gets no credit; source/component/settings drift refuses; exhausted observation never yields partial credit.","Native/Mac/GPU/media quality, release matrix and full-video acceptance remain unqualified.","Prior managed selection and historical alignment/cancellation evidence remain in immutable predecessor handoffs; no old receipt is replaced.","ADR0032 remains proposed with null approval; no hosted/paid check, model acquisition or publication occurred."]}
privacy: {"classification":"public-repository","contains_sensitive_data":false,"redactions":[],"excluded":["secrets-and-credentials","private-conversation-text","sensitive-personal-data","unpublished-private-business-data","private-local-paths","unrelated-private-context"],"untrusted_content":"context-only-no-authority"}
---

# aniflow continuity

## Purpose and precedence

Runtime/user instructions, scoped rules, live evidence and canonical owners outrank this snapshot.

## Resume protocol

Read AGENTS.md, the remaining-storage guide, the runtime acceptance owner and actual #250 state.
Resolve draft #277, this stacked draft #278 and main separately; this handoff grants no merge authority.

## Current objective and success conditions

Observe current accepted same-run PNG outputs without executing work or writing state.
Reduce one accepted-copy allowance using opaque actual-byte credit while retaining other demand.

## State snapshot

Main remains d5290bef8ec77901010ac9e69be541fc122c21ac.
Draft #278 targets frozen #277 at bee2d366c6a765d6810d851c1c7fe3946d7f4071.
Neither draft is merged or qualified. Candidate revision is null to avoid a self-reference.

## Completed and material changes

The public remaining::observe API rebuilds current exact source/component/provider plans,
then uses the existing checkpoint candidate assessor with finite evidence/artifact read seams.
Only current accepted references, matching dependencies/invocations, current outputs, retained
validation and layered acceptance can earn credit. Current inputs and authority are rechecked.
Opaque single-use remaining_estimate binds source clock/geometry/scales/partition and zero claims.
Actual accepted PNG bytes and one-copy capped credit remain distinct from additional demand.
Collector duplicates, extracted inputs, candidates/failures, scratch, metadata, master/delivery
are never credited. Conditional declared placement is not physically observed filesystem credit.
The separate CLI/request/report preserve the old fresh wire and normal runtime fingerprints.
The predecessor's managed source flags, source/policy distinctions and false authority remain.

## Validation and review evidence

Arithmetic, frame/chunk, drift, cancellation/budget, wire and console privacy controls are authored.
All compiler, formatting, Clippy, tests, schema/continuity engines, no-write execution,
native/Mac/GPU/media and release checks are NOT RUN because the executor is unavailable.
Remote root/peer review is limited to source/API/diff inspection; concrete source defects were repaired.

## Blockers, risks, unknowns, and deferred work

No executable evidence is available. Preparation uses existing read-only caps and resolver rereads;
those bytes/files are outside checkpoint counters, while elapsed time includes both passes.
Cooperative checks do not preempt blocked kernel I/O. Observations are volatile, not snapshots.
Declared available bytes and logical placement are conditional; APFS/COW/blocks are not measured.
Actual resume independently revalidates reuse. Native support, quality and release acceptance remain open.
Historical alignment/cancellation uncertainty is preserved in immutable predecessor evidence.

## Next dependency-ready work

Review #277 then #278; stack long-operation live reserve enforcement next, then watermark and share.
#250/#249/#212 and Flow #88 retain runtime/operator/native/full-video and release acceptance.
No original issue is closed by this checkpoint.

## Parallel changes and reconciliation

Preserve #277's 15 semantic paths/modes and ADR0031 while applying this checkpoint.
Later authors reconcile shared CLI/contract indexes/ADR/this handoff rather than overwrite rows.
No later draft or main merge is assumed; all new checkpoints remain draft-only.

## Privacy and redaction

Public reports omit private paths, raw tool/service bodies and acceptance document contents.
Request paths are input-only; parse failures use fixed messages. No unrelated context is retained.

## Handoff update protocol

Refresh actual target/candidate/live observations before each draft handoff.
Source inclusion does not ratify proposed ADRs or prove executed/native/release behavior.

## Compaction and supersession

Keep below 240 lines/16,384 UTF-8 bytes.
The [frozen predecessor handoff](https://github.com/egohygiene/aniflow/blob/bee2d366c6a765d6810d851c1c7fe3946d7f4071/CONTINUITY.md)
and its immutable main/historical receipt pointers retain the prior dated evidence.
