# Managed settings object-shape parity

Flow88 source reconciliation, retaining Aniflow302/Flow171 closed configuration
and typed refusal scope. This follows aniflow365→366→367 as a distinct contract
repair; no user selection or serialization defaults change.

The named managed-options contract uses object records. Its standalone schema
was missing from the source inventory; this checkpoint supplies the closed shape
schema and compiled pin. Serde's typed struct visitors can additionally accept
positional arrays, so the former typed-only loader did not enforce object shape. It now checks root/options/
selected-tool objects, then decodes original captured bytes to preserve duplicate
and unknown-field rejection. It does not round-trip through serde_json::Value.

Two authored adversarial controls cover positional root/options/tool records,
null tool selection, duplicate keys (including a null-first optional key),
unknown settings and a valid minimal object. They are NOT RUN. No tool role is
resolved, directory created or dependency acquired by the loader/these checks.

Compiler/build/tests/fmt/lint/schema engines/native/media/model/host/dependency/
download/install/CI/releases remain deferred. Source/Git inspection is not schema,
host or pipeline qualification. Broader acceptance stays open under Flow88.
