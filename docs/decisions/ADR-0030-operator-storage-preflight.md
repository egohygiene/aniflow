---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0030"
title: "Compose source and filesystem observations without processing authority"
status: "proposed"
date: "2026-12-07"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/249"
pull_request: "https://github.com/egohygiene/aniflow/pull/276"
related: ["ADR-0027","ADR-0028","ADR-0029"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0030 — Operator source/storage preflight

## Context

Issue #249 needs a useful estimate before frame extraction or model acquisition.
The declared planner, volatile source observer and physical filesystem observer
already own distinct responsibilities. An operator entry must compose them
without changing the old no-tool plan or implying processing acceptance.

## Decision

Add one explicit bounded JSON request and thin console adapter over a public
library composition. Source observation runs first, physical placement observation
second, and the declared planner receives observed geometry as logical role
declarations with unknown free bytes. Only the opaque filesystem owner compares
fresh role demand against actual grouped samples and the maximum reserve.

A new outer report separates observations from declarations. It projects bounded
source metadata/cost/limits, identifies the complete volatile owner-report digest,
and retains nested declared basis and false authority flags. Missing probe
availability may yield an explicit unavailable observation; malformed declarations,
drift, source refusal and cancellation remain errors. No acquisition, snapshots,
PNGs, run state, log or output directories are requested.

## Alternatives considered and rejected

Changing the legacy plan would add effects to an existing no-tool path. Reusing
the declared report identifier for actual observations would erase its evidence
boundary. A new media engine or physical-capacity calculator would duplicate
owners. Treating caller claims as validated resume credit would grant authority
without accepted checkpoints.

## Consequences and tradeoffs

The command provides fresh observations and conditional per-filesystem allowances,
without a global all-fits result. Logical bytes, future PNG/encoder/component
allowances and native memory remain assumptions. Device IDs do not establish
independent backing pools. Cooperative deadlines do not hard-preempt kernel I/O.
Existing extraction, recovery and assembly owners retain all hard admission,
snapshot, temporal/media/native acceptance and resume responsibilities.

## Implementation and evidence links

See [operator scope](../operator-storage-preflight.md) and
[validation limits](../validation/aniflow-249-operator-preflight.md).
The repository-local request/report identifiers do not register new organization
contracts; affected_contracts is empty. This record follows Hygiene policy v1.2.0
at a05b14f8b9e2772124f879f818e09a911e996ad8. It remains proposed with null
approval; source merge does not ratify this decision or qualify releases.

## Replacement or exit strategy

Preserve the versioned report or supply an explicit migration when integrating
validated resume credit or stronger observations. Retain this proposal and
historical evidence if it is later rejected, deprecated or superseded.

## Follow-up work

Issues #249/#250/#212 retain native/operator validation, checkpoint credit,
reserve enforcement and full-video acceptance. Review before estimates become
admission, automatic acquisition/calibration, cleanup or publication authority.
Flow #88 remains the final qualification pass.
