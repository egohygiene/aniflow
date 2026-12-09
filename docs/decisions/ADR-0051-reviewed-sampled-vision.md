---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0051"
title: "Explicit reviewed sparse PNG advice through the existing local runtime"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/257"
pull_request: "https://github.com/egohygiene/aniflow/pull/297"
related: ["ADR-0044"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0051 — Reviewed sparse PNG advice

## Context

The production AMV advisory owner currently projects records without pixels.
Its v1 packet/template/provider/runtime cannot honestly claim image inspection.
Native bounded reference extraction already records selected final-frame clocks,
PNG/RGB hashes and ordinary native acceptance, while example/lab caller reviews
are not a production authority. Optional sampled advice needs explicit current
native and sharing authority without changing the manual SRT base workflow.

## Decision

Add a read-only opaque current reference view over exact retained source/tool/
sampling/native-plan/checkpoint/validation/artifact authority. It starts no
decoder or new extraction. Derive an explicit sampled-vision packet from at
most eight selected accepted PNGs tied to the same current final H264 file,
geometry/frame count and rational clock.

Require a genuine supplied exact-image/deployment sharing declaration before
invocation or supplied-candidate acceptance. It is not an authenticated reviewer,
creative approval or automatic choice. Preserve the existing record-only
packets, hashes, templates, provider and old wire contracts.

Use the existing registered provider runtime for one bounded direct child.
The separate local adapter admits exact pinned image bytes/count/dimensions,
raw and full base64 JSON budgets before calls. Require actual selected service
version/digest and vision-capability declarations before and after one chat.
Reject observable remote/cloud markers and unsupported/drifting subjects.
No model acquisition, retries, new runtime, tools or paid fallback is added.

Only selected exact fact/image/frame/PTS citations enter the safe untrusted
advisory projection. Existing native technical acceptance, manual SRT, audio
quality, full creative review and publication remain separate.

## Alternatives considered and rejected

Sending a text-only model packets labeled as visual would misstate capability.
Accepting authored manifests or reviews as native authority would bypass actual
source/checkpoint evidence. Implicitly uploading every reference or full movie,
unbounded encoding, acquiring missing models, retrying cloud fallback or
treating loopback as offline attestation would alter privacy and authority.
A second orchestration/runtime stack would duplicate existing owners.

## Consequences and tradeoffs

Explicit sparse samples may help a human review composition, but no particular
model, pixel interpretation, semantic accuracy, full-film coverage or usefulness
is qualified. No separate audio/lyric files, raw metadata carriers or source-original mapping is sent. Selected pixels may contain visible text, including lyrics, and require explicit sharing review.
Service capability/digest responses are observations of declarations, not
verified weights or proof arbitrary loopback server code never forwards data.

Finite image/body/context/time/storage bounds remain cooperative. Current
original native/reference/review inputs are required, and private partial runs
can remain on refusal/cancellation. Supplied-candidate advice retains false
provider-execution authority; separate telemetry reports child/process and
service-reported usage facts. Human identity and creative approval are unproven.

## Implementation and evidence links

See [guide](../sampled-vision-advisory.md),
[static validation limits](../validation/aniflow-257-reviewed-sampled-vision.md)
and ten closed repository-local contracts. This does not register an
organization contract; affected_contracts stays empty.
Existing local governance/Hygiene policy remain unchanged.
This proposal has null approval; source merge is not ratification.
All compiler/tests/schema/native/model/operator/CI/release checks are NOT RUN.

## Replacement or exit strategy

Keep v1 record-only commands available independently. Extend media formats,
source mapping, model families, stronger isolation or automatic advice only
through explicitly reviewed versioned inputs and actual current evidence.
A model or egress receipt cannot replace native/creative/publishing authority.

## Follow-up work

#257 retains real-model advice usefulness and operator privacy/creative review.
Flow #88 retains deep controls, native/Mac/platform and release qualification.
No model/service call, download, native operation or publishing occurs here.
