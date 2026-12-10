---
schema: aether.architecture-document/v1
id: aniflow-adr-0053
title: PNG share through the existing bounded two-pass owner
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

# ADR-0053: PNG share video

PNG branding must participate in the actual capped encoder operation.
Encoding an intermediate branded H264 file would add another lossy generation;
checking bytes before final rendering/mux would not enforce the delivered cap.

Propose share v3 and finite coordinator v8/project v7. Bind the existing PNG
asset/color/alpha program and bounded complete RGBA decoder to the existing
share allocator, exact two-pass/retry graph, native temporal/audio/metadata/
decode checks and final exclusive-byte observation. Both passes map the original
master and the same private RGBA snapshot; the source/clean master stays retained.

PNG input and complete winning decode facts are explicit versioned records.
Legacy absent extension fields keep their bytes and identity. Independent clean
and clean-share owners do not inherit changed branding. Current status and
resume retain exact subjects; failed work supplies no acceptance or pass reuse.

Compiler/schema/native/test qualification is NOT RUN. PNG structure or decoder
success supplies no visual/color truth, licensing, authenticity or publication
approval. This ADR is proposed with no maintainer ratification.
