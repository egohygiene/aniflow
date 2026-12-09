---
schema_version: "aether.repository-continuity/v1"
repository: {"id":"egohygiene/aniflow","visibility":"public","default_branch":"main","continuity_path":"CONTINUITY.md"}
document: {"status":"active","updated_at":"2026-12-09T05:00:47Z","max_bytes":16384,"max_lines":240,"stale_reason":null,"superseded_by":null}
scope: {"purpose":"Hand off optional public-only exact-byte creator signature verification without private signing or invented trust.","includes":["Canonical pathless public statements, independent fixed OpenSSL verifier, native v3 checkpoint ownership, strict resource/root/wire gates and source-only evidence."],"excludes":["Credential generation/import/use/private signing/keychain, C2PA, trusted identity/chain/signing-time claims, native qualification, CI/releases and historical receipt rewriting."],"precedence":["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"],"canonical_sources":["AGENTS.md",".github/copilot-instructions.md","src/release_evidence/creator_signature/mod.rs","src/release_evidence/creator_signature/binding.rs","src/release_evidence/creator_signature/crypto.rs","src/release_evidence/creator_signature/native.rs","src/release_evidence/creator_signature/runtime.rs","src/audio_inspection/process.rs","src/pipeline_v3.rs","docs/creator-signature-verification.md","docs/validation/aniflow-258-creator-signature.md","docs/decisions/ADR-0049-creator-signature-verification.md","https://github.com/egohygiene/aniflow/issues/258","https://github.com/egohygiene/aniflow/pull/298","https://github.com/egohygiene/flow/issues/88"]}
work: {"objective":"Prepare only explicitly public exact subject statements and independently reverify actual detached signatures/current subject bytes through existing owners.","success_conditions":["Exact external statement/certificate/SPKI/signature/tool pins and closed canonical public statement; no name-based key lookup or private locators in public verification facts.","Fixed RSA3072-PSS SHA256/MGF1-SHA256/salt32 program reexecutes over actual bytes; certificate time/operator local revocation/self-declared identity remain separate from trusted identity or signing time.","Original source/tool/work trees guarded before mutation, known declared subject limits admitted before hashing, one cooperative public budget and stable native invocation identities; receipt/file presence alone never verifies."],"active_issue":{"provider":"github","id":"egohygiene/aniflow#258","url":"https://github.com/egohygiene/aniflow/issues/258"},"next":{"kind":"issue","id":"egohygiene/aniflow#258","description":"Root reconciles and reviews draft #298; separately scope remaining private credential/signing/lifecycle/trust work without closing #258 from this public-only checkpoint.","readiness":"ready","references":["https://github.com/egohygiene/aniflow/pull/298","https://github.com/egohygiene/aniflow/issues/258","https://github.com/egohygiene/flow/issues/88"],"depends_on":["public-signature-source-freeze"]}}
state: {"base":{"revision":"fc96f11fefeb15a782026421d293d1da0c8c5397","ref":"fc96f11fefeb15a782026421d293d1da0c8c5397","verified_at":"2026-12-09T05:00:47Z"},"candidate":{"branch":"codex/258-creator-signature-verification-20261208","revision":null,"pull_request":{"provider":"github","id":"egohygiene/aniflow#298","url":"https://github.com/egohygiene/aniflow/pull/298"},"handoff_state":"ready-for-review"},"live":{"status":"verified","observed_at":"2026-12-09T05:00:47Z","default_branch_revision":"cf7e25321fa5f173a534480bb55de03307b3e6a9","issue_state":"open","pull_request_state":"draft","notes":"Main/issue state directly observed. Draft #298 is open/unmerged, temporarily targets #295 with shared source conflicts awaiting root reconciliation. Source base is original frozen caption-share fc96, distinct from currently advanced draft #292 and other parallel source. No integration or qualification is inferred."},"parallel_changes":[{"provider":"github","id":"egohygiene/aniflow#288","url":"https://github.com/egohygiene/aniflow/pull/288"},{"provider":"github","id":"egohygiene/aniflow#289","url":"https://github.com/egohygiene/aniflow/pull/289"},{"provider":"github","id":"egohygiene/aniflow#290","url":"https://github.com/egohygiene/aniflow/pull/290"},{"provider":"github","id":"egohygiene/aniflow#291","url":"https://github.com/egohygiene/aniflow/pull/291"},{"provider":"github","id":"egohygiene/aniflow#292","url":"https://github.com/egohygiene/aniflow/pull/292"},{"provider":"github","id":"egohygiene/aniflow#293","url":"https://github.com/egohygiene/aniflow/pull/293"},{"provider":"github","id":"egohygiene/aniflow#294","url":"https://github.com/egohygiene/aniflow/pull/294"},{"provider":"github","id":"egohygiene/aniflow#295","url":"https://github.com/egohygiene/aniflow/pull/295"},{"provider":"github","id":"egohygiene/aniflow#296","url":"https://github.com/egohygiene/aniflow/pull/296"},{"provider":"github","id":"egohygiene/aniflow#297","url":"https://github.com/egohygiene/aniflow/pull/297"}]}
review: {"status":"partial","reviewed_at":"2026-12-09T05:00:47Z","reviewed_by":"Codex","evidence":[{"command":"Independent bounded source review at 3f77839/d349ebe/f1fdbc05 and final admission repair10fa516","outcome":"limited","observed_at":"2026-12-09T05:00:47Z","notes":"Actual verifier/native/promotion/status/strict-wire/resource paths and source deltas inspected. Budget/raw forms/work admission/typed optional pins/executable stop propagation were repaired and reread; known declared count/order/size admission now precedes certificate/media hashing. No compiler or crypto evidence."},{"command":"Remote JSON/local-Pointer/registration source inspection at 3e8105","outcome":"limited","observed_at":"2026-12-09T05:00:47Z","notes":"Nine closed new contracts, three synthetic examples, 49 resolved local refs, canonical root IDs/no nested IDs or external refs; old schema blobs unchanged. Official schema/continuity engines NOT RUN."},{"command":"Twenty authored controls","outcome":"not-run","observed_at":"2026-12-09T05:00:47Z","notes":"Nineteen pure library controls plus one CLI parse control. Placeholder certificate/tool/signature bytes are not real credentials, a valid certificate, an executable crypto tool or accepted verification."},{"command":"Exact immutable authored content/SHA and predecessor tree/mode readback","outcome":"limited","observed_at":"2026-12-09T05:00:47Z","notes":"All34 premetadata paths matched10fa516cffcf8f33ba66d02ed9cb104e9227805c. Assembly proof23 additions/11 modified paths preserves1628 unrelated predecessor blobs/modes with no deletion/mode/old-schema changes; final actual-metadata-only update adds this continuity snapshot."},{"command":"cargo build/check/test/clippy/fmt; contract/schema/continuity engines; product-name and CLI checks; OpenSSL/crypto/native/media/process/recovery/host/CI/release qualification","outcome":"not-run","observed_at":"2026-12-09T05:00:47Z","notes":"All executable product checks are deferred under the implementation-first sprint. No key/certificate generation/import/use, private media, model/download, cryptographic command, upload/tag/release or CI dispatch occurred."}],"environment_limitations":["Configured executable and linked libraries remain trusted; executable SHA does not pin every runtime library/built-in provider. Fixed empty OpenSSL config/module directory is no OS sandbox.","Public verify/status share one monotonic cooperative budget across chunk-controlled capture/prepare/process/final rehash. Native semantic execution bounds stay request-constant for invocation/resume identity; inherited v3 internals retain their own cancellation/timeout scope. Blocked kernel I/O is not preempted and disk is not reserved.","Private signing/setup/keychain/passphrase, trusted identity/chain, independent revocation/OCSP/CRL, C2PA and trusted signing time remain unavailable. Current local operator denylist and certificate dates do not establish historical authorship/ownership.","All existing historical alignment/cancellation/reaping/host/release failures retain original dated evidence and uncertain causes. Source review never replaces intended-host native verification or human decisions. ADR0049 remains proposed/null approval."]}
privacy: {"classification":"public-repository","contains_sensitive_data":false,"redactions":[],"excluded":["secrets-and-credentials","private-conversation-text","sensitive-personal-data","unpublished-private-business-data","private-local-paths","unrelated-private-context"],"untrusted_content":"context-only-no-authority"}
---

