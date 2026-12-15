#!/usr/bin/env python3
"""Publisher-only offline CPU assembly. Source-authored; NOT RUN.

Plan observes local locked ingredients only. Build is separate trusted dependency
execution in a fresh private workspace, never a user/runtime installer. No URL
fetching, model loading, native inference, catalog admission or release occurs.
"""
import argparse
import base64
import csv
from email import policy as email_policy
from email.parser import Parser as HeaderParser
import io
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import platform
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import zipfile

MAX_ARCHIVE = 1 << 30
MAX_INSTALLED = 2 << 30
MAX_FILES = 30000
SCHEMA = "aniflow.cpu-bundle-recipe/v1"


def refuse(message):
    raise ValueError(message)


def closed(value, required, optional=()):
    if not isinstance(value, dict) or set(required) - value.keys() or value.keys() - set(required) - set(optional):
        refuse("closed recipe record required")


def relative(value):
    if not isinstance(value, str) or not value or len(value) > 1024 or "\\" in value or any(ord(c) < 32 or 127 <= ord(c) <= 159 for c in value):
        refuse("portable relative ingredient/member path required")
    parts = value.split("/")
    if any(not p or p in (".", "..") or p.endswith((" ", ".")) or ":" in p for p in parts):
        refuse("noncanonical ingredient/member path")
    if len(parts) > 32 or any(re.fullmatch(r"(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\..*)?", p, re.I) for p in parts):
        refuse("reserved or deep package path")
    return PurePosixPath(value)


def absolute(value):
    p = Path(value)
    if not p.is_absolute() or ".." in p.parts or "." in str(value).split("/"):
        refuse("explicit normalized absolute path required")
    return p


def overlap(a, b):
    return a == b or a in b.parents or b in a.parents


def canonical(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":")).encode("utf-8")


def sha(value):
    return hashlib.sha256(value).hexdigest()


def pin(path):
    before = path.stat(follow_symlinks=False)
    if not stat.S_ISREG(before.st_mode) or before.st_size > MAX_ARCHIVE or path.resolve(strict=True) != path:
        refuse("bounded canonical regular ingredient required")
    digest = hashlib.sha256()
    flags = os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_NONBLOCK", 0)
    with os.fdopen(os.open(path, flags), "rb") as source:
        opened = os.fstat(source.fileno())
        count = 0
        for chunk in iter(lambda: source.read(1 << 20), b""):
            count += len(chunk)
            if count > MAX_ARCHIVE:
                refuse("ingredient exceeds 1 GiB")
            digest.update(chunk)
        after = os.fstat(source.fileno())
    identity = lambda s: (s.st_dev, s.st_ino, s.st_size, s.st_mtime_ns)
    if identity(before) != identity(opened) or identity(before) != identity(after) or identity(before) != identity(path.stat(follow_symlinks=False)) or count != before.st_size:
        refuse("ingredient changed during observation")
    return {"sha256": digest.hexdigest(), "byte_count": count}


def exact_file(root, record):
    relative(record["file"])
    if not re.fullmatch("[a-f0-9]{64}", record["sha256"]) or type(record["byte_count"]) is not int or not 0 < record["byte_count"] <= MAX_ARCHIVE:
        refuse("nonempty exact ingredient identity required")
    actual = pin(root / record["file"])
    if actual != {k: record[k] for k in ("sha256", "byte_count")}:
        refuse("ingredient bytes differ from recipe")
    return actual


def license_record(value):
    closed(value, ("file", "sha256", "byte_count", "spdx", "source_url"))
    relative(value["file"])
    if not isinstance(value["spdx"], str) or not value["spdx"] or len(value["spdx"]) > 200:
        refuse("explicit license declaration required")
    source_url(value["source_url"])
    if not re.fullmatch(r"https://(github\.com|raw\.githubusercontent\.com|objects\.githubusercontent\.com|release-assets\.githubusercontent\.com)/[^#\r\n]+", value["source_url"]):
        refuse("license source must use the existing catalog URL allowlist")


