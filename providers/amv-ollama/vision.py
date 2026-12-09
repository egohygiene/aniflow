"""One explicitly selected local image-evidence call through the owned runtime.

Only pinned bounded PNG samples and portable record facts are sent. Whole-movie
review, model installation, tools, retries and cloud fallback are unsupported.
API version/digest/capability checks are service observations, not weight,
offline-egress or OS-network-sandbox attestation. The parent process runtime
owns the hard deadline, cancellation and final candidate validation.
"""
import base64
import hashlib
import http.client
import ipaddress
import json
import os
from pathlib import Path
import re
import stat
import struct
import sys
import time
import zlib


INPUT_LIMIT = 2_097_152
RESPONSE_LIMIT = 262_144
OUTPUT_LIMIT = 131_072
MAX_REQUEST = 33_554_432
KEYS = ("observed_fact_ids", "observed_image_ids", "suggestions", "questions")
INVOCATION_KEYS = {
    "schema", "packet", "identity", "endpoint", "runtime_version", "model_name",
    "model_sha256", "service_egress_disabled_declared", "context_tokens",
    "output_tokens", "timeout_milliseconds", "maximum_images",
    "maximum_image_bytes", "maximum_total_image_bytes", "maximum_pixels",
    "maximum_request_bytes", "images", "template", "candidate_schema",
}
PACKET_KEYS = {
    "schema", "packet_sha256", "record_packet", "reference_manifest_sha256",
    "reference_plan_sha256", "reference_run_manifest_sha256",
    "reference_checkpoint_sha256", "images", "full_movie_reviewed", "omissions",
}
IMAGE_KEYS = {"image_id", "sha256", "byte_count", "file"}
FACT_KEYS = {
    "image_id", "sha256", "byte_count", "width", "height",
    "final_frame_ordinal", "final_pts", "source_interval", "decoded_rgb24_sha256",
}
PRIVATE_KEYS = {
    "file", "path", "locator", "directory", "run_directory",
    "source_run_directory", "frames_directory",
}


class Refused(Exception):
    pass


def require(condition):
    if not condition:
        raise Refused()


def unique_object(pairs):
    value = {}
    for key, member in pairs:
        require(key not in value)
        value[key] = member
    return value


def decode(data):
    return json.loads(
        data, object_pairs_hook=unique_object,
        parse_constant=lambda _: (_ for _ in ()).throw(Refused()),
    )


