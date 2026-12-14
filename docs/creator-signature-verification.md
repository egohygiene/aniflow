# Public creator signature verification

This optional profile prepares exact public statement bytes and independently
verifies a detached signature with an explicitly selected existing OpenSSL 3
tool. It changes no media bytes and grants no creative, ownership, publishing,
certificate-chain or C2PA approval. Consolidated owner #301 retains the remaining scope.

## Prepare, sign separately, then verify

1. Use existing release-evidence retention to seal the completed exact media and
   intended sidecars. Explicitly mark each selected subject public. Keep the
   archive request/subjects.json private: those records contain source locators.
2. Select an existing public X509 certificate and obtain its exact DER SHA256 and
   the SHA256 of its DER SubjectPublicKeyInfo through a separate trusted process.
   The externally selected SPKI fingerprint is the authoritative creator/key ID.
   Labels, release IDs and filenames never look up a key or establish ownership.
3. Fill the preparation request, then write the pathless public statement:

   ```sh
   aniflow delivery creator-signature prepare \
     --request prepare.json --statement /absolute/public/statement.json
   ```

   Preparation copies no private archive documents or credentials. It projects
   only selected already-public IDs/roles/digests/byte counts and earlier public
   parents. Statement bytes use the existing aniflow canonical JSON algorithm.
   The signature covers those exact bytes, including creator/key/certificate,
   algorithm, release/version and every selected media/sidecar digest/count.
4. Sign that exact statement externally, or explicitly use the separate\n   [existing-key source profile](creator-existing-key-signing.md). External signing\n   uses an existing RSA3072 credential with
   PSS, SHA256, MGF1-SHA256 and a 32-byte salt. The public verification profile has no private credentials. Credential generation,\n   import, keychain, passphrase and discovery remain separate unfinished work.
   A signature over a digest string, reformatted JSON or earlier file is different.
5. Assemble the public statement, one canonical DER certificate, raw 384-byte
   detached signature and corresponding completed public subject files. Obtain
   expected statement/certificate/signature/SPKI/tool fingerprints independently,
   then fill the verification request. It needs no private archive or producer
   run, and never adopts a prior verification receipt as cryptographic proof.

   ```sh
   aniflow delivery creator-signature plan --request verify.json
   aniflow delivery creator-signature verify --request verify.json
   aniflow delivery creator-signature run --request verify.json \
     --output-directory /absolute/native-runs
   aniflow delivery creator-signature resume --request verify.json \
     --run-directory /absolute/native-runs/ACTUAL_RUN
   aniflow delivery creator-signature status \
     --run-directory /absolute/native-runs/ACTUAL_RUN
   ```

Plan reads/hashes actual selected files and tools but does not run OpenSSL.
Verify executes the independent public verifier directly with its own process
group. Run/resume use the existing native Pipeline v3 provider/checkpoint owner;
the provider inherits that outer process group. Completed status locates promoted
files by current manifest ID/relative path, then reexecutes OpenSSL over those
actual statement/certificate/signature bytes and current subject files.
Status is therefore an explicit local verification workload, not a receipt-only
read. Incomplete status does not launch verification.

All commands require explicit normalized absolute paths. The OpenSSL executable
and provider executable must be nonsymlink regular files; selected parent trees
and the existing verification_work_directory must be canonical nonsymlink
directories. The verification work directory must be separate from every
original input/tool parent directory tree. Use a separate existing directory
for native runs; a native run parent inside/equal verification work is refused,
and an exact resume root must not overlap it. These conservative checks prevent
failed direct/native invocations from creating members inside original closed
source trees. No command silently selects or clutters a home directory.

## Fixed verification profile

The selected executable SHA256, exact semantic OpenSSL 3 release and exact
observed version line are pinned. LibreSSL, OpenSSL 1.x, PATH discovery,
arbitrary argv/env/providers, PEM certificate bundles and alternate algorithms
are unavailable. The fixed program:

- Rehashes actual statement/certificate/signature/public subjects and optional
  operator denylist; rejects an unknown/private field or positional JSON record.
- Requires exact canonical statement bytes and one round-tripped DER X509 value.
- Extracts the certificate's public SPKI, matches its external DER fingerprint,
  checks RSA3072 and OpenSSL public-key validity.
- Reads exact UTC certificate dates and applies the selected validity policy.
- Independently runs RSA-PSS verification over actual statement.json bytes with
  SHA256, MGF1-SHA256 and salt length32; requires the fixed successful tool exit
  and success output. Wrong key, tampering and unsupported output never succeed.
- Rehashes current original and owned small inputs after verification. Each
  completed status repeats cryptographic verification, not report adoption.

Only the narrow existing isolated process-owner entry sets OPENSSL_CONF=/dev/null
and OPENSSL_MODULES to a fresh owned empty nonsymlink directory. Existing owners
keep their original environment/exit behavior. Null stdin, bounded capture,
guard/cancellation and stop/wait/reaping use the existing process owner.
Configured executable and linked libraries remain trusted code. Their runtime
libraries/default built-in providers are not pinned by executable SHA alone.
This is not an OS sandbox or a new platform/native qualification.

## Time, revocation, rotation and trust

require_current refuses a not-yet-valid or expired certificate at the captured
local observation time and checks again before completion. archival_math_only
may report valid signature mathematics with an expired/future certificate;
it never establishes when signing happened. Local wall clock is not a trusted
timestamp, and an old certificate's current expiry does not prove historical
invalidity or validity.

