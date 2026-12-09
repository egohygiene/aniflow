"""Hermetic controls for the optional local vision adapter.

These fixtures exercise the adapter protocol with in-process fake calls and
temporary PNGs. They are not accepted native media evidence, an Ollama probe,
a model test, an image decoder qualification, or offline/network attestation.
Run explicitly with Python's standard library when qualification is authorized.
"""
import base64
import copy
import hashlib
from http.client import HTTPMessage
import importlib.util
import io
import json
import os
from pathlib import Path
import stat
import struct
import sys
import tempfile
import time
import unittest
from unittest.mock import patch
import zlib


ADAPTER = Path(__file__).resolve().parents[1] / "providers" / "amv-ollama" / "vision.py"
SPEC = importlib.util.spec_from_file_location("aniflow_amv_vision_controls", ADAPTER)
vision = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(vision)


def chunk(kind, data):
    return (struct.pack(">I", len(data)) + kind + data
            + struct.pack(">I", zlib.crc32(kind + data) & 0xffffffff))


def png(width=2, height=2, noisy=False, seed=0):
    count = width * height * 3
    if noisy:
        pixels = b"".join(
            hashlib.sha256(struct.pack(">II", seed, index)).digest()
            for index in range((count + 31) // 32)
        )[:count]
    else:
        pixels = bytes(((seed + 47) % 256, 59, 113)) * (width * height)
    rows = b"".join(b"\x00" + pixels[offset:offset + width * 3]
                    for offset in range(0, count, width * 3))
    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


def fraction(numerator, denominator=24):
    return {"numerator": numerator, "denominator": denominator}


class FakeService:
    """A callable protocol peer, never an HTTP server or listening socket."""

    def __init__(self, request, mutate=None, reply_mutate=None):
        self.request = request
        self.mutate = mutate
        self.reply_mutate = reply_mutate
        self.calls = []
        self.chats = 0

    def __call__(self, address, deadline, method, path, body=None):
        if address != ("127.0.0.1", 11434) or deadline <= time.monotonic():
            raise AssertionError("unexpected address/deadline in fake protocol")
        self.calls.append((method, path, body))
        after_chat = self.chats == 1
        if path == "/api/version":
            value = {"version": self.request["runtime_version"]}
        elif path == "/api/tags":
            value = {"models": [{"name": self.request["model_name"],
                                 "digest": self.request["model_sha256"]}]}
        elif path == "/api/show":
            expected = {"model": self.request["model_name"], "verbose": False}
            if vision.decode(body) != expected:
                raise AssertionError("unexpected show selection")
            value = {"capabilities": ["completion", "vision"]}
        elif path == "/api/chat":
            self.chats += 1
            if self.chats != 1:
                raise AssertionError("adapter retried the model")
            notes = {
                "observed_fact_ids": ["fact-fixture"],
                "observed_image_ids": [self.request["images"][0]["image_id"]],
                "suggestions": [], "questions": [],
            }
            value = {
                "done": True, "done_reason": "stop", "model": self.request["model_name"],
                "message": {"role": "assistant", "content": vision.encode(notes).decode()},
                "prompt_eval_count": 41, "eval_count": 7,
            }
            if self.reply_mutate:
                self.reply_mutate(value)
        else:
            raise AssertionError("unexpected fake protocol path")
        if self.mutate:
            self.mutate(path, after_chat, value)
        return value

    def body(self):
        bodies = [body for method, path, body in self.calls if path == "/api/chat"]
        if len(bodies) != 1:
            raise AssertionError("expected exactly one captured body")
        return bodies[0]


class VisionProtocolControls(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory(prefix="aniflow-vision-controls-")
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name).resolve(strict=True)
        self.request = {
            "schema": "aniflow.amv-ollama-vision-invocation/v1",
            "packet": {
                "schema": "aniflow.amv-vision-packet/v1",
                "packet_sha256": "a" * 64,
                # A protocol seam, not a complete Rust evidence-packet fixture.
                "record_packet": {
                    "schema": "aniflow.amv-evidence-packet/v1",
                    "media_samples": 0, "full_movie_reviewed": False,
                },
                "reference_manifest_sha256": "b" * 64,
                "reference_plan_sha256": "c" * 64,
                "reference_run_manifest_sha256": "d" * 64,
                "reference_checkpoint_sha256": "e" * 64,
                "images": [], "full_movie_reviewed": False,
                "omissions": ["sampled_images_only", "no_whole_movie_review"],
            },
            "identity": {"provider": "ollama-vision", "scope": "selected_samples"},
            "endpoint": "127.0.0.1:11434",
            "runtime_version": "0.12.0", "model_name": "fixture:vision",
            "model_sha256": "f" * 64, "service_egress_disabled_declared": True,
            "context_tokens": 8192, "output_tokens": 512, "timeout_milliseconds": 30000,
            "maximum_images": 8, "maximum_image_bytes": 8_388_608,
            "maximum_total_image_bytes": 16_777_216, "maximum_pixels": 16_777_216,
            "maximum_request_bytes": 262_144, "images": [],
            "template": "Describe only cited records and selected image evidence.",
            "candidate_schema": {
                "$id": "https://example.invalid/not-sent-candidate-schema",
                "type": "object",
                "properties": {
                    "schema": {"const": "aniflow.amv-vision-candidate/v1"},
                    "observed_fact_ids": {"type": "array", "items": {"type": "string"}},
                    "observed_image_ids": {"type": "array", "items": {"type": "string"}},
                    "suggestions": {"type": "array", "items": {"$ref": "#/$defs/note"}},
                    "questions": {"type": "array", "items": {"$ref": "#/$defs/note"}},
                },
                "$defs": {"note": {"type": "object", "additionalProperties": False,
                                  "properties": {"text": {"type": "string"}},
                                  "required": ["text"]}},
            },
        }
        self.add_image("sample-1", png(seed=1), 2, 2)
        self.add_image("sample-2", png(seed=2), 2, 2)

    def add_image(self, image_id, data, width, height):
        path = self.root / (image_id + ".png")
        path.write_bytes(data)
        path.chmod(0o600)
        digest = hashlib.sha256(data).hexdigest()
        ordinal = len(self.request["images"])
        self.request["images"].append({
            "image_id": image_id, "sha256": digest, "byte_count": len(data),
            "file": str(path),
        })
        self.request["packet"]["images"].append({
            "image_id": image_id, "sha256": digest, "byte_count": len(data),
            "width": width, "height": height, "final_frame_ordinal": ordinal,
            "final_pts": fraction(ordinal),
            "source_interval": {"start": fraction(ordinal), "end": fraction(ordinal + 1)},
            # Protocol metadata only; no RGB decode is performed by this harness.
            "decoded_rgb24_sha256": "1" * 64,
        })

    def invoke(self, request=None, service=None):
        request = self.request if request is None else request
        service = FakeService(request) if service is None else service
        with patch.object(vision, "call", side_effect=service), patch.object(
                vision.http.client, "HTTPConnection",
                side_effect=AssertionError("real transport must not be reached")):
            result = vision.invoke(request)
        return result, service

    def refused_before_service(self, request):
        service = FakeService(request)
        with self.assertRaises((vision.Refused, ValueError, OSError)):
            self.invoke(request, service)
        self.assertEqual(service.calls, [])
        return service

    def test_one_call_exact_pre_and_post_observations_and_result_shape(self):
        result, service = self.invoke()
        self.assertEqual([(method, path) for method, path, _ in service.calls], [
            ("GET", "/api/version"), ("GET", "/api/tags"), ("POST", "/api/show"),
            ("POST", "/api/chat"),
            ("GET", "/api/version"), ("GET", "/api/tags"), ("POST", "/api/show"),
        ])
        self.assertEqual(set(result), {
            "schema", "candidate", "runtime_version_reported", "model_name_reported",
            "model_sha256_reported", "vision_capability_reported", "images_sent",
            "request_bytes", "image_bytes", "model_calls", "input_tokens", "output_tokens",
        })
        self.assertEqual(result["schema"], "aniflow.amv-ollama-vision-result/v1")
        self.assertEqual(result["candidate"]["schema"], "aniflow.amv-vision-candidate/v1")
        self.assertEqual(result["candidate"]["packet_sha256"],
                         self.request["packet"]["packet_sha256"])
        self.assertEqual(result["candidate"]["declared_identity"], self.request["identity"])
        self.assertEqual(result["images_sent"], [
            {key: row[key] for key in ("image_id", "sha256", "byte_count")}
            for row in self.request["images"]
        ])
        self.assertEqual(result["request_bytes"], len(service.body()))
        self.assertEqual(result["image_bytes"],
                         sum(row["byte_count"] for row in self.request["images"]))
        self.assertEqual((result["model_calls"], result["input_tokens"],
                          result["output_tokens"]), (1, 41, 7))
        self.assertIs(result["vision_capability_reported"], True)

    def test_payload_uses_ordered_base64_and_portable_records_without_private_paths(self):
        _, service = self.invoke()
        raw = service.body()
        body = vision.decode(raw)
        for row in self.request["images"]:
            self.assertNotIn(row["file"].encode(), raw)
        self.assertNotIn(str(self.root).encode(), raw)
        self.assertFalse(body["stream"])
        self.assertFalse(body["think"])
        self.assertEqual(body["keep_alive"], 0)
        self.assertNotIn("tools", body)
        self.assertEqual(body["messages"][0]["content"], self.request["template"])
        user = body["messages"][1]
        self.assertEqual(vision.decode(user["content"]), self.request["packet"])
        self.assertEqual([base64.b64decode(value, validate=True) for value in user["images"]],
                         [Path(row["file"]).read_bytes() for row in self.request["images"]])
        projected = body["format"]
        self.assertEqual(set(projected["properties"]), set(vision.KEYS))
        self.assertEqual(projected["required"], list(vision.KEYS))
        self.assertEqual(projected["$defs"], self.request["candidate_schema"]["$defs"])
        self.assertIs(projected["additionalProperties"], False)
        self.assertNotIn("$id", projected)
        self.assertNotIn("schema", projected["properties"])

    def test_text_only_model_refuses_before_chat(self):
        def text_only(path, after, value):
            if path == "/api/show":
                value["capabilities"] = ["completion"]
        service = FakeService(self.request, mutate=text_only)
        with self.assertRaises(vision.Refused):
            self.invoke(service=service)
        self.assertEqual(service.chats, 0)
        self.assertEqual(len(service.calls), 3)

    def test_cloud_names_and_markers_refuse_without_chat(self):
        request = copy.deepcopy(self.request)
        request["model_name"] = "fixture:cloud"
        self.refused_before_service(request)
        for location in ("version", "tags", "selected", "show"):
            for marker in ("remote_host", "remote_model", "remote", "cloud"):
                with self.subTest(location=location, marker=marker):
                    def cloud(path, after, value):
                        if location == "version" and path == "/api/version":
                            value[marker] = "private-cloud-canary"
                        if location == "tags" and path == "/api/tags":
                            value[marker] = True
                        if location == "selected" and path == "/api/tags":
                            value["models"][0]["details"] = {marker: "remote"}
                        if location == "show" and path == "/api/show":
                            value["model_info"] = {marker: ["remote"]}
                    service = FakeService(self.request, mutate=cloud)
                    with self.assertRaises(vision.Refused):
                        self.invoke(service=service)
                    self.assertEqual(service.chats, 0)

    def test_ordered_identity_hash_and_exact_byte_pins_precede_service(self):
        cases = []
        request = copy.deepcopy(self.request)
        request["images"].reverse()
        cases.append(("order", request))
        request = copy.deepcopy(self.request)
        request["images"][0]["sha256"] = "2" * 64
        cases.append(("portable-pin-mismatch", request))
        request = copy.deepcopy(self.request)
        request["images"][0]["sha256"] = request["packet"]["images"][0]["sha256"] = "2" * 64
        cases.append(("file-hash-mismatch", request))
        request = copy.deepcopy(self.request)
        request["images"][0]["byte_count"] += 1
        request["packet"]["images"][0]["byte_count"] += 1
        cases.append(("file-size-mismatch", request))
        request = copy.deepcopy(self.request)
        request["packet"]["images"][0]["byte_count"] = True
        cases.append(("boolean-size", request))
        request = copy.deepcopy(self.request)
        request["packet"]["images"][0]["width"] += 1
        cases.append(("header-dimensions", request))
        for label, request in cases:
            with self.subTest(label=label):
                self.refused_before_service(request)

    def test_header_crc_and_non_png_are_refused_even_with_matching_hash(self):
        original = Path(self.request["images"][0]["file"]).read_bytes()
        for label, data in (
                ("crc", original[:29] + bytes([original[29] ^ 1]) + original[30:]),
                ("signature", b"not-a-png" + original[9:])):
            with self.subTest(label=label):
                request = copy.deepcopy(self.request)
                path = self.root / (label + ".png")
                path.write_bytes(data)
                request["images"][0]["file"] = str(path)
                digest = hashlib.sha256(data).hexdigest()
                request["images"][0]["sha256"] = request["packet"]["images"][0]["sha256"] = digest
                request["images"][0]["byte_count"] = request["packet"]["images"][0]["byte_count"] = len(data)
                self.refused_before_service(request)

    @unittest.skipUnless(hasattr(os, "O_NOFOLLOW"), "requires nofollow host API")
    def test_symlink_and_noncanonical_image_paths_are_refused_before_service(self):
        path = Path(self.request["images"][0]["file"])
        alias = self.root / "alias.png"
        alias.symlink_to(path)
        for name in (str(alias), str(self.root) + "/./sample-1.png"):
            request = copy.deepcopy(self.request)
            request["images"][0]["file"] = name
            self.refused_before_service(request)

    def test_selected_raw_per_image_count_and_pixel_caps_are_enforced(self):
        for key, value in (
                ("maximum_images", 1),
                ("maximum_image_bytes", self.request["images"][0]["byte_count"] - 1),
                ("maximum_total_image_bytes",
                 sum(row["byte_count"] for row in self.request["images"]) - 1),
                ("maximum_pixels", 3)):
            with self.subTest(key=key):
                request = copy.deepcopy(self.request)
                request[key] = value
                self.refused_before_service(request)

    def test_complete_encoded_request_budget_is_exact_not_raw_image_size(self):
        self.request["images"] = []
        self.request["packet"]["images"] = []
        self.add_image("large-sample", png(256, 256, noisy=True, seed=3), 256, 256)
        self.request["maximum_request_bytes"] = 33_554_432
        result, service = self.invoke()
        actual = result["request_bytes"]
        self.assertGreater(actual, 262_144)
        self.assertLess(result["image_bytes"], 262_144)
        request = copy.deepcopy(self.request)
        request["maximum_request_bytes"] = actual
        exact, _ = self.invoke(request)
        self.assertEqual(exact["request_bytes"], actual)
        request["maximum_request_bytes"] = actual - 1
        self.refused_before_service(request)
        self.assertEqual(actual, len(service.body()))

    def test_schema_projection_refuses_remote_dangling_and_nested_identifier_refs(self):
        for replacement in (
                {"$ref": "https://example.invalid/schema"},
                {"$ref": "#/$defs/missing"},
                {"$ref": "#/$defs/bad~2escape"},
                {"$dynamicRef": "#/$defs/note"},
                {"$id": "nested-id", "type": "object"}):
            with self.subTest(replacement=replacement):
                request = copy.deepcopy(self.request)
                request["candidate_schema"]["$defs"]["note"] = replacement
                self.refused_before_service(request)

    def test_private_path_or_locator_reflection_is_refused_before_service(self):
        private = self.request["images"][0]["file"]
        for location in ("packet-key", "packet-text", "template", "identity"):
            with self.subTest(location=location):
                request = copy.deepcopy(self.request)
                if location == "packet-key":
                    request["packet"]["record_packet"]["path"] = "canary"
                elif location == "packet-text":
                    request["packet"]["omissions"] = ["private file: " + private]
                elif location == "template":
                    request["template"] = "inspect " + private
                else:
                    request["identity"]["label"] = private
                self.refused_before_service(request)

    def test_closed_invocation_packet_and_sample_shapes_reject_unknown_or_null(self):
        for location, key, value in (
                ("invocation", "extra", None),
                ("invocation", "maximum_images", None),
                ("packet", "extra", None),
                ("packet", "full_movie_reviewed", True),
                ("image", "extra", None),
                ("fact", "extra", None),
                ("fact", "width", True)):
            with self.subTest(location=location, key=key):
                request = copy.deepcopy(self.request)
                target = {"invocation": request, "packet": request["packet"],
                          "image": request["images"][0],
                          "fact": request["packet"]["images"][0]}[location]
                target[key] = value
                self.refused_before_service(request)

    def test_loopback_and_numeric_resource_limits_fail_before_service(self):
        for key, value in (
                ("endpoint", "localhost:11434"), ("endpoint", "8.8.8.8:11434"),
                ("endpoint", "127.0.0.1:11434/path"),
                ("endpoint", "[::1%lo]:11434"), ("endpoint", "127.0.0.1:0"),
                ("context_tokens", 511), ("output_tokens", True),
                ("output_tokens", 2049), ("timeout_milliseconds", 300001),
                ("maximum_images", 9), ("maximum_pixels", 16_777_217),
                ("maximum_request_bytes", 262143),
                ("service_egress_disabled_declared", False)):
            with self.subTest(key=key, value=value):
                request = copy.deepcopy(self.request)
                request[key] = value
                self.refused_before_service(request)
        request = copy.deepcopy(self.request)
        request["context_tokens"] = request["output_tokens"] = 512
        self.refused_before_service(request)

    def test_postflight_identity_capability_or_cloud_drift_refuses_without_retry(self):
        for mode in ("version", "digest", "vision", "cloud"):
            with self.subTest(mode=mode):
                def drift(path, after, value):
                    if not after:
                        return
                    if mode == "version" and path == "/api/version":
                        value["version"] = "different"
                    elif mode == "digest" and path == "/api/tags":
                        value["models"][0]["digest"] = "0" * 64
                    elif mode == "vision" and path == "/api/show":
                        value["capabilities"] = ["completion"]
                    elif mode == "cloud" and path == "/api/show":
                        value["remote_host"] = "cloud-canary"
                service = FakeService(self.request, mutate=drift)
                with self.assertRaises(vision.Refused):
                    self.invoke(service=service)
                self.assertEqual(service.chats, 1)

    def test_duplicate_selected_model_or_large_tag_list_never_calls_chat(self):
        for duplicate in (True, False):
            with self.subTest(duplicate=duplicate):
                def tags(path, after, value):
                    if path == "/api/tags":
                        row = value["models"][0]
                        value["models"] = [row, copy.deepcopy(row)] if duplicate else [
                            {"name": "other-" + str(index), "digest": "0" * 64}
                            for index in range(257)
                        ]
                service = FakeService(self.request, mutate=tags)
                with self.assertRaises(vision.Refused):
                    self.invoke(service=service)
                self.assertEqual(service.chats, 0)

    def test_malformed_chat_completion_and_usage_refuse_without_retry(self):
        def notes(reply):
            return vision.decode(reply["message"]["content"])
        def replace_notes(reply, value):
            reply["message"]["content"] = vision.encode(value).decode()
        mutations = [
            lambda r: r.update(done=False),
            lambda r: r.update(done_reason="length"),
            lambda r: r.update(model="other:vision"),
            lambda r: r.update(tool_calls=[{"name": "tool"}]),
            lambda r: r.update(thinking="hidden"),
            lambda r: r["message"].update(role="user"),
            lambda r: r["message"].update(tool_calls=[{}]),
            lambda r: r["message"].update(thinking="hidden"),
            lambda r: r["message"].update(content="not json"),
            lambda r: r["message"].update(content="x" * 65537),
            lambda r: replace_notes(r, dict(notes(r), extra=None)),
            lambda r: replace_notes(r, dict(notes(r), suggestions=[{}] * 17)),
            lambda r: replace_notes(r, dict(notes(r), observed_image_ids=["sample-1"] * 9)),
            lambda r: r.update(prompt_eval_count=True),
            lambda r: r.update(prompt_eval_count=-1),
            lambda r: r.update(prompt_eval_count=8193),
            lambda r: r.update(eval_count=513),
        ]
        for index, mutate in enumerate(mutations):
            with self.subTest(case=index):
                service = FakeService(self.request, reply_mutate=mutate)
                with self.assertRaises((vision.Refused, ValueError)):
                    self.invoke(service=service)
                self.assertEqual(service.chats, 1)

    def test_missing_usage_remains_unknown_and_is_not_invented(self):
        def missing(reply):
            del reply["prompt_eval_count"]
            del reply["eval_count"]
        result, _ = self.invoke(service=FakeService(self.request, reply_mutate=missing))
        self.assertIsNone(result["input_tokens"])
        self.assertIsNone(result["output_tokens"])

    def test_file_change_after_preflight_or_after_model_is_refused(self):
        path = Path(self.request["images"][0]["file"])
        original = path.read_bytes()
        for phase in ("before-chat", "after-chat"):
            with self.subTest(phase=phase):
                path.write_bytes(original)
                def change(where, after, value):
                    if where == "/api/show" and after == (phase == "after-chat"):
                        path.write_bytes(original[:-1] + bytes([original[-1] ^ 1]))
                service = FakeService(self.request, mutate=change)
                with self.assertRaises(vision.Refused):
                    self.invoke(service=service)
                self.assertEqual(service.chats, 0 if phase == "before-chat" else 1)

    def test_strict_json_rejects_duplicates_and_nonfinite_constants(self):
        for value in ('{"a":1,"a":2}', '{"x":NaN}', '{"x":Infinity}', '{"x":-Infinity}'):
            with self.subTest(value=value):
                with self.assertRaises(vision.Refused):
                    vision.decode(value)

    @unittest.skipUnless(hasattr(os, "O_NOFOLLOW") and hasattr(os, "O_DIRECTORY"),
                         "requires nofollow and directory host APIs")
    def test_main_writes_exclusive_private_output_and_never_overwrites(self):
        source, output = self.root / "invocation.json", self.root / "result.json"
        source.write_bytes(vision.encode(self.request))
        result = {"schema": "synthetic-main-output"}
        argv = [str(ADAPTER), "--input", str(source), "--output", str(output)]
        with patch.object(sys, "argv", argv), patch.object(vision, "invoke", return_value=result):
            vision.main()
        self.assertEqual(vision.decode(output.read_bytes()), result)
        self.assertEqual(stat.S_IMODE(output.stat().st_mode), 0o600)
        with patch.object(sys, "argv", argv), patch.object(vision, "invoke") as invoked:
            with self.assertRaises(vision.Refused):
                vision.main()
            invoked.assert_not_called()
        self.assertEqual(vision.decode(output.read_bytes()), result)
        self.assertEqual(vision.decode(source.read_bytes()), self.request)

    @unittest.skipUnless(hasattr(os, "O_NOFOLLOW") and hasattr(os, "O_DIRECTORY"),
                         "requires nofollow and directory host APIs")
    def test_main_symlink_output_and_failed_invocation_leave_no_new_result(self):
        source, victim = self.root / "invocation.json", self.root / "victim.json"
        source.write_bytes(vision.encode(self.request))
        victim.write_text("private-canary", encoding="utf-8")
        output = self.root / "result.json"
        output.symlink_to(victim)
        argv = [str(ADAPTER), "--input", str(source), "--output", str(output)]
        with patch.object(sys, "argv", argv), patch.object(vision, "invoke") as invoked:
            with self.assertRaises(vision.Refused):
                vision.main()
            invoked.assert_not_called()
        self.assertEqual(victim.read_text(encoding="utf-8"), "private-canary")
        output.unlink()
        with patch.object(sys, "argv", argv), patch.object(
                vision, "invoke", side_effect=vision.Refused()):
            with self.assertRaises(vision.Refused):
                vision.main()
        self.assertFalse(output.exists())


class FakeResponse:
    def __init__(self, body, headers=None, status=200):
        self.status = status
        self.headers = HTTPMessage()
        for key, value in (headers if headers is not None else [
                ("Content-Length", str(len(body)))]):
            self.headers.add_header(key, value)
        self.stream = io.BytesIO(body)

    def getheaders(self):
        return list(self.headers.items())

    def read1(self, maximum):
        return self.stream.read(maximum)


class FakeConnection:
    def __init__(self, response):
        self.response, self.requests, self.closed, self.sock = response, [], False, None

    def request(self, method, path, body=None, headers=None):
        self.requests.append((method, path, body, headers))

    def getresponse(self):
        return self.response

    def close(self):
        self.closed = True


class VisionTransportControls(unittest.TestCase):
    def call(self, response):
        connection = FakeConnection(response)
        with patch.object(vision.http.client, "HTTPConnection", return_value=connection):
            value = vision.call(("127.0.0.1", 11434), time.monotonic() + 30,
                                "GET", "/api/version")
        return value, connection

    def test_bounded_json_body_uses_literal_selected_address_and_closes_transport(self):
        response = FakeResponse(b'{"version":"fixture"}')
        connection = FakeConnection(response)
        with patch.object(vision.http.client, "HTTPConnection", return_value=connection) as constructor:
            value = vision.call(("127.0.0.1", 11434), time.monotonic() + 30,
                                "GET", "/api/version")
        self.assertEqual(value, {"version": "fixture"})
        self.assertEqual(constructor.call_args.args, ("127.0.0.1", 11434))
        self.assertTrue(connection.closed)
        self.assertEqual(connection.requests[0][3]["Accept-Encoding"], "identity")

    def test_redirect_or_ambiguous_framing_is_refused_without_following(self):
        body = b"{}"
        cases = [
            FakeResponse(body, [("Location", "https://example.invalid")], status=302),
            FakeResponse(body, [("Content-Length", "2"), ("Content-Length", "2")]),
            FakeResponse(body, [("Content-Length", "2"), ("Transfer-Encoding", "chunked")]),
            FakeResponse(body, [("Content-Length", "2"), ("Content-Encoding", "gzip")]),
            FakeResponse(body, []),
            FakeResponse(body, [("Content-Length", "3")]),
        ]
        for response in cases:
            with self.subTest(headers=response.getheaders(), status=response.status):
                connection = FakeConnection(response)
                with patch.object(vision.http.client, "HTTPConnection", return_value=connection) as constructor:
                    with self.assertRaises(vision.Refused):
                        vision.call(("127.0.0.1", 11434), time.monotonic() + 30,
                                    "GET", "/api/version")
                self.assertTrue(connection.closed)
                self.assertEqual(constructor.call_count, 1)

    def test_chunked_response_cannot_exceed_measured_response_cap(self):
        response = FakeResponse(b"x" * (vision.RESPONSE_LIMIT + 1),
                                [("Transfer-Encoding", "chunked")])
        with self.assertRaises(vision.Refused):
            self.call(response)


if __name__ == "__main__":
    unittest.main()
