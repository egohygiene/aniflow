---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0026"
title: "Plan finite explicit finishing variants from one accepted clean master"
status: "proposed"
date: "2026-12-06"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/251"
pull_request: "https://github.com/egohygiene/aniflow/pull/268"
related: ["ADR-0012","ADR-0014","ADR-0017"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence:
  - type: "pull_request"
    url: "https://github.com/egohygiene/aniflow/pull/268"
    description: "Original December 6 plan-only source proposal; not complete issue acceptance."
  - type: "commit"
    url: "https://github.com/egohygiene/aniflow/commit/f181b84271cfcb39dbd521dc14c1714fbe5e0b49"
    description: "Exact original finishing checkpoint retained in the integration ancestry."
exceptions: []
approval: null
---

# ADR-0026 — Finite finishing variants

## Context

Issue #251 needs explicit clean, branded, captioned and share output selections
that reuse an accepted master. Existing native owners provide accepted assembly,
captions, metadata and selected destination work. Typed branding and two-pass
share-budget execution remain #252/#254 work. A general graph scheduler or
second acceptance database would duplicate those owners.

This proposal was originally authored on December 6 in PR #268 as an unmerged
ADR-0025. Current main already owns ADR-0025 for managed selected toolchains.
Integration allocates unused ADR-0026, preserving that existing record and this
proposal's original date, rationale and proposed disposition. It does not
supersede, accept or migrate any historical decision.

## Decision

Put a closed, bounded read-only planning module beneath the existing finishing
recipe. Require current original-source and clean archival-master identities;
keep derivative mappings outside that accepted workspace. Emit only explicitly
listed roles, with stable IDs, required/optional flags, safe distinct paths,
existing delivery/caption/audio intent and selected manual destinations.

Keep the whole-project inventory digest, per-variant media binding and
output/review mapping separate. Compatible encode groups omit output identity
and final metadata remux, allowing future native owners to avoid repeated
lossy encodes. Every share pass binds the same selected filter-chain identity.
A source/master/checkpoint change invalidates descendants; optional finishing
changes affect only variants that select those settings.

The fixed ordered preview reports omitted steps, owner prerequisites and review
points. Opaque future-owner configuration digests remain explicitly unadmitted.
No output, acceptance, measured resource admission, human decision or compatible
checkpoint reuse follows from a plan. Existing native owners retain process,
cancellation/resume, validation and final-byte authority. flow retains cross-tool
selection and orchestration; no sibling dependency is introduced.

## Alternatives considered and rejected

An arbitrary DAG scheduler or second acceptance database would duplicate
existing owners and introduce unsupported coordination. Automatic Cartesian
expansion would create outputs the caller did not select. Treating a plan as
accepted reuse or an executable watermark/share implementation would fabricate
native evidence. None is part of this proposal.

## Consequences and tradeoffs

The first version exposes plan-only library/CLI delivery. Native per-variant
composition, required-failure aggregation, persistent state, selective accepted
reuse and existing-exported-video admission remain explicit follow-ups.
Peak scratch/candidate/retry space stays unknown until native owners provide
their resource plans. Existing native/consumer qualification and the known
alignment cancellation failure remain open.

The local wire contracts are `aniflow.finishing-variants-request/v1` and
`aniflow.finishing-variants-plan/v1`; no organization contract identifier is
invented for them. The empty `affected_contracts` list records no registered
organization contract change.

## Implementation and evidence links

[PR #268](https://github.com/egohygiene/aniflow/pull/268) supplies the source
checkpoint and authored controls. [Usage](../finishing-variants.md) states
pending execution scope. Source inclusion is not compiler, schema-engine,
native, consumer, human-review or publication qualification.

This new record follows the front matter and anatomy in
[Hygiene policy v1.2.0](https://github.com/egohygiene/hygiene/blob/a05b14f8b9e2772124f879f818e09a911e996ad8/docs/decisions/POLICY.md).
It does not adopt a repository-wide policy reference or migrate the existing
legacy decision collection. All lifecycle authority remains with a human;
`status: proposed` and `approval: null` are retained.

## Replacement or exit strategy

Retain the plan-only boundary until the native owners supply corresponding
execution and evidence. A separately reviewed replacement must preserve
current wire compatibility or provide a versioned migration. Retire this
proposal only through a human disposition with durable evidence.

## Follow-up work

Review before execution APIs, new roles, alternate audio policies,
credentials/marks, mutable plans, arbitrary dependencies, shared physical
encodes or automatic approval are introduced. #251 retains full runtime
coordination and final-file acceptance; #252/#254 retain their typed native
finishes. flow #88 remains the final suite qualification owner.