def source_url(value):
    if not isinstance(value, str) or len(value) > 4096 or not value.startswith("https://") or any(c.isspace() for c in value):
        refuse("immutable-source HTTPS declaration required; never fetched here")


def ingredient(value, extra=()):
    closed(value, ("file", "sha256", "byte_count", "source_url", "source_revision", "licenses") + tuple(extra))
    relative(value["file"])
    source_url(value["source_url"])
    if not isinstance(value["source_revision"], str) or not value["source_revision"] or len(value["source_revision"]) > 200:
        refuse("explicit bounded ingredient source revision required")
    if not isinstance(value["licenses"], list) or not 1 <= len(value["licenses"]) <= 16:
        refuse("every ingredient needs retained license/notice declarations")
    for value in value["licenses"]:
        license_record(value)


def validate(recipe):
    closed(recipe, ("schema", "python", "pip", "wheels", "model", "package", "production"))
    if recipe["schema"] != SCHEMA:
        refuse("unsupported CPU bundle recipe")
    ingredient(recipe["python"], ("archive_prefix", "version"))
    relative(recipe["python"]["archive_prefix"])
    if not re.fullmatch(r"3\.(10|11|12)\.(0|[1-9][0-9]*)", recipe["python"]["version"]):
        refuse("explicit supported full-prefix CPython required")
    ingredient(recipe["pip"], ("name", "version"))
    if recipe["pip"]["name"] != "pip" or not recipe["pip"]["file"].endswith(".whl"):
        refuse("pinned pip bootstrap wheel required")
    if not isinstance(recipe["wheels"], list) or not 1 <= len(recipe["wheels"]) <= 256:
        refuse("complete bounded offline wheel closure required")
    names = set()
    files = set()
    for wheel in [recipe["pip"]] + recipe["wheels"]:
        ingredient(wheel, ("name", "version"))
        if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", wheel["name"]) or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9.+!_-]{0,199}", wheel["version"]):
            refuse("canonical exact wheel distribution/version required")
        if wheel["name"] in names or wheel["file"].casefold() in files or len(PurePosixPath(wheel["file"]).parts) != 1 or not wheel["file"].endswith(".whl"):
            refuse("duplicate, aliased or nested wheel selection")
        names.add(wheel["name"])
        files.add(wheel["file"].casefold())
    versions = {w["name"]: w["version"] for w in recipe["wheels"]}
    if not {"torch", "torchvision", "basicsr", "realesrgan", "numpy"}.issubset(versions) or not ({"opencv-python", "opencv-python-headless"} & versions.keys()):
        refuse("worker import dependencies must be explicitly in the complete wheel closure")
    if versions["basicsr"] != "1.4.2" or versions["realesrgan"] != "0.3.0" or not re.fullmatch(r"2\.(?:[6-9]|[1-9][0-9]+)\.[0-9]+(?:\+[A-Za-z0-9._]+)?", versions["torch"]):
        refuse("wheel closure differs from the current CPU worker API")
    ingredient(recipe["model"], ("id", "scale"))
    expected = {"realesrgan_x2plus": 2, "realesrgan_x4plus_anime6b": 4}
    model = recipe["model"]
    if expected.get(model["id"]) != model["scale"] or not model["source_url"].startswith("https://github.com/xinntao/Real-ESRGAN/releases/download/"):
        refuse("explicit supported official checkpoint source/scale required")
    package = recipe["package"]
    closed(package, ("id", "version", "platform", "source_revision", "model_id", "model_scale", "executable", "weights", "cpu_profile", "artifact_id", "artifact_url", "catalog_revision", "notes"))
    closed(package["platform"], ("os", "arch"))
    closed(package["cpu_profile"], ("prefix", "site_packages", "python_version", "minimum_macos_major"))
    for key in ("id", "artifact_id"):
        if not re.fullmatch(r"[A-Za-z0-9_.-]{1,180}", package[key]) or package[key] in (".", ".."):
            refuse("immutable package/artifact identifier required")
    for key in ("version", "source_revision", "catalog_revision"):
        if not isinstance(package[key], str) or not 0 < len(package[key]) <= 200:
            refuse("bounded package revision required")
    if package["platform"]["os"] not in ("linux", "macos") or package["platform"]["arch"] not in ("x86_64", "aarch64"):
        refuse("unsupported CPU target")
    layout = package["cpu_profile"]
    prefix = relative(layout["prefix"])
    site = relative(layout["site_packages"])
    executable = relative(package["executable"])
    weights = relative(package["weights"])
    if not str(site).endswith("/site-packages") or prefix not in executable.parents or overlap(Path(str(prefix)), Path(str(weights))) or layout["python_version"] != recipe["python"]["version"] or package["model_id"] != model["id"] or package["model_scale"] != model["scale"]:
        refuse("explicit complete prefix and outside-prefix native-scale checkpoint required")
    minimum = layout["minimum_macos_major"]
    if (package["platform"]["os"] == "macos" and (type(minimum) is not int or not 11 <= minimum <= 99)) or (package["platform"]["os"] == "linux" and minimum is not None):
        refuse("explicit macOS deployment objective required only for macOS")
    if not isinstance(package["notes"], list) or len(package["notes"]) > 28 or any(not isinstance(s, str) or len(s) > 2048 for s in package["notes"]):
        refuse("bounded package notes required")
    source_url(package["artifact_url"])
    if not re.fullmatch(r"https://(github\.com|raw\.githubusercontent\.com|objects\.githubusercontent\.com|release-assets\.githubusercontent\.com)/[^#\r\n]+", package["artifact_url"]):
        refuse("artifact URL must use the existing managed owner host allowlist")
    closed(recipe["production"], ("profile", "timeout_seconds", "minimum_free_bytes"))
    production = recipe["production"]
    if production["profile"] != "import-only-no-console-scripts-v1" or type(production["timeout_seconds"]) is not int or not 1 <= production["timeout_seconds"] <= 21600 or type(production["minimum_free_bytes"]) is not int or production["minimum_free_bytes"] < 0:
        refuse("finite production profile/deadline/free-space floor required")
    return recipe


