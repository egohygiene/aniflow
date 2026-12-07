---
schema: aether.architecture-decision/v1
id: aniflow-adr-0027
title: Keep pre-extraction storage declarations outside execution authority
kind: architecture-decision
status: proposed
owners: [egohygiene]
scope: [aniflow]
governed_by: [architecture-decisions]
supersedes: []
superseded_by: []
related: [aniflow-architecture, aniflow-ADR-0003, aniflow-ADR-0004, aniflow-ADR-0009]
---

# ADR-0027 — Declared pre-extraction storage planning

Issue #250's December 5 operator request needs useful storage planning before
PNG extraction and even when Upscayl/model files are unavailable. The existing
indexed resource observer requires a complete PNG index and pinned components.
Requiring that observer would make the requested preflight arrive after the
expensive operation it is supposed to help plan.

Add one pure typed library calculation and a console-only bounded JSON adapter.
They accept explicit geometry, rational count/clock, native/requested scales,
partition, finite role allowances and filesystem declarations. They do not
observe media, measure storage, acquire tools, write run state or grant
processing/reuse authority. Existing owners retain source inspection,
acquisition, hard admission, checkpoint reconstruction, execution and acceptance.

The primary fresh allowance/free comparison grants no credit to untrusted
caller claims. A separately labelled conditional scenario can explain claimed
existing frames, but only existing owner validation can justify actual future
reuse. Already allocated lengths remain separate from new demand. Logical-byte
summation, PNG planning allowance, native-image lower bounds and supplied free
space must not be described as measured allocation, universal bounds or
guaranteed completion.

The alternative of constructing a pretend full recovery configuration/index
would fabricate dependencies or evidence. A second FFmpeg/extraction or storage
execution engine would duplicate domain owners. Actual source-video observation,
per-filesystem identity/free checks, compatible checkpoint credit and low-space
enforcement belong in a later #249/#250 integration over existing owners.

This proposal introduces versioned public planning request/report contracts,
not a new execution protocol or a changed recovery contract. It has no recorded
acceptance date. Feature merge alone does not ratify it. Review before turning
estimates into admission authority, automatic calibration or cleanup, before
adding observed host/model claims, or before widening the finite profile.

See [operator scope](../../../upscayl-storage-preflight.md). Current controls
are authored and unexecuted; native and final-suite acceptance remain open.
