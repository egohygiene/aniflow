# #249 managed source preflight source checkpoint

Baseline: main `d5290bef8ec77901010ac9e69be541fc122c21ac`, including merged
filesystem #274, source #275 and operator #276. The candidate adds one normal
managed-source mode over those owners; it does not close #249 or qualify a Mac,
GPU, real source, model, encoder or installation.

Canonical source is `src/managed_experience/preflight.rs`; the thin delivery is
`src/cli/managed_preflight.rs`. Only additive managed-mode flags/early dispatch
change the root CLI. Existing serialized configuration, native/resume
fingerprints, acquisition/runtime paths and original owner contracts are retained.

Ten synthetic integration/console controls in
`tests/managed_source_storage_preflight.rs` cover cold managed selection,
mixed/manual roles, version preservation, separate declarations, path-free
results, canonical aliases, no application writes, scan/pixel/cancellation
refusal, selected interpolation refusal, existing config/CLI overrides, missing
PATH observer and explicit/native failure. Two parser controls cover otherwise
valid old modes, exclusion and required preflight flags/parent. These controls
are authored, **NOT RUN**; their synthetic tool is not real FFprobe or a model.

Source-only review/readback checks inspect exact selected-owner calls, checked
allowance arithmetic, declared/observed/unknown boundaries, Rust1.85 APIs and
closed schema fields/references. They cannot prove compilation or effects.
The report schema includes the existing operator constraints with flattened
local definitions and exact integer maxima; no schema engine was executed.

Deferred commands, all **NOT RUN**:

~~~sh
cargo fmt --all -- --check
./scripts/check-product-names.sh
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
python3 scripts/check-contracts.py
./scripts/smoke-test.sh
git diff --check
~~~

Official continuity/schema engines, real no-write observations and native/Mac
media tests are also NOT RUN. The execution environment was unavailable. No
hosted/paid check, acquisition, media upload, release, tag or qualification was
performed. Catalog future bytes, manual native4 assumptions, encoder/copy
allowances and conditional physical comparisons grant no runtime eligibility.
Historical alignment/cancellation receipts and their unresolved cause remain
unchanged in their immutable sources.