def members(archive, prefix):
    """Materialize only regular files and archive-internal links as regular copies."""
    base = relative(prefix)
    table = {}
    aliases = set()
    for item in archive:
        key = relative(item.name.rstrip("/"))
        if key != base and base not in key.parents:
            refuse("runtime archive member escapes selected prefix")
        if len(table) >= MAX_FILES or str(key).casefold() in aliases:
            refuse("runtime archive has duplicate/aliased or too many members")
        if not (item.isdir() or item.isfile() or item.issym() or item.islnk()) or not 0 <= item.size <= MAX_ARCHIVE:
            refuse("runtime archive has special/oversized member")
        aliases.add(str(key).casefold())
        table[key] = item

    def target(key, seen=()):
        if key in seen or len(seen) >= 32 or key not in table:
            refuse("runtime archive link is missing, cyclic or too deep")
        item = table[key]
        if item.isfile():
            return item
        if not (item.issym() or item.islnk()):
            refuse("runtime file link targets a directory")
        if item.linkname.startswith("/") or "\\" in item.linkname:
            refuse("absolute runtime link refused")
        parts = list(key.parent.parts) if item.issym() else []
        for part in item.linkname.split("/"):
            if part == "..":
                if not parts:
                    refuse("runtime archive link escapes")
                parts.pop()
            elif part not in ("", "."):
                parts.append(part)
        selected = relative("/".join(parts))
        if selected != base and base not in selected.parents:
            refuse("runtime archive link escapes selected prefix")
        return target(selected, seen + (key,))

    result = []
    total = 0
    for key, item in table.items():
        if item.isdir():
            continue
        resolved = target(key)
        total += resolved.size
        if total > MAX_INSTALLED:
            refuse("materialized CPython prefix exceeds existing installed bound")
        result.append((key.relative_to(base), resolved))
    return result


