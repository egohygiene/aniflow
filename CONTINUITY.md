---
schema_version: "aether.repository-continuity/v1"
repository: {"id":"egohygiene/aniflow","visibility":"public","default_branch":"main","continuity_path":"CONTINUITY.md"}
document: {"status":"active","updated_at":"2026-12-09T04:00:10Z","max_bytes":16384,"max_lines":240,"stale_reason":null,"superseded_by":null}
scope: {"purpose":"Hand off exact retained OTS operation verification against an explicitly selected Bitcoin header.","includes":["Current source/API/contract boundaries, selected-byte joins and limited review."],"excludes":["Calendar submission/upgrade, independent chain/UTC/identity trust, keys, native qualification and publication."],"precedence":["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"],"canonical_sources":["AGENTS.md",".github/copilot-instructions.md","src/release_evidence/ots/header.rs","src/release_evidence/detached/inspection.rs","src/release_evidence/ots/parser.rs","docs/ots-selected-header-verification.md","docs/decisions/ADR-0046-selected-header-ots-verification.md","https://github.com/egohygiene/aniflow/issues/260","https://github.com/egohygiene/flow/issues/88","https://github.com/egohygiene/aniflow/pull/288"]}
work: {"objective":"Verify an actual retained subject/proof operation path against one exact pinned raw Bitcoin header without asserting independent chain/time/ownership authority.","success_conditions":["Current retained receipt/subject/proof, actual evaluated commitment, selected height, raw Merkle root/root digest and double-SHA256 header identity all join.","Pending/unsupported/missing-header/wrong-subject/height/root states never become trusted timestamp or identity.","Original receipts and sources stay unchanged; CLI is a thin read-only adapter over the public owner."],"active_issue":{"provider":"github","id":"egohygiene/aniflow#260","url":"https://github.com/egohygiene/aniflow/issues/260"},"next":{"kind":"action","id":"bounded-explicit-calendar-lifecycle-source","description":"Continue the separately authorized bounded explicit calendar stamp/pending/upgrade adapter after final source review; real networking and key use remain separately authorized execution.","readiness":"ready","references":["https://github.com/egohygiene/aniflow/issues/260","https://github.com/egohygiene/flow/issues/88","https://github.com/egohygiene/aniflow/pull/288"],"depends_on":[]}}
state: {"base":{"revision":"cf7e25321fa5f173a534480bb55de03307b3e6a9","ref":"main","verified_at":"2026-12-09T03:56:55Z"},"candidate":{"branch":"codex/260-selected-proof-lifecycle-20261208","revision":null,"pull_request":{"provider":"github","id":"egohygiene/aniflow#288","url":"https://github.com/egohygiene/aniflow/pull/288"},"handoff_state":"ready-for-review"},"live":{"status":"verified","observed_at":"2026-12-09T04:00:10Z","default_branch_revision":"cf7e25321fa5f173a534480bb55de03307b3e6a9","issue_state":"open","pull_request_state":"draft","notes":"Draft #288 was observed open/draft at3b162616 against separately verified maincf7e253. It is an independent source checkpoint, not merged or executed. Base guidance and original retention/inspection authority remain unchanged."},"parallel_changes":[]}
review: {"status":"partial","reviewed_at":"2026-12-09T03:56:55Z","reviewed_by":"Codex","evidence":[{"command":"Root immutable functional9404702 source/type/API review","outcome":"limited","observed_at":"2026-12-09T03:56:55Z","notes":"Actual evaluated OTS subject/commitment path, exact raw Merkle root/root digest, header double-SHA/display order/height and current pair/header bytes were inspected. No definite blocker was found in that bounded source scope."},{"command":"Remote JSON/local-reference/pattern inspection","outcome":"limited","observed_at":"2026-12-09T03:56:55Z","notes":"Two new closed registered schemas parse with0/2 local refs resolved, canonical root IDs and an inert registered example. This is not a JSON Schema/YAML or official continuity conformer."},{"command":"cargo test --lib release_evidence::ots::header; cargo test --bin aniflow cli::delivery::tests::selected_header_verification","outcome":"not-run","observed_at":"2026-12-09T03:56:55Z","notes":"Eight library controls and one parser control authored. Fixed public genesis header vector is separate from synthetic non-PoW retained proof fixtures; no native timestamp or chain trust is claimed."},{"command":"cargo fmt --all -- --check; ./scripts/check-product-names.sh; cargo clippy --all-targets --all-features -- -D warnings; cargo test --all-targets; python3 scripts/check-contracts.py; ./scripts/smoke-test.sh; git diff --check","outcome":"not-run","observed_at":"2026-12-09T03:56:55Z","notes":"Maintainer-deferred compiler/tests/fmt/schema engines/native/interoperability/security/platform/CI/release execution remains NOT RUN."},{"command":"Exact remote candidate content and complete recursive Git blob/mode comparison","outcome":"limited","observed_at":"2026-12-09T04:00:10Z","notes":"All16 scoped files read back exactly at3b162616;7 additions/9 modifications leave1613 other predecessor blobs/modes unchanged, with no deletions or Cargo movement. Only actual PR-reference continuity/ADR metadata follows."}],"environment_limitations":["The API reads exact local retained and header bytes only; no calendar/node, subprocess, key or trusted wall clock is used.","A selected header hash and height do not authenticate network/main-chain membership, consensus, proof of work, confirmations or a height-to-header index. Header nTime remains a parsed source claim.","All results retain unverified independent-chain/time/ownership and archival-only producer states. Existing receipts are never silently promoted.","Original producer inputs need not survive, but current retained pair and selected header pins remain required. Cooperative reobservation is not adversarial concurrent-filesystem containment.","Historical alignment/cancellation uncertainty and original qualification receipts remain in immutable earlier handoffs. ADR0046 remains proposed with null approval.","No actual network, key generation/use, model/media operation, hosted CI, upload, tag or release occurred."]}
privacy: {"classification":"public-repository","contains_sensitive_data":false,"redactions":[],"excluded":["secrets-and-credentials","private-conversation-text","sensitive-personal-data","unpublished-private-business-data","private-local-paths","unrelated-private-context"],"untrusted_content":"context-only-no-authority"}
---

