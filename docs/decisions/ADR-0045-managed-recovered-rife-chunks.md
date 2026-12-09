---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0045"
title: "Selected managed dependencies for recovered RIFE chunks"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/256"
pull_request: "https://github.com/egohygiene/aniflow/pull/289"
related: ["ADR-0025"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0045 — Managed recovered RIFE chunks

## Context

Managed selected RIFE acquisition and full-duration recovered native chunks are
already separate current owners. The chunk route still requires all native pins.
Joining them must not make read-only planning install packages, change old schema
bytes or permit resume to reinterpret current defaults.

## Decision

Add a closed explicit managed recovered-chunks request and a read-only selection
plan. Planning observes current source/provider identity and dependency readiness
without resolving/installing/acquiring, and always leaves native planning pending.
Fresh selected run may acquire only selected RIFE roles under current policies,
then lower exact native pins, conservatively retain its package and delegate to
the existing chunk owner. Missing explicit input never falls back silently.

Add explicit native v2 request/operation/report/intent/status schemas so managed
runtime identity never silently widens old closed v1 input. Preserve valid v1
serialization, operation schema hashes, native child plans and all existing
pixel/clock/assembly contracts. Native outputs/root reject the complete managed
installation namespace. Resume/status consume saved native pins only, without
new configuration or catalog resolution.

## Alternatives considered and rejected

Calling the resolver from plan can mutate a cache despite read-only intent.
Placing managed fields inside old v1 payloads contradicts their closed published
schema. Selecting latest model/defaults on resume makes accepted chunk identities
ambiguous. A new interpolation scheduler/store would duplicate current owners.

## Consequences and tradeoffs

The selected managed route gains a fresh-run convenience boundary and explicit
versioned identities. A ready selection report is not native admission.
Acquisition can occur before later native refusal; conservative retention remains
after failure. Original/carrier/origin/tool/model/runtime/provider identities,
full rational clock, held pixels, geometry and native checkpoint admission remain
mandatory. Cooperative path guards do not establish hostile-filesystem containment.

## Implementation and evidence links

See the [operator guide](../managed-recovered-rife-chunks.md),
[validation limits](../validation/aniflow-256-managed-recovered-rife-chunks.md)
and seven local contracts described in [the contract index](../contracts/README.md).
These are repository-local contracts; no organization registration or absent local
policy-reference/ecosystem-context file is invented. Existing local governance and
Hygiene policy v1.2.0 are followed. All executable/schema/native checks are NOT RUN.

## Replacement or exit strategy

Keep version-specific readers and original pins/work. Any added profile, cleanup,
acquisition policy or runtime/model family needs an explicit reviewed extension.
Current native owners remain the sole acceptance and checkpoint reuse authority.

## Follow-up work

#248/#250 retain native host/dependency verification. #256 retains actual broader
restoration/color processing and genuine creative review; #212 and flow #88 retain
final host/operator/testing/release qualification. Source inclusion does not
ratify this proposal, close those issues or publish software/media.
