#!/usr/bin/env python3
"""Offline schema-reference regressions for plan-only finishing variants.

All instances are synthetic shape fixtures, not native acceptance or planner
output. Rust retains cross-field identities, source observations and effects.
No tools, media, providers, network retrieval or installed binaries are used.
"""
from __future__ import annotations

import copy
import json
from pathlib import Path
import unittest

try:
    from jsonschema import Draft202012Validator
    from referencing import Registry, Resource
    from referencing.exceptions import NoSuchResource, Unresolvable
except ImportError as error:
    raise SystemExit(
        "Finishing schema checks require already installed jsonschema/referencing packages."
    ) from error

ROOT = Path(__file__).resolve().parents[1]
BASE = "https://github.com/egohygiene/aniflow/"
REQUEST = "docs/contracts/finishing-variants-request-v1.schema.json"
PLAN = "docs/contracts/finishing-variants-plan-v1.schema.json"
PATHS = (
    REQUEST,
    PLAN,
    "docs/contracts/finishing-request-v1.schema.json",
    "docs/contracts/final-video-handoff-v1.schema.json",
    "docs/contracts/delivery-metadata-summary-v1.schema.json",
    "docs/contracts/delivery-metadata-policy-v1.schema.json",
    "docs/contracts/caption-configuration-v1.schema.json",
    "docs/contracts/music-video-intent-v1.schema.json",
    "docs/contracts/temporal-inspection-v1.schema.json",
    "docs/contracts/pipeline-run-outcome-v1.schema.json",
    "providers/video-assembly/configuration.schema.json",
)


def no_retrieval(uri):
    # Canonical identifiers name resources; they are not download endpoints.
    raise NoSuchResource(ref=uri)


def schema_documents():
    return {
        path: json.loads((ROOT / path).read_text(encoding="utf-8"))
        for path in PATHS
    }


def registry_for(documents):
    return Registry(retrieve=no_retrieval).with_resources(
        (BASE + path, Resource.from_contents(document))
        for path, document in documents.items()
    )


def rational(numerator, denominator=1):
    return {"numerator": numerator, "denominator": denominator}


def interval():
    return {"start": rational(0), "end": rational(1)}


def metadata_summary():
    return {
        "schema": "aniflow.delivery-metadata-summary/v1",
        "mode": "minimal",
        "status": "clean_within_scope",
        "before_fields": 0,
        "after_fields": 0,
        "residual_fields": 0,
        "regenerated_fields": 0,
        "inspected_scope": "synthetic shape only",
        "unsupported_scope": "no opaque inspection",
        "source_credentials": "not asserted",
        "signal_marks": "not asserted",
    }


def settings():
    return {
        "schema": "aniflow.video-assembly-configuration/v1",
        "ffmpeg": {
            "executable": "/synthetic/ffmpeg",
            "version": "8.0.1",
            "sha256": "a" * 64,
        },
        "ffprobe": {
            "executable": "/synthetic/ffprobe",
            "version": "8.0.1",
            "sha256": "b" * 64,
        },
    }


def request_fixture():
    delivery = settings()
    delivery["delivery_metadata"] = {
        "schema": "aniflow.delivery-metadata-policy/v1",
        "mode": "minimal",
        "approved": {},
    }
    return {
        "schema": "aniflow.finishing-variants-request/v1",
        "video_run_directory": "/synthetic/accepted",
        "original_source_id": "source_video",
        "master_artifact_id": "lossless_master",
        "output_directory": "/synthetic/variants",
        "delivery": delivery,
        "captions": {
            "lyrics_run_directory": "/synthetic/lyrics",
            "lyrics_delivery_directory": "/synthetic/subtitles",
            "configuration": {
                "schema": "aniflow.caption-configuration/v1",
                "mode": "burn_in",
                "settings": settings(),
                "font": {"file": "/synthetic/font.ttf", "sha256": "c" * 64},
                "style": {
                    "font_size": 40,
                    "bottom_margin": 32,
                    "foreground": "ffffff",
                    "box_color": "000000",
                    "box_opacity": 180,
                },
                "preview_cue_indices": [0],
            },
        },
        "variants": [{
            "id": "captioned",
            "role": "captioned",
            "required": True,
            "output_path": "captioned.mp4",
            "destinations": [],
            "audio": "preserve_exact",
        }],
    }


