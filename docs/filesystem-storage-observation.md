# Read-only placement filesystem storage

`upscayl_recovery::storage_preflight::filesystem` observes prospective local
workspace/output directories independently of source probes, extracted PNGs,
models and native media processing. It creates no directories, state, logs,
locks or candidates, and scans no directory contents or media.

The API is a separate observation layer. Existing
`storage_preflight::estimate` requests/reports keep their declared-input labels,
unknown measured fields and false processing/native flags.

## Compose the owner

```rust,no_run
use aniflow::CancellationToken;
use aniflow::upscayl_recovery::storage_preflight::filesystem::{
    Demand, Placement, observe,
};

let observation = observe(
    &[
        Placement {
            role: "workspace".into(),
            directory: "/canonical/project/new-workspace".into(),
        },
        Placement {
            role: "output".into(),
            directory: "/canonical/project/new-output".into(),
        },
    ],
    &CancellationToken::default(),
)?;
let comparison = observation.compare(&[
    Demand {
        role: "workspace".into(),
        additional_bytes: 8_000_000_000,
        minimum_free_bytes: 500_000_000,
    },
    Demand {
        role: "output".into(),
        additional_bytes: 2_000_000_000,
        minimum_free_bytes: 500_000_000,
    },
])?;
assert!(!comparison.processing_authorized);
# Ok::<(), aniflow::Error>(())
```

The example is authored and not executed. Replace the paths with selected
canonical placement directories; the prospective leaves may be absent.

There are one to eight unique role IDs, each a bounded lowercase ASCII token.
Paths must be absolute UTF-8, at most 4,096 bytes and 512 components, without raw
dot/parent components or Unicode control characters. Spaces and Unicode names
are supported within that profile. Unknown bytes are not normalized into a
different path.

On Unix, existing components must be directories rather than symlinks or
special files. A missing suffix uses the nearest observed canonical existing
directory. A dangling symlink is unavailable, not a missing-directory fallback.
A noncanonical existing ancestor is refused. macOS aliases such as `/var`
may point elsewhere; explicitly select their canonical parent before composing
the request. This is not executed Mac qualification.

A read-only `O_DIRECTORY | O_NOFOLLOW` descriptor binds the observed directory
inode/device. The existing cache storage owner supplies the same checked
`f_bavail × f_frsize` availability policy through safe descriptor-based
`fstatvfs`. It reports writer-available bytes, not total free blocks,
purgeable space or physical allocation.

Two complete placement inspections retain the first directory descriptors and
compare canonical ancestor, device, inode and missing suffix identity. Observed
changes produce an unavailable role. Cancellation is an execution-category
failure. Per-role path/filesystem failures remain structured unknowns; no
missing/unsupported capacity becomes zero or an available fallback.

## Group and compare correctly

Actual Unix `st_dev` groups roles that observe the same logical filesystem.
Different path strings do not grant duplicate capacity. All samples for an
observed group contribute one minimum available-byte value; the maximum and
sample count remain visible as observation context.

Supply exactly one `Demand` per requested role. Additional fresh logical
allowances are summed with checked arithmetic per observed filesystem.
`minimum_free_bytes` means a remaining-headroom floor, so the maximum selected
floor is applied once to the group rather than summing one reserve per alias.
Overflow or mismatched roles is refused.

Each group reports its conditional allowance comparison, headroom and
shortfall. Unavailable roles remain listed separately. There is no global
all-fits/admission flag. Caller demand is neither observed allocation nor
validated resume credit; already allocated bytes are not silently added to
new free-space demand. Existing owners retain exact reuse and work admission.

A source-entry wrapper can keep the declared planner's logical role IDs and
`available_bytes: null`, then compare those role allowances against this
independent observed layer. This avoids misleading independent free-space
comparisons when multiple declared roles share one actual filesystem.

## Snapshot and privacy limits

`Observation` has no public constructor or deserialization route. Its
`report()` returns copyable path-free data; `compare()` uses the opaque
in-memory observation. A copied or serialized report cannot be adopted as a
new owner snapshot. Both output schemas reject additional fields.

Serialized/debug reports exclude requested paths and canonical ancestors.
Roles and temporary host-device identities remain, so report delivery should
still use the selected operator/private channel. Device IDs are local snapshot
identifiers, not stable global or hardware identities.

`st_dev` grouping does not identify underlying physical pools. Distinct APFS
volumes, btrfs subvolumes, network mounts or other devices may share capacity.
Quotas, per-mount views and concurrent consumers can change availability. The
minimum sampled value is conservative context, not a reservation or guarantee
that processing can finish.

Bounded path/query counts impose no hard wall-time bound on kernel or network
filesystem calls. Leaf no-follow flags, descriptor identity and visible-path
rechecks do not constitute an OS sandbox, global path containment or a path
reservation. Native owners must recheck their own limits when processing.

Non-Unix hosts return structured unsupported roles without querying capacity.
No platform row is qualified by this implementation. Source scanning,
checkpoint reconstruction, physical allocation, low-space enforcement,
full-video native/GPU work and actual output acceptance remain separate owners.

## Validation

Fifteen controls are authored across platform profiles: fourteen apply to Unix,
six to non-Unix. They cover same-filesystem aggregation, sum/max reserve math,
unknown and overflow behavior, raw path bounds, prospective Unicode paths,
symlink/file refusals, actual inode/ancestor replacement, cancellation,
no-created-state/source preservation and serialized path privacy. All are
synthetic; private arithmetic fixtures are not real capacity observations.

Intended focused command on a working executor:

```sh
cargo test --locked --lib upscayl_recovery::storage_preflight::filesystem
```

Compiler, tests, formatter, Clippy, schema-engine and native/no-write execution
are **NOT RUN**. Source inspection is narrower evidence. See
[the checkpoint record](validation/aniflow-250-filesystem-observation.md).
#250/#249 and #212 retain their original acceptance; flow #88 remains last.
