# Runtime storage reserve guard

This checkpoint adds cooperative reserve checks while the existing extraction,
Upscayl per-frame/chunk and assembly owners perform long native writes or bounded
source/model/tool/output copies. It reuses each owner's existing
`minimum_free_bytes`; no new serialized configuration, default, tool diagnostic
code, schema or checkpoint fingerprint field is introduced.

A Unix guard pins an already admitted internal work directory by opened file
descriptor, device/inode and canonical resolution. Stable ancestor aliases such
as macOS `/var` remain supported; a leaf symlink, replacement or retargeted
resolution is refused. Sampling reuses the existing checked `fstatvfs` owner.
Copies check the actual opened destination descriptor and include the next
bounded write, rather than assuming the source/root filesystem. Guarded copies
use 1 MiB blocks; legacy uncontrolled copies keep their 64 KiB policy.

Native wrappers force a fresh sample on guard construction and after successful
process return, and poll at a fixed 100 ms cadence during the existing process
loop. Cancellation/deadline checks retain priority. Reserve refusal stops and
waits through the existing process owner: owned groups use its existing group
stop, while inherited provider children stop/wait only the direct selected
child. This does not prove descendant containment or an OS sandbox.

A zero configured reserve adds no hidden floor. An upcoming copy still needs
its bounded write allowance. A reserve refusal is a typed execution error;
directory/device drift is state, unobservable capacity is I/O and an unsupported
storage backend is dependency. The nonserialized guarded-result adapter
preserves these categories without extending legacy audio diagnostic contracts.
Original unguarded process/copy/staging entry points keep their prior behavior.

## Retention and allocation

Native extraction/assembly attempts now use the same existing v3
`provider-work` sibling relationship as Upscayl, with original standalone-parent
behavior retained. Whole-operation admission checks both the assigned candidate
and actual private-work filesystem. Successful private native work is kept too:
the outer runtime can refuse or clean its disposable candidate after provider
success, without deleting the native equivalent in retained work.

Extraction's runtime PNG allowance and the declared preflight extracted-PNG term
therefore charge three copies: private native, disposable candidate and accepted
publication. Only one accepted extraction copy can receive a separately labelled
conditional claim. Settings and canonical fingerprint bytes remain unchanged,
but a previously narrow `maximum_working_bytes` may now refuse conservatively;
raise the explicit supported ceiling or select a smaller source. Live reserve
polling supplements whole-budget admission and never replaces it.

Recovery's indexed-input resource owner still counts imported originals once
and upscaled outputs three times: it does not perform source extraction.
Assembly already budgets private/candidate/accepted output copies. Repeated
explicit attempts can retain further work; these are finite per-attempt
allowances, not a lifetime storage quota.

A collection copy refusal attempts a same-filesystem move of the partial
assigned directory into a newly generated private failure root before returning.
There is no cross-filesystem copy fallback or fourth full image-set allocation.
The typed primary error is preserved. If retention itself fails, the returned
message explicitly warns that the outer runtime may remove the assigned view.
The move assumes the existing confined work-directory scope; it does not claim
atomic no-replace protection against an adversary.

After a successful collection, its completed assigned view remains disposable.
A later generic validation refusal may delete that view; accepted per-frame or
chunk inputs remain untouched. No retained partial grants acceptance, automatic
retry, cleanup, adoption or historical resume credit.

## Limits and deferred checks

Sampling is sequential and best effort. Concurrent writers, delayed allocation,
APFS shared pools, quotas, sparse/compressed files and blocked kernel I/O can
still cause a write to fail before the next check. The guard is not a
reservation, a physical-disconnect simulator, a hard allocation guarantee or a
native qualification result. Existing source, decoded-media, temporal,
checkpoint and final-video acceptance owners remain authoritative.

All compiler, formatter, Clippy, unit/integration, schema, native/GPU/Mac,
physical fault and host filesystem checks for this checkpoint are **NOT RUN**:
the execution environment failed to become available. Authored controls use
synthetic availability samples, real temporary descriptors and pinned shell
children; they are not provider/model or physical low-space proof.

On a working checkout, the focused authored controls are:

```sh
cargo test --locked --lib cache_v3::storage_guard
cargo test --locked --lib frame_io::reserve_tests
cargo test --locked --lib audio_inspection::process::guarded_tests
cargo test --locked --lib upscayl_recovery::storage_preflight
cargo test --locked --test runtime_storage_compatibility
```

Run the repository's normal required checks and relevant extraction, recovery,
chunk and assembly regressions before relying on the result. Native filesystem
fault/recovery and full-video qualification remain tracked in
[aniflow #250](https://github.com/egohygiene/aniflow/issues/250),
[aniflow #212](https://github.com/egohygiene/aniflow/issues/212) and
[flow #88](https://github.com/egohygiene/flow/issues/88).
The architectural boundary is [proposed ADR-0033](decisions/ADR-0033-runtime-storage-reserve-guard.md);
source review or merge does not ratify it.
