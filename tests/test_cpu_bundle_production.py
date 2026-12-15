"""Authored producer controls. NOT RUN; never execute a candidate interpreter."""
import importlib.util
import io
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest import mock
import zipfile

SOURCE = Path(__file__).resolve().parents[1] / "scripts" / "build-cpu-bundle.py"
SPEC = importlib.util.spec_from_file_location("cpu_bundle_production", SOURCE)
producer = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(producer)


class ProductionControls(unittest.TestCase):
    def test_build_needs_separate_trusted_execution_before_any_work(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary) / "never-created"
            with self.assertRaises(ValueError):
                producer.build({}, Path(temporary), output, False)
            self.assertFalse(output.exists())

    def test_archive_links_materialize_internal_files_but_never_escape_or_cycle(self):
        def archive(link):
            data = io.BytesIO()
            with tarfile.open(fileobj=data, mode="w") as output:
                member = tarfile.TarInfo("python/bin/python3.11")
                member.size = 3
                output.addfile(member, io.BytesIO(b"cpu"))
                member = tarfile.TarInfo("python/bin/python3")
                member.type = tarfile.SYMTYPE
                member.linkname = link
                output.addfile(member)
            data.seek(0)
            return tarfile.open(fileobj=data, mode="r:")
        with archive("python3.11") as source:
            selected = producer.members(source, "python")
            self.assertEqual({str(p): i.name for p, i in selected},
                             {"bin/python3": "python/bin/python3.11",
                              "bin/python3.11": "python/bin/python3.11"})
        for link in ("/outside", "../../outside", "python3"):
            with self.subTest(link=link), archive(link) as source:
                with self.assertRaises(ValueError):
                    producer.members(source, "python")

    def test_zip_ignores_original_mtimes_order_and_permissions_outside_executable_bit(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            a, b = root / "a", root / "b"
            a.mkdir()
            b.mkdir()
            (a / "b").write_bytes(b"two")
            (a / "a").write_bytes(b"one")
            (b / "a").write_bytes(b"one")
            (b / "b").write_bytes(b"two")
            import os
            os.utime(b / "a", (1700000000, 1700000000))
            producer.deterministic_zip(a, root / "a.zip")
            producer.deterministic_zip(b, root / "b.zip")
            self.assertEqual((root / "a.zip").read_bytes(), (root / "b.zip").read_bytes())

    def test_import_only_record_removes_stage_dependent_script_hashes(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "pkg").mkdir()
            (root / "pkg" / "__init__.py").write_bytes(b"")
            (root / "pkg-1.dist-info").mkdir()
            record = root / "pkg-1.dist-info" / "RECORD"
            kept = "pkg/__init__.py,,\npkg-1.dist-info/RECORD,,\n"
            record.write_text(kept + "../../bin/pkg-command,sha256=FIRST-STAGING-PATH,42\n")
            first = producer.import_record(root, "pkg-1.dist-info/RECORD", {"bin/pkg-command"})
            record.write_text(kept + "../../bin/pkg-command,sha256=SECOND-STAGING-PATH,99\n")
            second = producer.import_record(root, "pkg-1.dist-info/RECORD", {"bin/pkg-command"})
            self.assertEqual(first, second)
            self.assertNotIn(b"bin/", first)
            record.write_text(kept + "../../foreign/file,,\n")
            with self.assertRaises(ValueError):
                producer.import_record(root, "pkg-1.dist-info/RECORD", {"bin/pkg-command"})

    def test_member_aliases_and_current_ingredient_changes_refuse(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            selected = root / "source"
            selected.write_bytes(b"first")
            pin = producer.pin(selected)
            selected.write_bytes(b"later")
            with self.assertRaises(ValueError):
                producer.exact_file(root, {"file": "source", **pin})
        for value in ("../outside", "/absolute", "a//b", "CON.txt", "a\\b"):
            with self.subTest(path=value), self.assertRaises(ValueError):
                producer.relative(value)

    def wheel(self, metadata=None, wheel=None, extra=()):
        data = io.BytesIO()
        with zipfile.ZipFile(data, "w") as archive:
            archive.writestr("sample_pkg/__init__.py", b"")
            if metadata is not None:
                archive.writestr("sample_pkg-1.0.dist-info/METADATA", metadata)
            if wheel is not None:
                archive.writestr("sample_pkg-1.0.dist-info/WHEEL", wheel)
            for name, content in extra:
                archive.writestr(name, content)
        data.seek(0)
        return zipfile.ZipFile(data)

    def test_wheel_identity_is_checked_without_import_or_process_execution(self):
        metadata = b"Metadata-Version: 2.1\nName: sample_Pkg\nVersion: 1.0\n\nDescription\n"
        wheel = b"Wheel-Version: 1.0\nRoot-Is-Purelib: true\nTag: py3-none-any\n\n"
        with self.wheel(metadata, wheel) as archive, mock.patch.object(producer.subprocess, "run") as run:
            total = producer.wheel_inventory(archive, {"name": "sample-pkg", "version": "1.0"})
            self.assertGreater(total, 0)
            run.assert_not_called()

    def test_wheel_mismatched_or_duplicate_identity_and_bootstrap_labels_refuse(self):
        metadata = "Metadata-Version: 2.1\nName: sample-pkg\nVersion: 1.0\n\n"
        wheel = "Wheel-Version: 1.0\nRoot-Is-Purelib: true\nTag: py3-none-any\n\n"
        for changed in (
            metadata.replace("sample-pkg", "other"),
            metadata.replace("Version: 1.0", "Version: 2.0"),
            metadata.replace("Name:", "Name: sample-pkg\nName:", 1),
            metadata.replace("Version: 1.0", "Version: 1.0\nVersion: 1.0"),
        ):
            with self.subTest(metadata=changed), self.wheel(changed, wheel) as archive:
                with self.assertRaises(ValueError):
                    producer.wheel_inventory(archive, {"name": "sample-pkg", "version": "1.0"})
        with self.wheel(metadata, wheel) as archive, self.assertRaises(ValueError):
            producer.wheel_inventory(archive, {"name": "pip", "version": "1.0"})

    def test_wheel_required_metadata_bounds_and_multiple_distributions_refuse(self):
        metadata = "Metadata-Version: 2.1\nName: sample-pkg\nVersion: 1.0\n\n"
        wheel = "Wheel-Version: 1.0\nRoot-Is-Purelib: true\nTag: py3-none-any\n\n"
        for meta, headers, extra in (
            (None, wheel, ()),
            (metadata, None, ()),
            (metadata, wheel + "x" * 16385, ()),
            (metadata, wheel, (("other-1.dist-info/METADATA", metadata),)),
            (metadata, wheel.replace("Tag:", "Tag: py3-none-any\nTag:", 1), ()),
            (metadata, wheel.replace("py3-none-any", "unframed"), ()),
            (metadata, wheel, (("../outside", b"no"),)),
            (metadata, wheel, (("sample_pkg", b"file conflicts with package directory"),)),
        ):
            with self.subTest(extra=extra), self.wheel(meta, headers, extra) as archive:
                with self.assertRaises(ValueError):
                    producer.wheel_inventory(archive, {"name": "sample-pkg", "version": "1.0"})


if __name__ == "__main__":
    unittest.main()
