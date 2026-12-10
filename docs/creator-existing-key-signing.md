# Explicit existing-key creator signing

This experimental source profile signs the exact canonical public statement
with one explicitly selected existing RSA3072 key, then runs the independent
public verifier over the candidate and again over the freshly written output.
It reuses the fixed OpenSSL3 process owner, RSA-PSS/SHA256/MGF1-SHA256/salt32
profile and existing statement/subject/certificate/clock/revocation checks.
Unsigned media workflows remain independent.

```sh
aniflow delivery creator-signature sign --request /absolute/private/sign-request.json
```

The private request has schema`aniflow.creator-signing-request/v1`, a
`verification` record using the existing public verification request,
`key: {file, sha256}`, and`signing_work_directory`. The verification record
selects the future signature filename, sets`signature_sha256` to64zeroes,
and uses`validity: require_current`. That sentinel is a request for a new
signature, never a claim about actual signature bytes. The output must not
already exist. Obtain key/tool/statement/certificate/SPKI/subject pins from
your actual selected files; example hashes are not evidence.

Use separate existing normalized absolute directories for public inputs, key,
signing scratch, independent verification scratch, and final signature output.
The key and its parent must belong to the current user, permit no group/other
access, and have one regular nonsymlink file link. Only unencrypted PKCS8 PEM
with an explicit selected digest is supported. There is no passphrase prompt,
credential discovery, secret environment payload or alternate signer fallback.
Key material is never copied into scratch, serialized into a result, or added
to provider configuration/bundles. The tool opens the selected private file;
this trusted local process boundary is not an OS sandbox or hardened keystore.

Every native command uses direct fixed arguments and a cleared/isolated
OpenSSL environment. Public certificate canonical DER/SPKI/RSA3072/current
validity and selected local denylist are checked before signing. Key public
SPKI must match the externally selected certificate. Original/key/tool/private
public-snapshot bytes remain current across the operation's shared deadline.
Signature output is384bytes and uses create-new writing.

The final file remains a candidate if an interruption or later check fails.
Existing output is never adopted or overwritten on retry. Choose a fresh
destination, or independently verify the retained file using the existing
public verification request with its observed actual signature digest.
Successful output contains public signature/verification data, no key path or
private-key digest. A verifier result still carries self-declared identity,
unvalidated certificate chain, local-clock policy and no trusted signing time,
C2PA, ownership, native qualification or publishing authority.

Credential generation/import, keychain/passphrase support, rotation management,
independent identity/chain policy, invisible watermark selection and trusted OTS
remain under #301. This checkpoint implements selected existing-file signing;
it does not complete that broader issue.

**NOT RUN:** compilation, all controls, real OpenSSL/key/certificate/signature,
wrong-key/expiry/revocation/native/Mac/cancellation and cleanup qualification.
Three additional request/permission/link/change/argv controls are authored using
inert bytes. No credential was read, created, imported or used in this sprint.
Review the [proposal](decisions/ADR-0057-existing-key-signing.md) before use.
