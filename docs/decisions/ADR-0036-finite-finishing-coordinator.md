---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0036"
title: "Finite finishing coordination over accepted native children"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/251"
pull_request: "https://github.com/egohygiene/aniflow/pull/282"
related: ["ADR-0026","ADR-0034","ADR-0035"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0036 — Finite native finishing coordination

## Context

The read-only finite variant planner has no native execution authority.
Existing creator-text and strict-size sharing owners each accept independent
derivatives from the same clean master. Publishing needs coordinated recovery
and explicit output mappings without another process/media engine.

## Decision

Add one bounded domain coordinator for explicitly selected text and share
roles. Reobserve the accepted original/master, typed settings and current
native plans; freeze immutable per-binding child paths before launch.
Use the existing runtime, validators, checkpoint reuse and writer discipline.
Retain the clean master without calling it another generated clean encode.

Plan snapshots and phase records describe coordination only. Current native
owner acceptance plus exact mapped-copy receipt/bytes establish technical
readiness. An opaque non-deserializable accepted handle exposes a fresh
downstream selection with a recheck method.

## Alternatives considered and rejected

A general DAG or second scheduler duplicates existing owners. Applying share
to a branded H.264 sibling adds an avoidable lossy generation. Trusting a saved
accepted flag or a file's presence bypasses current owner evidence.
Replacing an occupied output discards reviewed historical bytes.

## Consequences and tradeoffs

Initial support is deliberately finite: watermarked, clean share and marked
share. Other combinations refuse. Exact-compatible native requests can share
a child; independent mappings remain separately observed copies.
Explicit revisions retain old children/output bytes and require fresh
occupied mappings for changed finishes. A changed original/master requires a
new root. Ordinary interrupts resume through existing native owners; hard-crash
locks/partial initialization may require deliberate reconciliation.

Mapped no-replace publication uses a private retained copy on the output
filesystem. Cooperative reserve checks and finite plan/member limits are not
reservations, kernel quotas or lifetime cleanup guarantees.

## Implementation and evidence links

See [guide](../finishing-coordinator.md) and
[qualification record](../validation/aniflow-251-finite-coordinator.md).
The three new local wire contracts are registered in the repository checker.
They are not registered organization contracts, so affected_contracts is empty.
Compiler, tests, schema engines and native qualification are NOT RUN.
The inherited [Hygiene policy](https://github.com/egohygiene/hygiene/blob/a05b14f8b9e2772124f879f818e09a911e996ad8/docs/decisions/POLICY.md)
remains the lifecycle authority; source or merge does not accept this proposal.

## Replacement or exit strategy

Keep v1 requests and native checkpoint identities stable. Extend caption
composition through an explicit compatible/versioned boundary. Broader owner
support must preserve exact accepted source lineage, bounded effects and
independent final review. Old private state remains available for reconciliation.

## Follow-up work

Issue #251 retains broader combinations and native acceptance. Caption #253,
bundle #255 and final Flow #88 work remain separate. Actual selected final
appearance/audio review, platform/release qualification and human ADR
disposition remain required where applicable.