def encode(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode("utf-8")


def bounded_integer(value, minimum, maximum):
    require(type(value) is int and minimum <= value <= maximum)


def digest(value):
    require(isinstance(value, str) and re.fullmatch(r"[a-f0-9]{64}", value))


def endpoint(value):
    require(isinstance(value, str) and len(value) <= 64 and "%" not in value)
    if value.startswith("["):
        host, separator, port = value[1:].partition("]:")
    else:
        require(value.count(":") == 1)
        host, separator, port = value.rpartition(":")
    require(separator and ipaddress.ip_address(host).is_loopback)
    require(port.isascii() and port.isdigit() and 0 < int(port) < 65536)
    return host, int(port)


def empty_marker(value):
    return (value is None or value is False or value == ""
            or isinstance(value, (list, dict)) and not value)


def reject_cloud(record):
    require(isinstance(record, dict))
    for key in ("remote_host", "remote_model", "remote", "cloud"):
        if key in record:
            require(empty_marker(record[key]))
    for key in ("details", "model_info"):
        if key in record:
            require(isinstance(record[key], dict))
            reject_cloud(record[key])


def call(address, deadline, method, path, body=None):
    require((method, path) in {
        ("GET", "/api/version"), ("GET", "/api/tags"),
        ("POST", "/api/show"), ("POST", "/api/chat"),
    })
    require(body is None or isinstance(body, bytes) and len(body) <= MAX_REQUEST)
    remaining = deadline - time.monotonic()
    require(remaining > 0)
    connection = http.client.HTTPConnection(*address, timeout=remaining)
    try:
        connection.request(
            method, path, body=body,
            headers={"Content-Type": "application/json", "Accept-Encoding": "identity",
                     "Connection": "close"},
        )
        response = connection.getresponse()
        headers = response.getheaders()
        require(response.status == 200
                and sum(len(key) + len(value) for key, value in headers) <= 16_384)
        lengths = response.headers.get_all("Content-Length", [])
        transfers = response.headers.get_all("Transfer-Encoding", [])
        encodings = response.headers.get_all("Content-Encoding", [])
        require(len(lengths) <= 1 and len(transfers) <= 1 and len(encodings) <= 1
                and not (lengths and transfers))
        require(not encodings or encodings[0].lower() == "identity")
        require((lengths and lengths[0].isascii() and lengths[0].isdigit()
                 and int(lengths[0]) <= RESPONSE_LIMIT)
                or (transfers and transfers[0].lower() == "chunked"))
        chunks, size = [], 0
        while True:
            remaining = deadline - time.monotonic()
            require(remaining > 0)
            if connection.sock is not None:
                connection.sock.settimeout(remaining)
            part = response.read1(min(65_536, RESPONSE_LIMIT + 1 - size))
            if not part:
                break
            chunks.append(part)
            size += len(part)
            require(size <= RESPONSE_LIMIT)
        data = b"".join(chunks)
        require(time.monotonic() <= deadline)
        if lengths:
            require(len(data) == int(lengths[0]))
        return decode(data)
    finally:
        connection.close()


def observe(request, address, deadline):
    version = call(address, deadline, "GET", "/api/version")
    require(isinstance(version, dict)
            and version.get("version") == request["runtime_version"])
    reject_cloud(version)
    tags = call(address, deadline, "GET", "/api/tags")
    require(isinstance(tags, dict) and isinstance(tags.get("models"), list)
            and len(tags["models"]) <= 256)
    reject_cloud(tags)
    require(all(isinstance(model, dict) for model in tags["models"]))
    found = [model for model in tags["models"]
             if model.get("name") == request["model_name"]]
    require(len(found) == 1 and found[0].get("digest") == request["model_sha256"])
    reject_cloud(found[0])
    shown = call(
        address, deadline, "POST", "/api/show",
        encode({"model": request["model_name"], "verbose": False}),
    )
    require(isinstance(shown, dict))
    reject_cloud(shown)
    capabilities = shown.get("capabilities")
    require(isinstance(capabilities, list) and len(capabilities) <= 64
            and all(isinstance(value, str) and 0 < len(value) <= 64
                    for value in capabilities)
            and "vision" in capabilities)


def local_format(candidate):
    require(isinstance(candidate, dict)
            and isinstance(candidate.get("properties"), dict)
            and isinstance(candidate.get("$defs", {}), dict))
    properties = candidate["properties"]
    require(all(isinstance(properties.get(key), (dict, bool)) for key in KEYS))
    projected = {
        "type": "object", "additionalProperties": False, "required": list(KEYS),
        "properties": {key: properties[key] for key in KEYS},
        "$defs": candidate.get("$defs", {}),
    }

    def pointer(reference):
        require(isinstance(reference, str) and reference.startswith("#/"))
        current = projected
        for token in reference[2:].split("/"):
            require(not re.search(r"~(?![01])", token))
            token = token.replace("~1", "/").replace("~0", "~")
            if isinstance(current, dict):
                require(token in current)
                current = current[token]
            elif isinstance(current, list):
                require(token.isascii() and token.isdigit()
                        and str(int(token)) == token and int(token) < len(current))
                current = current[int(token)]
            else:
                raise Refused()
        require(isinstance(current, (dict, bool)))

    def walk(value):
        if isinstance(value, dict):
            require(not {"$id", "$dynamicRef", "$recursiveRef", "$anchor",
                         "$dynamicAnchor"}.intersection(value))
            for key, child in value.items():
                if key == "$ref":
                    pointer(child)
                else:
                    walk(child)
        elif isinstance(value, list):
            for child in value:
                walk(child)

    walk(projected)
    return projected


def portable(value, private_files):
    if isinstance(value, dict):
        require(not PRIVATE_KEYS.intersection(value))
        for child in value.values():
            portable(child, private_files)
    elif isinstance(value, list):
        for child in value:
            portable(child, private_files)
    elif isinstance(value, str):
        value.encode("utf-8")
        require(not value.startswith(("/", "\\\\"))
                and not re.match(r"^[A-Za-z]:[\\/]", value)
                and all(name not in value for name in private_files))


def rational(value):
    require(isinstance(value, dict) and set(value) == {"numerator", "denominator"})
    bounded_integer(value["numerator"], -(1 << 63), (1 << 63) - 1)
    bounded_integer(value["denominator"], 1, (1 << 63) - 1)


def image_rows(request):
    packet, images = request["packet"], request["images"]
    require(isinstance(packet, dict) and set(packet) == PACKET_KEYS
            and packet.get("schema") == "aniflow.amv-vision-packet/v1"
            and packet.get("full_movie_reviewed") is False)
    digest(packet.get("packet_sha256"))
    for key in ("reference_manifest_sha256", "reference_plan_sha256",
                "reference_run_manifest_sha256", "reference_checkpoint_sha256"):
        digest(packet[key])
    require(isinstance(packet["omissions"], list) and len(packet["omissions"]) <= 32
            and all(isinstance(value, str) and len(value.encode("utf-8")) <= 1024
                    for value in packet["omissions"]))
    records = packet.get("record_packet")
    require(isinstance(records, dict)
            and records.get("schema") == "aniflow.amv-evidence-packet/v1"
            and type(records.get("media_samples")) is int and records["media_samples"] == 0
            and records.get("full_movie_reviewed") is False)
    facts = packet.get("images")
    require(isinstance(images, list) and isinstance(facts, list)
            and 1 <= len(images) <= request["maximum_images"] and len(images) == len(facts))
    seen, total = set(), 0
    for image, fact in zip(images, facts):
        require(isinstance(image, dict) and set(image) == IMAGE_KEYS
                and isinstance(fact, dict) and set(fact) == FACT_KEYS)
        identity = image["image_id"]
        require(isinstance(identity, str)
                and re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]{0,63}", identity)
                and identity not in seen)
        seen.add(identity)
        digest(image["sha256"])
        digest(fact["decoded_rgb24_sha256"])
        bounded_integer(image["byte_count"], 1, request["maximum_image_bytes"])
        bounded_integer(fact["byte_count"], 1, request["maximum_image_bytes"])
        require(isinstance(image["file"], str))
        require(all(image[key] == fact[key] for key in ("image_id", "sha256", "byte_count")))
        bounded_integer(fact["width"], 1, request["maximum_pixels"])
        bounded_integer(fact["height"], 1, request["maximum_pixels"])
        require(fact["width"] * fact["height"] <= request["maximum_pixels"])
        bounded_integer(fact["final_frame_ordinal"], 0, (1 << 64) - 1)
        rational(fact["final_pts"])
        interval = fact["source_interval"]
        require(isinstance(interval, dict) and set(interval) == {"start", "end"})
        rational(interval["start"])
        rational(interval["end"])
        start, end = interval["start"], interval["end"]
        require(start["numerator"] * end["denominator"]
                < end["numerator"] * start["denominator"])
        total += image["byte_count"]
        require(total <= request["maximum_total_image_bytes"])
    return images, facts, total


