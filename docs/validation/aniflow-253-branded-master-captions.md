# Combined branded-master caption source checkpoint

Issue: [#253](https://github.com/egohygiene/aniflow/issues/253).
This checkpoint follows clean-delivery draft
[#285](https://github.com/egohygiene/aniflow/pull/285) at
84cfa9612a6ee7673fdddfc1faada3b31af03bf8.

## Inspected native source

Native functional source
[f563ac188f425b41e3d9a5bab8566c4a9024b18c](https://github.com/egohygiene/aniflow/commit/f563ac188f425b41e3d9a5bab8566c4a9024b18c)
changes eleven native/source paths. It adds an explicit caption request v3
and operation v3, optional fields omitted in all legacy serialized records,
exact creator/font/layout bindings and a distinct metadata-bearing wrapper.
Caption configuration remains v2.

The existing master source, provider/runtime, direct geometry/range conversion,
preview/delivery, full decode, exact clock/copied AAC, metadata and current
native acceptance owners remain in place. The combined selected filter is
master conversion then creator text then captions, shared by preview/final
and encoded once from FFV1. No earlier lossy branded/captioned parent is used.

Independent root inspection covered the native filter/layout/font/materialized
input boundary. A second bounded source inspection covered request/operation
version gates, context dispatch and master/report selection. Neither found a
definite blocker. These are source observations, not executed acceptance.

## Coordinator bridge and contract assembly

Functional bridge source [bc61bb3ef1554539108127b3ffad1ebe316800c7](https://github.com/egohygiene/aniflow/commit/bc61bb3ef1554539108127b3ffad1ebe316800c7)
is assembled on the frozen clean predecessor. It selects watermarked_captioned
with one current combined preview declaration, refuses simultaneous plain-caption
or caption-share selections, and retains optional exact Clean through its existing
native owner. Root and an independent peer inspected actual version dispatch,
current native request/preview/declaration authority and all thirteen controls;
neither found a definite blocker. A final thin CLI addition normalizes the selected
creator-font/tool paths through the same existing caption path resolver.

Eleven new closed contracts are assembled and registered, together with a
synthetic request example and canonical pointers. Limited remote JSON parsing
and local-pointer inspection resolve all **826** local references, with canonical
absolute root IDs, no nested IDs or external references, and exact raw i64/u64
literals retained. Existing schema blobs are not rewritten. This is not a JSON
Schema engine, Rust deserializer, font-engine or native-media result. Final
candidate content and complete predecessor tree/modes are checked separately
before the draft handoff.

## Authored controls and executable limits

The scoped control inventory is thirteen: eight native-layout/legacy-wire,
four coordinator and one finite-project control, reported authored by the
primary author and inspected at the immutable functional bridge above. Every
compiler, test, formatting, Clippy,
official schema/continuity engine, CLI/native/Mac/media/operator and release
check is **NOT RUN**.

```bash
cargo test --lib subtitle_delivery --locked
cargo test --lib music_video_recipe::finishing --locked
cargo fmt --all -- --check
./scripts/check-product-names.sh
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
python3 scripts/check-contracts.py
./scripts/smoke-test.sh
git diff --check
```

The commands above are deferred, not passing results. No tool/model acquisition,
private media, hosted CI, uploads, signatures, keys, tag or release executed.
Synthetic request/declared-review fixtures never establish genuine preview or
complete-file creative approval.

## Retained acceptance

Actual current source/SRT/font/tool/preview/review changes must invalidate stale
bindings. Static cmap/global metrics admit only a bounded top creator and
single-line bottom-caption layout with room between them; they do not prove
shaping, licensing, readability or visual quality. Source/master originals and
selected AAC packets remain retained. Broader soft mux, caption/share and
additional layouts stay separate unsupported work.

#253/#251/#212 and the existing Flow #88 ledger retain real host, failure/
recovery, native fidelity, complete-file visual/audio and release qualification.
Historical alignment/cancellation failure uncertainty is unchanged. Proposed
ADR0040 remains unratified; no declaration, schema, successful exit, source
merge or current technical output grants publication authority.

## Final draft handoff

[Draft #286](https://github.com/egohygiene/aniflow/pull/286) is stacked after
frozen #285. All 39 scoped files read back exactly at
3bc715a93da2c15d0a6e12bcc332c4e0a0474438. Complete predecessor comparison retains
1,569 unrelated blobs/modes with seventeen additions and twenty-two modifications,
no deletions/mode changes and no existing schema edits. The actual-PR update
changes only this note, ADR metadata and continuity; no executable result is added.
