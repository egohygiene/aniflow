# Pinned PNG finishing coordination

Coordinator v6 selects the existing pinned PNG creator owner through
creator_image. The project remains a finite explicit list; it does not execute
an arbitrary filter graph. The original accepted clean FFV1 master stays retained.

Start from the complete [synthetic coordinator request](contracts/examples/finishing-coordinator-request-v6.example.json).
Replace source IDs/paths, tool/asset pins and output mappings with your current
local selections. Its dummy paths and hashes are not native acceptance.
Keep all tool fields from the example: its branding digest represents the
complete typed configuration after defaults. Project delivery tools must equal
creator_image.tools exactly. Keep creator_text null, captions null and share
explicitly null unless selecting an independent clean_share child.

The request uses aniflow.finishing-coordinator-request/v6 and its project uses
aniflow.finishing-variants-request/v5. Both project nullable records
captions/share must be present. At least one variant has the existing generic
watermarked role. This version permits only watermarked, clean and clean_share.
The watermarked role is bound to the PNG owner by the exact private request and
native plan; it does not change existing text profile semantics.

After editing the complete image configuration, refresh its canonical digest.
This example preparation command is authored but has not been run here:

```sh
python3 - <<'PY'
import hashlib, json
from pathlib import Path
path = Path("png-finishing.json")
request = json.loads(path.read_text())
encoded = json.dumps(request["creator_image"], sort_keys=True,
                     separators=(",", ":"), ensure_ascii=False).encode()
request["project"]["watermark_owner_configuration_sha256"] = hashlib.sha256(encoded).hexdigest()
path.write_text(json.dumps(request, indent=2, ensure_ascii=False) + "\n")
PY
```

Do not remove defaulted tool fields before computing this raw-JSON digest.
The Rust owner hashes the complete typed configuration and refuses a mismatch.

Choose an existing canonical output_directory separate from source, PNG, tools
and coordinator state. Give every selected variant its own unused relative MP4
mapping. Choose a fresh absolute coordinator run_directory beneath an existing
canonical parent. The ordinary commands deliver this version:

```sh
aniflow --output json video variants plan --request png-finishing.json
aniflow video variants run --request png-finishing.json --run-directory /absolute/fresh/png-coordinator
aniflow video variants resume --request png-finishing.json --run-directory /absolute/existing/png-coordinator
aniflow --output json video variants status --run-directory /absolute/existing/png-coordinator
```

Planning reobserves current accepted source, PNG structure/pins and component
identity. It renders no media and records no approval. The declared project plan
keeps execution_available false; pending_native_plan is a requirement for a real
native child, never accepted media. Run/resume delegate to the existing image
owner's exact child root. Status requires current exact native acceptance and a
verified mapped copy. Changed source, asset, tools or configuration cannot adopt
stale work. A changed selection needs a fresh mapping when prior output exists.

An optional clean role requires the existing explicit clean_delivery policy,
matching tools and unchanged accepted-master geometry. An optional clean_share
uses the existing unmarked share baseline and exact project share digest/cap.
PNG edits do not change those independent owner requests. Image-marked share,
caption/image combination and image previews remain unsupported by this profile.

After native acceptance, existing selected-member bundle v1, archive v2 and
goal v3 consumers can select the coordinator variant ID. Their generic
watermarked role and transitive owner/native bindings already cover image
branding. No old schema is widened, no new bundle engine is added, and bundling
does not repeat rendering, metering or sanitation. Ordinary bundle commands are
described in the existing [selected bundle guide](media-bundle.md).

The [standalone PNG guide](creator-image-watermark.md) retains the narrow static
RGBA8/straight-alpha/sRGB declaration, dimensions, placement, color conversion,
clock/AAC/metadata and full-decode requirements. Neither structural checks nor
native technical acceptance grant appearance, authorship or publishing approval.
Private requests/reports contain local locators; publish deliberately selected
final media. Storage monitoring remains cooperative rather than an OS quota.

Ten controls, five new contracts and this guide are authored. Compiler, tests,
formatting, lint, schema engines, native/Mac/media/visual/operator checks, CI and
releases remain NOT RUN. See the [validation record](validation/aniflow-251-png-finishing-coordinator.md).