def subject(metadata):
    return (metadata.st_dev, metadata.st_ino, metadata.st_size,
            metadata.st_mtime_ns, metadata.st_ctime_ns)


def pinned_png(image, fact, maximum, deadline):
    name = image["file"]
    require(isinstance(name, str) and len(name.encode("utf-8")) <= 4096
            and not any(ord(char) < 32 or 127 <= ord(char) <= 159 for char in name))
    path = Path(name)
    require(path.is_absolute() and str(path) == name
            and ".." not in path.parts and path.resolve(strict=True) == path)
    require(hasattr(os, "O_NOFOLLOW"))
    descriptor = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | getattr(os, "O_NONBLOCK", 0))
    try:
        before = os.fstat(descriptor)
        require(stat.S_ISREG(before.st_mode) and before.st_size == image["byte_count"]
                and 0 < before.st_size <= maximum)
        blocks, size = [], 0
        while True:
            require(time.monotonic() <= deadline)
            block = os.read(descriptor, min(65_536, maximum + 1 - size))
            if not block:
                break
            blocks.append(block)
            size += len(block)
            require(size <= maximum)
        data = b"".join(blocks)
        after = os.fstat(descriptor)
        named = os.stat(path, follow_symlinks=False)
        require(stat.S_ISREG(named.st_mode) and subject(before) == subject(after)
                and subject(before) == subject(named) and path.resolve(strict=True) == path)
    finally:
        os.close(descriptor)
    require(len(data) == image["byte_count"]
            and hashlib.sha256(data).hexdigest() == image["sha256"]
            and len(data) >= 33 and data[:8] == b"\x89PNG\r\n\x1a\n"
            and data[8:12] == b"\x00\x00\x00\x0d" and data[12:16] == b"IHDR")
    width, height = struct.unpack(">II", data[16:24])
    require((width, height) == (fact["width"], fact["height"])
            and zlib.crc32(data[12:29]) & 0xffffffff == struct.unpack(">I", data[29:33])[0])
    return data


