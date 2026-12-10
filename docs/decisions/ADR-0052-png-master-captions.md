---
schema: aether.architecture-document/v1
id: aniflow-adr-0052
title: PNG master captions through existing finishing owners
kind: architecture-decision
version: 0.1.0
status: proposed
owners: [egohygiene]
created: 2026-12-09
updated: 2026-12-09
decision: null
approved_by: null
approved_at: null
---

# ADR-0052: PNG master captions

The existing pinned PNG and reviewed-caption owners separately preserve source,
asset, temporal and review authority. Chaining lossy delivery outputs would
introduce an unnecessary second H264 generation and a different preview subject.

Propose caption request/operation v4 and master-report v3, coordinator v7 and
finite project v6. Reuse the PNG asset binding, bounded RGBA decode, color/alpha
program, caption renderer, native delivery/validation and current v3 lifecycle.
One fixed program places the PNG before supplied-SRT/exact-font captions in a
single encode from the clean archival parent. All finite inputs are pinned;
legacy wire schemas and absent optional fields retain their existing bytes.

A separate preview context binds the exact combined graph and assets.
Static top/bottom safe areas are admission only. Only a supplied declaration
over a genuine current combined preview permits candidate generation.
No final creative, native compatibility, authenticity or publication authority
follows. Compiler, schema engines and native controls are NOT RUN.
This proposal has no recorded maintainer ratification.
