#!/usr/bin/env python3
"""Offline schema-reference regressions for the checkout-only handoff lab.

Requires already installed jsonschema and referencing; never retrieves a URI.
Synthetic documents test structure only, not image review, native admission,
timestamps, provider execution or the Rust relational invariants.
"""

from __future__ import annotations

import copy
import json
from pathlib import Path
import unittest

try:
    from jsonschema import Draft202012Validator, FormatChecker, ValidationError
    from referencing import Registry, Resource
    from referencing.exceptions import NoSuchResource, Unresolvable
except ImportError as error:
    raise SystemExit(
        "Handoff schema checks require already installed jsonschema and referencing; "
        "no installation was attempted."
    ) from error

ROOT = Path(__file__).resolve().parents[1]
CANONICAL = "https://github.com/egohygiene/aniflow/"
LAB = "experiments/reference-frame-handoff/"
MANIFEST = "docs/contracts/reference-manifest-v1.schema.json"
SAMPLING = "docs/contracts/reference-sampling-v1.schema.json"
TEMPORAL = "docs/contracts/temporal-inspection-v1.schema.json"
LAB_PATHS = {name: LAB + name + ".schema.json"
             for name in ("handoff", "private", "review", "state", "submission")}
PATHS = (*LAB_PATHS.values(), MANIFEST, SAMPLING, TEMPORAL)


def deny_retrieval(uri):
    """Canonical identifiers are registry keys, not HTTP download endpoints."""
    raise NoSuchResource(ref=uri)


def load_documents():
    return {path: json.loads((ROOT / path).read_text(encoding="utf-8"))
            for path in PATHS}


def validator(path, documents):
    registry = Registry(retrieve=deny_retrieval).with_resources(
        (CANONICAL + location, Resource.from_contents(document))
        for location, document in documents.items()
    )
    return Draft202012Validator(
        documents[path], registry=registry, format_checker=FormatChecker()
    )


def fixtures():
    digest = "a" * 64
    period = {"numerator": 1, "denominator": 24}
    first = {
        "sample_ordinal": 0, "source_ordinal": 0,
        "source_time": {"start": {"numerator": 0, "denominator": 1},
                        "end": copy.deepcopy(period)},
        "reasons": ["first", "periodic"], "filename": "frame-00000000.png",
        "sha256": digest, "byte_count": 100,
        "decoded_rgb24_sha256": digest,
    }
    last = copy.deepcopy(first)
    last.update({
        "sample_ordinal": 1, "source_ordinal": 23, "reasons": ["last"],
        "filename": "frame-00000001.png",
        "source_time": {"start": {"numerator": 23, "denominator": 24},
                        "end": {"numerator": 1, "denominator": 1}},
    })
    sampling = {
        "schema": "aniflow.reference-sampling/v1", "every_n_frames": 24,
        "maximum_samples": 2, "include_first": True, "include_last": True,
        "overflow": "reject",
    }
    handoff = {
        "schema": "aniflow.reference-handoff-lab/v1",
        "request_id": "synthetic-schema-fixture",
        "reference_manifest_sha256": digest, "review_sha256": digest,
        "source_sha256": digest, "first": first, "last": last,
        "experiment": "synthetic-local-copy; no generation, runtime acceptance or human authenticity claim",
    }
    review = {
        "schema": "aniflow.reference-handoff-review-lab/v1",
        "manifest_sha256": digest, "selected_sha256": [digest, digest],
        "reviewer": "synthetic-schema-fixture-not-human-approval",
        "reviewed_at": "2026-12-07T12:00:00Z", "decision": "reviewed-for-handoff",
    }
    private = {
        "schema": "aniflow.reference-handoff-private-lab/v1",
        "producer_label": "synthetic-local-fixture", "account_label": "not selected",
        "prompt": "", "upload_approval": None, "spending_approval": None,
        "maximum_cost_minor": 0, "currency": "USD",
        "deadline_unix_seconds": 2000, "maximum_attempts": 1,
        "maximum_returned_bytes": 1024,
    }
    submission = {
        "schema": "aniflow.reference-handoff-submission-lab/v1",
        "handoff_sha256": digest, "private_request_sha256": digest,
        "candidate_sha256": digest, "candidate_bytes": 100, "submissions": 1,
    }
    state = {
        "schema": "aniflow.reference-handoff-state-lab/v1",
        "handoff_sha256": digest, "private_request_sha256": digest,
        "phase": "admitted",
        "admission": {
            "candidate_sha256": digest, "report_sha256": digest,
            "width": 64, "height": 64, "frame_count": 24,
            "frame_period": period, "duration": {"numerator": 1, "denominator": 1},
        },
    }
    tool = lambda name: {"id": name, "version": "8.0.1", "sha256": digest}
    manifest = {
        "schema": "aniflow.reference-manifest/v1", "source_sha256": digest,
        "source_byte_count": 1000, "source_frames": 24, "source_period": period,
        "width": 64, "height": 64, "policy": sampling,
        "ffmpeg": tool("ffmpeg"), "ffprobe": tool("ffprobe"),
        "images": [first, last],
        "conversion": "explicit_bt709_source_to_full_range_rgb24",
        "native_qualified": False,
    }
    return {LAB_PATHS["handoff"]: handoff, LAB_PATHS["review"]: review,
            LAB_PATHS["private"]: private, LAB_PATHS["submission"]: submission,
            LAB_PATHS["state"]: state, MANIFEST: manifest}


