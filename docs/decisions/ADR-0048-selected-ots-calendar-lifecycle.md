---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0048"
title: "Bounded explicit OTS calendar candidate lifecycle"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/260"
pull_request: "https://github.com/egohygiene/aniflow/pull/295"
related: ["ADR-0015","ADR-0046","ADR-0049"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0048 — Explicit bounded OTS calendar candidates

## Context

Exact local retention and selected-header checking do not submit commitments
or upgrade pending OTS proofs. Upstream ots-client can choose default calendars,
follow proof-embedded entrypoints, mutate the supplied proof, wait indefinitely,
or return a nonzero code after writing useful pending work. A generic success
label must not convert any of those observations into trusted time or ownership.

## Decision

Add one typed selected-calendar stamp or upgrade profile through existing
Pipeline v3 plan/run/resume/status, provider locks and integrity checkpoints.
Reuse sealed-subject selection, retained-pair inspection and the actual bounded
OTS operation parser. Use only the explicitly pinned/declared ots-client v0.8.0
profile, selected HTTPS calendars/whitelist, no default whitelist/cache/Bitcoin,
finite timeout/capture/storage bounds, no wait loop and fresh private copies.

Extend the existing isolated guarded process owner with a narrow crate-private
normal-exit observation seam. Legacy callers remain strict-success. Only stamp
zero and upgrade zero/one are eligible for independent candidate checks; signals,
timeouts, cancellation, capture/guard/storage failures never qualify. The new
path fixes private HOME/XDG and inherits the outer v3 process group.

Keep original receipts/proofs unchanged. Require actual subject binding,
distinct upgrade bytes, exact preserved backup and all old evaluated attestation
paths plus a new path. Publish copied subject/proof/private report only through
the existing no-replace v3 integrity/checkpoint owner. Current status reobserves
published locators and exact pins, then projects an allowlisted summary.

No timestamp, Bitcoin chain, reliable UTC, key, certificate, identity, ownership,
creator approval or publication authority follows. Calendar flags select client
entrypoints, not OS network confinement; redirects/DNS/TLS and transitive Python
dependencies remain selected-client trust and native qualification scope.

## Alternatives considered and rejected

A second networking/process/timestamp engine would duplicate existing owners.
Treating every nonzero exit as successful pending work would swallow failures.
Using the provider runtime's ordinary failed-output cleanup for exit-one upgrade
would erase a candidate before inspection. In-place upgrades would mutate
historical evidence. Automatic verify/RPC or arbitrary trust flags would invent
authority beyond actual available chain evidence.

## Consequences and tradeoffs

One explicit bounded attempt can retain subject-bound pending or attested proof
candidates. Stale requests cannot resume as though compatible. Original pairs
survive refusal; partial scratch remains unaccepted. A launcher hash and declared
source revision do not qualify its installed dependencies or behavior. Existing
opaque proof-retention receipts remain unparsed/unverified and are issued only
by their existing explicit owner, which still needs its sealed source bundle.

The combined process owner also provides the separately coordinated fixed strict
OpenSSL configuration seam used by proposed ADR0049. It accepts no arbitrary
environment map and preserves legacy behavior; certificate/signature semantics
belong to their own owner and proposal.

## Implementation and evidence links

See [the guide](../ots-selected-calendar-lifecycle.md),
[request](../contracts/ots-calendar-request-v1.schema.json),
[intent](../contracts/ots-calendar-intent-v1.schema.json),
[report](../contracts/ots-calendar-report-v1.schema.json) and
[summary](../contracts/ots-calendar-summary-v1.schema.json).
The guide retains immutable upstream argument/command source links.
These are repository-local wire IDs, not organization-index contracts;
affected_contracts remains empty. Eight isolated library controls, one v3
integration control and one CLI control are authored. All executable/schema
engine/native/network checks remain NOT RUN. Hygiene policy1.2.0 is followed
without inventing absent local adoption/context files; this ADR is proposed/null.

## Replacement or exit strategy

Keep historical receipts/version-specific readers and exact native artifacts.
Any wider client/operation/dependency/network profile needs an explicit versioned
selection and source review. Independently trusted chain verification must name
actual authority and evidence rather than infer it from a calendar/client exit.

## Follow-up work

#260 retains real client/calendar interoperability, independently trusted chain/
UTC evidence and supported-host qualification. #258 retains separate signing/
certificate/key/rights concerns. Flow#88 retains actual platform, native, fault,
security and final release qualification. No execution, key use, proposal
ratification, account posting, software tag or release occurs in this checkpoint.
