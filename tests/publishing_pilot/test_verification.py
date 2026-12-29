import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
import verify_publishing as check


class VerificationTests(unittest.TestCase):
    def test_cargo_must_pass_every_named_case_once(self):
        lines = [f"test tests::{name} ... ok\n" for name in check.CHECKS]
        self.assertEqual(check.checked_names("".join(lines)), 32)
        for rows in ([], lines[1:], lines + lines[:1], lines[1:] + [lines[0].replace("ok", "ignored")]):
            with self.assertRaises(ValueError):
                check.checked_names("".join(rows))

    def test_passing_states_cannot_hide_missing_observations(self):
        pilot = dict(state="passed", source_preserved=True, manual_cues_preserved=2,
                     unreviewed_export_refused=True, completed_resume_preserved=True,
                     outputs={"h264_delivery": {}})
        qc = dict(state="passed", original_inventory_preserved=True, qc_readback_preserved=True,
                  wrong_receipt_pin_refused=True, measurement={}, qc_receipt_sha256="0" * 64)
        self.assertTrue(check.checked_reports(pilot, qc)["review_required"])
        for record, key in ((pilot, "manual_cues_preserved"), (pilot, "source_preserved"),
                            (qc, "qc_readback_preserved"), (qc, "wrong_receipt_pin_refused")):
            previous = record.pop(key)
            with self.assertRaises(ValueError):
                check.checked_reports(pilot, qc)
            record[key] = previous
