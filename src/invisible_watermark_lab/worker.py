"""Fixed experimental DWT/DCT lab over a supplied exact sealed prefix.
No package installer, model, video engine, network client or authentication claim.
The Rust owner pins inputs/prefix and owns subprocess/cancellation/acceptance.
"""
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import platform
import resource
import sys

ALGORITHM_BLOB = "323331d1a14fcab153f274f1d65f8be390ca12ff"
MAX_FILE = 16 * 1024 * 1024


def refuse():
    raise ValueError("watermark lab input or native result refused")


def read(path, maximum):
    path = Path(path)
    if path.is_symlink() or not path.is_file() or path.stat().st_size > maximum:
        refuse()
    with path.open("rb") as stream:
        value = stream.read(maximum + 1)
    if len(value) > maximum:
        refuse()
    return value


def write(path, value):
    if not value or len(value) > MAX_FILE:
        refuse()
    with Path(path).open("xb") as stream:
        stream.write(value)
        stream.flush()
        os.fsync(stream.fileno())
    return {"path": str(path), "sha256": hashlib.sha256(value).hexdigest(), "byte_count": len(value)}


def selected_algorithm(job):
    root = Path(job["runtime"]["root"])
    site = root / job["runtime"]["site_packages"]
    if (root.resolve(strict=True) != root or site.resolve(strict=True) != site
            or Path(sys.prefix).resolve(strict=True) != root
            or Path(sys.base_prefix).resolve(strict=True) != root
            or platform.python_implementation() != "CPython"
            or platform.python_version() != job["python_version"]
            or not sys.flags.isolated or not sys.flags.no_site or not sys.dont_write_bytecode):
        refuse()
    # Failure to apply either selected hard limit is a refusal, never a downgrade.
    resource.setrlimit(resource.RLIMIT_AS, (job["memory_bytes"], job["memory_bytes"]))
    resource.setrlimit(resource.RLIMIT_FSIZE, (MAX_FILE, MAX_FILE))
    for name in ("OMP_NUM_THREADS", "MKL_NUM_THREADS", "OPENBLAS_NUM_THREADS"):
        os.environ[name] = "1"
    os.environ["CUDA_VISIBLE_DEVICES"] = ""
    sys.path.insert(0, str(site))
    source = read(site / "imwatermark" / "maxDct.py", 65536)
    identity = hashlib.sha1(b"blob " + str(len(source)).encode("ascii") + b"\0" + source).hexdigest()
    if identity != ALGORITHM_BLOB:
        refuse()
    import cv2
    import numpy as np
    import pywt
    cv2.setNumThreads(1)
    # Load only the reviewed native-array helper, not the model-backed __init__.
    spec = importlib.util.spec_from_file_location("aniflow_selected_max_dct", site / "imwatermark" / "maxDct.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    payload = read(job["payload"]["file"], 32)
    if len(payload) != 32 or hashlib.sha256(payload).hexdigest() != job["payload"]["sha256"]:
        refuse()
    bits = np.unpackbits(np.frombuffer(payload, dtype=np.uint8))
    algorithm = module.EmbedMaxDct(watermarks=bits.tolist(), wmLen=256, scales=[0, 36, 36], block=4)
    return cv2, np, pywt, algorithm, bits


def run(job):
    cv2, np, pywt, algorithm, bits = selected_algorithm(job)
    wrong = bits.copy()
    wrong[0] ^= 1

    def detect(image, expected):
        observed = np.asarray(algorithm.decode(image), dtype=np.uint8)
        if observed.shape != (256,):
            refuse()
        errors = int(np.count_nonzero(observed != expected))
        return {"bit_errors": errors, "bit_count": 256, "exact_match": errors == 0}

    frames = []
    for item in job["frames"]:
        raw = read(item["path"], MAX_FILE)
        if hashlib.sha256(raw).hexdigest() != item["sha256"]:
            refuse()
        image = cv2.imdecode(np.frombuffer(raw, dtype=np.uint8), cv2.IMREAD_UNCHANGED)
        if (image is None or image.dtype != np.uint8
                or image.shape != (item["height"], item["width"], 3)):
            refuse()
        candidate = algorithm.encode(image.copy())
        if candidate.shape != image.shape or candidate.dtype != np.uint8:
            refuse()
        ok, encoded = cv2.imencode(".png", candidate)
        if not ok:
            refuse()
        name = "candidate-" + item["id"] + ".png"
        output = write(name, encoded.tobytes())
        decoded = cv2.imdecode(np.frombuffer(read(name, MAX_FILE), dtype=np.uint8), cv2.IMREAD_UNCHANGED)
        if decoded is None or not np.array_equal(decoded, candidate):
            refuse()
        delta = decoded.astype(np.float64) - image.astype(np.float64)
        mse = float(np.mean(delta * delta))
        ok, compressed = cv2.imencode(".jpg", decoded, [cv2.IMWRITE_JPEG_QUALITY, 85])
        if not ok or len(compressed) > MAX_FILE:
            refuse()
        jpeg_file = write("jpeg85-" + item["id"] + ".jpg", compressed.tobytes())
        jpeg = cv2.imdecode(np.frombuffer(read(jpeg_file["path"], MAX_FILE), dtype=np.uint8), cv2.IMREAD_COLOR)
        h, w, _ = decoded.shape
        crop = decoded[8:h - 8, 8:w - 8]
        resized = cv2.resize(decoded, (w * 3 // 4, h * 3 // 4), interpolation=cv2.INTER_AREA)
        def retained_png(prefix, pixels):
            ok, encoded = cv2.imencode(".png", pixels)
            if not ok:
                refuse()
            file = write(prefix + item["id"] + ".png", encoded.tobytes())
            observed = cv2.imdecode(np.frombuffer(read(file["path"], MAX_FILE), dtype=np.uint8), cv2.IMREAD_UNCHANGED)
            if observed is None or not np.array_equal(observed, pixels):
                refuse()
            return {"detection": detect(observed, bits), "file": file}

        frames.append({
            "id": item["id"], "input_sha256": item["sha256"], "output": output,
            "width": w, "height": h,
            "unmarked_control": detect(image, bits),
            "candidate": detect(decoded, bits),
            "wrong_token": detect(decoded, wrong),
            "jpeg_quality_85": {"detection": detect(jpeg, bits), "file": jpeg_file},
            "crop_8_pixels_each_edge": retained_png("crop8-", crop),
            "resize_three_quarters": retained_png("resize75-", resized),
            "rgb_mse": mse,
            "rgb_psnr_db": None if mse == 0 else 10 * math.log10(255 * 255 / mse),
        })
    return {
        "schema": "aniflow.invisible-watermark-frame-native/v1",
        "algorithm_git_blob": ALGORITHM_BLOB,
        "method": "dwt_dct_u_scale36_block4_payload256_exact",
        "algorithm_key": "none_unkeyed_signal",
        "payload_id": job["payload_id"],
        "model": "none",
        "dependencies": {"numpy": np.__version__, "opencv": cv2.__version__, "pywavelets": pywt.__version__},
        "frames": frames,
        "geometry_preserved": True,
        "video_audio_timing_examined": False,
        "perceptual_approval": False,
        "native_qualified": False,
        "authorship_proven": False,
        "publication_authority": False,
    }


if __name__ == "__main__":
    try:
        job = json.loads(read("private-job.json", 65536))
        result = json.dumps(run(job), allow_nan=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
        if len(result) > 65536:
            refuse()
        sys.stdout.buffer.write(result)
    except Exception:
        # No traceback, source text, credential value, path or native diagnostic.
        sys.stderr.write("watermark lab refused; private diagnostics withheld\n")
        sys.exit(1)
