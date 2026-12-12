"""Thin local adapter for the reviewed Real-ESRGAN 0.3.0 helper.

This is trusted dependency execution, not a Python or network sandbox.
The Rust owner stages inputs/weights, pins the whole prefix, supervises the
process, decodes each result independently, and alone publishes candidates.
"""
import hashlib
import importlib.metadata
import json
import os
from pathlib import Path
import platform
import re
import sys
import types

HELPER_BLOB = "67e5232d61e93807f22b052499a733cd348a61a0"


def refuse(message):
    raise ValueError(message)



def fatal_model(inner_model, nn):
    """Keep upstream RuntimeError swallowing from producing repeated tiles."""
    class InferenceFailed(Exception):
        """Escapes the upstream RuntimeError-only handler."""

    class FatalModel(nn.Module):
        def __init__(self, inner):
            super().__init__()
            self.inner = inner

        def forward(self, tensor):
            try:
                return self.inner(tensor)
            except RuntimeError as error:
                raise InferenceFailed("CPU tile failed; discard this chunk") from error

    return FatalModel(inner_model)


def run(job):
    root = Path(job["runtime_root"])
    site = root / job["site_packages"]
    if root.resolve(strict=True) != root or site.resolve(strict=True) != site:
        refuse("CPU prefix/site-packages changed")
    if Path(sys.prefix).resolve(strict=True) != root or Path(sys.base_prefix).resolve(strict=True) != root:
        refuse("Use a sealed CPython prefix; a venv with an external base is not pinned")
    if platform.python_version() != job["python_version"]:
        refuse("Python banner does not match the explicit pin")
    if not sys.flags.isolated or not sys.flags.no_site or not sys.dont_write_bytecode:
        refuse("Worker requires -I -S -B")
    for key in ("XDG_CACHE_HOME", "TORCH_HOME", "MPLCONFIGDIR"):
        os.environ[key] = str(Path.cwd() / "cache")
    os.environ["OMP_NUM_THREADS"] = "1"
    os.environ["MKL_NUM_THREADS"] = "1"
    os.environ["OPENBLAS_NUM_THREADS"] = "1"
    os.environ["CUDA_VISIBLE_DEVICES"] = ""
    os.environ["PYTORCH_ENABLE_MPS_FALLBACK"] = "0"
    # -S skips sitecustomize, user site and .pth execution. Only the explicitly
    # selected installed dependency directory is added; no cwd/PYTHONPATH.
    sys.path.insert(0, str(site))
    if importlib.metadata.version("realesrgan") != "0.3.0":
        refuse("Only the reviewed Real-ESRGAN 0.3.0 helper is admitted")
    if importlib.metadata.version("basicsr") != "1.4.2":
        refuse("Only the selected BasicSR 1.4.2 API is admitted")
    torch_version = importlib.metadata.version("torch")
    parsed = re.fullmatch(r"2\.(\d+)\.(\d+)(?:\+[A-Za-z0-9._]+)?", torch_version)
    if parsed is None or int(parsed.group(1)) < 6:
        refuse("weights_only loading requires a stable PyTorch >=2.6,<3 runtime")
    helper = site / "realesrgan" / "utils.py"
    helper_bytes = helper.read_bytes()
    helper_blob = hashlib.sha1(
        b"blob " + str(len(helper_bytes)).encode("ascii") + b"\0" + helper_bytes
    ).hexdigest()
    if helper_blob != HELPER_BLOB:
        refuse("The Real-ESRGAN helper source differs from the reviewed Git blob")
    import cv2
    import numpy as np
    import torch
    from torchvision.transforms.functional import rgb_to_grayscale
    # BasicSR 1.4.2 imports the former module spelling. Reuse the maintained
    # function; no transform implementation or model architecture is copied.
    compatibility = types.ModuleType("torchvision.transforms.functional_tensor")
    compatibility.rgb_to_grayscale = rgb_to_grayscale
    sys.modules["torchvision.transforms.functional_tensor"] = compatibility
    from basicsr.archs.rrdbnet_arch import RRDBNet
    from realesrgan.utils import RealESRGANer
    torch.set_num_threads(1)
    torch.set_num_interop_threads(1)
    torch.set_default_dtype(torch.float32)
    torch.set_default_device("cpu")
    torch.set_grad_enabled(False)
    scale, blocks = {
        "realesrgan_x2plus": (2, 23),
        "realesrgan_x4plus_anime6b": (4, 6),
    }[job["model"]]
    weights = Path(job["weights"])
    if not weights.is_absolute() or weights.resolve(strict=True) != weights:
        refuse("Only a staged local checkpoint is accepted")
    if hashlib.sha256(weights.read_bytes()).hexdigest() != job["weights_sha256"]:
        refuse("Staged PyTorch checkpoint changed")
    original_load = torch.load
    loads = []

    def pinned_load(path, *args, **kwargs):
        if args or set(kwargs) - {"map_location"} or Path(path) != weights or loads:
            refuse("Unexpected checkpoint load or DNI/download request")
        loads.append(str(path))
        return original_load(str(weights), map_location=torch.device("cpu"),
                             weights_only=True, mmap=False)

    torch.load = pinned_load
    try:
        model = RRDBNet(num_in_ch=3, num_out_ch=3, num_feat=64,
                        num_block=blocks, num_grow_ch=32, scale=scale)
        upsampler = RealESRGANer(
            scale=scale, model_path=str(weights), model=model,
            tile=job["tile_size"], tile_pad=10, pre_pad=0,
            half=False, device=torch.device("cpu"), gpu_id=None,
        )
    finally:
        torch.load = original_load
    if len(loads) != 1:
        refuse("Exactly one weights_only checkpoint load is required")

    upsampler.model = fatal_model(upsampler.model, torch.nn)
    input_root = Path(job["input"])
    output_root = Path(job["output"])
    width, height = job["width"], job["height"]
    names = job["filenames"]
    if len(names) != len(set(names)) or not 1 <= len(names) <= 256:
        refuse("Invalid finite CPU chunk")
    if set(p.name for p in input_root.iterdir()) != set(names) or any(output_root.iterdir()):
        refuse("Private CPU inputs/outputs differ from exact chunk")
    with torch.inference_mode():
        for name in names:
            if Path(name).name != name or not name.endswith(".png"):
                refuse("Invalid private PNG basename")
            image = cv2.imread(str(input_root / name), cv2.IMREAD_UNCHANGED)
            if image is None or image.dtype != np.uint8 or image.shape != (height, width, 3):
                refuse("CPU input must decode to exactly the selected RGB8 geometry")
            result, _ = upsampler.enhance(image, outscale=scale)
            if result.dtype != np.uint8 or result.shape != (height * scale, width * scale, 3):
                refuse("CPU output is incomplete, resized or has an unsupported channel profile")
            target = output_root / name
            if target.exists():
                refuse("CPU output already exists")
            ok, encoded = cv2.imencode(".png", result)
            if not ok or len(encoded) > job["maximum_output_frame_bytes"]:
                refuse("CPU output encoding exceeds the selected finite bound")
            with target.open("xb") as output:
                output.write(encoded.tobytes())
                output.flush()
                os.fsync(output.fileno())
    if set(p.name for p in output_root.iterdir()) != set(names):
        refuse("CPU output membership differs from the complete chunk")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        refuse("Expected exactly one private CPU job")
    with open(sys.argv[1], "rb") as source:
        raw = source.read(262145)
    if len(raw) > 262144:
        refuse("CPU job exceeds 256 KiB")
    run(json.loads(raw))
