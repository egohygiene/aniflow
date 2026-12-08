---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0032"
title: "Owner-validated remaining storage estimates without execution authority"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/250"
pull_request: "https://github.com/egohygiene/aniflow/pull/278"
related: ["ADR-0027","ADR-0030","ADR-0031"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0032 — Owner-validated remaining storage

## Context

The declared planner's existing frame claims are arithmetic scenarios, and a
manifest Complete count is not accepted-output authority. An operator needs to
see additional demand after accepted work without invoking resume, a provider,
a validator, an acquisition or a writer.

## Decision

Add a read-only runtime query using the existing checkpoint candidate assessor,
with controlled artifact/evidence reads and current ordered input, exact plan,
provider lock, execution bounds, dependency, output hash, retained validation and
layered acceptance checks. Only currently referenced, non-excluded accepted
checkpoints can be candidates. Invalid units and their downstream frontier earn
no credit. Source or current source/model/provider/settings drift refuses the
observation; cancellation or read-limit exhaustion never yields partial credit.

An opaque non-deserializable single-use Upscayl credit captures freshly checked
same-run frame/chunk outputs. Its remaining_estimate method requires matching
source clock, geometry, native/requested scales and partition, and zero caller
reuse claims. Each accepted unit earns at most min(actual PNG bytes, one
accepted-copy allowance). Candidate/failure copies, metadata, scratch, extracted
inputs, collector copies, master and delivery budgets retain their fresh demand.

The old fresh request/report and legacy runtime None-control behavior remain.
A separate explicit request/CLI reports actual accepted logical bytes separately
from additional demand. Declared free bytes already exclude existing allocation:
accepted bytes must not be subtracted again in the free-space comparison.

## Alternatives considered and rejected

Inventory counts or caller hashes do not establish reuse. Running resume to
estimate would create state or execute work. A new acceptance database or parser
would duplicate the existing runtime. Applying credit to extracted/master/
delivery data would exceed the verified PNG-unit boundary.

## Consequences and tradeoffs

Observations are volatile and read-only; they are not snapshots, authenticated
attestations, reuse authorization, processing admission or native qualification.
Actual resume independently revalidates. Current preparation hashes explicit
source, PNGs, pinned executable/model/runtime bytes using existing configured
caps, before and after the query. Checkpoint byte/file/entry counters exclude
those legacy resolver rereads. Cooperative elapsed/cancellation checks surround
preparation and occur during controlled query reads; blocked kernel I/O cannot
be preempted. No version subprocess is launched and a pin is not GPU readiness.

## Implementation and evidence links

See [operator guide](../upscayl-remaining-storage.md) and
[validation scope](../validation/aniflow-250-remaining-credit.md).
This repository-local wire does not register an organization contract.
This proposal follows the canonical Hygiene policy described in ADR-0030;
status remains proposed and approval null. A source merge does not ratify it.

## Replacement or exit strategy

Retain the fresh estimator and versioned report. Stronger observations or
integration into admission require an explicit migration and separate review.

## Follow-up work

Issue #250 retains live reserve enforcement, Mac/GPU/operator/full-video
qualification and any future additional artifact-class credit. #212 and Flow
#88 retain integration and release acceptance. No native or release check is
closed by these authored controls.
