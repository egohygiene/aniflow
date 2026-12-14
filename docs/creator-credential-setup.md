# Separate encrypted creator credential setup

Flow171 A12 source continuation, December14,2026. The command must be selected
separately; ordinary video/signature verification never creates credentials.

```sh
aniflow --output json delivery creator-signature setup-credentials --request /absolute/private/setup.json --output-directory /absolute/private/new-credential-set
```

The public SDK is `release_evidence::creator_signature::credentials::setup`.
The [private request schema](contracts/creator-credential-setup-v1.schema.json)
selects `source.kind: generate` or `import_encrypted` with one explicit
current encrypted-PKCS8 key/file digest. It also selects one existing private
passphrase file, exact OpenSSL3 executable/version line, a self-declared creator
label, certificate lifetime1..365days and finite time/storage/free-space bounds.
Imports use the selected same passphrase for decrypt/rewrap; this is not an
automatic password-change, credential-discovery or OS-keystore operation.

The request and key/passphrase types are not serializable/debuggable.
Input credentials must be current-user owner-only single-link regular files in
canonical private directories. Passphrase files are nonempty, at most1024bytes;
OpenSSL file-password sources read the first line. Choose and separately protect
a strong password. This command does not generate, display, copy or recover it.

## Retained private and public material

The fresh credential directory is owner-only and contains:

- `private-key.pem`: encrypted PKCS8 RSA3072; keep private and backed up.
- `public-key.der`: SubjectPublicKeyInfo; SHA-256 is the authoritative key ID.
- `certificate.der`: a self-signed non-CA digital-signature leaf certificate.
- `public-record.json`: nonsecret SPKI/certificate identity, label, validity,
  selected encryption metadata and tool identity, with qualification/trust limits.

**Never distribute the whole directory.** Select only public SPKI/certificate/
record copies through the existing explicit public-sidecar/bundle operations.
Private key bytes, passphrase values, input credential locators and their pins
never enter the public record or generic provider payloads. Setup's returned
directory is private operational data, not a media/software-release artifact.

## Native profile and limitations

All OpenSSL calls use the existing strict isolated owner with empty configuration/
module policy, bounded captures, shared deadline, current-file guards and private
diagnostics. No shell string, prompt, cloud fallback or alternate key is used.

Generate creates an encrypted bootstrap key; import copies an already encrypted
key into ephemeral owner-only work. Both rewrap into PBES2/AES256-CBC with
PBKDF2-HMAC-SHA256 and600000iterations before retention. Native ASN.1 metadata
must match those algorithms/iterations and an observed8..64byte salt; a supported
explicit256-bit derived-key-length field is permitted. OpenSSL3's native default
salt generation is retained, and its observed length is recorded rather than
promised as16bytes. Native key mathematics, RSA3072 public identity, canonical DER
certificate, certificate/SPKI join and current validity are checked.

No plaintext private-key file or passphrase copy is created. OpenSSL necessarily
uses decrypted material in its private process memory. The encrypted generated
bootstrap can use OpenSSL's native initial KDF defaults before rewrapping; it is
never retained as the selected key. Ephemeral encrypted scratch must close before
successful return. Filesystem deletion is not secure erasure or a backup policy.
Actual RNG/encryption/native compatibility and storage/backup review remain
required. On partial failure, preserve/inspect the fresh private output before
deciding cleanup; the command never retries or adopts an existing directory.

## Identity and lifecycle

The certificate proves no account, domain, organization, rights or C2PA identity.
Its label is self-declared; the SPKI fingerprint is authoritative. External
identity/chain approval and actual signing-time proofs remain independent.

Rotation creates/imports a deliberately selected new key and preserves previous
public certificates, SPKIs, exact signed statements/signatures and timestamps.
A new label is not an automatic replacement lookup. Explicitly select the new
SPKI for future signing. Use the existing canonical
`creator-signature-denylist/v1` policy for old key/certificate revocation, with
a genuinely reviewed policy ID/issued/expiry interval and exact revoked
fingerprints. A local denylist is an operator-selected policy, not an online CA
revocation/ownership service.

Verify old releases against their original exact public subjects and key/cert
pins. The existing RequireCurrent versus ArchivalMathOnly validity policy
distinguishes current certificate validity from historical signature mathematics;
an expired certificate alone neither erases a valid old signature nor establishes
a trusted original signing time. Do not invent a backdated approval or timestamp.
Keep protected backups until their actual recovery/lifecycle policy is tested.

Use [sign-encrypted](creator-signature-verification.md#explicit-encrypted-existing-key-use)
with the exact current protected key/passphrase and independently selected public
verification request. No key availability or successful setup approves a media
release. A clean unsigned export remains independent.

Three label/KDF/CLI controls are authored, **NOT RUN**. Actual generation/import,
wrong-password/key/cert, permission/change/interruption, native entropy/encryption,
rotation/revocation/expiry/old-release/backup and host/crypto qualification remain
B5/B6 work. No credential operation was performed during this source sprint.