def wheel_inventory(archive, locked):
    """Read bounded wheel identity/inventory only; never import dependency code."""
    seen = set()
    infos = {}
    expanded = 0
    dist_infos = set()
    for item in archive.infolist():
        key = relative(item.filename.rstrip("/"))
        spelling = str(key)
        if spelling.casefold() in seen or len(seen) >= MAX_FILES or item.flag_bits & 1 or item.file_size > MAX_ARCHIVE:
            refuse("invalid or unbounded wheel inventory")
        mode = stat.S_IFMT(item.external_attr >> 16)
        if mode not in (0, stat.S_IFREG, stat.S_IFDIR) or item.is_dir() and mode == stat.S_IFREG or not item.is_dir() and mode == stat.S_IFDIR:
            refuse("wheel links and special or contradictory member types are unavailable")
        seen.add(spelling.casefold())
        infos[spelling] = item
        expanded += item.file_size
        if expanded > MAX_INSTALLED:
            refuse("expanded wheel exceeds installed bound")
        if key.parts[0].endswith(".dist-info"):
            dist_infos.add(key.parts[0])
    for spelling in infos:
        for parent in PurePosixPath(spelling).parents:
            selected = infos.get(str(parent))
            if selected is not None and not selected.is_dir():
                refuse("wheel file/directory member collision")
    if len(dist_infos) != 1:
        refuse("one wheel distribution metadata directory required")
    directory = next(iter(dist_infos))

    def headers(basename, maximum):
        item = infos.get(directory + "/" + basename)
        if item is None or item.is_dir() or item.file_size > maximum:
            refuse("missing or oversized required wheel metadata")
        with archive.open(item) as reader:
            raw = reader.read(maximum + 1)
        if len(raw) != item.file_size or len(raw) > maximum:
            refuse("wheel metadata size changed or exceeded bound")
        try:
            text = raw.decode("utf-8")
        except UnicodeError:
            refuse("wheel metadata must be UTF-8")
        parsed = HeaderParser(policy=email_policy.default).parsestr(text, headersonly=True)
        if parsed.defects:
            refuse("malformed wheel metadata headers")
        return parsed

    def single(message, key):
        values = message.get_all(key, [])
        if len(values) != 1:
            refuse("wheel metadata identity field must occur exactly once")
        return str(values[0])

    metadata = headers("METADATA", 1 << 20)
    name = single(metadata, "Name")
    version = single(metadata, "Version")
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]*", name) or re.sub(r"[-_.]+", "-", name).lower() != locked["name"] or version != locked["version"]:
        refuse("wheel distribution/version differs from locked ingredient")
    if not re.fullmatch(r"[12]\.[0-9]+", single(metadata, "Metadata-Version")):
        refuse("unsupported wheel core metadata version")
    wheel = headers("WHEEL", 16384)
    if single(wheel, "Wheel-Version") != "1.0" or single(wheel, "Root-Is-Purelib") not in ("true", "false"):
        refuse("unsupported wheel format or purelib declaration")
    tags = [str(value) for value in wheel.get_all("Tag", [])]
    if not 1 <= len(tags) <= 128 or len(tags) != len(set(tags)) or any(len(tag) > 200 or not re.fullmatch(r"[A-Za-z0-9_.]+-[A-Za-z0-9_.]+-[A-Za-z0-9_.]+", tag) for tag in tags):
        refuse("bounded explicit wheel tag declarations required")
    # Compatibility and dependency closure remain pip/native qualification.
    return expanded


def write_new(path, content):
    path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    with path.open("xb") as output:
        output.write(content)
        output.flush()
        os.fsync(output.fileno())


def copy_new(source, destination, executable=False):
    destination.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    with source.open("rb") as reader, destination.open("xb") as writer:
        shutil.copyfileobj(reader, writer, 1 << 20)
    destination.chmod(0o755 if executable else 0o644)


def copy_exact(source, destination, expected):
    copy_new(source, destination)
    if pin(destination) != {k: expected[k] for k in ("sha256", "byte_count")}:
        refuse("copied ingredient changed or differs from lock")


