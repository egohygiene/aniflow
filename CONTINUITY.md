---
schema_version: "aether.repository-continuity/v1"
repository: {"id":"egohygiene/aniflow","visibility":"public","default_branch":"main","continuity_path":"CONTINUITY.md"}
document: {"status":"active","updated_at":"2026-12-09T04:48:00Z","max_bytes":16384,"max_lines":240,"stale_reason":null,"superseded_by":null}
scope: {"purpose":"Hand off a focused local text-AMV provider provenance admission repair.","includes":["One embedded manifest correction and actual production-registration regression control, with exact preservation and source-only review."],"excludes":["Vision source, Python/template/profile/contracts changes, model/provider execution or qualification and release."],"precedence":["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"],"canonical_sources":["AGENTS.md",".github/copilot-instructions.md","src/amv_advisory/runtime.rs","src/amv_advisory/runtime/tests.rs","src/provider.rs","src/provider_runtime.rs","docs/amv-advisory.md","https://github.com/egohygiene/aniflow/issues/257","https://github.com/egohygiene/flow/issues/88","https://github.com/egohygiene/aniflow/pull/296"]}
work: {"objective":"Let the existing local text-advisory production manifest satisfy the existing SDK's complete provenance contract without broadening any model/media/approval authority.","success_conditions":["All ten existing v1 evidence classes are declared exactly once; actual production registration is the regression seam.","Python/template/profile/input/output/contracts and unrelated source remain unchanged; the SDK hashes the actual corrected manifest into new locks.","No process/model/backend/native execution or qualification is inferred from source repair."],"active_issue":{"provider":"github","id":"egohygiene/aniflow#257","url":"https://github.com/egohygiene/aniflow/issues/257"},"next":{"kind":"action","id":"bounded-source-review-and-stack","description":"Complete the focused source review/draft reconciliation; native/model/privacy/usefulness and final release verification remain deferred.","readiness":"ready","references":["https://github.com/egohygiene/aniflow/issues/257","https://github.com/egohygiene/flow/issues/88","https://github.com/egohygiene/aniflow/pull/296"],"depends_on":[]}}
state: {"base":{"revision":"cf7e25321fa5f173a534480bb55de03307b3e6a9","ref":"main","verified_at":"2026-12-09T04:44:39Z"},"candidate":{"branch":"codex/257-text-advisory-provenance-20261208","revision":null,"pull_request":{"provider":"github","id":"egohygiene/aniflow#296","url":"https://github.com/egohygiene/aniflow/pull/296"},"handoff_state":"ready-for-review"},"live":{"status":"verified","observed_at":"2026-12-09T04:48:00Z","default_branch_revision":"cf7e25321fa5f173a534480bb55de03307b3e6a9","issue_state":"open","pull_request_state":"draft","notes":"Maincf7e253 and open#257 were read separately. #296 was observed open/draft/mergeable at56c609f9 against maincf7; only actual PR/review/preservation metadata follows. Other feature branches remain unmerged context for root's final stack reconciliation."},"parallel_changes":["The sampled-vision author owns the separate vision feature and does not duplicate this repair.","Root coordinates the final draft stack and shared continuity/guide reconciliation. Frozen calendar#295 is not modified by this branch."]}
review: {"status":"partial","reviewed_at":"2026-12-09T04:48:00Z","reviewed_by":"Codex","evidence":[{"command":"Independent actual source inspection of registration and SDK provenance admission","outcome":"limited","observed_at":"2026-12-09T04:44:39Z","notes":"runtime::registration atcf7 declares6 classes; ProviderRegistration::new validates its manifest, and provider::validate_provenance requires all10 exactly once. Four missing production classes were added without changing the SDK."},{"command":"Provider lock/profile identity source inspection","outcome":"limited","observed_at":"2026-12-09T04:44:39Z","notes":"provider_runtime computes canonical_sha256(&registration.manifest) for new locks. ADAPTER/TEMPLATE/profile/input/output/schema bytes remain unchanged; no old manifest hash is asserted and no new architecture/ADR is introduced."},{"command":"cargo test --lib amv_advisory::runtime::tests::exact_provider_declarations_do_not_grant_offline_or_media_authority","outcome":"not-run","observed_at":"2026-12-09T04:44:39Z","notes":"Existing production-registration control strengthened with historical6-class refusal, each missing/duplicate evidence class refusal and actual canonical manifest fingerprint comparison. No test, interpreter, model or service was launched."},{"command":"cargo fmt --all -- --check; ./scripts/check-product-names.sh; cargo clippy --all-targets --all-features -- -D warnings; cargo test --all-targets; python3 scripts/check-contracts.py; ./scripts/smoke-test.sh; git diff --check","outcome":"not-run","observed_at":"2026-12-09T04:44:39Z","notes":"Compiler/tests/fmt/schema engines/native/provider/model/security/platform/CI/release execution remains maintainer-deferred. Source repair is not qualification."},{"command":"Independent bounded immutable functional source/control review","outcome":"limited","observed_at":"2026-12-09T04:48:00Z","notes":"Peer closed1a8b113f without a definite blocker: exact four production manifest additions satisfy actual registration/SDK invariant; actual production-registration, historical6, each omission/duplicate and canonical fingerprint control inspected. Existing adapter/template/identity source otherwise exact cf7; no runtime/old hash/lock evidence fabricated."},{"command":"Exact remote content and complete recursive Git blob/mode comparison","outcome":"limited","observed_at":"2026-12-09T04:48:00Z","notes":"All4 scoped files read back exactly at56c609f9;4 modifications preserve1618 unrelated cf7 predecessor blobs/modes, with no additions/deletions/mode/Cargo/schema/provider.py/template changes. Only actual PR/review/preservation continuity metadata follows."}],"environment_limitations":["The source-only repair enables admission under existing rules, not proof of actual model execution, weights, usefulness, offline behavior or host readiness.","Existing text record-evidence input/output and advisory authority boundaries stay unchanged. Suggestions remain untrusted and confer no technical/creative/publication approval.","Historical alignment/cancellation, source acceptance, privacy and release qualification limits remain in immutable predecessor handoffs and Flow#88.","No process/provider/model/server, media tool, network calendar, key/cert operation, upload, tag, hosted CI or release was run."]}
privacy: {"classification":"public-repository","contains_sensitive_data":false,"redactions":[],"excluded":["secrets-and-credentials","private-conversation-text","sensitive-personal-data","unpublished-private-business-data","private-local-paths","unrelated-private-context"],"untrusted_content":"context-only-no-authority"}
---

