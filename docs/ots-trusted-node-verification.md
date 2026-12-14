# Explicit trusted Bitcoin-node OTS verification

Flow171 A14 source continuation, December14,2026. Optional and separate from
ordinary unsigned exports, offline retention/restoration and calendar stamping.

The existing [selected-header verifier](ots-selected-header-verification.md)
already reobserves actual retained subject/proof bytes, evaluates the OTS path and
checks its Merkle commitment against an exact80-byte header. That result remains
conditional. The new `release_evidence::ots::trusted_node::verify` SDK explicitly
queries one operator-selected trusted local full node for active-chain evidence;
it does not implement a second Bitcoin/OTS/HTTP/process engine.

## Actual trust and scope

The fixed Bitcoin Core28.0 CLI/RPC interface was inspected at immutable commit
[`110183746150428e6385880c79f8c5733b1361ba`](https://github.com/bitcoin/bitcoin/tree/110183746150428e6385880c79f8c5733b1361ba),
including `src/bitcoin-cli.cpp`, `src/rpc/blockchain.cpp` and its
[MIT license](https://github.com/bitcoin/bitcoin/blob/110183746150428e6385880c79f8c5733b1361ba/COPYING).
No upstream code, client, node, credentials or blockchain data was copied,
installed, downloaded, started or queried during this source work.
The adapter-reference revision is a source protocol reference, not attestation
that a selected binary was built from that commit.

At execution, the operator trusts the selected exact `bitcoin-cli` executable,
linked libraries, private deployment and full node's consensus validation.
Actual version output must identify `Bitcoin Core RPC client version v28.0.0`.
The adapter independently compares the node observations with the exact retained
proof/header. This is not an unauthenticated remote gateway or autonomous node
selection. Mainnet status/synchronization observations do not authenticate the
operator or eliminate compromise of the selected trusted node/client.

Bitcoin header `nTime` is a consensus-constrained recorded time. It does not
certify accurate UTC or the node's wall clock. The report distinguishes active
chain anchoring, recorded time, locally observed time and creator ownership.
No timestamp record establishes authorship/rights, media approval or release
qualification.

## Private request and explicit command

Use the [closed private request](contracts/ots-trusted-node-request-v1.schema.json):

- Select an already-matched exact retained subject/proof receipt and raw header.
- Pin one actual existing Core28.0.0 client and one private RPC config by SHA-256.
- Select an explicit loopback RPC port, nonsecret trust-reference ID, at least6
  confirmations, an overall timeout at most120seconds and existing scratch parent.
- Set `acknowledge_loopback_rpc: true` only for the selected actual operation.

The credential file must contain exactly one nonempty `rpcuser` and
`rpcpassword` declaration (blank/comment lines permitted), at most16KiB.
It must be an owner-only single-link nonsymlink regular file in a canonical
current-user-owned private directory. Includes, sections, alternate endpoints,
cookie-file paths, wallet selection and all other config keys are refused.
Keep the request/config, their pins and deployment locations private.

```sh
aniflow --output json delivery proof-verify-trusted-node --request /absolute/private/node-request.json
task proof:verify:trusted-node ANIFLOW_BIN=/absolute/aniflow REQUEST=/absolute/private/node-request.json
```

The Task alias never builds or installs a binary. The operation uses the existing
cleared-environment isolated owner, a new ephemeral private data directory,
fixed literal loopback host/port, finite RPC timeout, bounded captures and shared
deadline/cancellation/current-file guards. Raw private diagnostics are withheld.
No password value is in argv/environment/logs; only a private `-conf=` locator
is passed as one direct OS argument. Nothing sends source media, its digest or
the OTS proof to the node: queries use public block heights/hashes only.

The eight fixed calls observe client version, mainnet genesis, initial chain
status, active hash at selected height, exact raw header, verbose header,
current chain status and a final active-hash recheck. The node must report mainnet,
not initial sync, finite high verification progress, coherent heights, selected
header/time/work and required confirmations. An observed reorg or mismatch fails.
Proof/header/credential/client bytes are reobserved before return.

These sequential RPC observations are not an atomic remote snapshot or a future
reorg guarantee. The selected full node owns consensus. Cooperative file/deadline
checks cannot preempt blocked kernel I/O; logical/capture bounds are not hard RSS
or filesystem quotas. No uncertain query is automatically retried.

## Public result and final acceptance

The [public result](contracts/ots-trusted-node-verification-v1.schema.json)
retains original conditional mathematics, exact subject/proof/header identities,
before/after chain observations, confirmations, recorded block time, actual
client identity, adapter reference, nonsecret trust ID and bounded capture hashes.
It contains no credential values/configuration pins/private deployment paths.
It leaves accurate UTC, creator ownership, native qualification and publication
authority false. Missing, pending or unsupported OTS data remains with the
existing offline/calendar owners and cannot become trusted by selecting a node.

Five protocol/credential/confirmation/CLI controls are authored, **NOT RUN**.
Actual OTS/Bitcoin/calendar interoperability, credential errors, reorg/fault/
cancel behavior, local clock policy and native/host/crypto qualification remain
the final B5/B6 acceptance work. The actual creator identity and qualified release
gates remain separate; optional proof failures do not block clean unsigned output.