def inventory(root):
    result = []
    total = 0
    aliases = set()
    for directory, dirs, files in os.walk(root, followlinks=False):
        for name in dirs:
            path = Path(directory) / name
            if path.is_symlink():
                refuse("generated runtime cannot contain symbolic links")
        for name in files:
            path = Path(directory) / name
            key = str(path.relative_to(root).as_posix())
            relative(key)
            if key.casefold() in aliases:
                refuse("generated runtime contains aliased paths")
            aliases.add(key.casefold())
            current = pin(path)
            total += current["byte_count"]
            if len(result) >= MAX_FILES or total > MAX_INSTALLED:
                refuse("generated layout exceeds existing store bounds")
            result.append({"path": key, **current, "executable": bool(path.stat().st_mode & 0o111)})
    return sorted(result, key=lambda f: f["path"])


def import_record(root, name, omitted):
    """Remove only explicitly omitted generated entries; rehash kept inventory."""
    content = (root / name).read_bytes()
    if len(content) > (4 << 20):
        refuse("wheel RECORD exceeds bounded metadata policy")
    records = []
    seen = set()
    for row in csv.reader(io.StringIO(content.decode("utf-8"))):
        if len(row) != 3:
            refuse("invalid installed wheel RECORD")
        selected = row[0]
        if "\\" in selected or selected.startswith("/"):
            refuse("nonportable installed RECORD path")
        parts = selected.split("/")
        while parts and parts[0] == "..":
            parts.pop(0)
        mapped = "/".join(parts)
        if mapped in omitted:
            continue
        relative(selected)  # Any other traversal remains unavailable.
        if selected in seen:
            refuse("duplicate installed RECORD entry")
        seen.add(selected)
        if selected == name:
            records.append((selected, "", ""))
        else:
            identity = pin(root / selected)
            digest = "sha256=" + base64.urlsafe_b64encode(bytes.fromhex(identity["sha256"])).decode().rstrip("=")
            records.append((selected, digest, str(identity["byte_count"])))
    if name not in seen:
        refuse("installed RECORD has no self entry")
    output = io.StringIO(newline="")
    csv.writer(output, lineterminator="\n").writerows(sorted(records))
    return output.getvalue().encode("utf-8")


def deterministic_zip(layout, destination):
    files = inventory(layout)
    with zipfile.ZipFile(destination, "x", compression=zipfile.ZIP_STORED, allowZip64=False) as archive:
        for entry in files:
            info = zipfile.ZipInfo(entry["path"], date_time=(1980, 1, 1, 0, 0, 0))
            info.create_system = 3
            info.external_attr = ((0o100755 if entry["executable"] else 0o100644) << 16)
            info.compress_type = zipfile.ZIP_STORED
            with (layout / entry["path"]).open("rb") as reader, archive.open(info, "w") as writer:
                shutil.copyfileobj(reader, writer, 1 << 20)
            if destination.stat().st_size > MAX_ARCHIVE:
                refuse("ZIP exceeds existing 1 GiB archive bound")
    if destination.stat().st_size > MAX_ARCHIVE:
        refuse("ZIP directory exceeds archive bound")
    return files


def plan(recipe, ingredients, output):
    validate(recipe)
    if ingredients.resolve(strict=True) != ingredients or not ingredients.is_dir():
        refuse("canonical local ingredient directory required")
    if output.exists() or output.is_symlink() or output.parent.resolve(strict=True) != output.parent:
        refuse("fresh output under existing canonical parent required")
    if overlap(output, ingredients):
        refuse("output and ingredient directory must be disjoint")
    pins = []
    all_inputs = [recipe["python"], recipe["pip"], *recipe["wheels"], recipe["model"]]
    all_licenses = [notice for item in all_inputs for notice in item["licenses"]]
    if len(all_licenses) > 64:
        refuse("license declarations exceed existing catalog bound")
    for value in all_inputs + all_licenses:
        pins.append({"file": value["file"], **exact_file(ingredients, value)})
    with tarfile.open(ingredients / recipe["python"]["file"], "r:gz") as archive:
        python_files = members(archive, recipe["python"]["archive_prefix"])
        expanded = sum(item.size for _, item in python_files)
    for value in [recipe["pip"], *recipe["wheels"]]:
        with zipfile.ZipFile(ingredients / value["file"]) as archive:
            expanded += wheel_inventory(archive, value)
    # Conservative preparation floor, not a reservation or runtime RSS proof.
    if expanded > MAX_INSTALLED:
        refuse("declared runtime plus wheels exceeds existing installed bound")
    needed = 4 * expanded + 3 * sum(v["byte_count"] for v in all_inputs) + recipe["production"]["minimum_free_bytes"]
    if shutil.disk_usage(output.parent).free < needed:
        refuse("insufficient declared CPU package production space")
    return {"schema": "aniflow.cpu-bundle-production-plan/v1", "recipe_sha256": sha(canonical(recipe)),
            "ingredients": pins, "declared_peak_disk_bytes": needed, "provider_invoked": False,
            "license_coverage_approved": False, "relocation_qualified": False,
            "native_qualified": False, "installation_performed": False, "publication_performed": False}


