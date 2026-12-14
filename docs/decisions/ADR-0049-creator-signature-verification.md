---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0049"
title: "Public exact-byte creator signature verification"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/258"
pull_request: "https://github.com/egohygiene/aniflow/pull/298"
related: ["ADR-0043"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0049 — Public creator signature verification

## Context

Current retention pins exact completed bytes but explicitly records not_signed
and does not establish creator identity. An OTS candidate is not a creator
signature. Private archive manifests include locators and cannot safely become
the public signed statement.

## Decision

Project only explicitly selected already-public retained subjects into a closed
canonical pathless statement. Bind release/version, SPKI-based creator/key ID,
certificate fingerprint, fixed algorithm and ordered subject digests/counts.
Keep signature/certificate/verification sidecars outside the signed statement,
so no self-digest or cyclic signature/manifest subjects occur.

Implement a real independent public-only verifier with exact external statement,
certificate, SPKI, signature and tool pins. Reexecute fixed OpenSSL3 RSA3072/PSS,
SHA256/MGF1-SHA256/salt32 over actual statement bytes; check DER/SPKI/key/dates
and every corresponding public subject. Require current bytes before/after.
Use the existing guarded isolated process owner and native v3 checkpoint owner,
not a crypto implementation, generic command engine or new media workflow.

Private keys, generation/import/signing/keychain/passphrase/C2PA have no request
or CLI representation. Certificate identity is self-declared, chain trust is not
validated, signing time is not established and local revocation policy remains
operator-selected. Current expiry is distinct from signature mathematics.

## Alternatives considered and rejected

Unsigned declaration/file presence does not verify a signature. Signing a private
archive manifest leaks locators. A display label cannot select a key. Reusing a
stored success report avoids checking current bytes. Treating self-signed
certificates, trusted identity and C2PA as interchangeable overstates authority.
A new crypto or process engine would compete with existing owners.

## Consequences and tradeoffs

Verification is optional and changes no completed media. Explicit canonical
source/work/tool roots and finite byte/working/time policies can refuse unsafe
or oversized work. Direct verify and completed status execute local OpenSSL.
One cooperative monotonic budget flows through controlled observations; native
semantic execution limits remain stable for checkpoint identity. Existing v3
runtime boundaries, blocked I/O and linked-library trust retain their limits.
The fixed empty OpenSSL config/module directory constrains ambient discovery,
but the configured executable/linked libraries are trusted code, not sandboxed.

## Implementation and evidence links

See [usage](../creator-signature-verification.md),
[validation scope](../validation/aniflow-258-creator-signature.md), source pins
3f77839/d349ebe/f1fdbc05/10fa516 and the coordinated process blob
e1ec34a9db51ea78080be3b1f57260a47628fab0. Nine closed local contracts and
twenty controls are authored; all compiler/tests/crypto/native execution is
NOT RUN. Local wire IDs are not organization contract registrations, so
affected_contracts remains empty. This proposed record follows Hygiene policy
1.2.0 at a05b14f8b9e2772124f879f818e09a911e996ad8; no approval is inferred.

## Replacement or exit strategy

Add a new explicit profile before supporting another algorithm, certificate
trust authority, private credential operation, external identity proof, C2PA
or online revocation. Retain old public certificates/statements/signatures and
fingerprints after key rotation; labels never reassign old SPKI identity.

## Follow-up work

#258 remains open for separately requested private credential setup/signing,
key lifecycle/trusted identity and intended-host qualification. Existing clean
unsigned delivery does not depend on optional proof execution. Final Flow #88
retains native/release/operator verification. ADR0049 is proposed/null approval.

## Encrypted existing-key continuation — December14,2026

A distinct private creator-encrypted-signing-request/v1 selects one encrypted
PKCS8 PEM key and one current-user-owned owner-only pinned passphrase file.
Neither request is serializable/debuggable. Existing original-protection,
time/space, strict OpenSSL isolation, SPKI/certificate/current-validity/local
denylist, exact RSA3072-PSS and independent verifier ownership remain unchanged.
A direct file: locator carries no passphrase value, prompt or fallback.

No decrypted key or passphrase file is copied into work/public manifests,
generic provider payloads or returned signing/verification evidence.
The original unencrypted contract remains available explicitly. This adds
encrypted use, not key generation/import, an OS keystore, chain/identity trust,
C2PA, signing-time proof or actual cryptographic qualification. Approval is null.

## Separate encrypted setup continuation — December14,2026

A new explicit setup request may generate RSA3072 or import one encrypted PKCS8
key into a new private credential directory. It selects an existing private
passphrase file, exact OpenSSL3 identity, finite resource bounds, an explicit
self-declared creator label and certificate lifetime at most365days.
Fixed encrypted rewrapping uses PBES2 AES256-CBC, PBKDF2-HMAC-SHA256 with600000
iterations and inspected native ASN.1 metadata. Generated bootstrap and imported
scratch remain encrypted; no plaintext key is captured or persisted.

The resulting leaf certificate, SPKI and nonsecret public record retain key
fingerprint and actual certificate interval, distinct from external identity/
chain/C2PA/signing-time trust. Public distribution selects only those files,
never the credential directory, private-key receipt or input passphrase.
Actual encryption/crypto, native RNG, lifecycle/rotation/revocation/backup and
host/storage qualification remains required. No setup/identity operation was
performed or ADR approval granted by source authoring.
