---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0046"
title: "Conditional OTS verification against selected Bitcoin header bytes"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/260"
pull_request: "https://github.com/egohygiene/aniflow/pull/288"
related: ["ADR-0015","ADR-0041"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0046 — Conditional selected-header OTS verification

## Context

Existing exact-byte proof retention, restoration and OTS operation inspection
do not compare a computed commitment with an actual selected Bitcoin header.
An operator needs an offline bounded verification step that retains the
difference between a mathematical header join and trusted-chain/time/identity
authority. A supplied hash or success label cannot confer those wider claims.

## Decision

Expose a public read-only selected-header API and a thin explicit CLI.
Require an existing retained pair plus external receipt pin. Reuse its actual
copied subject/proof checks and the existing OTS operation parser. Select an
optional actual raw 80-byte header with ordinary file SHA-256, expected Bitcoin
double-SHA256 display hash and a selected height label.

Verify an evaluated Bitcoin attestation's height, exact raw Merkle commitment
and commitment SHA-256 against that header. Return actual matched operation-path
digests and parsed nTime, then reobserve the pair/header. Keep pending, absent,
unsupported and mismatched states explicit. Do not rewrite old receipts or
turn restored bytes into native producer acceptance.

Every result refuses independently verified-chain/time/ownership authority.
Height is not encoded in the header; supplied block identity/height and nTime
are not proof of chain membership, consensus, confirmations or reliable UTC.
No caller trust Boolean, ambient calendar, process, network or wall clock exists
in this profile. No second crypto, timestamp or process engine is created.

## Alternatives considered and rejected

A header hash alone would omit the actual subject-to-Merkle proof path.
Promoting any parsed Bitcoin attestation to a verified timestamp would confuse
a claim with independently selected trust. Rewriting the original opaque
receipt would erase its historical meaning. Implementing consensus, keys or
calendar transport in this bounded increment would duplicate or broaden owners.

## Consequences and tradeoffs

The same retained pair can be verified against explicitly selected header bytes
without original production paths or any network. Untrusted or absent headers
never confer a verified-chain state. Full independently trusted timestamp
verification still needs an external chain authority and native qualification.
Reports are path-free but selected hashes/heights/time remain caller-selected
evidence, not publication permission.

## Implementation and evidence links

See [the guide](../ots-selected-header-verification.md),
[request](../contracts/ots-selected-header-request-v1.schema.json) and
[report](../contracts/ots-selected-header-verification-v1.schema.json).
These repository-local wire IDs are not organization-index contracts, so
affected_contracts remains empty. The implementation reuses
release_evidence::detached::inspection, release_evidence::ots and sha2.
Eight library controls and one parser control are authored; all executable and
official schema/continuity/native checks remain NOT RUN.
The existing governance and Hygiene policy1.2.0 are followed without inventing
absent local policy-reference/context files. This ADR remains proposed/null.

## Replacement or exit strategy

Preserve version-specific readers and original receipts. Extend separately to
an explicit bounded calendar adapter and independently trusted chain verification.
Any future trusted state must identify its actual authority/evidence and cannot
be inferred from this selected-header result or a local clock.

## Follow-up work

#260 retains stamp/pending/upgrade, trusted-chain and interoperability scope.
#258 retains creator/signature/key/rights concerns. Flow#88 retains actual
platform, security, fault, native and final release qualification. No proposal
ratification, runtime evidence, account publishing or software release occurs.

## Explicit trusted-node continuation — December14,2026

A separate selected Bitcoin Core28.0 loopback adapter can execute fixed read-only
chain/header calls through the existing byte-pinned isolated process owner.
It requires a matched retained subject/proof/header first; explicit network
selection; private current credential config; synchronized mainnet status;
selected active-chain hash, exact raw header, height/time/work and bounded
confirmations; and an active-hash recheck to catch an observed reorg.
The existing offline conditional-header result is not rewritten.

Results explicitly trust the operator-selected full node/client and retain
actual public observations. They do not independently implement consensus,
authenticate a remote operator, prove accurate UTC from nTime, establish creator
ownership, approve media or qualify the native/released profile. Credentials,
their pins and deployment locators stay outside public reports. Actual chain/
calendar/crypto/clock and host qualification remains required. Approval is null.