def usage(reply, key, maximum):
    value = reply.get(key)
    require(value is None or type(value) is int and 0 <= value <= maximum)
    return value


def invoke(request):
    require(isinstance(request, dict) and set(request) == INVOCATION_KEYS
            and request["schema"] == "aniflow.amv-ollama-vision-invocation/v1"
            and request["service_egress_disabled_declared"] is True)
    bounded_integer(request["context_tokens"], 512, 32768)
    bounded_integer(request["output_tokens"], 1, 2048)
    require(request["output_tokens"] < request["context_tokens"])
    bounded_integer(request["timeout_milliseconds"], 1, 300000)
    bounded_integer(request["maximum_images"], 1, 8)
    bounded_integer(request["maximum_image_bytes"], 1, 8_388_608)
    bounded_integer(request["maximum_total_image_bytes"], 1, 16_777_216)
    bounded_integer(request["maximum_pixels"], 1, 16_777_216)
    bounded_integer(request["maximum_request_bytes"], 262_144, MAX_REQUEST)
    require(isinstance(request["runtime_version"], str)
            and re.fullmatch(r"[A-Za-z0-9._+-]{1,64}", request["runtime_version"]))
    require(isinstance(request["model_name"], str)
            and re.fullmatch(r"[A-Za-z0-9._:/+-]{1,48}", request["model_name"])
            and ":cloud" not in request["model_name"].lower())
    digest(request["model_sha256"])
    require(isinstance(request["identity"], dict)
            and isinstance(request["template"], str)
            and 0 < len(request["template"].encode("utf-8")) <= 2048)
    address = endpoint(request["endpoint"])
    deadline = time.monotonic() + request["timeout_milliseconds"] / 1000
    images, facts, image_bytes = image_rows(request)
    private_files = [image["file"] for image in images]
    portable(request["packet"], private_files)
    portable(request["template"], private_files)
    portable(request["identity"], private_files)
    blobs = [pinned_png(image, fact, request["maximum_image_bytes"], deadline)
             for image, fact in zip(images, facts)]
    projected = local_format(request["candidate_schema"])
    payload = {
        "model": request["model_name"], "stream": False, "think": False, "keep_alive": 0,
        "format": projected,
        "options": {"temperature": 0, "num_ctx": request["context_tokens"],
                    "num_predict": request["output_tokens"]},
        "messages": [{"role": "system", "content": request["template"]},
                     {"role": "user", "content": encode(request["packet"]).decode("utf-8"),
                      "images": [base64.b64encode(data).decode("ascii") for data in blobs]}],
    }
    body = encode(payload)
    require(len(body) <= request["maximum_request_bytes"])
    observe(request, address, deadline)
    for image, fact, original in zip(images, facts, blobs):
        require(pinned_png(image, fact, request["maximum_image_bytes"], deadline) == original)
    reply = call(address, deadline, "POST", "/api/chat", body)
    require(isinstance(reply, dict) and reply.get("done") is True
            and reply.get("done_reason") == "stop" and reply.get("model") == request["model_name"]
            and not reply.get("tool_calls") and not reply.get("thinking"))
    reject_cloud(reply)
    message = reply.get("message")
    require(isinstance(message, dict) and message.get("role") == "assistant"
            and not message.get("tool_calls") and not message.get("thinking"))
    text = message.get("content")
    require(isinstance(text, str) and len(text.encode("utf-8")) <= 65_536)
    notes = decode(text)
    require(isinstance(notes, dict) and set(notes) == set(KEYS)
            and all(isinstance(notes[key], list) and len(notes[key]) <= 16 for key in KEYS)
            and len(notes["observed_image_ids"]) <= 8)
    input_tokens = usage(reply, "prompt_eval_count", request["context_tokens"])
    output_tokens = usage(reply, "eval_count", request["output_tokens"])
    observe(request, address, deadline)
    for image, fact, original in zip(images, facts, blobs):
        require(pinned_png(image, fact, request["maximum_image_bytes"], deadline) == original)
    candidate = {
        "schema": "aniflow.amv-vision-candidate/v1",
        "packet_sha256": request["packet"]["packet_sha256"],
        "declared_identity": request["identity"], **notes,
    }
    result = {
        "schema": "aniflow.amv-ollama-vision-result/v1", "candidate": candidate,
        "runtime_version_reported": request["runtime_version"],
        "model_name_reported": request["model_name"],
        "model_sha256_reported": request["model_sha256"],
        "vision_capability_reported": True,
        "images_sent": [{key: image[key] for key in ("image_id", "sha256", "byte_count")}
                        for image in images],
        "request_bytes": len(body), "image_bytes": image_bytes, "model_calls": 1,
        "input_tokens": input_tokens, "output_tokens": output_tokens,
    }
    require(len(encode(result)) <= OUTPUT_LIMIT)
    return result


