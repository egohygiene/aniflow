# Remaining Upscayl storage from accepted work

Use the explicit read-only command after a per-frame or bounded-chunk run exists:

```sh
aniflow --json video upscale-storage-remaining --request remaining.json
```

Start with [the request example](contracts/examples/upscayl-storage-remaining-request-v1.example.json).
Replace every absolute path. configuration_file is an existing pinned
UpscaylRecoveryConfiguration JSON document (including an optional managed runtime
pin); this command does not discover, acquire or install anything. Supply the
same current source video, frame index, PNG folder, provider executable,
configuration and execution_bounds used by the retained run. Copy the exact
execution bounds from its retained provider report or original invocation;
changing bounds changes invocation identity and prevents that checkpoint credit.

The nested estimate is the existing declared storage request. Match the observed
source dimensions, exact frame rate, frame count, native/requested scales and
checkpoint partition; all existing_frame_claims must be zero. Filesystem IDs are
logical declarations. Existing accepted output device identity is not observed;
credit assignment to the upscaled filesystem ID is a conditional declared
role-placement assumption, not a physically observed filesystem credit.
available_bytes may be null and is never measured by this
command. Do not include the separately reported accepted PNG bytes in
other_existing_bytes; that field covers other existing allocations.

Library callers use remaining::observe(existing_run, &current_request, limits,
&token), inspect its summary(), then consume the opaque token with
remaining_estimate(&declarations). Tokens cannot be constructed or deserialized
from caller counts, hashes or a prior JSON report.

The runtime owner checks current exact plan/provider/configuration/source
bindings, dependency semantics, invocation bounds, current output hashes,
retained validation and layered acceptance. Complete records only select
candidates. Missing, failed, excluded, invalidated or changed outputs receive
zero credit, and unaccepted dependencies prevent downstream credit. Source,
model or settings drift refuses the observation. Read/cancellation/deadline
exhaustion returns an error, never partial credit. No writer lock is acquired;
an active or unreconciled writer lock refuses observation.

For each accepted PNG unit, credit is the lesser of actual accepted logical
bytes and one accepted-copy allowance. Two output candidate/failure-copy
allowances, all scratch/metadata, extracted inputs, collector duplicates and
master/delivery allowances remain. The report shows accepted bytes separately,
fresh demand and remaining additional demand. Already allocated accepted bytes
are not subtracted a second time from declared available free space.

Checkpoint observation controls bound actual bytes/files/directory entries and
retained evidence sizes. Existing read-only preparation runs before and after
the query using its existing source/PNG/component caps; its resolver rereads are
not included in checkpoint byte/file/evidence counters. Elapsed time includes
both preparation passes. Cooperative elapsed/cancellation
checks cannot preempt blocked kernel I/O. A valid component pin does not prove
native GPU availability or visual quality.

No source snapshot, PNG, cache session, provider invocation, validation invocation,
download, log, acceptance record, directory or run revision is created. Reports
contain no private file paths or raw retained service/tool bodies. These are
volatile observations; actual resume must independently validate reuse. Nothing
here grants execution, cleanup, publication or native qualification.

The request schema documents slash-absolute paths; runtime also requires native
absolute-path semantics. Windows wire/native qualification is not established.