not_checked states that revocation is not checked. An explicitly pinned canonical
local denylist can refuse selected certificate/SPKI fingerprints. It has an
operator policy ID and bounded issued/expires interval, checked at observation
and completion. A fresh empty local list still establishes only that the selected
key/certificate is not listed in that operator policy. There is no CA/OCSP/CRL,
independent revocation authority or automatic network refresh.

Rotation creates a new SPKI-based creator/key identity. Keep old public
certificates/statements/signatures and external pins for old releases; labels
cannot silently reassign an old identity. Denying an old fingerprint changes
current policy eligibility, not historical signature mathematics. A certificate
is only the selected public-key carrier: self-signed, externally issued and
trusted identity proofs are not conflated. Chain trust, account/domain ownership,
Identity brand applicability and C2PA remain separate unavailable profiles.

## Finite resources and retained output

Requests/statements/certificates/denylist inputs are at most64 KiB; a signature
is exactly384 bytes. Select1–64 nonempty public subjects, each/total within the
explicit limits (absolute maximum1 TiB); actual retained-copy/tool/report scratch
allowance must fit maximum_working_bytes. OpenSSL binaries are at most512 MiB.
The report is at most2 MiB and all working/free-space arithmetic is checked.

One monotonic cooperative budget starts before initial public verification
hashing and is passed through controlled capture, native preparation, OpenSSL,
final hashing and public recheck/status. The existing controlled regular-file
hasher checks between64 KiB reads; the same resolver has an opt-in controlled
file-only entry without changing old planner behavior or identity algorithms.
Tool calls use the remaining budget without serializing elapsed time into
native execution limits. Native v3's frozen semantic execution limits remain
constant so invocation/resume identities stay stable. Existing native runtime
internals keep their own cancellation/timeout ownership; host checks occur at
their boundaries. These controls cannot preempt blocked kernel I/O, impose OS
quotas or reserve disk. Statement preparation separately reuses the existing
archival byte owner and does not claim a new timed archival verification engine.

Native outputs use fixed IDs and final relative paths for statement.json,
certificate.der, signature.bin and private-verification.json. The private report
binds the operation, provider lock and actual verification; it does not serialize
invocation candidate paths as published locators. Public verification records
contain only public subject/key/certificate facts and tool fingerprint/version.
Requests, native plans/reports and status locators remain private local evidence.

The [synthetic request](contracts/examples/creator-signature-request-v1.example.json),
[preparation request](contracts/examples/creator-signature-prepare-request-v1.example.json)
and [statement](contracts/examples/creator-signature-statement-v1.example.json)
use placeholder hashes/files. They are not a genuine certificate, credential,
signature, acceptance receipt or executable demo.
All native/crypto/host checks remain NOT RUN; see the
[validation ledger](validation/aniflow-258-creator-signature.md).


## Explicit encrypted existing-key use

The separate private
[creator-encrypted-signing-request/v1](contracts/creator-encrypted-signing-request-v1.schema.json)
selects the same public verification request and signing-work directory, one
encrypted PKCS8 PEM `key` and a distinct `passphrase` file. Each private
selection contains its normalized absolute file locator and actual SHA-256.
Neither private request type implements Serialize or Debug. Keep the request and
both files in current-user-owned private storage; never bundle their locators,
pins or contents with media/software/public evidence.

```sh
aniflow --output json delivery creator-signature sign-encrypted --request /absolute/private/encrypted-signing.json
```

The SDK is `release_evidence::creator_signature::signing::sign_encrypted`.
Both credentials must be single-link regular nonsymlink current-user files with
owner-only access in a canonical owner-only directory. The passphrase file is
nonempty and at most1024bytes; OpenSSL's file-password source reads its first line.
Use a strong separately protected password; this facade is not a password
generator or OS keystore. Actual encrypted PKCS8 support depends on the selected
pinned OpenSSL3 executable and linked libraries.

No decrypted key, credential copy or password value is written into work/output,
argv, environment, logs or verification records. The only password argument is
a fixed `file:` locator, passed directly as one OS argument; it is private
operational data and is never retained in public/native provider payloads.
The existing strict runner, shared guard/deadline, changed-file/permission
checks and withheld diagnostics remain. Missing/wrong/stale credentials fail;
there is no prompt, empty-password downgrade, alternate key, retry or fallback.

The existing exact statement/public-subject, RSA3072/SPKI/certificate/current-time/
local-denylist checks and independent RSA-PSS verification run before the final
fresh signature is written. Public result/verification contracts remain unchanged.
The legacy `sign` command remains explicitly unencrypted; it is not selected
automatically when encrypted use fails.

Four argument/CLI/wire controls are authored, **NOT RUN**. Actual wrong-password,
wrong-key/certificate, permission/change/interruption, encryption compatibility,
crypto/identity/host/release tests remain final B5/B6 work. Separate requested
credential generation/import/storage lifecycle, public chain distribution,
rotation policy, old-release archival verification and independently proven
identity/C2PA retain their original scopes; encrypted use does not complete them.


The separate [encrypted credential setup](creator-credential-setup.md) now
provides explicit generation/import and private storage, with self-declared
public certificate/SPKI export and documented rotation/revocation/expiry/
old-release policy. It does not create an OS keystore, verified creator identity,
C2PA trust or actual native qualification. Earlier setup-absence notes retain
their historical scope.
