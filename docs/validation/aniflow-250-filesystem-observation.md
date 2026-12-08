# #250 read-only filesystem observation checkpoint

Base source: `4da91b89cd158d656606da58853a3a4ea2c7fbcd`, after #273.
The declared planner remains unchanged except for a separate public child
module export and a clarifying module comment. Its input/report labels,
conditional claim handling, false native/processing flags and arithmetic stay
authoritative for that pure calculation.

## Scoped source

`storage_preflight::filesystem::observe` constructs an opaque in-memory
snapshot for one to eight prospective placement directories. `report()`
exposes path-free delivery data; `compare()` requires one demand per role.
There is no public constructor or deserialization/adoption path for snapshots.

Existing canonical ancestor checks, read-only leaf-no-follow directory
descriptors, inode/device binding and two complete placement inspections keep
observed instability separate from successful capacity snapshots. Missing tails
do not cause directory/log/lock creation. Existing components that are
symlinks, files or unavailable remain structured unknowns. Cancellation is an
execution-category failure, rather than an input error.

The cache owner now exposes an internal descriptor variant. Both variants use
the same checked Unix `blocks_available × fragment_size` arithmetic and
overflow message. The existing path-based cache function still performs its
same path `statvfs` query; admission conditions, lifecycle and mutations are
unchanged. Safe `fstatvfs(&File)` is present in locked nix 0.31.3; no Cargo,
lockfile, unsafe-code, shell or new dependency change is introduced.

Unix `st_dev` groups actual logical-filesystem aliases during the snapshot.
Availability is the minimum across both samples for every grouped role.
Conditional comparison sums fresh logical allowances and applies one maximum
remaining-headroom floor per group using checked arithmetic. Unknown roles
have no zero/available-capacity fallback. There is no global all-fits/admission
flag or checkpoint credit.

## Authored controls

Fifteen methods are authored; fourteen apply to Unix and six to non-Unix:

- Shared capacity versus summed fresh demand, maximum reserve, minimum sample,
  unknown roles, exact role coverage and overflow refusal.
- Bounded roles/paths, raw dot/control rejection and nonexistent Unicode/spaced
  directories with no-created-state and original-byte preservation.
- Actual same-device grouping, leaf/ancestor/dangling symlink and file refusal.
- A private between-pass seam injects actual directory/inode replacement,
  missing-ancestor creation and cancellation. The public owner supplies an
  empty closure. Original fixture bytes remain separate from generated state.
- Serialized/debug report path privacy and structured unsupported non-Unix
  behavior. Pure arithmetic fixtures are explicitly synthetic capacities.

Two closed output schemas and contract-checker registrations are authored.
Their identifiers are absolute logical locations, their references are local,
and role filters use a negative invalid-character class so trailing controls
are not admitted by end-anchor behavior.

Intended focused commands on a working executor:

```sh
cargo test --locked --lib upscayl_recovery::storage_preflight::filesystem
cargo test --locked --lib upscayl_recovery::storage_preflight
python3 -B scripts/check-contracts.py
```

## Evidence limits and retained scope

Compiler, unit tests, formatter, Clippy, Python/schema-engine, actual no-write,
native/Mac/media/provider/GPU and hosted qualification are **NOT RUN**. Static
source/API, JSON/reference and exact remote member/mode review are narrower
evidence; no test method is reported as passed.

The observation is not measured physical allocation, a temporal peak,
underlying shared-pool identity, a quota check or a reservation. Distinct
APFS/btrfs/network device identities may compete for one backing pool, and
concurrent consumers can invalidate snapshots. Metadata/query counts impose
no hard kernel/network-filesystem wall-time bound. Descriptor binding and
visible-path checks do not establish global OS containment.

Source inspection, compatible checkpoint reconstruction, reserve enforcement
during actual work and full native/Mac/GPU/resume/fault/quality acceptance stay
with #249/#250/#212. Closed #64 remains historical; flow #88 stays last. ADR-0029
is proposed with null approval. No source/model acquisition, real media,
provider call, paid/hosted dispatch, key/license selection, release/tag, upload,
publication or human lifecycle disposition occurs.
