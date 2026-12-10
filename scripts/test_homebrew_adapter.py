"""Authored synthetic adapter controls; no native binary, brew or release execution."""
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from release import homebrew

class HomebrewAdapterControls(unittest.TestCase):
    def asset(self, target="aarch64-apple-darwin"):
        return homebrew.Asset(target, "aniflow-v0.3.0-" + target + ".tar.gz",
                              "a"*64, "b"*64, "c"*64, "d"*40, 123)
    def test_formula_retains_architecture_descriptor_and_does_not_fetch_models(self):
        text = homebrew.formula([self.asset()], "v0.3.0", "d"*40).decode()
        self.assertIn("on_arm do", text)
        self.assertIn('pkgshare.install_symlink libexec/"contracts"', text)
        self.assertIn("exact FFmpeg/ffprobe 8.0.1", text)
        self.assertNotIn("post_install", text)
        self.assertNotIn("curl ", text)
        self.assertNotIn('depends_on "ffmpeg"', text)
    def test_asset_version_revision_digest_and_duplicates_are_not_guessed(self):
        for version, revision in [('v0.3.0"; system("bad")', "d"*40), ("v0.3.0", "e"*40)]:
            with self.assertRaises(ValueError):
                homebrew.formula([self.asset()], version, revision)
        with self.assertRaises(ValueError):
            homebrew.formula([self.asset(), self.asset()], "v0.3.0", "d"*40)
    def test_unsigned_bundle_refuses_before_creating_adapter(self):
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / "new-adapter"
            with patch.object(homebrew.bundle, "verify_bundle", side_effect=ValueError("unsigned")):
                with self.assertRaises(ValueError):
                    homebrew.generate(Path(temp), "v0.3.0", "d"*40, output)
            self.assertFalse(output.exists())

if __name__ == "__main__":
    unittest.main()