class HandoffSchemaReferences(unittest.TestCase):
    def setUp(self):
        self.documents = load_documents()
        self.examples = fixtures()

    def test_repaired_resource_ids_identify_the_canonical_schema_locations(self):
        for path in (*LAB_PATHS.values(), MANIFEST):
            with self.subTest(path=path):
                self.assertEqual(CANONICAL + path, self.documents[path]["$id"])

    def test_closed_registry_validates_complete_synthetic_documents(self):
        for path, document in self.documents.items():
            with self.subTest(schema=path):
                Draft202012Validator.check_schema(document)
        for path, instance in self.examples.items():
            with self.subTest(instance=path):
                validator(path, self.documents).validate(instance)

    def test_nested_owner_hash_and_temporal_range_are_actually_validated(self):
        path = LAB_PATHS["handoff"]
        for field in ("digest", "denominator"):
            instance = copy.deepcopy(self.examples[path])
            if field == "digest":
                instance["first"]["sha256"] = "not-a-digest"
            else:
                instance["last"]["source_time"]["end"]["denominator"] = 0
            with self.subTest(field=field), self.assertRaises(ValidationError):
                validator(path, self.documents).validate(instance)

    def test_state_temporal_reference_is_actually_validated(self):
        path = LAB_PATHS["state"]
        instance = copy.deepcopy(self.examples[path])
        instance["admission"]["frame_period"]["denominator"] = 0
        with self.assertRaises(ValidationError):
            validator(path, self.documents).validate(instance)

    def test_legacy_relative_ids_cannot_resolve_as_root_resources(self):
        for path in (LAB_PATHS["handoff"], LAB_PATHS["review"],
                     LAB_PATHS["state"], LAB_PATHS["submission"], MANIFEST):
            documents = copy.deepcopy(self.documents)
            documents[path]["$id"] = self.examples[path]["schema"]
            with self.subTest(path=path), self.assertRaises(Unresolvable):
                validator(path, documents).validate(self.examples[path])

    def test_unknown_reference_is_refused_without_network_retrieval(self):
        path = LAB_PATHS["handoff"]
        documents = copy.deepcopy(self.documents)
        documents[path]["properties"]["first"]["$ref"] = (
            "https://example.invalid/unavailable.schema.json"
        )
        with self.assertRaises(Unresolvable):
            validator(path, documents).validate(self.examples[path])


if __name__ == "__main__":
    unittest.main()
