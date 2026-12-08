---
schema_version: "aether.repository-continuity/v1"
repository: {"id":"egohygiene/aniflow","visibility":"public","default_branch":"main","continuity_path":"CONTINUITY.md"}
document: {"status":"active","updated_at":"2026-12-08T04:10:46Z","max_bytes":16384,"max_lines":240,"stale_reason":null,"superseded_by":null}
scope: {"purpose":"Hand off runtime storage reserve monitoring stacked after managed preflight and owner-validated credit.","includes":["Current exact dependencies, selected process/copy monitoring, retained-attempt scope and deferred checks."],"excludes":["Native/operator acceptance, physical reservation, releases, full historical receipts and unrelated roadmap copies."],"precedence":["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"],"canonical_sources":["AGENTS.md",".github/copilot-instructions.md","src/cache_v3/storage_guard.rs","src/audio_inspection/process.rs","src/frame_io.rs","docs/runtime-storage-guard.md","docs/validation/aniflow-250-runtime-storage-guard.md","docs/decisions/ADR-0033-runtime-storage-reserve-guard.md","https://github.com/egohygiene/aniflow/issues/250","https://github.com/egohygiene/aniflow/pull/277","https://github.com/egohygiene/aniflow/pull/278","https://github.com/egohygiene/flow/issues/88","https://github.com/egohygiene/aniflow/pull/279"]}
work: {"objective":"Monitor the existing reserve during long selected native writes/copies without changing serialized identities or granting partial-work acceptance.","success_conditions":["Existing storage/process/native/checkpoint owners remain authoritative.","Actual destination descriptors and private-work filesystems are checked; zero reserve has no hidden floor.","Partial work remains unaccepted and preserved within explicit retention limits; current checks remain honestly not-run."],"active_issue":{"provider":"github","id":"egohygiene/aniflow#250","url":"https://github.com/egohygiene/aniflow/issues/250"},"next":{"kind":"action","id":"aniflow-runtime-reserve-review","description":"Review this third draft checkpoint, then integrate downstream watermark/share against exact frozen interfaces and run authored checks on an executable host.","readiness":"ready","references":["docs/runtime-storage-guard.md","https://github.com/egohygiene/aniflow/pull/278","https://github.com/egohygiene/flow/issues/88"],"depends_on":["aniflow#277-source-review","aniflow#278-source-review","runtime-reserve-source-review"]}}
state: {"base":{"revision":"a80cdb621141673c0569336e87ab29247dadf5d2","ref":"a80cdb621141673c0569336e87ab29247dadf5d2","verified_at":"2026-12-08T04:10:46Z"},"candidate":{"branch":"codex/250-runtime-space-guard-20261208","revision":null,"pull_request":{"provider":"github","id":"egohygiene/aniflow#279","url":"https://github.com/egohygiene/aniflow/pull/279"},"handoff_state":"ready-for-review"},"live":{"status":"verified","observed_at":"2026-12-08T04:10:46Z","default_branch_revision":"d5290bef8ec77901010ac9e69be541fc122c21ac","issue_state":"open","pull_request_state":"draft","notes":"Main was separately rechecked at d5290bef8ec77901010ac9e69be541fc122c21ac. #278 was open/draft at a80cdb621141673c0569336e87ab29247dadf5d2. Own #279 was open/draft/clean at ce0ac3694b93bb3f3b28b959338043d65fe63793 before this metadata-only refresh. No source merge, approval or executable qualification is claimed."},"parallel_changes":[{"provider":"github","id":"egohygiene/aniflow#277","url":"https://github.com/egohygiene/aniflow/pull/277"},{"provider":"github","id":"egohygiene/aniflow#278","url":"https://github.com/egohygiene/aniflow/pull/278"}]}
review: {"status":"partial","reviewed_at":"2026-12-08T04:06:54Z","reviewed_by":"Codex","evidence":[{"command":"Immutable GitHub source/blob, exact dependencies and independent root/peer review","outcome":"limited","observed_at":"2026-12-08T04:06:54Z","notes":"Reviewed typed callback/FD/path/stop scope, retention, conservative allocation, synthetic fixture readiness and canonical baseline bytes. Fixed fresh postprocess checks, cancellation priority and fixture readiness."},{"command":"Remote changed-blob/readback, unrelated baseline preservation and local-link inspection","outcome":"limited","observed_at":"2026-12-08T04:06:54Z","notes":"Development scope had 25 exact changed blobs with 1462 unrelated baseline blobs/modes unchanged and 62 local links resolved; final stack semantically composes shared indexes and replaces this current handoff. Source inspection does not prove compilation."},{"command":"Current Cargo/format/Clippy/tests/schema/continuity/native/Mac/GPU/physical fault execution","outcome":"not-run","observed_at":"2026-12-08T04:06:54Z","notes":"Eighteen synthetic unit definitions (one non-Unix alternative), one canonical default-settings integration control and updated declared-estimate expectations are authored. No executable workspace became available."},{"command":"Separate live main, predecessor #278 and own draft #279 metadata refresh","outcome":"limited","observed_at":"2026-12-08T04:10:46Z","notes":"Confirmed actual PR link/draft state, independent main/base heads and clean stack before this two-file metadata-only commit; prior source/test review scope and NOT RUN results remain unchanged."}],"environment_limitations":["The execution environment failed to become available; no commands, tests, compiler, schema engine or native proof ran.","100ms cooperative polling, bounded copy chunks and forced boundary samples do not reserve space or preempt blocked kernel I/O.","Inherit stops/waits the direct selected child; Own retains the existing process-group scope, without global descendant/reaping guarantees.","Repeated explicit failures/successful retained attempts have no finite lifetime storage quota or automatic cleanup.","Native Upscayl/Mac/GPU/full-video fault/quality/audio acceptance, release qualification and historical alignment/cancellation uncertainty remain unchanged.","Proposed ADR-0031/0032/0033 have no approval; source integration is not ratification."]}
privacy: {"classification":"public-repository","contains_sensitive_data":false,"redactions":[],"excluded":["secrets-and-credentials","private-conversation-text","private-local-paths","unrelated-private-context"],"untrusted_content":"context-only-no-authority"}
---

