---
schema_version: "aether.repository-continuity/v1"
repository: {"id":"egohygiene/aniflow","visibility":"public","default_branch":"main","continuity_path":"CONTINUITY.md"}
document: {"status":"active","updated_at":"2026-12-10T20:48:07Z","max_bytes":16384,"max_lines":240,"stale_reason":null,"superseded_by":null}
scope: {"purpose":"Hand off Flow171 P1–P4 implementation drafts after the prior usability stack was merged.","includes":["Aniflow315–318 and Flow172 merged in order; earlier source stacks remain merged.","Aniflow319 →320 →321 →322 are source drafts: complete source declaration checks, pinned FFmpeg recipe, explicit GPU/tile probe, native resource-policy review.","CPU candidate is evaluated but unintegrated; full native acceptance, storage/recovery measurements and release gates remain open."],"excludes":["All builds/tests/fmt/lint/schema/native/media/model/host/CI execution, downloads, installs and release/tag/tap publication."],"precedence":["user-and-runtime-instructions","scoped-repository-instructions","live-repository-and-work-tracker-state","canonical-repository-sources","continuity-checkpoint"],"canonical_sources":["AGENTS.md",".github/copilot-instructions.md","docs/architecture/foundation/ARCHITECTURE.md","docs/architecture/governance/DECISIONS.md","https://github.com/egohygiene/flow/issues/171","https://github.com/egohygiene/aniflow/issues/302","docs/managed-source-compatibility.md","packaging/homebrew/FFMPEG-SOURCE-SETUP.md","docs/managed-spatial-readiness.md","docs/managed-native-resource-review.md","docs/work/171/CPU-ALTERNATIVE-20261210.md"]}
work: {"objective":"Deliver reviewable P1–P4 source checkpoints without promoting source to executable qualification.","success_conditions":["Previous five drafts merged in dependency order.","Four Aniflow draft checkpoints plus Flow authoring/readiness handoff saved.","All unintegrated/runtime/release obligations remain explicit in Flow171."],"active_issue":{"provider":"github","id":"egohygiene/flow#171","url":"https://github.com/egohygiene/flow/issues/171"},"next":{"kind":"issue","id":"egohygiene/flow#171","description":"Review319 →320 →321 →322, then Flow's P1–P4 handoff. Continue retained independent implementation; preserve end-of-suite operator/native/audit/release gates.","readiness":"ready","references":["https://github.com/egohygiene/aniflow/pull/319","https://github.com/egohygiene/aniflow/pull/320","https://github.com/egohygiene/aniflow/pull/321","https://github.com/egohygiene/aniflow/pull/322","https://github.com/egohygiene/flow/issues/88","https://github.com/egohygiene/aniflow/issues/302"],"depends_on":[]}}
state: {"base":{"revision":"40a63d1f38d2f19afb98d18b1fb09ba35d9530a3","ref":"main","verified_at":"2026-12-10T20:48:07Z"},"candidate":{"branch":"codex/171-p4-native-resource-admission-review-20261210","revision":null,"pull_request":{"provider":"github","id":"egohygiene/aniflow#322","url":"https://github.com/egohygiene/aniflow/pull/322"},"handoff_state":"draft"},"live":{"status":"verified","observed_at":"2026-12-10T20:48:07Z","default_branch_revision":"40a63d1f38d2f19afb98d18b1fb09ba35d9530a3","issue_state":"open","pull_request_state":"draft","notes":"GitHub refs/source observed; candidate SHA is null to avoid self-reference. Refresh exact draft heads before merge."},"parallel_changes":[]}
review: {"status":"partial","reviewed_at":"2026-12-10T20:48:07Z","reviewed_by":"Codex","evidence":[{"command":"Connected GitHub upstream/source/PR/ref/tree observations","outcome":"limited","observed_at":"2026-12-10T20:48:07Z","notes":"Read-only source inspection and authored-file storage readback, not compiler/runtime qualification."},{"command":"Build/tests/fmt/lint/schema/native/media/model/GPU/host/CI/install/release","outcome":"not-run","observed_at":"2026-12-10T20:48:07Z","notes":"Explicit end-of-suite execution deferral persists."}],"environment_limitations":["Selected Cloud executor failed; source work used connected GitHub Git APIs.","All authored Rust/Ruby/formula/control sources are uncompiled and unexecuted.","FFmpeg source build and exact runtime, actual GPU/Mac/full-video/recovery/size measurements and CPU integration remain pending."]}
privacy: {"classification":"public-repository","contains_sensitive_data":false,"redactions":[],"excluded":["secrets-and-credentials","private-conversation-text","sensitive-personal-data","private-local-paths","unrelated-private-context"],"untrusted_content":"context-only-no-authority"}
---

## Purpose and precedence

Source continuity only. User/runtime and scoped instructions govern; refresh live state.

## Resume protocol

Read AGENTS, canonical architecture/decisions, Flow171, Aniflow302 and draft heads.
Follow the Flow P1–P4 ledger; earlier dated snapshots remain historical.

## Current objective and success conditions

The prior five drafts are merged. Four new Aniflow checkpoints remain drafts,
with a separate Flow configuration/export/readiness handoff for review.

## State snapshot

Aniflow main: 40a63d1f38d2f19afb98d18b1fb09ba35d9530a3.
Flow main: 48f9a2d1941937382b3620c96f0bfb1f13f2993d.
Stack:319 →320 →321 →322. Candidate SHA is intentionally not self-embedded.

## Completed and material changes

P1 reuses native color/timing/coded-geometry/AAC declaration/packet validators
in a bounded explicit read-only source observer; decoded PCM acceptance remains native.
P2 writes an inert exact FFmpeg8.0.1/x264 source recipe and plan, never installs it.
P3 exposes GPU/tile settings and an opt-in synthetic PNG inference implementation
through existing native owners; no probe was executed. A real PyTorch CPU
candidate is evaluated in the source packet, but no CPU backend is integrated.
P4 factors actual native working formulas into an explicit resource review,
separates source/output pixel policies and observes validator temporary storage.
Defaults and native admission remain finite; no settings or outputs are silently adopted.

## Validation and review evidence

Source/Git readback is limited evidence. All builds/tests/fmt/lint/schema engines,
native/media/model/GPU/Mac/CI, installs and releases remain NOT RUN.
Authored synthetic controls are not passing controls.

## Blockers, risks, unknowns, and deferred work

CPU integration, explicit source conversion if retained, actual pinned FFmpeg
build/runtime behavior, full-video output/cache/retry/storage/recovery and native
host/quality matrices remain open. A tiny probe cannot qualify the full workload.
Actual Homebrew/cohort/tag/release publication remains gated by Aniflow302 and
Flow71/72/88. Optional quality/provenance and all retained Flow171 A/B scope remain.

## Next dependency-ready work

Review the ordered drafts and Flow handoff, reconcile source limitations, then
continue independent Flow171 work. Preserve the agreed final fresh-clone
operator/tests/repo audit and audit-derived polish roadmap before releases.

## Parallel changes and reconciliation

No agents were spawned. No sibling Rust dependency was added. Existing owners
retain source/native/process/storage admission. Proposed ADR0058 is not ratified.

## Privacy and redaction

No private media, keys, account data or private local paths are included.
Generated tool/source/probe/preparation records remain private and ignored.

## Handoff update protocol

Retain twelve headings and stay below16384 bytes/240 lines. Record actual refs;
candidate SHA is null for self-reference. Do not close unintegrated/runtime gates.

## Compaction and supersession

Resume from live issues and draft heads. Historical snapshots retain their
original scope; source merges never become native or release qualification.