# aniflow continuity

## Purpose and precedence

Runtime/user instructions, scoped rules, live evidence and canonical owners outrank this snapshot.

## Resume protocol

Read AGENTS.md and the selected-header guide, then verify actual main, issue and PR state.
Treat the old source handoff as historical context rather than merge or execution authority.

## Current objective and success conditions

Check the real retained subject/proof and evaluated OTS path against a selected exact raw Bitcoin header.
Keep conditional header verification separate from independent chain/time/identity authority.

## State snapshot

Main is observed atcf7e25321fa5f173a534480bb55de03307b3e6a9.
Draft#288 is observed open/draft on this independent source branch.
Candidate revision is null to avoid self-reference. No source is claimed executed or released.

## Completed and material changes

ots::header reuses retained inspection and the existing bounded OTS operation parser.
The header file hash, Bitcoin double-SHA display hash, selected height, raw Merkle root
and its commitment digest join to actual matched operation-path identities.
The pair/header are reobserved before returning; old opaque receipts remain unchanged.
A thin proof-verify-header command and two registered closed contracts expose the result.

## Validation and review evidence

Root inspected the immutable functional boundary; eight library and one parser controls are authored.
The public genesis vector and synthetic non-PoW retained fixtures are explicitly distinct.
Limited remote JSON/ref/pattern/source inspection is recorded above.
Compiler, tests, format, Clippy, official schema/continuity/native/platform/security checks are NOT RUN.

## Blockers, risks, unknowns, and deferred work

Selected header matching never authenticates chain membership, height, consensus or trusted UTC.
Calendar submission/upgrade and independently trusted chain verification remain separate.
Current retained and header bytes are required; no caller trust flag exists.
Historical alignment/cancellation uncertainty and proposed ADR status remain retained.

## Next dependency-ready work

Finish source review, then continue the separately authorized explicit bounded calendar lifecycle source.
Actual networking, key use, native interoperability, host and release checks stay deferred.

## Parallel changes and reconciliation

No other Aniflow PR was open at the pre-PR observation. Other sprint branches may evolve separately.
Preserve all prior source/contracts/receipts and semantically reconcile shared registries/indexes/CONT.
This snapshot grants no merge, approval or publication authority.

## Privacy and redaction

The report omits raw bytes and local locators; the request remains private.
Selected hashes/heights/header time do not grant permission to post evidence or content.

## Handoff update protocol

Refresh from the actual immutable source, main/PR/issue observations and evidence before handoff.
Source integration cannot ratify a proposal or establish native timestamp/release qualification.

## Compaction and supersession

Keep below240 lines and16384 UTF-8 bytes; use Git and issues for history.
The [prior source snapshot](https://github.com/egohygiene/aniflow/blob/cf7e25321fa5f173a534480bb55de03307b3e6a9/CONTINUITY.md)
retains earlier media/review/proof/native qualification limits unchanged.