# aniflow continuity

## Purpose and precedence

Runtime/user instructions, scoped repository rules, live evidence and canonical owners outrank this snapshot.

## Resume protocol

Read AGENTS.md, the runtime guide, dependency PRs and live #249/#250.
Verify main and every stacked draft independently before merging or choosing work.

## Current objective and success conditions

Monitor existing minimum_free_bytes through selected extraction/Upscayl/assembly writes and
bounded copies, preserving historical serialized defaults/fingerprints and typed failure categories.

## State snapshot

Observed main: d5290bef8ec77901010ac9e69be541fc122c21ac. Predecessor #278:
a80cdb621141673c0569336e87ab29247dadf5d2, based on CLI #277
bee2d366c6a765d6810d851c1c7fe3946d7f4071. Both were open drafts; no merge is claimed.
Own [draft #279](https://github.com/egohygiene/aniflow/pull/279) was open/draft/clean at
ce0ac3694b93bb3f3b28b959338043d65fe63793 before this two-file metadata refresh.
Development source bba58000c6d0671d1405ad5cf8a7c022e4cd956f/tree b68239e233d2185b1c748abbaada7d1dc418e2d5
is semantically composed onto the predecessor, retaining its unrelated source and credit controls.

## Completed and material changes

An ephemeral Unix descriptor-bound guard samples actual work/write filesystems, polls every 100 ms
and forces native operation boundary samples. Guarded copies use 1 MiB writes; legacy paths retain 64 KiB.
Nonserialized typed guard failures preserve existing serialized diagnostics and configuration.
Native private work survives disposable-candidate validation cleanup. Collection errors attempt
same-filesystem partial-view retention without another full copy; retention failure warns explicitly.
Successful collection views stay disposable; accepted per-frame/chunk originals remain unchanged.
Retained extraction/candidate/accepted PNGs now charge 3 copies in runtime and declared allowances;
narrow explicit working ceilings may need increasing. Recovery imported originals/output three-copy policy stays.

## Validation and review evidence

Root and an independent peer reviewed immutable source, exact stop/FD/path/callback scope and controls.
Fresh postprocess sampling, cancellation priority and synthetic readiness races were repaired.
All compiler, formatting, Clippy, tests, schema/continuity engines, native/Mac/GPU/physical fault
and full-video checks are NOT RUN. Remote source/readback/link inspection is limited evidence.

## Blockers, risks, unknowns, and deferred work

No executable environment was available. Sampling is best effort, not reservation or hard I/O control.
Inherited children retain direct-child stop/wait limits. Failure retention assumes confined work paths,
not adversarial atomic no-replace protection. Repeated attempts can retain more than one finite budget.
Current native resource/fault/quality/audio, historical alignment uncertainty and release acceptance remain open.

## Next dependency-ready work

Review this third checkpoint after #277/#278; downstream watermark/share reuse its frozen helpers.
Qualify authored controls on a working executor. #249/#250/#212 and flow #88 retain remaining acceptance.

## Parallel changes and reconciliation

Shared ADR indexes compose predecessor 0031/0032 and new proposed 0033; neither approval nor historical
status is inferred. This handoff replaces current prose rather than concatenating earlier snapshots.
Predecessor CLI/credit schemas, controlled read seams, test controls and all unrelated source stay exact.

## Privacy and redaction

Only public source identities and finite scope are retained; no credentials, private paths or conversations.

## Handoff update protocol

Refresh from actual checks/integration evidence. Keep declared, observed, retained and accepted authority
separate. Source merge does not ratify proposed decisions or qualify native/released platforms.

## Compaction and supersession

Keep below 240 lines/16,384 UTF-8 bytes. Prior dated evidence remains at the
[predecessor handoff](https://github.com/egohygiene/aniflow/blob/a80cdb621141673c0569336e87ab29247dadf5d2/CONTINUITY.md)
and [main handoff](https://github.com/egohygiene/aniflow/blob/d5290bef8ec77901010ac9e69be541fc122c21ac/CONTINUITY.md).
This checkpoint does not rewrite historical receipts.
