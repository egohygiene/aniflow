# Inert CPU package authoring

This advanced publisher helper builds a catalog declaration from an already
prepared local layout and an actual matching ZIP. It does not create a Python
environment, install dependencies, download models, import Python, acquire a
managed package, generate release assets or publish anything. There is still no
curated ready-to-download CPU runtime row.

```sh
aniflow --output json toolchain managed cpu-package-plan --request /absolute/project/cpu-package.json
```

The closed request contract is
[managed-cpu-package-draft-request-v1](contracts/managed-cpu-package-draft-request-v1.schema.json).
Select explicit disjoint layout_root and archive_file. Metadata declares the
package/version/platform/model/native scale, Python prefix/site-packages/version/
Mac deployment objective, executable, outside-prefix checkpoint, retained license/
notice paths, public artifact URL/source revision and catalog revision.
archive_prefix optionally maps all ZIP members under one explicit root.

Every regular ZIP member must match one surveyed layout file, exact bytes/hash
and mapped name. Structural duplicate/case/path/link/device/size refusals reuse
the existing ZIP owner. Layout links, special files, unsupported paths/depth,
unassigned outside-prefix members, conflicting/missing notices and ordinary
pyvenv.cfg layouts refuse. This uses the existing1GiB archive/member,2GiB installed
and30000 member bounds. Empty CPU prefix runtime files such as __init__.py are
allowed; executables, models/licenses and every legacy provider remain nonempty.
It never changes input bytes or executable modes.

The report contains compact catalog_json and its exact raw UTF8 catalog_sha256,
plus package/archive pins and observed file totals. Save catalog_json exactly,
without changing whitespace or adding a newline, then use the existing pinned
local-catalog reader/managed selector. The proposed public URL is metadata, not
a verified available download or authenticated publisher.

Archive/member bytes and repeated selected file stability are observed only when
this helper actually runs successfully. Its file/member read counters include
a full compressed ZIP allowance; parser/metadata I/O is not syscall-metered.
Cooperative checks cannot hard-preempt kernel I/O or provide an atomic snapshot.
No stdout field is a proof of real model architecture, complete licensing,
relocation, system-library ABI/offline/host/performance/RSS/creative quality.

The publisher still must prepare/review a real self-contained licensed runtime
and official checkpoint, test actual acquisition/native behavior and follow the
final coordinated release gates. These fixtures use wholly synthetic bytes and
cannot qualify or publish a real model. All new tests/compiler/schema/native/
media/model/host/install/release execution remains NOT RUN in this sprint.

## Save an installable local catalog packet

The explicit preparation command writes a new private directory with exact
`catalog.json` bytes, bounded `observation.json` and `receipt.json` last:

```sh
aniflow --output json toolchain managed cpu-package-prepare --request /absolute/project/cpu-package.json --output-directory /absolute/project/.cache/cpu-catalog
```

The directory must be fresh and disjoint from the source layout/archive.
No whitespace/newline editing or extracting an escaped JSON string is needed.
The receipt carries the actual catalog SHA256 and package declaration identity.
An interrupted packet is retained and cannot be silently adopted or overwritten.

## Install the supplied CPU archive without publishing it first

With the same explicit full-layout/ZIP request, this command reobserves actual
bytes, requires the package to match this machine, and uses the existing managed
archive/store owner. It has no network transport:

```sh
aniflow --output json toolchain managed --offline --cache-directory /absolute/project/.cache/aniflow-managed cpu-package-install --request /absolute/project/cpu-package.json
```

It seeds only the exact selected archive in the verified cache, then performs
ordinary offline installation/member/receipt verification. Source layout and ZIP
remain unchanged. The dedicated store must be disjoint from both and must be
new or already owned by Aniflow. Existing corrupt cache/package state refuses
and retains the ordinary explicit repair requirement; immutable IDs cannot be
repointed. No Python/model executable runs and no active selection changes.

Use the receipt's actual catalog hash and package ID with ordinary read-only
commands after the later native verification session:

```sh
aniflow --output json toolchain managed --catalog /absolute/project/.cache/cpu-catalog/catalog.json --catalog-sha256 ACTUAL_CATALOG_SHA256 --cache-directory /absolute/project/.cache/aniflow-managed --offline doctor EXACT_PACKAGE_ID
```

The same catalog/package digest can feed the explicit CPU source configuration.
These are authored source commands, NOT RUN here. They remove manual catalog
escaping, public-upload and cache-seeding work; a real reviewed CPython/PyTorch/
RealESRGAN/BasicSR dependency closure and supported official checkpoint still
have to be supplied. Runtime creation, licenses/redistribution, relocation,
ABI/offline/native/media/quality and release remain separate gates.

## Produce the supplied runtime layout

The separate [offline CPU bundle producer](cpu-bundle-production.md) now provides
source for assembling a full prefix from pinned local CPython/wheel/model/license
ingredients and emitting this owner's ordinary request. It has read-only planning
and separate explicit trusted build authority. It does not run during catalog or
managed preparation. Real production, license/ABI/relocation/native/release proof
remain NOT RUN and no curated public package is added.
