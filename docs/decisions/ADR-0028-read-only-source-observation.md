---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0028"
title: "Observe a bounded volatile MOV source before extraction without application scratch"
status: "proposed"
date: "2026-12-07"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/249"
pull_request: null
related: ["ADR-0003","ADR-0005","ADR-0027"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence:
  - type: "commit"
    url: "https://github.com/egohygiene/aniflow/commit/734942b1e737c20da52c6e28f862a0a60f203917"
    description: "Partial source and authored synthetic controls; not compiler or native-media qualification."
exceptions: []
approval: null
---

# ADR-0028 — Read-only source observation

## Context

Issue #249 needs source geometry, exact frame timing/count and storage planning
before PNG extraction or model acquisition. The old no-tool plan intentionally
does not probe media. Public temporal inspection creates a private snapshot;
native extraction uses a run/scratch context and produces further acceptance
evidence. Neither can be silently relabelled as a zero-output preflight.

## Decision

Add a typed library observation under the existing temporal owner. Reuse the
existing piped process runner, exact temporal parser and factored source
profile/grid checks. Give the existing runner a clean-environment, no-directory
path with cooperative overall control through pin hashes, child polling,
source reads and phase checks. Preserve old runner calls and snapshot/runtime
paths.

Probe only the selected original MOV-family source with a positive fixed
demuxer/format/file-protocol policy and external-data-reference aliases disabled.
Bound source length, selected geometry, frames/packets, aggregate capture,
invocations and overall time. Perform before/after source identity observations
and record their volatile scope. No aniflow source copy, scratch, state, output,
acquisition or network request is introduced.

The public report exposes sanitized source/tool identities, exact observed
clock/geometry, the existing temporal inspection and cost counters. It grants
no processing, output reuse, immutable-snapshot, native or final-file acceptance.
The existing temporal assessment does not supply full coded-crop, audio-codec
or decoded-pixel proof.

## Alternatives considered and rejected

Automatically running the old snapshot API would violate the requested
application no-write boundary. Returning invented geometry when models or
FFprobe are missing would fabricate observations. Building another media or
process engine would duplicate current owners. Auto-selecting arbitrary
demuxers with file access would widen the original-path read boundary.
Changing the old no-tool plan would hide full-source scan cost.

## Consequences and tradeoffs

The original path is observed in place and can change during probing; matching
before/after hashes cannot rule out a writer restoring original bytes. Fixed
tool/argv/environment controls are not an OS sandbox. Cooperative callbacks
cannot preempt blocked kernel I/O or guarantee bounded inherited stop/wait.
Capture limits are not measured RSS, and actual probe I/O remains unknown.

The repository-local wire identifier is
`aniflow.read-only-source-inspection/v1`. It does not register an organization
contract, so `affected_contracts` is empty. Missing dependency status is distinct
from malformed declarations, pin/version drift, invalid media or cancellation.

## Implementation and evidence links

[Source guide](../read-only-source-inspection.md) and the
[report contract](../contracts/read-only-source-inspection-v1.schema.json)
describe the selected scope. Authored unit/fake-process cases are unexecuted;
real FFprobe/MOV, compiler, schema and native no-write checks remain pending.

This new record follows
[Hygiene policy v1.2.0](https://github.com/egohygiene/hygiene/blob/a05b14f8b9e2772124f879f818e09a911e996ad8/docs/decisions/POLICY.md)
without migrating legacy records or declaring repository-wide policy adoption.
Proposed status, null approval and separate implementation/verification remain.

## Replacement or exit strategy

Keep observation separate from execution admission. A future confined snapshot
or sandbox route must declare its effects and preserve the current API/wire
contract or provide an explicit migration. A human disposition governs
rejection, deprecation or supersession; retain the original evidence.

## Follow-up work

Expose an explicit operator preflight that combines this observation with the
existing storage owners. Preserve the current no-tool plan. Qualify real
FFprobe, supported native media, cost, failure/cancellation and actual no-write
behavior before advertising runtime support. Existing owners retain reserve
enforcement, compatible checkpoint reuse and native/human acceptance.
