# #255 archival master and reviewed SRT source checkpoint

This is bounded source-review material, not executed or native qualification.

## Source owners

- coordinator/parent.rs constructs an opaque current AcceptedParent from the
  exact active plan, declared original/master and reobserved native handoff.
- media_bundle/v2 keeps all public v1 request/plan/manifest/status types and
  their four schema blobs unchanged. v2 adds explicit archival/SRT selection.
- Existing recipe source/indexed status, recipe_lyrics attachment and manual
  lyrics delivery remain the review/audio/assembly/clock/export authorities.
- Existing storage helpers perform pinned copies, private-request writes and
  synced no-clobber final marker publication. No competing process engine,
  model, decoder, meter or acceptance database is introduced.
- The thin archive CLI dispatches the selected public library API. Existing
  legacy command routing/result shapes remain unchanged.

## Authored controls

Ten library controls and one additive CLI parser control are authored:

1. Master-only, SRT-only and mixed packets copy exact bytes, preserve originals
   and keep private input locators out of the public projection.
2. Empty v2 derivative selection never constructs an invalid v1 request; a
   nonempty legacy selection remains a valid original wire shape.
3. Changed second-copy SRT preserves the first staged master without a marker.
4. Changed word/timing/parent binding cannot complete staged copies.
5. Precreate and precommit cancellation never promotes loose member presence.
6. Tampered master/SRT or extra private/public files refuse without repair.
7. Manifest traversal cannot follow or rewrite an unselected sentinel.
8. Input overlap, existing packets and symbolic aliases refuse replacement.
9. Recipe and assembly must match the entire exact handoff, including clocks
   and acceptance, rather than only the same master-file digest.
10. Missing native authority and supplied acceptance/review flags do not adopt
    loose media or create an output root.
11. Explicit archive plan/create/status parsing requires its selected request
    and destination, and rejects acceptance/overwrite/publish/sign/download flags.

Private Prepared fixtures exercise staging mechanics. They cannot be
deserialized by callers or used to mint an AcceptedParent/AcceptedVariant.
They are neither valid media fixtures nor native acceptance evidence.

## Limited static inspection

Immutable source/API/contract inspection, bounded JSON/local-reference checks
and exact remote file/tree/mode readback are limited evidence. They do not run
a compiler, JSON Schema/YAML conformer or the repository's validators.
Large integer schema literals retain their exact source text.

## Required later execution

The following commands are NOT RUN:

```sh
cargo fmt --all -- --check
./scripts/check-product-names.sh
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
python3 scripts/check-contracts.py
./scripts/smoke-test.sh
git diff --check
```

Actual source/indexed recipe audio/assembly/manual-review joins, native
lossless-master/SRT copying, private modes, cancellation/interruption/recovery,
no-write behavior, host storage limits and intended Mac/operator checks remain
unqualified. Source review does not establish native portability or safe
untrusted-filesystem containment against an adversarial concurrent writer.

Archival metadata is copied within its actual accepted scope, not newly
sanitized. Current review records do not independently authenticate a reviewer
or approve rendering, audio quality, release rights or publishing. Master audio
goals remain pending; per-variant QC does not silently attach to the master.
Historical alignment cancellation/start-marker receipts and their unproven
cause remain in the existing immutable handoffs. #255/#212 and Flow #88 retain
all original goals, genuine reviews, final testing and release acceptance.
