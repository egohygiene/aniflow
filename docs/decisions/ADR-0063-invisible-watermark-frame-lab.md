---
schema: egohygiene.architecture-decision/v1
id: ADR-0063
title: Bounded selected DWT-DCT creator-watermark frame lab
status: proposed
date: 2026-12-14
decision_scope: repository
visibility: public
owners: [egohygiene/aniflow]
issue: https://github.com/egohygiene/flow/issues/171
related: [ADR-0049, ADR-0050]
supersedes: []
superseded_by: []
implementation_status: in_progress
approval: null
---
# ADR-0063: Bounded selected DWT/DCT watermark frame lab

Select ShieldMnt/invisible-watermark0.2.0 at immutable
68d0376d94a4701ed240af0841ec12e00676e325, specifically maxDct.py Git blob
323331d1a14fcab153f274f1d65f8be390ca12ff, under its preserved MIT license.

The fixed method uses256 payload bits, Haar DWT,4x4 DCT blocks and scales
[0,36,36]. It has no learned weights or cryptographic algorithm key.
A selected32-byte token is private operational input, not an authentication key;
its payload may be recovered/copied and cannot prove authorship or ownership.

A bounded one-to-eight RGB8 still-frame lab reuses existing PNG admission,
whole-prefix byte observation and isolated process/storage/copy owners.
The unchanged upstream algorithm is loaded only after exact Git-blob comparison,
without importing its model-backed package entry points or acquiring anything.
It retains unmarked control, marked candidate, exact-match bit error results,
wrong-token and native JPEG/crop/resize observations. The upstream inverse-DWT
detail-coefficient ordering is preserved and must be included in actual quality
review; no silent upstream repair or quality guarantee is introduced.

The adapter adds no general video pipeline or production watermark default.
Actual clip/audio/timing/color/final/share-encode and representative robustness
acceptance remains separate. Frame metrics and a successful process cannot
approve a production derivative, establish identity or certify detection.
The full private lab directory is excluded from public media/software bundles.
This proposal is unratified and no experiment was executed during authoring.