def plan_fixture():
    request = request_fixture()
    master = {
        "artifact_id": "lossless_master",
        "variant": "clean_archival_master",
        "locator": "/synthetic/accepted/master.mp4",
        "sha256": "d" * 64,
        "byte_count": 4096,
        "width": 16,
        "height": 16,
        "frame_count": 24,
        "frame_rate": rational(24),
        "video_interval": interval(),
        "video_duration": rational(1),
        "video_codec": "ffv1",
        "pixel_format": "bgr0",
        "color_primaries": "bt709",
        "color_transfer": "bt709",
        "color_matrix": "gbr",
        "color_range": "pc",
        "sample_aspect_ratio": "1/1",
        "orientation_degrees": 0,
        "audio": {
            "codec": "aac",
            "profile": "LC",
            "sample_rate_hz": 48000,
            "channels": 2,
            "channel_layout": "stereo",
            "interval": interval(),
            "packet_configuration_timing_sha256": "e" * 64,
        },
        "metadata": metadata_summary(),
        "producer_lock_sha256": "a" * 64,
        "stage_invocation_sha256": "b" * 64,
        "stage_checkpoint_sha256": "c" * 64,
        "private_report_sha256": "d" * 64,
    }
    variant = {
        "selection": request["variants"][0],
        "media_binding_sha256": "a" * 64,
        "output_binding_sha256": "b" * 64,
        "encode_group_sha256": "c" * 64,
        "filter_chain_sha256": "d" * 64,
        "pass_count": 1,
        "pass_filter_chain_sha256": ["d" * 64],
        "retained_output_upper_bound_bytes": 8192,
        "actual_final_bytes": None,
        "actual_final_sha256": None,
        "steps": [
            {"phase": phase, "readiness": "pending_owner_support", "reason": "shape fixture only"}
            for phase in (
                "branding", "captions", "color", "invisible_mark", "final_encode",
                "metadata_mux", "credentials", "final_validation", "final_review"
            )
        ],
    }
    return {
        "schema": "aniflow.finishing-variants-plan/v1",
        "project_sha256": "a" * 64,
        "payload": {
            "request": request,
            "accepted_completion_id": "b" * 64,
            "original_source": {
                "id": "source_video", "artifact_type": "video/mp4",
                "sha256": "c" * 64, "byte_count": 8192, "file_count": 1,
            },
            "archival_master": master,
            "components": [
                {"path": "/synthetic/ffmpeg", "sha256": "a" * 64, "byte_count": 1024},
                {"path": "/synthetic/ffprobe", "sha256": "b" * 64, "byte_count": 1024},
            ],
            "captions_binding_sha256": "c" * 64,
            "variants": [variant],
            "compatible_encode_groups": [{
                "encode_group_sha256": "c" * 64, "variant_ids": ["captioned"], "pass_count": 1,
            }],
            "retained_outputs_upper_bound_bytes": 8192,
            "peak_working_bytes": None,
            "free_space_observed": False,
            "extraction_or_upscale_requested": False,
            "execution_available": False,
            "acceptance_scope": (
                "read_only_intent_only; groups_are_not_native_reuse; "
                "no_output_review_or_publication_acceptance"
            ),
        },
    }


class FinishingVariantSchemaTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.documents = schema_documents()
        cls.registry = registry_for(cls.documents)

    def validator(self, path):
        return Draft202012Validator(self.documents[path], registry=self.registry)

    def test_resource_identity_and_schema_syntax(self):
        for path, document in self.documents.items():
            with self.subTest(path=path):
                self.assertEqual(document["$id"], BASE + path)
                Draft202012Validator.check_schema(document)
        self.assertEqual(
            self.documents[REQUEST]["properties"]["schema"]["const"],
            "aniflow.finishing-variants-request/v1",
        )
        self.assertEqual(
            self.documents[PLAN]["properties"]["schema"]["const"],
            "aniflow.finishing-variants-plan/v1",
        )

    def test_request_reaches_caption_and_metadata_owners_offline(self):
        self.validator(REQUEST).validate(request_fixture())

    def test_plan_reaches_nested_master_audio_and_metadata_offline(self):
        self.validator(PLAN).validate(plan_fixture())

    def test_nested_request_constraints_are_not_bypassed(self):
        valid = request_fixture()
        for field in ("mode", "version", "policy"):
            instance = copy.deepcopy(valid)
            if field == "mode":
                instance["captions"]["configuration"]["mode"] = "automatic"
            elif field == "version":
                instance["captions"]["configuration"]["settings"]["ffmpeg"]["version"] = "unversioned"
            else:
                instance["delivery"]["delivery_metadata"]["approved"]["title"] = "forbidden in minimal mode"
            with self.subTest(field=field):
                self.assertTrue(list(self.validator(REQUEST).iter_errors(instance)))

    def test_nested_plan_constraints_are_not_bypassed(self):
        for field in ("video", "audio", "metadata", "created-output"):
            instance = plan_fixture()
            master = instance["payload"]["archival_master"]
            if field == "video":
                master["video_interval"]["end"]["denominator"] = 0
            elif field == "audio":
                master["audio"]["interval"]["end"]["denominator"] = 0
            elif field == "metadata":
                master["metadata"]["mode"] = "automatic"
            else:
                instance["payload"]["variants"][0]["actual_final_bytes"] = 4096
            with self.subTest(field=field):
                self.assertTrue(list(self.validator(PLAN).iter_errors(instance)))

    def test_missing_resource_is_refused_without_network_retrieval(self):
        with self.assertRaises(Unresolvable):
            self.registry.resolver().lookup(BASE + "unregistered.schema.json")


if __name__ == "__main__":
    unittest.main()