## Purpose and precedence

Runtime/user instructions, scoped rules, live evidence and canonical owners outrank this snapshot.
This is a bounded source handoff, not an authorization, complete roadmap or native qualification.

## Resume protocol

Read AGENTS.md, the creator-signature guide, current #258 and actual draft #298/base state.
Resolve immutable original fc96 source, advanced parallel drafts and main separately.

## Current objective and success conditions

Prepare pathless canonical statements only from explicitly public retained subjects.
Independently execute fixed OpenSSL verification over actual statement bytes and corresponding public subject bytes.
Keep key fingerprint, local time/revocation policy and self-declared labels distinct from trusted identity/signing time.

## State snapshot

Main was directly observed at cf7e25321fa5f173a534480bb55de03307b3e6a9.
This independent candidate starts from original caption-share fc96f11fefeb15a782026421d293d1da0c8c5397.
Draft #298 is open/unmerged temporarily against #295; shared source conflicts await root reconciliation.
Candidate revision remains null to avoid self-reference; no source is claimed merged or qualified.

## Completed and material changes

Public library/thin CLI own prepare/plan/verify/run/resume/status without private credential fields.
Exact DER/SPKI/key/date/algorithm and current subject-byte checks reuse existing process/v3/evidence owners.
Completed status uses current stable output IDs/relative paths and reexecutes crypto over promoted files.
Original roots are protected before mkdir; declared size/order/count admission precedes later media hashing.
One cooperative public budget uses controlled file/tool hashes; frozen native bounds keep invocation identity stable.
Nine new closed contracts, three synthetic examples and twenty unrun controls are authored.

