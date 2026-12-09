# Verify retained OTS commitments against a selected Bitcoin header

Use `release_evidence::ots::header::verify_retained` or the thin CLI:

```sh
aniflow --output json delivery proof-verify-header --request selected-header.json
```

Start with the [inert request example](contracts/examples/ots-selected-header-request-v1.example.json).
Supply an existing retained subject/proof pair and its externally known receipt
SHA-256. Select the exact raw 80-byte Bitcoin header file, its ordinary file
SHA-256, the expected Bitcoin display-order block hash and the intended height.
The example paths and repeated-letter hashes are placeholders, not evidence.

## What is actually checked

The existing [retained inspector](retained-ots-inspection.md) rehashes the real
copied subject and proof against the external receipt. Its existing bounded OTS
parser evaluates the supported operations from the subject digest. A saved
loose report, caller-selected acceptance flag or a header hash alone is not used
as proof authority.

This profile reads only an exact regular nonsymlink 80-byte header. It checks
its file hash and reverse-display-order double SHA-256 Bitcoin block identity.
For an evaluated Bitcoin attestation at the explicitly selected height, the
resulting OTS commitment must equal the header's raw serialized Merkle-root
bytes. Its commitment SHA-256 must also match. The report retains the exact
matched operation-path digest, proof/subject identities and parsed header nTime.
The pair and header are reobserved before returning. No file is written or
rewritten; the original opaque receipt keeps its historical unverified state.

The [closed request](contracts/ots-selected-header-request-v1.schema.json) and
[report](contracts/ots-selected-header-verification-v1.schema.json) distinguish:

- matches_selected_header: at least one actual evaluated path joins the selected
  header's Merkle root, height label and independently supplied block hash;
- no_header_selected: a supported subject-bound Bitcoin proof has no selected header;
- pending_calendar: only a pending calendar claim is available, without submission
  or calendar authenticity being observed;
- no_bitcoin_attestation and no_attestation_at_selected_height;
- merkle_root_mismatch, subject_mismatch and proof_unsupported.

Malformed/truncated/oversized proof input, invalid header size or pins, changed
members, cancellation and unsafe paths use the existing typed error contract.
Unsupported format is separate from a universally invalid OTS document.
Setting header to null performs no header-file read and cannot establish a match.

## Authority remains conditional

matches_selected_header means verified against these selected header bytes.
A block hash and height supplied together do not authenticate main-chain
membership, network selection, proof of work, consensus, confirmations or a
height-to-header index. Height is not encoded in the 80-byte header. Header
nTime is a parsed, source-reported integer; no independently trusted UTC or
existence time is established by this profile.

Every report retains timestamp_state
not_verified_against_independently_trusted_chain, chain_verification
not_performed, ownership not_established and archival-only producer acceptance.
There is no request flag that grants chain verification, ownership, creator
identity, rights, creative approval or publication authority. Current native
producer acceptance is not recreated from archived bytes.

The report omits local paths and raw subject/proof/header content. Its selected
hashes, heights and time field are still evidence chosen by the caller, not an
automatic public posting handoff. No calendar/node query, subprocess, key,
wall-clock trust or new cryptographic primitive is introduced. Existing sha2
and the OTS parser remain the calculation owners.

## Source review and later qualification

Eight library controls and one CLI parser control are authored, NOT RUN.
A fixed public Bitcoin genesis header vector covers byte order, double hashing,
Merkle layout and nTime. Separate synthetic retained fixtures use deliberately
untrusted non-PoW headers and an actually evaluated SHA-256 proof path; they are
not historical Bitcoin timestamps. Other controls cover missing/unsupported/
pending/wrong subjects, changed pins/heights/Merkle roots, exact membership,
restoration, cancellation and refused trust flags.

Compiler, formatting, Clippy, tests, official schema/continuity engines,
native/interoperability and security/platform qualification remain NOT RUN:

```sh
cargo test --lib release_evidence::ots::header
cargo test --bin aniflow cli::delivery::tests::selected_header_verification
cargo fmt --all -- --check
./scripts/check-product-names.sh
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
python3 scripts/check-contracts.py
./scripts/smoke-test.sh
git diff --check
```

The actual calendar stamp/pending/upgrade lifecycle and independently trusted
chain verification remain in [#260](https://github.com/egohygiene/aniflow/issues/260).
Creator certificates/signatures remain separate in
[#258](https://github.com/egohygiene/aniflow/issues/258).
Final qualification and historical failure limits remain with
[flow #88](https://github.com/egohygiene/flow/issues/88).
