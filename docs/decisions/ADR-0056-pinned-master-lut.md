---
id: ADR-0056
title: Explicit pinned SDR master LUT
status: proposed
proposed: 2026-12-10
approved_by: null
approved_at: null
---

# ADR-0056 — Explicit pinned SDR master LUT

## Context

The existing master finishing owner already renders exact-clock, copied-AAC,
separate FFV1 candidates. Numeric color alone does not cover a supplied look
asset. Unbounded filter text or a second renderer would duplicate that owner.

## Proposal

Add an explicit profile v2 containing a normalized absolute .cube file,
SHA256, byte count and grid size. Keep v1 unchanged. Admit only bounded static
3D unit-domain SDR data, grids2..33, up to4MiB. Freeze the filter's asset name
to `look.cube` in private native work; copy, parse and reobserve exact bytes.
Use tetrahedral interpolation with a16-bit RGB intermediate and8-bit output.
Keep existing clock, audio, metadata, full decode and current-source acceptance.

## Alternatives and trade-offs

Retaining numeric color alone omits supplied looks. Arbitrary FFmpeg filter
programs widen the interface without an owner. OCIO, HDR, linear-light
transforms, shapers and over-range LUTs need independent precision contracts;
this finite profile refuses them. Fixed SDR scope is deliberately narrower than
a general color-management application.

## Consequences and evidence

LUT identity joins the request/profile/intent and therefore native lock/cache
identity. Selected original and copied assets remain current through acceptance
and readback. Clean parents remain the unchanged bypass. Parsing is no license
grant or creative review. Compilation, tests, FFmpeg/native/Mac execution and
real color/cancellation/recovery qualification are NOT RUN and remain deferred.

## Review trigger

Revisit for accepted high-precision/HDR or OCIO input/output contracts, larger
grids, supported-host observations or a demonstrated portability limitation.
The proposal has no recorded maintainer ratification.
