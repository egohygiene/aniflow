# Offline CPU runtime bundle production

Source checkpoint under [Flow #88](https://github.com/egohygiene/flow/issues/88).
**No producer, compiler, tests, schema engine, package manager, interpreter,
model, media, dependency install or release command was run while authoring.**
There is still no curated ready-to-download CPU package row.

The publisher helper `scripts/build-cpu-bundle.py` supplies the production step
before [CPU catalog authoring](cpu-package-authoring.md). It assembles a complete
runtime from ingredients instead of requiring an already installed prefix.
It never fetches a URL, loads a model, installs into the managed cache or publishes.

## Lock and review ingredients

The closed [recipe](contracts/cpu-bundle-recipe-v1.schema.json) selects:

- One relocatable complete CPython 3.10–3.12 `.tar.gz`, exact version/prefix,
  SHA256, byte count, source revision and retained license files. A venv with an
  external base is unavailable. Archive-internal file links are materialized as
  ordinary files; absolute/escaping/cyclic links and special members refuse.
- One exact pip bootstrap wheel and an explicit full target-matching wheel
  closure. Every wheel has exact name/version/file/hash/bytes/source/license
  declarations. Current worker APIs require Real-ESRGAN 0.3.0, BasicSR 1.4.2,
  stable PyTorch >=2.6,<3, torchvision, numpy and OpenCV. Transitive dependencies
  must also be locked. Native/platform wheels and any upstream sdist-to-wheel
  work must be supplied/reviewed separately.
- An explicitly selected official `realesrgan_x2plus` native 2x or
  `realesrgan_x4plus_anime6b` native 4x checkpoint, retained outside the prefix.
- Immutable package/catalog metadata and a declared exact current target.
  macOS carries its explicit minimum deployment objective.

The [inert template](contracts/examples/cpu-bundle-recipe-v1.template.json)
deliberately has invalid placeholder hashes and missing real dependency closure.
Its macOS target/example versions do not qualify any Mac or package. Replace
every placeholder with reviewed observed artifacts. No network/index resolver,
moving package choice, fake public asset or invented digest is used.

Every ingredient requires retained license/notice declarations; generated
`license-inventory.json` relates actual retained file hashes to source/revision.
This is an inventory, not a legal/redistribution approval. Source URLs/revisions
are declarations, not authenticated publisher evidence.

## Read-only planning

For the later explicitly scheduled production session:

```sh
python3 scripts/build-cpu-bundle.py --recipe /absolute/publisher/recipe.json --ingredients-directory /absolute/publisher/ingredients --output-directory /absolute/publisher/new-build
```

Planning reads/pins local ingredients and archive inventories, validates finite
layout/closure/version/model metadata, and declares a conservative disk floor.
It checks one bounded distribution metadata directory in every wheel, including
the pip bootstrap, and requires the actual Name/Version to match its lock.
Required WHEEL/core metadata, duplicate identity fields, tags, links/special
members and finite inventories are checked without importing dependency code.
The exact private copied wheels are checked again before trusted execution.
Tags remain declarations; pip and later native qualification own compatibility
and complete dependency closure.

It creates no output directory and executes no dependency. This is not a disk
reservation, memory/ABI observation or native inference proof.

## Explicit trusted build

This separate publisher action executes selected interpreter and pip code in a
fresh private workspace. It is ordinary trusted dependency execution, not a
process/network sandbox. It must be run only after reviewing actual ingredients:

```sh
python3 scripts/build-cpu-bundle.py --recipe /absolute/publisher/recipe.json --ingredients-directory /absolute/publisher/ingredients --output-directory /absolute/publisher/new-build --build --acknowledge-trusted-dependency-execution
```

The producer requires the exact current OS/architecture, snapshots each exact
ingredient, materializes the full CPython prefix, and invokes the pinned bootstrap
with `-I -S -B`. The wheel operation uses `--no-index --no-deps --require-hashes
--only-binary=:all: --no-compile`; no sdist/build hook or dependency discovery is
allowed. A separate offline pip metadata check refuses missing/conflicting
dependencies. No worker import/inference/model loading is performed.
External stdout/stderr is discarded; exact argv/exit records and partial workspace
are retained. Deadlines bound each of the two dependency calls.

The fixed import-only profile retains generated console scripts/bytecode only in
the private build tree. Runtime wheel RECORD entries are regenerated against
retained files; omitted generated entries and the normalization rule are recorded.
The native worker uses its explicit site with `-I -S -B`, and needs no generated
console scripts. This is not a general-purpose pip/console installation.

The producer assembles the external checkpoint/licenses, inventories current
regular files and writes a sorted ZIP_STORED archive with fixed 1980 timestamps
and normalized executable modes. This avoids compression/version, source-mtime
and generated-console staging-path drift. Reproducibility is **source intent**,
not an executed observation. The existing1GiB archive,2GiB installed and30000
member bounds remain; oversized packages refuse rather than weakening the store.
Input and output roots are disjoint; failures preserve their private tree and
cannot be resumed/adopted automatically.

## Return to existing package owners

Production emits `cpu-package-request.json`, an ordinary
`aniflow.managed-cpu-package-draft-request/v1`, with exact layout and ZIP.
`production-receipt.json` is written last with actual archive/request/inventory
pins and false qualification/install/publication flags. The existing owner must
independently reobserve them:

```sh
aniflow --output json toolchain managed cpu-package-plan --request /absolute/publisher/new-build/cpu-package-request.json
aniflow --output json toolchain managed cpu-package-prepare --request /absolute/publisher/new-build/cpu-package-request.json --output-directory /absolute/publisher/new-catalog
```

Later local installation uses the existing explicit offline managed command from
the authoring guide. No installer/extractor/cache engine is duplicated here.
Actual real ingredients, relocation on supported hosts, system-library ABI,
offline runtime/import/inference, memory/storage, full license review, model
quality, packaging/acquisition and coordinated releases remain final gates in #88.
CPU spatial does not imply GPU-free RIFE interpolation.

Authored synthetic controls cover archive link confinement, aliases, exact local
ingredient changes, separate build acknowledgement, staging-independent RECORD
normalization and deterministic ZIP bytes. All are **NOT RUN**.
