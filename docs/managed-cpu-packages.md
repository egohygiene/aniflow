# Managed CPU packages

CPU is a distinct managed provider, cpu_realesrgan, with backend cpu. It uses
the existing exact archive/member/store/receipt/retention engine. It never
pretends to have NCNN parameter files or inherits a Vulkan package.

A selected package contains a full nonsymlink CPython3.10–3.12 prefix, every
declared runtime/dependency/metadata/license/notice file, exactly one supported
official PyTorch checkpoint outside that prefix, exact URLs/lengths/SHA-256 and
a retained license inventory. cpu_profile declares prefix, site_packages,
python_version and the selected macOS minimum-major objective when applicable.
The original archive <=1GiB, installed <=2GiB, file <=1GiB and <=30000 member
bounds remain unchanged; larger bundles are refused. Use a minimal reviewed CPU
runtime, not CUDA wheels. Archive layout cannot establish relocation, ABI,
complete licensing or native availability.

The compiled catalog has **no curated CPU package**. No source metadata invents
a release asset, digest, supported host or distribution permission. A separately
reviewed custom local catalog may select real immutable CPU archives; the same
store can then install/cache/verify them. Final actual cohort/CPU artifacts and
intended-host/quality/redistribution qualification remain existing release work.

## Explicit catalog selection

The ordinary toolchain managed interface now accepts an optional local --catalog
and mandatory paired --catalog-sha256. It reads pinned inert policy data; no
catalog is fetched over the network. Omitting both retains the compiled catalog
and all legacy package identity/serialization.

Proposed source command shape:

    aniflow --output json toolchain managed --catalog /absolute/catalog.json --catalog-sha256 ACTUAL_CATALOG_SHA256 plan EXACT_PACKAGE_ID
    aniflow --output json toolchain managed --catalog /absolute/catalog.json --catalog-sha256 ACTUAL_CATALOG_SHA256 --offline install EXACT_PACKAGE_ID

Offline/no-download can install only currently verified installed/cached bytes.
An explicitly permitted install may fetch only the catalog's bounded pinned
public upstream artifacts through the existing downloader. Read-only plan,
doctor and list do not create a store or run a tool. Installation is not Python
execution, backend qualification or media approval.

CPU source selection and frozen recipe integration follow in the dependent
drafts. The legacy NCNN role resolver refuses CPU; it cannot fabricate .param/
.bin paths. All build/tests/schema/native/package/model/install execution in
this source sprint remains NOT RUN.

## Publisher authoring helper

The [CPU package authoring guide](cpu-package-authoring.md) now describes a
read-only local-layout/ZIP helper over the same managed archive/member rules.
It generates actual byte pins and complete regular-file inventory, including
empty CPU prefix runtime files, without creating a store/install or executing
Python. Byte correspondence is separate from publisher/license/relocation/
native/quality evidence; no curated bundle or release row is manufactured.