def build(recipe, ingredients, output, accepted):
    if not accepted:
        refuse("explicit trusted dependency execution acknowledgement required")
    observed = plan(recipe, ingredients, output)
    target = recipe["package"]["platform"]
    actual = {"os": {"Darwin": "macos", "Linux": "linux"}.get(platform.system()),
              "arch": {"arm64": "aarch64", "aarch64": "aarch64", "x86_64": "x86_64"}.get(platform.machine())}
    if actual != target:
        refuse("CPU producer supports only its exact current target")
    output.mkdir(mode=0o700)
    originals = ingredients
    ingredients = output / "inputs"
    ingredients.mkdir(mode=0o700)
    unique_inputs = {}
    for item in [recipe["python"], recipe["pip"], *recipe["wheels"], recipe["model"]]:
        for selected in [item, *item["licenses"]]:
            prior = unique_inputs.get(selected["file"])
            identity = {k: selected[k] for k in ("sha256", "byte_count")}
            if prior is not None and prior != identity:
                refuse("one ingredient path has conflicting locked identities")
            if prior is None:
                copy_exact(originals / selected["file"], ingredients / selected["file"], selected)
                unique_inputs[selected["file"]] = identity
    # Recheck identity on exact private snapshots, not merely an earlier path view.
    for selected in [recipe["pip"], *recipe["wheels"]]:
        with zipfile.ZipFile(ingredients / selected["file"]) as archive:
            wheel_inventory(archive, selected)
    write_new(output / "recipe.json", canonical(recipe))
    write_new(output / "production-plan.json", canonical(observed))
    layout = output / "layout"
    prefix = layout / recipe["package"]["cpu_profile"]["prefix"]
    prefix.mkdir(mode=0o700, parents=True)
    with tarfile.open(ingredients / recipe["python"]["file"], "r:gz") as archive:
        for relative_path, item in members(archive, recipe["python"]["archive_prefix"]):
            destination = prefix / relative_path
            with archive.extractfile(item) as source:
                destination.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
                with destination.open("xb") as writer:
                    shutil.copyfileobj(source, writer, 1 << 20)
            destination.chmod(0o755 if item.mode & 0o111 else 0o644)
    if any(p.name == "pyvenv.cfg" for p in prefix.rglob("pyvenv.cfg")):
        refuse("full prefix required; a venv with external base is unavailable")
    executable = layout / recipe["package"]["executable"]
    if not executable.is_file() or not os.access(executable, os.X_OK):
        refuse("selected interpreter is absent or not executable")
    wheelhouse = output / "wheelhouse"
    wheelhouse.mkdir(mode=0o700)
    for wheel in recipe["wheels"]:
        copy_exact(ingredients / wheel["file"], wheelhouse / wheel["file"], wheel)
    requirements = "\n".join(f'{w["name"]}=={w["version"]} --hash=sha256:{w["sha256"]}' for w in sorted(recipe["wheels"], key=lambda w: w["name"])) + "\n"
    write_new(output / "requirements.lock", requirements.encode())
    # No shell/PYTHONPATH/user site and no package/index resolution. The pinned
    # bootstrap wheel and selected runtime remain explicitly trusted code.
    bootstrap = ("import runpy,sys\nsys.path.insert(0,sys.argv.pop(1))\n"
                 "runpy.run_module('pip',run_name='__main__')\n")
    write_new(output / "bootstrap.py", bootstrap.encode())
    installed = output / "pip-output"
    argv = [str(executable), "-I", "-S", "-B", str(output / "bootstrap.py"),
            str(ingredients / recipe["pip"]["file"]), "--isolated", "install",
            "--no-index", "--no-cache-dir", "--no-deps", "--only-binary=:all:",
            "--require-hashes", "--no-compile", "--ignore-installed",
            "--target", str(installed), "--find-links", str(wheelhouse),
            "--requirement", str(output / "requirements.lock")]
    # Run evidence is retained on timeout/failure. This is publisher build code,
    # not a media/runtime supervisor or process/network sandbox.
    environment = {"PATH": "/usr/bin:/bin", "LC_ALL": "C", "TZ": "UTC",
                   "PYTHONDONTWRITEBYTECODE": "1", "SOURCE_DATE_EPOCH": "315532800",
                   "PIP_CONFIG_FILE": os.devnull, "TMPDIR": str(output)}
    write_new(output / "build-argv.json", canonical(argv))
    result = subprocess.run(argv, cwd=output, env=environment, stdin=subprocess.DEVNULL,
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                            timeout=recipe["production"]["timeout_seconds"], check=False)
    write_new(output / "build-exit.json", canonical({"exit_code": result.returncode}))
    if result.returncode:
        refuse("pinned offline wheel installation failed; retain production workspace")
    check_script = ("import runpy,sys\nsys.path[:0]=sys.argv[1:3]\n"
                    "sys.argv=['pip','--isolated','check']\nrunpy.run_module('pip',run_name='__main__')\n")
    write_new(output / "check-closure.py", check_script.encode())
    check_argv = [str(executable), "-I", "-S", "-B", str(output / "check-closure.py"),
                  str(ingredients / recipe["pip"]["file"]), str(installed)]
    write_new(output / "check-argv.json", canonical(check_argv))
    checked = subprocess.run(check_argv, cwd=output, env=environment, stdin=subprocess.DEVNULL,
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                             timeout=recipe["production"]["timeout_seconds"], check=False)
    write_new(output / "check-exit.json", canonical({"exit_code": checked.returncode}))
    if checked.returncode:
        refuse("locked wheel dependency closure is incomplete; preserve workspace")
    site = prefix / recipe["package"]["cpu_profile"]["site_packages"]
    installed_files = inventory(installed)
    omitted = [entry["path"] for entry in installed_files if PurePosixPath(entry["path"]).parts[0] == "bin"
               or "__pycache__" in PurePosixPath(entry["path"]).parts or entry["path"].endswith(".pyc")]
    for entry in installed_files:
        parts = PurePosixPath(entry["path"]).parts
        if parts[0] == "bin" or "__pycache__" in parts or parts[-1].endswith(".pyc"):
            continue
        # Installed console scripts are intentionally retained only in pip-output.
        # Import-only native worker uses its explicit site and -I -S -B.
        if parts[-1] == "direct_url.json":
            refuse("unexpected local build locator in installed wheel metadata")
        if parts[-1] == "RECORD" and len(parts) == 2 and parts[0].endswith(".dist-info"):
            write_new(site / entry["path"], import_record(installed, entry["path"], set(omitted)))
        else:
            copy_new(installed / entry["path"], site / entry["path"], entry["executable"])
    copy_exact(ingredients / recipe["model"]["file"], layout / recipe["package"]["weights"], recipe["model"])
    licenses = []
    inventory_rows = []
    for index, item in enumerate([recipe["python"], recipe["pip"], *recipe["wheels"], recipe["model"]]):
        retained = []
        for number, notice in enumerate(item["licenses"]):
            name = f"licenses/ingredient-{index:03d}/notice-{number:02d}.txt"
            copy_exact(ingredients / notice["file"], layout / name, notice)
            licenses.append({"spdx": notice["spdx"], "path": name, "source_url": notice["source_url"]})
            retained.append({"path": name, "sha256": notice["sha256"], "byte_count": notice["byte_count"]})
        inventory_rows.append({"file": item["file"], "sha256": item["sha256"], "byte_count": item["byte_count"],
                               "source_url": item["source_url"], "source_revision": item["source_revision"],
                               "license_declarations": retained})
    source_pin = pin(Path(__file__).resolve())
    write_new(layout / "license-inventory.json", canonical({"schema": "aniflow.cpu-bundle-license-inventory/v1",
        "ingredients": inventory_rows, "coverage_approved": False}))
    write_new(layout / "NOTICE-build.json", canonical({"schema": "aniflow.cpu-bundle-build-notice/v1",
        "recipe": recipe, "producer_sha256": source_pin["sha256"], "producer_python": platform.python_version(),
        "profile": recipe["production"]["profile"], "omitted_generated_console_and_bytecode": sorted(omitted),
        "record_normalization": "omit_generated_console_bytecode_and_rehash_retained_inventory",
        "abi_qualified": False, "relocation_qualified": False, "native_qualified": False}))
    files = deterministic_zip(layout, output / "cpu-runtime.zip")
    for value in [recipe["python"], recipe["pip"], *recipe["wheels"], recipe["model"]]:
        exact_file(originals, value)
        for notice in value["licenses"]:
            exact_file(originals, notice)
    metadata = {**recipe["package"], "licenses": licenses,
                "notices": ["license-inventory.json", "NOTICE-build.json"], "archive_prefix": None,
                "notes": recipe["package"]["notes"] + [
                    "Import-only production; generated console scripts retained outside runtime.",
                    "Ingredient/license declarations and bytes are not native/ABI/relocation/redistribution approval."]}
    request = {"schema": "aniflow.managed-cpu-package-draft-request/v1",
               "layout_root": str(layout), "archive_file": str(output / "cpu-runtime.zip"), "metadata": metadata}
    write_new(output / "cpu-package-request.json", canonical(request))
    receipt = {"schema": "aniflow.cpu-bundle-production-receipt/v1", "recipe_sha256": observed["recipe_sha256"],
               "archive": pin(output / "cpu-runtime.zip"), "files": files, "package_request_sha256": sha(canonical(request)),
               "dependency_code_executed": True, "model_loaded": False, "license_coverage_approved": False,
               "relocation_qualified": False, "native_qualified": False,
               "installation_performed": False, "publication_performed": False}
    write_new(output / "production-receipt.json", canonical(receipt))
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--recipe", required=True)
    parser.add_argument("--ingredients-directory", required=True)
    parser.add_argument("--output-directory", required=True)
    parser.add_argument("--build", action="store_true")
    parser.add_argument("--acknowledge-trusted-dependency-execution", action="store_true")
    args = parser.parse_args()
    lock = absolute(args.recipe)
    ingredients = absolute(args.ingredients_directory)
    output = absolute(args.output_directory)
    if overlap(output, lock) or overlap(output, Path(__file__).resolve()):
        refuse("production output overlaps source or recipe")
    if lock.stat().st_size > 262144:
        refuse("recipe exceeds 256 KiB")
    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                refuse("duplicate recipe key")
            result[key] = value
        return result
    raw = lock.read_bytes()
    if lock.resolve(strict=True) != lock or lock.is_symlink():
        refuse("canonical regular recipe required")
    if pin(lock)["sha256"] != sha(raw):
        refuse("recipe changed during read")
    recipe = json.loads(raw, object_pairs_hook=unique)
    result = build(recipe, ingredients, output, args.acknowledge_trusted_dependency_execution) if args.build else plan(recipe, ingredients, output)
    print(json.dumps(result, sort_keys=True))
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (ValueError, TypeError, KeyError, OSError, tarfile.TarError, zipfile.BadZipFile, subprocess.SubprocessError) as error:
        print(json.dumps({"schema": "aniflow.cpu-bundle-production-error/v1",
                          "error": str(error), "action": "preserve private workspace; no install or release performed"}), file=sys.stderr)
        raise SystemExit(1)
