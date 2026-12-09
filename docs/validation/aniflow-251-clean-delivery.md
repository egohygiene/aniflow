# Clean-delivery coordinator source checkpoint

Issue: [#251](https://github.com/egohygiene/aniflow/issues/251).
Immutable evaluated base: 453269a1475b113328f34ed6aa2f3b02155abbb7.
The prior five draft sources are merged there; no native or release qualification
is inferred from that merge. This candidate is a separate draft checkpoint.

## Source changes

- coordinator/clean.rs owns explicit v3 request shape/version/policy and current
  lossless-master/same-geometry restrictions. Existing v1/v2 omit the new field.
- coordinator::OwnerRequest adds CleanDelivery over existing
  destination::video plan/run_at/resume/observe; no destination owner is rewritten.
- Existing exact native plan, current request/report, final_video handoff,
  child writer, mapped no-replace copy and opaque AcceptedVariant checks remain
  the only accepted-output route.
- Explicit v3 request/plan/status contracts are self-contained; old schemas and
  child-binding hash tags are unchanged. The existing CLI reads these requests.

## Authored controls — NOT RUN

Eight controls cover legacy omission/round-trip inputs and null-field refusal;
same source/native request and versioned outputs; clean/caption changes leaving
unaffected native siblings exact; required policy/tools/geometry/profile refusal;
accepted-master geometry and lossy-parent refusal; object/enum wire shapes;
mapping independence; and cancelled/loose unaccepted media causing no output.

Synthetic requests and declarations exercise boundaries, never native media
or genuine human review. Existing native destination controls retain their
separate scope. The concrete source API was introduced after main 019422;
all 29 changed Rust files in that introduction cohort were inspected. Its only
existing typed coordinator Request literal was updated in coordinator/tests.rs;
the CLI deserializes requests and bundle code consumes opaque accepted handles.
A general GitHub search index returned incomplete/empty results and was not
used as proof of absence.

## Limited inspection

Independent root inspection of the functional bridge and existing native
source/profile gates found no definite blocker. Remote JSON/Pointer closure,
canonical root IDs, exact integer-literal preservation and registry/readback
checks are structural/source evidence only. They do not execute a JSON Schema
engine, deserialize Rust or prove no-write/runtime behavior.

## Deferred executable commands

```bash
cargo test --lib music_video_recipe::finishing::coordinator --locked
cargo fmt --all -- --check
./scripts/check-product-names.sh
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
python3 scripts/check-contracts.py
./scripts/smoke-test.sh
git diff --check
```

All commands above are **NOT RUN**. No compiler/build/dependency resolution,
formatter, test, official continuity/schema engine, native process/media/model,
Mac/operator/visual/audio/recovery qualification or hosted CI was executed.

## Remaining acceptance

#251/#212 and the existing Flow #88 ledger retain full native fault/recovery,
geometry/color/audio/metadata fidelity, complete-file creative and release
qualification. Source port/container declarations are inherited owner scope,
not new host certification. Existing historical alignment/cancellation
uncertainty remains unchanged. ADR0039 is proposed with null approval; source
integration is not ratification or publication.
