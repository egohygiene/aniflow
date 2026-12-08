# #250 runtime reserve checkpoint - limited source review

Parent implementation base: `d5290bef8ec77901010ac9e69be541fc122c21ac`.
The final stacked parent also includes separately reviewed CLI/credit
checkpoints; their source provenance and acceptance are not rewritten here.

Review scope is the existing process callback, descriptor-bound reserve owner,
selected copy/native wrappers, managed Upscayl staging, retained private work,
same-filesystem collector failure retention and honest extraction allowance.
No new serialized policy/default/diagnostic/schema fields or native engine are
introduced. Historical settings/fingerprint source files remain byte-identical.

Authored controls: exact zero/next-write/overflow, synthetic capacity drop/I/O
failure, ancestor alias retarget, inode/leaf-symlink replacement, actual
destination metadata, path-free debug, partial-copy retention/source identity,
legacy-vs-zero-floor copied bytes, exact attempt sibling selection,
same-inode failure move/outer candidate cleanup, primary error retention,
owned/inherited direct-child stop and wait, refusal before spawn, and an
immutable-baseline canonical default-settings fixture. Existing declared
preflight controls were updated for the retained third extraction copy.

All controls, compiler, Cargo, formatter, Clippy, schema engines, official
continuity conformer, native tools/models/GPU/Mac, physical fault and full-video
checks are **NOT RUN**. No executable environment became available. A synthetic
sample or shell child is not physical allocation or provider acceptance.

Remote-only inspection can verify exact source/blob scope, call arguments,
unchanged serialized source, finite arithmetic, local link closure and source
control provenance. It cannot establish that the Rust compiles or executes.

[Runtime limits and operator commands](../runtime-storage-guard.md) retain the
actual qualification owners #250/#212/flow #88.