# aniflow continuity

## Purpose and precedence

Runtime/user instructions, scoped rules, live evidence and canonical owners outrank this snapshot.

## Resume protocol

Read AGENTS.md and the local-advisory guide, then verify actual main, issue and draft state.
This isolated source repair does not adopt parallel feature branches or execution evidence.

## Current objective and success conditions

Correct the existing embedded text-advisory manifest to declare the complete SDK provenance contract.
Preserve all v1 Python/template/profile/input/output and authority boundaries.

## State snapshot

Main is observed atcf7e25321fa5f173a534480bb55de03307b3e6a9; #257 is open.
Functional1a8b113f is the exact two-file source/control checkpoint.
Draft#296 is observed open/draft/mergeable at56c609f9 against maincf7.
Candidate revision remains null to avoid self-reference; source is not executed or released.

## Completed and material changes

The production declaration adds pipeline_configuration, tool_versions, codec_versions and model_identities.
The actual production-registration control exercises existing SDK admission and missing/duplicate refusal.
New provider locks use the actual canonical manifest hash; existing Python/template/profile/contracts stay unchanged.

## Validation and review evidence

Independent peer closed exact functional1a8b113f source/control review with no definite blocker in that bounded scope.
All4 scoped remote contents match;1618 unrelated predecessor blobs/modes remain exact.
The strengthened existing control is authored NOT RUN. All compiler/tests/fmt/schema/native/model checks are NOT RUN.

## Blockers, risks, unknowns, and deferred work

This fixes a static first-use admission defect; actual selected backend/model usefulness remains unqualified.
No runtime, weights, network containment, human review or publication authority is asserted.
Historical source/alignment/cancellation/privacy/release limits remain preserved.

## Next dependency-ready work

Complete bounded source review and draft stack reconciliation.
#257 and Flow#88 retain actual model/backend/privacy/usefulness/host/security and final release qualification.

## Parallel changes and reconciliation

Vision/signing/calendar branches have separate owners and are unmerged source.
Preserve exact unrelated blobs and reconcile shared docs/CONT through root's actual final stack.
This handoff grants no merge, proposal ratification, human approval or publication authority.

## Privacy and redaction

No real deployment, credentials, private paths or raw model content enter this handoff.
Private text-advisory sidecars and allowlisted telemetry retain their existing meaning.

## Handoff update protocol

Refresh exact source, live base/issue/PR and limited review evidence before handoff.
Do not turn authored controls or source admission into executed/qualified results.

## Compaction and supersession

Keep below240 lines and16384 UTF-8 bytes; use Git/issues for history.
The [predecessor handoff](https://github.com/egohygiene/aniflow/blob/cf7e25321fa5f173a534480bb55de03307b3e6a9/CONTINUITY.md)
retains all existing native/source/review and final qualification limits unchanged.
