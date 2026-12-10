"""Generate a reviewable Homebrew adapter only from the existing verified release bundle.

No downloads, publication, model setup, FFmpeg selection or Homebrew execution.
The existing bundle owner still performs its explicit signature verification.
"""
from __future__ import annotations

from dataclasses import asdict, dataclass
import re

from . import bundle
from .common import (ROOT, REPOSITORY, TAG, SHA, digest, json_bytes, new_directory,
                     regular_bytes, read_json, require, verify_inventory, write_new)

TARGETS = ("aarch64-apple-darwin", "x86_64-apple-darwin", "x86_64-unknown-linux-gnu")
HASH = re.compile(r"[0-9a-f]{64}\Z")
DESCRIPTOR = "contracts/aniflow-release-contract-v1.json"

@dataclass(frozen=True)
class Asset:
    target: str
    archive: str
    archive_sha256: str
    executable_sha256: str
    descriptor_sha256: str
    source_revision: str
    byte_count: int

def _asset(asset, version, revision):
    require(TAG.fullmatch(version) is not None and SHA.fullmatch(revision) is not None, "exact release identity required")
    require(asset.target in TARGETS and asset.archive == "aniflow-" + version + "-" + asset.target + ".tar.gz",
            "unexpected target/archive identity")
    require(asset.source_revision == revision and type(asset.byte_count) is int and asset.byte_count > 0,
            "asset source or byte count differs")
    require(all(HASH.fullmatch(value) is not None for value in
                [asset.archive_sha256, asset.executable_sha256, asset.descriptor_sha256]), "exact asset hashes required")

def assets(directory, version, revision, targets, repository=ROOT):
    require(targets and len(set(targets)) == len(targets) and set(targets) <= set(TARGETS),
            "select a nonempty unique supported Homebrew target set")
    records = verify_inventory(directory)
    selected = []
    for target in targets:
        name = "aniflow-" + version + "-" + target + ".tar.gz"
        require(name in records, "selected native archive absent")
        archive = regular_bytes(directory / name)
        build = read_json(directory / "targets" / target / "build.json")
        require(build["schema"] == "aniflow.release-build-evidence/v1" and build["version"] == version and
                build["source_revision"] == revision and build["target"] == target and
                build["archive_sha256"] == digest(archive), "archive/build source identity differs")
        files = bundle.archive_inventory(archive, target)
        require(DESCRIPTOR in files, "compiled descriptor absent")
        bundle.validate_release_contract(files[DESCRIPTOR], version, repository)
        require(build["binary_sha256"] == digest(files["bin/aniflow"]) and
                build["release_contract_sha256"] == digest(files[DESCRIPTOR]) and
                build["archive_members"] == {name: digest(data) for name, data in files.items()},
                "native executable/descriptor/member inventory differs")
        selected.append(Asset(target, name, digest(archive), digest(files["bin/aniflow"]),
                              digest(files[DESCRIPTOR]), revision, len(archive)))
    for item in selected:
        _asset(item, version, revision)
    return sorted(selected, key=lambda item: TARGETS.index(item.target))

def formula(selected, version, revision):
    require(selected and len({item.target for item in selected}) == len(selected), "unique native assets required")
    for item in selected:
        _asset(item, version, revision)
    by_target = {item.target: item for item in selected}
    lines = ['require "json"', "", "class Aniflow < Formula",
             '  desc "Reproducible, resumable video-processing pipeline orchestrator"',
             '  homepage "https://github.com/' + REPOSITORY + '"',
             '  version "' + version[1:] + '"', '  license "MIT"', ""]
    def asset_lines(item, indent):
        url = "https://github.com/" + REPOSITORY + "/releases/download/" + version + "/" + item.archive
        return [indent + 'url "' + url + '"', indent + 'sha256 "' + item.archive_sha256 + '"']
    macs = [target for target in TARGETS[:2] if target in by_target]
    if macs:
        lines += ["  on_macos do"]
        for target in macs:
            lines += ["    on_" + ("arm" if target.startswith("aarch64") else "intel") + " do"]
            lines += asset_lines(by_target[target], "      ")
            lines += ["    end"]
        if len(macs) == 1:
            lines += ["    depends_on arch: :" + ("arm64" if macs[0].startswith("aarch64") else "x86_64")]
        lines += ["  end", ""]
    if "x86_64-unknown-linux-gnu" in by_target:
        lines += ["  on_linux do", "    depends_on arch: :x86_64"]
        lines += asset_lines(by_target["x86_64-unknown-linux-gnu"], "    ")
        lines += ["  end", ""]
    if not macs:
        lines += ['  depends_on :linux', ""]
    elif "x86_64-unknown-linux-gnu" not in by_target:
        lines += ['  depends_on :macos', ""]
    lines += [
        "  def install",
        '    libexec.install Dir["*"]',
        '    bin.install_symlink libexec/"bin/aniflow"',
        '    pkgshare.install_symlink libexec/"contracts"',
        "  end", "",
        "  def caveats", "    <<~EOS",
        "      Media processing separately requires exact FFmpeg/ffprobe 8.0.1.",
        "      A moving Homebrew ffmpeg formula is not that exact runtime guarantee.",
        "      Upscayl/models are acquired only by explicit selected preparation;",
        "      existing manual tool/model paths remain supported. No model is fetched here.",
        "      Native Mac/GPU/media and publisher qualification remain separate.",
        "      Keep managed XDG caches and retained project runs outside this keg.",
        "      Upgrades or brew cleanup may stale external pinned suite selections;",
        "      inspect current status and explicitly register/reapprove changed bytes.",
        "    EOS", "  end", "",
        "  test do",
        '    value = JSON.parse(Utils.safe_popen_read(bin/"aniflow", "--output", "json", "release-contract"))',
        '    assert_equal 1, value.fetch("schema_version")',
        '    assert_equal "release_contract", value.fetch("command")',
        '    assert_equal "success", value.fetch("status")',
        '    assert_nil value["error"]',
        '    descriptor = value.fetch("result")',
        '    assert_equal "aniflow", descriptor.fetch("tool")',
        '    assert_equal version.to_s, descriptor.fetch("version")',
        '    ids = descriptor.fetch("profiles").map { |profile| profile.fetch("id") }',
        '    assert_includes ids, "managed-source-preparation-v1"',
        '    assert_includes ids, "music-video-source-v1"',
        "  end", "end", ""]
    return "\n".join(lines).encode("utf-8")

def generate(directory, version, revision, output, targets=TARGETS, repository=ROOT):
    # No adapter can bypass the repository's existing signed release-bundle gate.
    verified = bundle.verify_bundle(directory, version, revision)
    before = regular_bytes(directory / "SHA256SUMS", 1048576)
    selected = assets(directory, version, revision, tuple(targets), repository)
    text = formula(selected, version, revision)
    require(regular_bytes(directory / "SHA256SUMS", 1048576) == before, "bundle inventory changed")
    verify_inventory(directory)
    output = new_directory(output, repository)
    output.chmod(0o700)
    write_new(output / "aniflow.rb", text)
    record = {"schema": "aniflow.homebrew-adapter/v1", "repository": REPOSITORY,
              "version": version, "source_revision": revision,
              "verified_bundle": verified, "bundle_checksums_sha256": digest(before),
              "assets": [asdict(item) for item in selected], "formula_sha256": digest(text),
              "runtime_requirement": "exact FFmpeg/ffprobe 8.0.1; selected tool/model/GPU qualification separate",
              "publication_performed": False, "homebrew_executed": False,
              "native_qualification_established": False}
    write_new(output / "homebrew-adapter.json", json_bytes(record))
    return record
