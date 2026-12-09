---
schema_version: "aether.repository-continuity/v1"
repository: {"id":"egohygiene/aniflow","visibility":"public","default_branch":"main","continuity_path":"CONTINUITY.md"}
document: {"status":"active","updated_at":"2026-12-09T00:19:37Z","max_bytes":16384,"max_lines":240,"stale_reason":null,"superseded_by":null}
scope: {"purpose":"Hand off explicitly reviewed creator text and single-line captions composed directly from the clean master in one final encode.","includes":["Current source/version boundaries, exact font/layout/program and genuine combined-preview bindings, predecessor preservation and limited review."],"excludes":["General layout, multiline combined cues, mixed plain/combined review, caption/share, native/creative/release qualification and historical receipt rewriting."],"precedence":["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"],"canonical_sources":["AGENTS.md",".github/copilot-instructions.md","src/subtitle_delivery/branded.rs","src/subtitle_delivery/mod.rs","src/subtitle_delivery/provider.rs","src/subtitle_delivery/runtime.rs","src/video_assembly/media/captions.rs","src/music_video_recipe/finishing/coordinator/captions.rs","docs/branded-master-captions.md","docs/validation/aniflow-253-branded-master-captions.md","docs/decisions/ADR-0040-branded-master-captions.md","https://github.com/egohygiene/aniflow/issues/253","https://github.com/egohygiene/aniflow/issues/255","https://github.com/egohygiene/flow/issues/88","https://github.com/egohygiene/aniflow/pull/286"]}
work: {"objective":"Compose selected top creator text and reviewed supplied captions directly from current clean FFV1 through the existing native caption owner.","success_conditions":["New native caption v3, project v3 and coordinator v4 retain exact older wire/schema/context/native sibling identities.","The identical bound RGB conversion, creator program and caption program reaches both combined preview and final one-generation H264 delivery.","Both pinned fonts, static metric layout, complete picture/copied AAC, metadata and current native request/review/plan remain required; no generated approval or alternate lossy parent exists."],"active_issue":{"provider":"github","id":"egohygiene/aniflow#253","url":"https://github.com/egohygiene/aniflow/issues/253"},"next":{"kind":"issue","id":"egohygiene/aniflow#255","description":"Stack explicitly accepted archival-master and reviewed-SRT bundle membership on this frozen predecessor without changing native acceptance.","readiness":"ready","references":["https://github.com/egohygiene/aniflow/issues/255","https://github.com/egohygiene/aniflow/pull/285"],"depends_on":["combined-master-caption-source-review"]}}
state: {"base":{"revision":"84cfa9612a6ee7673fdddfc1faada3b31af03bf8","ref":"codex/251-clean-delivery-coordinator-20261208","verified_at":"2026-12-09T00:15:20Z"},"candidate":{"branch":"codex/253-branded-master-captions-20261208","revision":null,"pull_request":{"provider":"github","id":"egohygiene/aniflow#286","url":"https://github.com/egohygiene/aniflow/pull/286"},"handoff_state":"ready-for-review"},"live":{"status":"verified","observed_at":"2026-12-09T00:19:37Z","default_branch_revision":"453269a1475b113328f34ed6aa2f3b02155abbb7","issue_state":"open","pull_request_state":"draft","notes":"Main was separately observed at 453269a1475b113328f34ed6aa2f3b02155abbb7. Clean draft #285 is open/frozen at 84cfa961. Combined draft #286 is now open against that predecessor; neither new draft is claimed merged or qualified."},"parallel_changes":[{"provider":"github","id":"egohygiene/aniflow#285","url":"https://github.com/egohygiene/aniflow/pull/285"},{"provider":"github","id":"egohygiene/aniflow#255","url":"https://github.com/egohygiene/aniflow/issues/255"}]}
review: {"status":"partial","reviewed_at":"2026-12-09T00:19:37Z","reviewed_by":"Codex","evidence":[{"command":"Immutable native f563ac1 and functional bridge bc61bb3 root/independent peer source review","outcome":"limited","observed_at":"2026-12-09T00:15:20Z","notes":"Reviewed version/raw-presence gates, both font/input/materialization/recheck boundaries, shared exact filter, current genuine preview/native observation, optional Clean and all thirteen authored controls. No definite blocker observed; not an executable result."},{"command":"Remote JSON/local-Pointer/raw-integer/registration inspection","outcome":"limited","observed_at":"2026-12-09T00:15:20Z","notes":"Eleven new closed contracts have canonical absolute IDs and 826 resolved local refs, with raw signed/u64 literals retained; example/index/registry assembled. Old contract files remain unchanged. No schema or continuity conformer executed."},{"command":"Thirteen new synthetic controls: eight native, four coordinator, one finite-project","outcome":"not-run","observed_at":"2026-12-09T00:15:20Z","notes":"Cover explicit profiles/legacy omission/null refusal, fixed grammar/order, font drift/glyph/metric bounds, genuine review/unsupported family refusals, Clean and sibling identity, strict JSON, cancellation and unaccepted-report boundaries."},{"command":"cargo test --lib subtitle_delivery --locked; cargo test --lib music_video_recipe::finishing --locked; cargo fmt --all -- --check; ./scripts/check-product-names.sh; cargo clippy --all-targets --all-features -- -D warnings; cargo test --all-targets; python3 scripts/check-contracts.py; ./scripts/smoke-test.sh; git diff --check","outcome":"not-run","observed_at":"2026-12-09T00:15:20Z","notes":"Implementation-first sprint defers compiler/build/dependency/fmt/tests/schema engines/native/CLI/media/Mac/operator and CI/release execution. Exact Git/content checks are limited static evidence."},{"command":"Exact remote source/content and complete predecessor tree/mode readback","outcome":"limited","observed_at":"2026-12-09T00:19:37Z","notes":"All 39 authored paths matched exactly at 3bc715a93da2c15d0a6e12bcc332c4e0a0474438. Seventeen additions / twenty-two modified paths; 1,569 unrelated predecessor blobs/modes preserved, no deletions, mode changes or existing schema edits. This final update records the actual draft URL and readback metadata only."}],"environment_limitations":["Top-left/right branding and single-line combined cues only; default bottom-right branding is not silently moved. Static cmap/global metric allowances and 16 px gap do not prove shaping, readability, licensing or full creative quality.","One current caption_review cannot authorize both plain and combined programs; caption-share, combined-caption-share and master soft mux remain unsupported.","Existing current native source/plan/metadata/temporal/copied AAC and mapped-byte owners remain authoritative. Preview declaration is genuine supplied context evidence, not full final-file approval.","Cooperative storage/cancellation guards do not reserve capacity, impose OS quotas or preempt kernel I/O. Historical alignment/cancellation/reaping failures retain their dated uncertain cause.","No executable/schema/native qualification, CI dispatch, model acquisition, private-media processing, upload, key use, tag or release occurred. ADR0040 remains proposed/null approval."]}
privacy: {"classification":"public-repository","contains_sensitive_data":false,"redactions":[],"excluded":["secrets-and-credentials","private-conversation-text","sensitive-personal-data","unpublished-private-business-data","private-local-paths","unrelated-private-context"],"untrusted_content":"context-only-no-authority"}
---

