# Selected managed dependencies for recovered RIFE chunks

This source profile connects the existing managed RIFE store to the existing
full-duration recovered chunk owner. It is authored, uncompiled and unqualified.
It does not add another interpolation engine or change the accepted carrier.

Use a closed `aniflow.managed-recovered-rife-chunks-request/v1` document.
Start with the [synthetic shape example](contracts/examples/managed-recovered-rife-chunks-request-v1.example.json),
replace all paths/digests with actual current local inputs, and supply actual
operator-observed host RAM. The carrier must already be accepted by the current
recovered source owner; loose PNGs, old reports and caller acceptance flags do
not qualify. The provider executable is the actual local aniflow executable
and must meet the existing executable/no-symlink/native byte bounds.

```sh
aniflow --output json video rife recovered chunks plan --request /private/managed-chunks.json
aniflow video rife recovered chunks run --request /private/managed-chunks.json --run-directory /private/new-chunks
aniflow video rife recovered chunks resume --run-directory /private/new-chunks
aniflow --output json video rife recovered chunks status --run-directory /private/new-chunks
aniflow video rife recovered chunks bind-assembly --run-directory /private/new-chunks --output-file /private/new-assembly.json
```

These are instructions for a later operator session; no command above ran in
this checkpoint. Existing global `--output human|json` selects presentation.

## Planning and selected run

Managed `plan` observes exact current source/provider bytes and reports only
selected RIFE dependency availability. It never calls the resolver, creates a
cache, installs verified artifacts or downloads. Even a ready dependency report
has `native_plan_pending: true`; it does not claim tool compatibility, a
native accepted graph, output quality or completed processing.

Explicit `run` first refuses an occupied output root, stale/unavailable source,
invalid chunk domain or overlapping cache/source/provider/root. It resolves
only RIFE roles through the established managed store. Existing offline and
no-download policies, verified artifacts, host selection and per-role manual
overrides remain authoritative. Upscayl options do not select Upscayl work.
A verified cached artifact may be installed locally by selected run even with
offline/no-download policy; neither policy promises zero filesystem writes.

The run lowers to an explicit native
`aniflow.chunked-recovered-rife-request/v2`, freezes executable/model/runtime
digests, package/catalog identity, host, settings, provider, source and grouping,
and conservatively retains the package before entering native chunk execution.
A later failure retains that reference and private work; it is not native
acceptance. The existing native owner still performs its full admission and
bounded v3 checkpoints, emits exact producer/collector evidence, and rechecks
source/components. No download/resolve result substitutes for those gates.

## Configuration and immutable resume

For this selected managed request, existing CLI composition applies:
command-line fields over project request fields over an explicitly supplied
managed user configuration, then managed role defaults. Existing paired model
directory/parameter/weight semantics and sticky offline/no-download flags are
retained. For example, fresh plan/run may use `--rife-model rife-v4.6`,
`--managed-cache-directory /private/aniflow-managed`, or explicit
`--rife-executable`/`--rife-model-directory` paths.
A missing explicitly supplied configuration/component is an error.

Resume/status/bind-assembly accept only the run directory. They never accept a
replacement managed request, model/path overrides, latest catalog selection,
installation or acquisition. Saved exact native pins must remain current.
Changing bytes, package/catalog identity, paths, source/origin evidence,
provider, host/settings or chunk grouping refuses incompatible reuse. Current
accepted chunks may be reused only by the established native checkpoint owner.

## Compatibility and safety limits

Valid legacy unmanaged v1 request serialization, schema references, native child
plans, pixel/clock mapping and existing entry points remain unchanged. V1 does
not admit a managed-runtime field, including explicit JSON null. Native v2
request/operation/report/intent/status families are paired; pixel outputs and
assembly carriers retain their existing schemas and full acceptance rules.
V2 can also carry fully manual pins without claiming a managed package.

Managed installation roots, the entire selected cache namespace, sources,
origins, provider and output root must remain disjoint. Native owner and direct
invocation outputs also reject protected managed namespaces. These checks are
cooperative local safeguards, not hostile-filesystem or hard kernel-I/O
containment. Package lifetime references are conservative; no automatic cleanup
or adoption of partial output is introduced.

The exact full-duration 2x rational clock, original/cut/endpoint holds, RGB
geometry and source lineage are retained. The existing maximum of 128 chunks,
each an even 2..256 derived frames, still applies; smaller grouping can refuse a
long input. At 128 derived frames per chunk, 5,602 original frames select 88
chunks for 11,204 derived frames. Counts are planning arithmetic, not performance
or memory proof. Audio remains owned by the existing later assembly route and
is neither synthesized nor altered by RIFE.

Full native/model fidelity, cancellation/resume, resource behavior, actual Mac
availability, genuine visual review and release qualification remain pending.
The broader restoration/color work in #256 is not claimed implemented here.
See [validation limits](validation/aniflow-256-managed-recovered-rife-chunks.md)
and [ADR-0045](decisions/ADR-0045-managed-recovered-rife-chunks.md).