def main():
    require(len(sys.argv) == 5 and sys.argv[1] == "--input" and sys.argv[3] == "--output")
    source, output = Path(sys.argv[2]), Path(sys.argv[4])
    require(source.is_absolute() and output.is_absolute()
            and source.resolve(strict=True) == source
            and output.parent.resolve(strict=True) == output.parent)
    require(hasattr(os, "O_NOFOLLOW") and hasattr(os, "O_DIRECTORY"))
    descriptor = os.open(source, os.O_RDONLY | os.O_NOFOLLOW | getattr(os, "O_NONBLOCK", 0))
    with os.fdopen(descriptor, "rb") as handle:
        before = os.fstat(handle.fileno())
        require(stat.S_ISREG(before.st_mode) and before.st_size <= INPUT_LIMIT)
        data = handle.read(INPUT_LIMIT + 1)
        require(subject(before) == subject(os.fstat(handle.fileno()))
                and subject(before) == subject(os.stat(source, follow_symlinks=False)))
    require(len(data) <= INPUT_LIMIT)
    parent = os.open(output.parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        parent_subject = os.fstat(parent)
        require(stat.S_ISDIR(parent_subject.st_mode))
        try:
            os.stat(output.name, dir_fd=parent, follow_symlinks=False)
        except FileNotFoundError:
            pass
        else:
            raise Refused()
        encoded = encode(invoke(decode(data)))
        require(0 < len(encoded) <= OUTPUT_LIMIT)
        current_parent = os.stat(output.parent, follow_symlinks=False)
        require(stat.S_ISDIR(current_parent.st_mode)
                and (current_parent.st_dev, current_parent.st_ino)
                == (parent_subject.st_dev, parent_subject.st_ino)
                and output.parent.resolve(strict=True) == output.parent)
        descriptor = os.open(
            output.name, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW,
            0o600, dir_fd=parent,
        )
        with os.fdopen(descriptor, "wb") as handle:
            handle.write(encoded)
            handle.flush()
            os.fsync(handle.fileno())
        os.fsync(parent)
    finally:
        os.close(parent)


if __name__ == "__main__":
    try:
        main()
    except (Exception, KeyboardInterrupt):
        sys.stderr.write("local_amv_vision_provider_refused\n")
        sys.exit(2)
