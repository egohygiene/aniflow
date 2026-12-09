# Aniflow source sprint review — December 8, 2026

Eleven draft checkpoints advance the remaining Aniflow finishing, delivery, quality, advice and provenance work. Review them in numerical order, #288 through #298. No draft is merged by this sprint; software releases remain after the complete Flow suite implementation and review.

This packet describes authored source and bounded static inspection. It does not establish compilation, successful tests, real native/media/model/cryptographic execution, creative approval, supported-platform qualification or publication readiness.

## Source baseline and review order

- Main observed at `cf7e25321fa5f173a534480bb55de03307b3e6a9`.
- Functional combined source freeze: [`f741b920`](https://github.com/egohygiene/aniflow/commit/f741b920a091b276f0a77b443fe2c1b07495a746), tree `b744905bad3ab8bf534bdc82d627f69083275ce2`.
- This packet and its continuity update are a later documentation-only change.
- At that source freeze: 214 changed files against main, including 153 additions, with no deletions or mode changes. This includes 61 new schema files and 14 synthetic examples.
- Each PR's first parent preserves the previous integrated checkpoint; its author freeze remains in ancestry. Base branches follow the same review order.
- Decisions ADR-0042 through ADR-0051 remain proposed, without invented approval.

| Order | Draft | Owning issues | Authored capability | Profile boundary |
| --- | --- | --- | --- | --- |
| 1 | [#288](https://github.com/egohygiene/aniflow/pull/288) | [#260](https://github.com/egohygiene/aniflow/issues/260) | Evaluate an actual retained OTS subject/proof path against an explicitly pinned Bitcoin block header. | Conditional header/Merkle math; no independently trusted chain, block time, ownership or authorship. |
| 2 | [#289](https://github.com/egohygiene/aniflow/pull/289) | [#256](https://github.com/egohygiene/aniflow/issues/256), #248–250 | Run selected recovered RIFE chunks through existing managed acquisition, native ownership and exact saved resume pins. | Planning is read-only; acquisition is explicit at run. Real tool/model/backend and recovery qualification remain. |
| 3 | [#290](https://github.com/egohygiene/aniflow/pull/290) | [#255](https://github.com/egohygiene/aniflow/issues/255) | Attach selected current audio-goal and destination checks to accepted local media bundles. | Goal/QC evidence stays separate from normalization, musical approval, platform approval and account publishing. |
| 4 | [#291](https://github.com/egohygiene/aniflow/pull/291) | [#252](https://github.com/egohygiene/aniflow/issues/252) | Add a separately identified visible PNG-logo derivative through the existing creator/native owner. | Bounded static RGBA8/sRGB PNG, four corners and relative sizing/margins/opacity. Existing text default remains 4% of width. |
| 5 | [#292](https://github.com/egohygiene/aniflow/pull/292) | [#254](https://github.com/egohygiene/aniflow/issues/254), #251/#253 | Encode reviewed plain or existing text-branded captions directly from the clean master into the selected share variant. | Same selected compositor across both passes/retries; full final acceptance and exclusive 105,000,000-byte cap. Image-logo combinations and soft-track expansion are unavailable in this profile. |
| 6 | [#293](https://github.com/egohygiene/aniflow/pull/293) | [#256](https://github.com/egohygiene/aniflow/issues/256) | Produce a separate full-duration spatial-restoration and numeric-color FFV1 candidate. | Denoise/deband/sharpen then selected brightness/contrast/saturation/gamma. Fixed RGB8→limited YUV444P8→RGB8 conversion changes precision; FFV1 encoding does not make that conversion lossless. Candidate is not an approved clean master. |
| 7 | [#294](https://github.com/egohygiene/aniflow/pull/294) | [#251](https://github.com/egohygiene/aniflow/issues/251), #252/#255 | Wire the PNG owner into finite finishing/project configuration and existing accepted watermarked bundle membership. | Allows independent clean/clean-share siblings. Image-plus-caption and image-share composition refuse. |
| 8 | [#295](https://github.com/egohygiene/aniflow/pull/295) | [#260](https://github.com/egohygiene/aniflow/issues/260) | Add bounded explicit OTS calendar stamp/upgrade commands and native checkpoints. | Selected pinned client and HTTPS calendars; exact retained subject/proof checks. No automatic network fallback or trusted chain/time claim. |
| 9 | [#296](https://github.com/egohygiene/aniflow/pull/296) | [#257](https://github.com/egohygiene/aniflow/issues/257) | Repair the existing text-advisory runtime manifest so actual provider registration declares all required provenance classes. | Local registration bug fix; old wire protocol/provider entry point retained. Strengthened existing regression remains unrun. |
| 10 | [#297](https://github.com/egohygiene/aniflow/pull/297) | [#257](https://github.com/egohygiene/aniflow/issues/257) | Bind explicitly reviewed sampled PNGs to current accepted final-video bytes and obtain bounded local Ollama vision advice with grounded citations. | At most eight selected samples, exact deployment/review/privacy/model pins. Sparse advice is not whole-video/audio inspection or creative approval; a local endpoint declaration cannot prove arbitrary server behavior. |
| 11 | [#298](https://github.com/egohygiene/aniflow/pull/298) | [#258](https://github.com/egohygiene/aniflow/issues/258) | Prepare canonical public-only creator statements and independently verify detached RSA3072-PSS signatures over actual statement/subject bytes using pinned OpenSSL3. | Private signing/setup/keychain and trusted identity remain unavailable. Local certificate dates/denylist differ from trusted signing time, identity or independent revocation. |

## Operator-facing changes to review

Existing source/master bytes remain independently owned. Selected branding, captions, sharing, restoration and proof operations create or describe distinct derivatives/evidence; they do not silently replace the original clean master.

Manual SRT text/timing and exact supplied fonts remain the base caption workflow. There is no new automatic lyric-detection dependency. Caption-share work reuses the reviewed compositor directly from the clean source rather than feeding an already lossy delivery file through another encode.

The share limit is strictly less than decimal 105 MB: accepted final bytes must be at most 104,999,999. That constraint applies to the final selected share output, including its selected composition. It is not the maximum size of an archival master or complete bundle.

The new master-finishing output is a candidate for separate review and explicit source re-admission. It does not widen every existing clean-master authority or silently inherit an earlier approval.

PNG finishing uses the existing generic watermarked variant role. A new bundle engine or additional image-only bundle version was unnecessary.

Optional advice and proof operations remain optional. Plain unsigned/offline clean delivery does not wait for a model, credential or timestamp. Selected OTS networking and signing/key access must keep their own explicit execution scope.

## Static evidence and limits

Each immutable author freeze and cumulative integrated tree was inspected for intended blob/mode preservation. Shared CLI dispatch, native-owner registration, contract registration, ADR indexes and continuity were reconciled. All 27 newly introduced command names are registered in the shared JSON machine-envelope enum without duplicate command names.

All 100 changed Rust files were inspected for compile-time file references: 46 literal includes resolve to 37 existing blobs, and 217 external module declarations resolve without missing or ambiguous files. This is a file-reference check, not compilation.

All 61 new schema files retain their authored raw bytes, including exact large-integer bounds. The existing machine-envelope schema receives an additive command-enum change; other existing schema files are preserved. Local-reference inspection is source evidence, not an official schema-engine pass.

Peer/root review repaired specific source defects before stacking, including raw JSON shape admission, a missing local schema reference, stable published-path derivation, native process-call arity, source-root protection, preservation of upgraded OTS attestations, required citation fields, optional component pin types, and signature-verifier deadline and early-resource admission.

Authored controls cover bounded pure, CLI, Python-protocol and native-integration cases, with synthetic examples where applicable. They have not been executed in this sprint.

**NOT RUN:** Cargo build/check/test/fmt/Clippy, Python parsing/tests, official contract/schema/continuity engines, real FFmpeg/RIFE/Upscayl/OpenSSL/OTS/model runs, host/package/platform/cancellation/resource qualification, creative review, CI dispatch, tagging or release publication. Earlier dated execution evidence remains historical and is not promoted to these new revisions.

GitHub mergeability is only branch metadata. It does not establish compiler, runtime, schema, security, media-quality or release correctness.

## Remaining issue map

All 18 existing Aniflow issues remain open. Source checkpoints advance portions of their acceptance criteria; they do not erase inherited scope or replace actual evidence. No acceptance box is checked by this packet.

| Issues | What still prevents complete closure |
| --- | --- |
| [#248](https://github.com/egohygiene/aniflow/issues/248), [#249](https://github.com/egohygiene/aniflow/issues/249), [#250](https://github.com/egohygiene/aniflow/issues/250) | Intended-host managed tool/model first use, actual native recovery/cancellation/resource/storage evidence and resolution of observed failures. |
| [#251](https://github.com/egohygiene/aniflow/issues/251)–[#254](https://github.com/egohygiene/aniflow/issues/254) | Remaining explicitly supported composition/preview/soft-subtitle/font profiles; image-caption/image-share combinations; actual full-duration encode/decode, cap, player, interruption and creative review. Existing supported profiles must be qualified rather than inferred from drafts. |
| [#255](https://github.com/egohygiene/aniflow/issues/255) | Selected proof/certificate/signature sidecar packaging and remaining publishing handoff, real current final audio/destination QC and a genuinely reviewed pilot bundle. Local integrity alone does not complete publishing. |
| [#256](https://github.com/egohygiene/aniflow/issues/256) | LUT/OCIO/automatic-balance/temporal/other-precision profiles remain unavailable; selected real native quality comparisons, bypass controls and recovery evidence are still required. Optional scope needs implementation or a real approved disposition. |
| [#257](https://github.com/egohygiene/aniflow/issues/257) | Actual selected audio/model/vision backend execution, privacy/resource/cancellation/usefulness evidence and explicit per-capability implementation/qualification or approved disposition. |
| [#258](https://github.com/egohygiene/aniflow/issues/258) | Private signing and separately requested credential setup/import/storage/key lifecycle; selected trust/identity/chain/C2PA scope; real crypto, tamper, expiry, recovery and intended-host verification. Public verification does not implement private signing. |
| [#259](https://github.com/egohygiene/aniflow/issues/259) | A selected licensed invisible-watermark algorithm/model/key profile and real short-excerpt quality/detection/transform experiments. The existing lab/reference contracts do not qualify an embed/detect implementation. No synthetic no-go/defer decision is recorded. |
| [#260](https://github.com/egohygiene/aniflow/issues/260) | Actual calendar/native interoperability and an independently trusted Bitcoin chain/time verification profile; tamper/interruption/upgrade evidence. Selected-header math is conditional. |
| [#267](https://github.com/egohygiene/aniflow/issues/267) | Real reviewed reference-generation handoff and usefulness/disposition. The already merged checkout-only synthetic lab is retained, not duplicated or promoted to a production provider. |
| [#261](https://github.com/egohygiene/aniflow/issues/261), [#262](https://github.com/egohygiene/aniflow/issues/262) | Native compatibility and installation-channel qualification, then exact software artifacts/checksums/notices/provenance, tags and GitHub releases. Full releases stay at the end of the Flow suite. |
| [#263](https://github.com/egohygiene/aniflow/issues/263), [#212](https://github.com/egohygiene/aniflow/issues/212) | Complete inherited criterion/evidence/disposition reconciliation, final documentation and actual pilot/operator acceptance; coordinate final [Flow #88](https://github.com/egohygiene/flow/issues/88). |

## Suggested continuation

1. Review these eleven drafts in order. Resolve source-review findings before any later merge authorization.
2. Scope the remaining concrete production additions: selected branding/caption/share combinations and sidecar packaging, then private signing/key lifecycle if selected. Keep optional research separate from ordinary exports.
3. Complete related Flow/Renderflow/Optiflow integration through their existing owners. Aniflow source work above does not claim completion of another repository's issues.
4. Run the intended Mac workflow together: managed installation, one short known input, manual SRT/font, clean/branded/captioned/share outputs, bundle inspection, then interruption/resume and real resource/quality checks.
5. Perform the requested suite-wide audit, refactoring/fixes and actual checks. Qualify supported compatibility cells and installation paths against the final source.
6. Publish each Flow tool only after the agreed readiness work: actual version/tag, verified artifacts, checksums and accurate compatibility/release notes.

Additional optional profiles or research require actual implementation/evidence or an explicit approved disposition. This packet does not silently defer them to force the issue count to zero.
