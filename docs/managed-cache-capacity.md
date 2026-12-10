# Include the selected managed cache in resource review

```sh
aniflow --output json video prepare-source resources --request /absolute/private/request.json --output-directory /absolute/project/.cache/flow/passionate --include-managed-cache
```

The flag explicitly adds store-owned archive/staging/version/root-metadata
demand to the existing workspace and validator temporary filesystem comparison.
It reads current selections/receipts and runs the existing bounded source scan;
it never downloads, creates a store/run, repairs, deletes or reserves storage.
Without the flag, the legacy report serialization/effects are retained.

The store downloads into staging and renames into archives; it extracts one
declared package closure plus its bounded receipt, then renames into versions.
Fresh network/archive bytes, staging bytes and root metadata allowances are
separate. A ready verified package has zero new install demand. Existing
archives/installed/quarantined/failed bytes already reduce sampled free space
and are never subtracted again. Physical block/inode/COW/metadata behavior,
parallel acquisitions and repeated retained failures remain unmeasured.

The selected root, archives, staging and versions paths are observed separately.
If new installation requires renames across devices, review reports a blocker.
Grouping aliases sums new demand and applies the largest free-headroom reserve
once. Logical filesystems can still share backing storage; these samples are
not reservations or proof of independent pool capacity.

Missing offline/no-download assets and corrupt immutable installs remain
blockers. Space does not grant transport, repair or cleanup authority.
The preparation request's allow_download and exact separate approval remain
necessary. Fully manual roles carry no managed install demand. Unavailable
source/partition/capacity observations never become a global ready result.

All code and synthetic controls are authored, NOT RUN. Real cache/native/Mac/
low-space/recovery qualification remains in the final Flow88/Aniflow302 pass.
