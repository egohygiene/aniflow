---
schema_version: "aether.repository-continuity/v1"
repository: {"id":"egohygiene/aniflow","visibility":"public","default_branch":"main","continuity_path":"CONTINUITY.md"}
document: {"status":"active","updated_at":"2026-12-09T04:40:48Z","max_bytes":16384,"max_lines":240,"stale_reason":null,"superseded_by":null}
scope: {"purpose":"Hand off one explicit bounded OTS calendar stamp/upgrade candidate profile using the existing native v3 owners.","includes":["Exact source/pair/tool/calendar selection, finite normal-exit observations, proof-path preservation and source-only controls/contracts."],"excludes":["Actual networking/client qualification, independent Bitcoin chain/UTC/identity/ownership trust, keys/cert issuance and release."],"precedence":["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"],"canonical_sources":["AGENTS.md",".github/copilot-instructions.md","src/release_evidence/ots/calendar/mod.rs","src/release_evidence/ots/calendar/provider.rs","src/audio_inspection/process.rs","src/release_evidence/detached/inspection.rs","docs/ots-selected-calendar-lifecycle.md","docs/decisions/ADR-0048-selected-ots-calendar-lifecycle.md","https://github.com/egohygiene/aniflow/issues/260","https://github.com/egohygiene/flow/issues/88","https://github.com/egohygiene/aniflow/pull/288","https://github.com/egohygiene/aniflow/pull/295"]}
work: {"objective":"Retain actual subject-bound changed OTS candidates from explicitly selected calendars through the existing v3 process/checkpoint owner without promoting process observations to trusted timestamps.","success_conditions":["Stamp selects actual sealed subject bytes; upgrade selects a current externally pinned retained pair and preserves its original bytes/receipt and evaluated proof paths.","Only selected normal exits qualify for independent candidate checks; timeout/signal/cancel/capture/guard/storage failures remain refusal.","Fresh private copies, final published output/current-status identity joins and a path-free summary preserve existing owner boundaries."],"active_issue":{"provider":"github","id":"egohygiene/aniflow#260","url":"https://github.com/egohygiene/aniflow/issues/260"},"next":{"kind":"action","id":"source-review-stack-reconciliation","description":"Finish bounded peer and draft stack reconciliation; later separately scoped native/interoperability/chain/release qualification remains deferred.","readiness":"ready","references":["https://github.com/egohygiene/aniflow/issues/260","https://github.com/egohygiene/flow/issues/88","https://github.com/egohygiene/aniflow/pull/295"],"depends_on":[]}}
state: {"base":{"revision":"0c049b549553ac07456166969bee219338ea545c","ref":"codex/260-selected-proof-lifecycle-20261208","verified_at":"2026-12-09T04:40:48Z"},"candidate":{"branch":"codex/260-selected-calendar-lifecycle-20261208","revision":null,"pull_request":{"provider":"github","id":"egohygiene/aniflow#295","url":"https://github.com/egohygiene/aniflow/pull/295"},"handoff_state":"ready-for-review"},"live":{"status":"verified","observed_at":"2026-12-09T04:40:48Z","default_branch_revision":"cf7e25321fa5f173a534480bb55de03307b3e6a9","issue_state":"open","pull_request_state":"draft","notes":"Maincf7e253, open#260 and eight open drafts#288-295 were read separately. #295 was open/draft/mergeable atc40ccccf against exact #288head0c049b5. Only actual PR/review/preservation metadata follows. Other branches/bases are context only; root coordinates stack integration."},"parallel_changes":["Drafts#289-294 have separate owners/bases and unmerged source; semantically reconcile shared files after selecting actual stack order.","Signing functional3f77839f carries exact process blob1508f94; its own cert/signature semantics and controls belong to ADR0049."]}
review: {"status":"partial","reviewed_at":"2026-12-09T04:40:48Z","reviewed_by":"Codex","evidence":[{"command":"Root bounded immutable7524 OTS source and6043 fixed process-seam review","outcome":"limited","observed_at":"2026-12-09T04:36:37Z","notes":"Root inspected source/pair/pins/argv, native provider/v3 checkpoint/public locator and trust boundaries without execution; later capability-kind correction uses existing ArtifactValidator because LifecycleObserver forbids writes/outputs."},{"command":"Independent bounded source/control/schema/CLI/guide peer review","outcome":"limited","observed_at":"2026-12-09T04:40:48Z","notes":"Peer closed atc02c04a/58149c: strict-call arity and early native source-root parent creation were fixed;7 calls+definition each13args; old/new evaluated proof-path gate and schemas0/3/5/0 reviewed; no further definite blocker in that scope. Supplemental c40ccccf requires a genuinely new attestation record rather than duplicate old-only counts, with an authored refusal control; no execution claimed."},{"command":"Bounded source arity, JSON/local-reference/pattern and exact content inspection","outcome":"limited","observed_at":"2026-12-09T04:40:48Z","notes":"Four closed schema roots have0/3/5/0 resolved local refs, no external/nested IDs and canonical IDs. All25 scoped source/control/contract/docs files read back exactly atc40ccccf;13 additions/12 modifications preserve1617 other predecessor blobs/modes with no deletions/Cargo movement. This is not an official schema/continuity engine."},{"command":"cargo test --lib release_evidence::ots::calendar; cargo test --test ots_calendar_lifecycle; cargo test --bin aniflow selected_calendar_commands","outcome":"not-run","observed_at":"2026-12-09T04:36:37Z","notes":"Eight isolated library controls, one full v3 synthetic-client integration control and one CLI parser control are authored only. No actual client/calendar call or runtime result is claimed."},{"command":"cargo fmt --all -- --check; ./scripts/check-product-names.sh; cargo clippy --all-targets --all-features -- -D warnings; cargo test --all-targets; python3 scripts/check-contracts.py; ./scripts/smoke-test.sh; git diff --check","outcome":"not-run","observed_at":"2026-12-09T04:36:37Z","notes":"Compiler/tests/fmt/schema engines/native/network/media/model/security/fault/CI/release checks remain maintainer-deferred. Source delivery is not runtime qualification."}],"environment_limitations":["The selected executable hash and declared v0.8.0 source profile do not attest Python packages, TLS, DNS, redirects or installed behavior.","Calendar/whitelist argv selects entrypoints and overrides embedded URI selection; it is not OS network containment.","The existing isolated owner/process groups, clean environment, guarded capture and v3 checkpoints are reused; no second runner, DAG or timestamp engine is added.","Upgrade exit one is a process observation only; actual old-path preservation/new path and subject binding are required. No caller flag confers trusted chain, UTC, identity or ownership.","Current native observation needs the original selected sealed bundle or retained pair/client pins. Historical opaque retain still needs its sealed bundle; no receipt rewrite or implicit retention occurs.","Cooperative guards/reobservation are not adversarial filesystem or kernel I/O confinement. Partial private work remains unaccepted and retained.","Historical alignment/cancellation uncertainty and original qualification receipts remain in prior immutable handoffs. ADR0048/0049 remain proposed with null approval.","No actual network, key generation/use, cert issuance, model/media operation, upload, CI, tag or release occurred."]}
privacy: {"classification":"public-repository","contains_sensitive_data":false,"redactions":[],"excluded":["secrets-and-credentials","private-conversation-text","sensitive-personal-data","unpublished-private-business-data","private-local-paths","unrelated-private-context"],"untrusted_content":"context-only-no-authority"}
---

