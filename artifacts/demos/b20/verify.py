#!/usr/bin/env python3
"""Verify the prepared GlassDB snapshots without loading rust-analyzer again."""
import argparse
from collections import Counter
import gzip
import hashlib
import json
from pathlib import Path


HERE = Path(__file__).resolve().parent
LIBRARIES = {
    f"{package}::lib::{package.replace('-', '_')}"
    for package in [
        "glassdb", "glassdb-backend", "glassdb-backend-gcs", "glassdb-backend-s3",
        "glassdb-bench-scale", "glassdb-concurr", "glassdb-data", "glassdb-proto",
        "glassdb-storage", "glassdb-trans",
    ]
}
NATIVE_ONLY = {
    "glassdb-bench-scale::bin::backendbench",
    "glassdb-bench-scale::bin::perfbench",
    "glassdb-proto::bin::regen-proto",
    "glassdb::bench::diagnostics",
    "glassdb::bench::transactions",
}
CACHE = {"glassdb-storage::bench::cache"}


def verify(profile, path):
    data = path.read_bytes()
    raw = gzip.decompress(data) if path.suffix == ".gz" else data
    report = json.loads(raw)
    snapshot = report["snapshot"]
    metadata = snapshot["analysis"]
    elements, uses = snapshot["elements"], snapshot["uses"]
    assert report["analysis"] == "semantic"
    assert metadata["backend"] == "rust-analyzer"
    assert metadata["version"] == "0.0.352"
    assert metadata["patches"] == ["local-derived-bodies"]
    assert metadata["complete"] is True, snapshot["limitations"]
    assert metadata["tests"] is False
    assert not snapshot["limitations"]
    assert metadata["unresolved_observations"] == 0
    assert all(use["to"] is not None for use in uses)
    assert sum(t["observations"] for t in metadata["targets"]) == len(uses)
    expected = LIBRARIES | CACHE | (NATIVE_ONLY if profile == "native" else set())
    assert {t["id"] for t in metadata["targets"]} == expected
    assert all(t["unresolved_observations"] == 0 for t in metadata["targets"])
    assert all(t["kind"] != "test" and "test" not in t["cfg"] for t in metadata["targets"])
    for use in uses:
        for endpoint in ["from", "to", "member", "target_member"]:
            assert use.get(endpoint) is None or use[endpoint] in elements, use
        assert use["source"]["line"] > 0, use
        path_parts = Path(use["source"]["file"]).parts
        assert "tests" not in path_parts and "fuzz" not in path_parts, use
    runtime = {
        name: sum(use["source"]["file"].endswith(f"/rt/{name}.rs") for use in uses)
        for name in ["native", "sim"]
    }
    assert runtime[profile] > 0, runtime
    assert runtime["sim" if profile == "native" else "native"] == 0, runtime
    return {
        "profile": profile,
        "report_sha256": hashlib.sha256(raw).hexdigest(),
        "elements": len(elements),
        "observations": len(uses),
        "targets": len(metadata["targets"]),
        "unresolved": 0,
        "coverage_notes": 0,
        "complete": True,
        "resolution_states": dict(sorted(Counter(use["resolution"] for use in uses).items())),
        "source_precision": dict(sorted(Counter(use.get("source_precision") for use in uses).items())),
        "runtime_source_observations": runtime,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--data-dir", type=Path, default=HERE)
    args = parser.parse_args()
    print(json.dumps({profile: verify(profile, args.data_dir / f"{profile}.json.gz")
                      for profile in ["native", "sim"]}, indent=2))


if __name__ == "__main__":
    main()
