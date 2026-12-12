"""Authored standard-library controls; not executed in this source sprint."""
import importlib.util
from pathlib import Path
import types
import unittest

source = Path(__file__).resolve().parents[1] / "src" / "cpu_upscale" / "worker.py"
spec = importlib.util.spec_from_file_location("aniflow_cpu_worker", source)
worker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(worker)


class Module:
    def __call__(self, value):
        return self.forward(value)


class CpuTileFailure(unittest.TestCase):
    def test_failed_later_tile_escapes_upstream_runtimeerror_catch(self):
        calls = []
        def model(value):
            calls.append(value)
            if value == "second":
                raise RuntimeError("synthetic native allocation failure")
            return "first complete tile"
        wrapped = worker.fatal_model(model, types.SimpleNamespace(Module=Module))
        self.assertEqual(wrapped("first"), "first complete tile")
        with self.assertRaises(Exception) as caught:
            try:
                wrapped("second")
            except RuntimeError:
                self.fail("upstream would swallow this and could reuse its previous tile")
        self.assertNotIsInstance(caught.exception, RuntimeError)
        self.assertIsInstance(caught.exception.__cause__, RuntimeError)
        self.assertEqual(calls, ["first", "second"])

    def test_ordinary_values_and_other_failures_are_not_changed_to_success(self):
        nn = types.SimpleNamespace(Module=Module)
        self.assertEqual(worker.fatal_model(lambda x: x + 1, nn)(2), 3)
        def fail(_):
            raise ValueError("not an inference result")
        with self.assertRaises(ValueError):
            worker.fatal_model(fail, nn)(2)


if __name__ == "__main__":
    unittest.main()
