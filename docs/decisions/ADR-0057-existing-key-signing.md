---
id: ADR-0057
title: Explicit existing-key creator signing
status: proposed
proposed: 2026-12-10
approved_by: null
approved_at: null
---

# ADR-0057 — Explicit existing-key creator signing

## Context

The public exact-byte statement and detached RSA-PSS verifier exist. Requiring
an external command for every signing step leaves a production workflow gap.
Private credential handling must remain separate from ordinary media/provider
configuration and public evidence.

## Proposal

Add a separate nonserializable/non-Debug private request for an existing pinned
current-user-owned unencrypted PKCS8 PEM file. Keep owner-only directory/file,
single-link, canonical-path and fresh-output checks. Reuse fixed isolated
OpenSSL3 direct arguments and independent public verification over candidate
and final bytes under a shared deadline. Copy no private key into scratch or
export. Return only public signature and verification data.

## Alternatives and trade-offs

External signing remains available. A managed keystore, encrypted-key/passphrase
handling, keychain, hardware or remote signer needs its own explicit profile and
lifecycle. This finite trusted-file profile does not provide those guarantees.
The selected tool and linked libraries remain trusted local code. Permission
checks do not claim hardened memory or a complete OS/ACL sandbox.

## Consequences and evidence

Key use is an explicit signing command, independent of base media delivery.
Public results establish exact byte/signature math within their existing limits,
not legal identity, certificate-chain trust, trusted time, C2PA or publication.
An interrupted final output is retained as an unaccepted candidate. Existing
files are never adopted or overwritten; ordinary public verification can inspect
a retained candidate independently. All compiler/tests/native/key/crypto/host
and interruption/cleanup qualification is NOT RUN.

## Review triggers

Revisit for actual supported-host/credential observations, accepted keystore
requirements, encrypted keys, trusted chain policy or a demonstrated operational
need. There is no recorded maintainer ratification of this proposal.
