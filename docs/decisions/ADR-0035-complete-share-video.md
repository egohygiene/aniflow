---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0035"
title: "Complete bounded two-pass share derivatives from accepted clean masters"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/254"
pull_request: "https://github.com/egohygiene/aniflow/pull/281"
related: ["ADR-0033","ADR-0034"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0035 — Complete bounded share derivatives

## Context

A publishing pilot needs a separate complete MP4 below an exclusive decimal
105 MB cap. A byte-truncation option can leave a valid-looking partial clip;
a branded lossy intermediate also costs another generation of quality.

## Decision

Add one fixed share owner over the accepted clean FFV1 master and existing
native video, Pipeline v3, metadata, packet and full-decode validation owners.
Exact rational allocation reserves copied AAC bytes and container overhead.
Two libx264 medium passes share one frozen filter/font/clock/rate identity.
Optional creator text is applied directly to the final derivative.

Only a fully muxed, faststart, metadata-complete, fully decoded and timing/audio
validated candidate below the exclusive cap can be accepted. Bounded feedback
starts a fresh isolated pass pair for each retry. Failed work and statistics
are retained privately and never authorize reuse. Standalone plan/run/status/
resume use the existing provider lock and immutable accepted checkpoints.

## Alternatives considered and rejected

Truncating with a byte limit, trimming, reducing geometry/FPS or silently
discarding/reencoding audio would violate complete-source intent. Reusing
failed statistics would need stronger accepted compatibility evidence.
A new media engine or dated platform profile would duplicate owners or impose
unrelated requirements on a general sharing derivative.

## Consequences and tradeoffs

The initial audio profile explicitly copies accepted AAC-LC or preserves a
silent source. A 192 kbit/s planning reserve is not AAC encoding; reference
AAC reencoding needs a validated timing/priming owner. Estimates are not size
guarantees. All possible attempts/logs/copies/assets are budgeted, actual
retained/output filesystems are admitted and live guarded checks remain
cooperative rather than storage reservations or kernel quotas. Explicit
subsequent resumes may retain another bounded invocation.

## Implementation and evidence links

See [operator guide](../share-video.md) and
[qualification scope](../validation/aniflow-254-complete-share.md).
No compiler, test, schema-engine or native proof is claimed. These are local
repository contracts; affected_contracts remains empty. The proposal follows
the canonical Hygiene ADR fields and seven sections, with null approval.
Source publication does not ratify the decision or qualify a release.

## Replacement or exit strategy

Keep this versioned copy-or-silent profile stable. Introduce an explicit
migration/profile if validated audio conversion, different encoders or accepted
pass-one reuse are added. Retain failed work and historical evidence through
any later cleanup or replacement.

## Follow-up work

Issue #254 and Flow #88 retain native pass/failure/retry/near-cap, branded/font,
packet/timing, recovery, MacBook and release-matrix qualification. Creative
review of each lossy final copy remains separate from structural acceptance.