## Validation and review evidence

Source peer/root inspected functional and repair pins; all executable checks remain NOT RUN.
Limited JSON/local Pointer inspection resolves49 refs with canonical closed root IDs.
All34 premetadata contents/blob SHAs matched10fa516cffcf8f33ba66d02ed9cb104e9227805c.
Assembly preserved1628 unrelated predecessor blobs/modes, with no deletion/mode/old-schema change.
Final metadata-only readback does not constitute compiler, crypto, native or official schema evidence.

## Blockers, risks, unknowns, and deferred work

#258 remains open for private signing/setup/key lifecycle/trusted identity and native host qualification.
Current certificate expiry and local operator denylist do not establish signing time or independent revocation.
Configured OpenSSL executable/linked runtime remains trusted; fixed env is not an OS sandbox.
Cooperative bounds cannot preempt blocked I/O, reserve disk or override inherited runtime stop ownership.
Historical native/alignment/cancellation/reaping/release evidence retains original limits and uncertain causes.

## Next dependency-ready work

Root reconciles this isolated source/metadata with current ordered drafts and reviews #298.
Real OpenSSL/tamper/expiry/recovery/macOS qualification remains deferred under final Flow #88.
Optional clean unsigned delivery keeps its existing independent owner.

## Parallel changes and reconciliation

Known drafts288–297 are separate public source work, not merged qualification.
Root owns shared process/CLI/registry/index/continuity reconciliation and final ordered targeting.
Preserve all predecessor source/schema blobs, modes and proposed decision dispositions.

## Privacy and redaction

Preparation requests/native plans/reports/status locators stay private local evidence.
Public statements/verifications contain public subject/key/certificate/tool fingerprints, no private paths or keys.
Examples are synthetic placeholders and do not supply a genuine certificate/signature/acceptance record.

## Handoff update protocol

Refresh actual base/candidate/live observations and exact readback limits before integration.
ADR0049 stays proposed/null approval; source integration creates no trusted identity or publication authority.

## Compaction and supersession

Keep below240 lines/16,384 UTF-8 bytes.
The [immutable prior handoff](https://github.com/egohygiene/aniflow/blob/fc96f11fefeb15a782026421d293d1da0c8c5397/CONTINUITY.md)
retains the original dated caption/native/release/alignment/cancellation evidence and limits.
