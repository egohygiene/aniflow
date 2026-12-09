# Explicit selected-calendar OTS candidates

This source checkpoint adds one bounded stamp or upgrade attempt through the
existing Pipeline v3 runtime. It produces exact subject/proof bytes and native
process observations. It does not establish a trusted timestamp, Bitcoin-chain
membership, creator identity, ownership or publication permission.

All compiler, tests, format, schema engines, native interoperability and actual
calendar calls are **NOT RUN** in this sprint. The examples below describe later
explicit runtime use; the inert contract example cannot be executed as supplied.

## Select the exact client and source

The profile is based on upstream
[ots-client v0.8.0](https://github.com/opentimestamps/opentimestamps-client/tree/f3a9e92e4dcb89ed93396d71ec808b3290a438c4),
particularly [arguments](https://github.com/opentimestamps/opentimestamps-client/blob/f3a9e92e4dcb89ed93396d71ec808b3290a438c4/otsclient/args.py)
and [stamp/upgrade behavior](https://github.com/opentimestamps/opentimestamps-client/blob/f3a9e92e4dcb89ed93396d71ec808b3290a438c4/otsclient/cmds.py).
A request selects an absolute executable, exact executable SHA-256, declared
version 0.8.0 and that source revision. No search, download, version probe,
installation, model, key, certificate or provider fallback occurs.

The revision/version are a declared compatibility profile. Hashing a launcher
does not attest its Python interpreter, packages, TLS trust, redirects, DNS,
transitive native dependencies or actual implementation behavior. The executable
remains trusted selected code. Native interoperability remains unqualified.

A stamp selects a current sealed release-evidence bundle, external manifest pin
and either its exact manifest or one copied subject. The existing sealed-subject
owner checks it; original production files need not survive.

An upgrade selects a current retained subject/proof pair and external receipt pin.
The existing detached-pair/OTS inspection owner requires an actual supported
subject-bound pending proof. It works without the original production files or
sealed bundle. Neither the original proof nor its opaque receipt is rewritten.

See the closed [request](contracts/ots-calendar-request-v1.schema.json) and
[inert request example](contracts/examples/ots-calendar-request-v1.example.json).
For an upgrade, replace the source record with:

```json
{
  "kind": "upgrade",
  "retained_directory": "/absolute/private/pair",
  "receipt_sha256": "<actual lowercase SHA-256 of receipt.json>"
}
```

## Explicit network and finite execution

Requests contain one to four distinct HTTPS calendar entrypoints, a finite
calendar timeout, an outer client deadline, working/storage bounds and explicit
`network_authorization: "selected_calendars_only"`. This name authorizes only
the selected argv profile; it is not OS network confinement or a claim that
every final HTTP destination is independently enforced. HTTP redirects, DNS,
TLS and the selected client's dependencies remain within the client trust scope.
No raw embedded proof URI is emitted or automatically selected by this adapter.

Both operations use global `--no-cache --no-default-whitelist --no-bitcoin`,
an explicit whitelist, then the subcommand, explicit `--calendar` entries and
`--timeout`. Stamp also passes an explicit reply count and the private
`subject.bin`. Upgrade passes only the fresh `candidate.ots` copy; upstream's
explicit calendar option overrides the proof's embedded calendar entrypoints.
There is no `--wait`, default-calendar fallback, Bitcoin RPC, `verify`,
automatic retry, account provider or media upload. The client submits commitments
as defined by its selected implementation, not an aniflow claim of transport
confinement or anonymity.

The existing isolated process owner clears ambient environment and uses a private
working directory. Only this new normal-exit path also fixes HOME and XDG cache/
config/data homes there. This avoids user-home credential/cache discovery through
ordinary Python/HTTP fallback. It does not sandbox the executable. Existing
legacy helpers keep their original environment and strict-success behavior.

Only normal exit zero is eligible for stamp. Upgrade may observe normal exit
zero or one because upstream can write an improved yet incomplete proof and
then return one. Timeout, signal, cancellation, capture failure/overflow,
storage guard refusal and every other exit remain unaccepted. An exit code is
a process observation, never independent proof verification.

Fresh scratch, copied inputs and changed candidates are retained on failure.
The existing v3 process-group, cancellation, deadlines, capture, no-replace and
checkpoint owner remains in control; no second runner or DAG is introduced.
Limits and guards are cooperative observations, not kernel I/O, network or
concurrent-adversary containment.

## Candidate and current-status gates

After execution, the existing bounded parser evaluates the actual candidate.
It must be supported and match the copied subject SHA-256. Upgrade must produce
different bytes, preserve the exact old proof in its native backup and original
retained pair, preserve every evaluated old attestation path/commitment/detail,
and add at least one actual attestation path. Unchanged pending work is refused;
the old pair remains available for a later explicitly selected attempt.

Pending calendar, Bitcoin-attestation-present and no-supported-attestation
candidates remain distinct. A Bitcoin attestation is a claim. No result asserts
verified chain membership or reliable UTC. A contradictory exit-one candidate
with a Bitcoin attestation is refused rather than inferred complete.

The three v3 outputs are copied subject bytes, candidate proof and a private
report. Integrity gates/checkpoints bind exact identities. Current observation
derives published locators from the current v3 status, rehashes them, rechecks
the original selected source/client/profile and compares the actual OTS
interpretation. It never equates an attempt output path with its promoted path.

The private [report](contracts/ots-calendar-report-v1.schema.json) includes the
path-bearing intent and hashes/counts of bounded native diagnostics. Raw
diagnostics are not copied into its public summary. CLI status emits only the
closed [allowlisted summary](contracts/ots-calendar-summary-v1.schema.json),
with no local paths, calendar URIs, raw subject/proof bytes or diagnostic text.
A summary is not public-release permission.

## Later explicit commands and library API

```sh
# Read-only planning: does not submit or upgrade a timestamp.
aniflow --output json delivery proof-calendar-plan --request calendar.json

# Each run/resume is an explicit network operation, deferred in this sprint.
aniflow --output json delivery proof-calendar-run --request calendar.json --output-directory /absolute/private/runs
aniflow --output json delivery proof-calendar-resume --request calendar.json --run-directory /absolute/private/run

# Current-byte observation only; does not call calendars.
aniflow --output json delivery proof-calendar-status --run-directory /absolute/private/run
```

The public library owner is `release_evidence::ots::calendar`, with
`Request::{load,from_json_slice,validate}`, `intent/recheck`,
`plan/run/resume/observe` and `Report::public_summary`.
Planning/status never execute the client; run/resume keep existing v3 attempt
rules. A changed source, prior receipt, client, calendar or bound cannot silently
reuse a stale plan. Fresh retries and source changes are explicit selections.

There is no implicit conversion of a native candidate into the historical opaque
retention format. Existing `delivery proof-retain` can copy a selected published
candidate into a fresh pair with its actual proof SHA and optional exact prior
receipt. That existing owner still requires the sealed bundle. Its immutable
receipt continues to say unparsed/unverified; separate inspection interprets
the bytes. If the bundle is unavailable, the new native subject/proof/report
remain retained without pretending an opaque successor receipt was issued.

[Selected-header verification](ots-selected-header-verification.md) remains a
separate offline mathematical check; even its matching result does not confer
independently trusted chain/time. Actual interoperable calendar/native/platform/
fault/security qualification and independent chain authority remain open under
[#260](https://github.com/egohygiene/aniflow/issues/260) and
[Flow #88](https://github.com/egohygiene/flow/issues/88).

Eight isolated library controls, one full v3 synthetic-client integration control
and one CLI parser control are authored, all **NOT RUN**. They cover pending
stamp/exit-one upgrade, old pair/backup preservation, early source-root refusal,
actual evaluated prior-path preservation, unbound/unsupported/unchanged/failed
candidates, legacy strict exit behavior, finite capture/deadline/cancel/guard
controls, private HOME/XDG, published-locator/status rechecks and stale resume.
