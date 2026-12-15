"""Decode-only actual retained pixels. No embedding, model, network or repair."""
import importlib.util
import json
import math
import sys


def run(job, worker):
    cv2, np, pywt, algorithm, bits = worker.selected_algorithm(job)
    wrong = bits.copy()
    wrong[0] ^= 1

    def image(item):
        raw = worker.read(item["path"], worker.MAX_FILE)
        if worker.hashlib.sha256(raw).hexdigest() != item["sha256"]:
            worker.refuse()
        pixels = cv2.imdecode(np.frombuffer(raw, dtype=np.uint8), cv2.IMREAD_UNCHANGED)
        if (pixels is None or pixels.dtype != np.uint8
                or pixels.shape != (item["height"], item["width"], 3)):
            worker.refuse()
        return pixels

    frames = []
    if len(job["frames"]) != len(job["references"]):
        worker.refuse()
    for item, reference in zip(job["frames"], job["references"]):
        if (item["id"] != reference["id"] or item["width"] != reference["width"]
                or item["height"] != reference["height"]):
            worker.refuse()
        pixels = image(item)
        unmarked = image(reference)
        observed = np.asarray(algorithm.decode(pixels), dtype=np.uint8)
        if observed.shape != (256,):
            worker.refuse()

        def score(expected):
            errors = int(np.count_nonzero(observed != expected))
            return {"bit_errors": errors, "bit_count": 256, "exact_match": errors == 0}

        delta = pixels.astype(np.float64) - unmarked.astype(np.float64)
        mse = float(np.mean(delta * delta))
        frames.append({
            "id": item["id"], "input_sha256": item["sha256"],
            "reference_sha256": reference["sha256"],
            "rgb24_sha256": worker.hashlib.sha256(pixels[:, :, ::-1].tobytes()).hexdigest(),
            "reference_rgb24_sha256": worker.hashlib.sha256(unmarked[:, :, ::-1].tobytes()).hexdigest(),
            "width": item["width"], "height": item["height"],
            "expected_token": score(bits), "wrong_token": score(wrong),
            "rgb_mse": mse,
            "rgb_psnr_db": None if mse == 0 else 10 * math.log10(255 * 255 / mse),
        })
    return {
        "schema": "aniflow.invisible-watermark-detection-native/v1",
        "algorithm_git_blob": worker.ALGORITHM_BLOB,
        "method": "decode_only_dwt_dct_u_scale36_block4_payload256_exact",
        "algorithm_key": "none_unkeyed_signal", "payload_id": job["payload_id"],
        "dependencies": {"numpy": np.__version__, "opencv": cv2.__version__, "pywavelets": pywt.__version__},
        "frames": frames, "embedding_performed": False, "native_qualified": False,
        "perceptual_approval": False, "authorship_proven": False, "publication_authority": False,
    }


if __name__ == "__main__":
    try:
        spec = importlib.util.spec_from_file_location("aniflow_fixed_lab", "worker.py")
        worker = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(worker)
        job = json.loads(worker.read("private-job.json", 65536))
        result = json.dumps(run(job, worker), allow_nan=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
        if len(result) > 65536:
            worker.refuse()
        sys.stdout.buffer.write(result)
    except Exception:
        sys.stderr.write("watermark detector refused; private diagnostics withheld\n")
        sys.exit(1)