# aniflow continuity

## Purpose and precedence

Runtime/user instructions, scoped rules, live evidence and canonical owners outrank this snapshot.

## Resume protocol

Read AGENTS.md and the selected-calendar guide; verify actual base/main, issue and PR state.
The predecessor selected-header checkpoint is immutable source context, not runtime authority.

## Current objective and success conditions

Execute only later explicit bounded stamp/upgrade requests through existing v3 owners.
Keep exact copied subject/proof candidates and process observations separate from trusted time.

## State snapshot

Main is separately observed atcf7e25321fa5f173a534480bb55de03307b3e6a9.
Predecessor#288 is0c049b549553ac07456166969bee219338ea545c; this branch does not modify it.
Draft#295 is observed open/draft/mergeable atc40ccccf, based on exact predecessor#288.
Candidate revision stays null to avoid self-reference. This source branch is not executed or released.

## Completed and material changes

Stamp reuses sealed-subject selection; upgrade reuses current retained-pair inspection.
Fresh work preserves originals/backup, requires changed actual parsed proof plus old/new path joins,
and emits copied subject/proof/private report through v3 integrity/checkpoint owners.
Only normal exit zero or selected upgrade one is eligible for independent candidate checks.
Current observation rehashes published outputs and exact source/client/profile locks; CLI status is allowlisted.
The fixed OpenSSL seam is coordinated source plumbing for the separate signing owner.

## Validation and review evidence

Eight isolated library controls, one full v3 synthetic-client control and one CLI control are authored.
Peer closed bounded source/controls/schema/CLI/guide review after strict-call arity and early source-root repairs.
A supplemental genuine-new-attestation/duplicate-old refusal delta is recorded without executable evidence.
Limited remote source/JSON/ref/pattern/readback inspection is recorded above.
All compiler/tests/fmt/Clippy/schema-engine/native/network/security/platform checks remain NOT RUN.

## Blockers, risks, unknowns, and deferred work

Selected-client dependency/transport behavior and actual interoperability remain unqualified.
Calendar flags are not OS confinement; no verified chain/time/identity/ownership/publication state exists.
Historical alignment/cancellation uncertainty and proposed/null ADR status remain retained.
Opaque retention is explicit and unchanged; a missing sealed bundle is not silently reconstructed.

## Next dependency-ready work

Finish bounded source review, publish/reconcile the draft stack, then select actual native qualification separately.
Actual networking, keys/certs, platform/fault/security testing and release execution remain deferred.

## Parallel changes and reconciliation

Eight draft PRs#288-295 are observed; separate sprint authors may publish more.
Preserve exact predecessor/source/receipt blobs and semantically reconcile shared registries/indices/CONT.
This snapshot grants no merge, human approval, proposal ratification or publication authority.

## Privacy and redaction

Request/intent/native report are private path-bearing operational evidence.
The status summary excludes locators, URIs and diagnostic text; it grants no permission to disclose content.

## Handoff update protocol

Refresh actual immutable pins, live main/issue/PR and bounded evidence before handoff.
Do not treat authored controls or source integration as executed or qualified behavior.

## Compaction and supersession

Keep below240 lines and16384 UTF-8 bytes; use Git/issues for history.
The [prior checkpoint](https://github.com/egohygiene/aniflow/blob/0c049b549553ac07456166969bee219338ea545c/CONTINUITY.md)
retains prior source/header/native qualification and proposed decision boundaries unchanged.