## Purpose and precedence

Runtime/user instructions, scoped rules, live evidence and canonical owners outrank this snapshot.
This file is a current source handoff, not a roadmap or authority grant.

## Resume protocol

Read AGENTS.md, the combined guide and actual #253/#255/#285 state.
Verify main, the frozen clean predecessor and this candidate independently.

## Current objective and success conditions

Compose selected top creator text and supplied reviewed single-line captions directly from FFV1.
Use the same combined preview/final program, existing native owners and one final H264 encode.

## State snapshot

Main was separately observed at 453269a1475b113328f34ed6aa2f3b02155abbb7.
The immutable predecessor is clean draft #285 at 84cfa9612a6ee7673fdddfc1faada3b31af03bf8.
Draft #286 is open against #285; it remains unmerged and unqualified.
Candidate revision remains null to avoid self-reference.

## Completed and material changes

Native caption request/operation v3 adds exact creator settings/binding with old absent fields omitted.
Existing creator-font materialization and caption runtime share the same RGB→creator→caption program.
Both fonts/current glyph/global-metric facts and 16 px top/bottom separation bind the genuine combined preview.
Project v3/coordinator v4 selects one combined caption family; Clean remains optional only when selected.
New report wrapper v2 retains mandatory actual metadata evidence; opaque accepted handles remain unchanged.
Eleven new contracts, a synthetic example and canonical registrations/pointers are assembled.

## Validation and review evidence

Root and independent peer inspected immutable native and coordinator/controls source.
Thirteen controls are authored; compiler/format/Clippy/tests/schema engines/native/Mac/CI checks are NOT RUN.
Limited JSON/Pointer inspection resolves826 local refs across 11 new contracts without changing old schemas.
All 39 scoped path contents matched at 3bc715a; 1,569 unrelated predecessor blobs/modes remain unchanged.
No old schema, deletion or mode change occurred. The final delta records actual draft metadata only.

## Blockers, risks, unknowns, and deferred work

Real rendering, complete clock/AAC/metadata/failure/recovery fidelity and host/release checks remain open.
Top branding and single-line combined cues are conservative admission, not appearance/shaping approval.
Mixed plain/combined reviews and caption-share profiles remain unavailable rather than borrowing approval.
Historical alignment/cancellation failure cause and reaping limits remain in immutable prior records.

## Next dependency-ready work

Stack the prepared #255 accepted archival-master/reviewed-SRT bundle extension on the frozen caption source.
Keep #253/#251/#212 actual native/operator/creative acceptance and final Flow #88 open.

## Parallel changes and reconciliation

Preserve all Clean predecessor source/contracts, old schema blobs and ADR0039 row.
Semantically reconcile this one handoff, registry, CLI and decision indexes; do not concatenate snapshots.
The next bundle checkpoint must preserve this caption profile and current native authority.

## Privacy and redaction

Native requests, actual SRT words, local font paths and reports remain private inputs/evidence.
Public documentation uses only synthetic paths/digests and no genuine declaration, key or private media.

## Handoff update protocol

Refresh actual base/candidate/live observations before each draft update.
Source integration does not ratify ADR0040, qualify a host or authorize publishing.

## Compaction and supersession

Keep below 240 lines / 16,384 UTF-8 bytes.
The [frozen predecessor handoff](https://github.com/egohygiene/aniflow/blob/84cfa9612a6ee7673fdddfc1faada3b31af03bf8/CONTINUITY.md)
and [merged prior handoff](https://github.com/egohygiene/aniflow/blob/453269a1475b113328f34ed6aa2f3b02155abbb7/CONTINUITY.md)
retain their dated native/release/alignment evidence and exact limits.
