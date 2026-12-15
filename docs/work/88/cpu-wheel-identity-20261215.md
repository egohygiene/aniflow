# CPU producer wheel identity reconciliation

Owner: Flow88, retaining curated runtime/model distribution prerequisites from
Aniflow302 and Flow171. Baseline producer is Aniflow364 as merged at
6a49029acdb443e3746c143c50e4db9ecd860db8.

The producer pinned archive bytes and recipe labels but did not compare actual
wheel WHEEL/METADATA identity to those locked distribution/version labels.
Planning could therefore present a mislabeled wheel/bootstrap as a matching
ingredient until a later trusted interpreter/pip call refused or used it.

Both read-only planning and the private exact snapshot path now check bounded
required metadata, one distribution directory, unique Name/Version fields and
declared wheel tags. They do not import any dependency, infer target
compatibility or replace pip's actual dependency/compatibility checks. Existing
recipe and production report wire shapes and qualification flags are unchanged.

Three adversarial metadata controls are authored, including mismatch/duplicates/
bootstrap mislabeling, missing/oversized metadata, multiple distributions,
malformed tags and traversal. They are **NOT RUN**. No genuine wheel/runtime
ingredients were acquired, assembled, installed, imported, inferred or released.
Compiler/tests/schema/native/host/download/CI/release qualification stays deferred.
