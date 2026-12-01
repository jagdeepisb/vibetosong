#!/usr/bin/env python3
"""Offline integrity checks for the method catalogue and writing journeys."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
catalogue = json.loads((ROOT / "catalogue/methods.json").read_text())
journeys = json.loads((ROOT / "catalogue/journeys.json").read_text())
methods = catalogue["methods"]
assert catalogue["schema_version"] == 1
ids = {m["id"] for m in methods}
assert len(ids) == len(methods), "duplicate method IDs"
assert {p.stem for p in (ROOT / "methods").glob("*.md")} == ids
for method in methods:
    assert method["method_path"] == f"methods/{method['id']}.md"
    for key in ("title", "summary", "input", "output", "fallback"):
        assert method[key].strip(), (method["id"], key)
    for key in ("method_path", "example_path"):
        assert (ROOT / method[key]).is_file(), (method["id"], key)
    assert set(method["tool_ids"]) <= {"parse", "repetition", "validate", "format"}
    if method["tool_ids"]:
        assert method["minimum_tool_version"]
assert len({j["id"] for j in journeys}) == len(journeys)
for journey in journeys:
    assert journey["title"] and journey["description"]
    steps = [step[0] for step in journey["steps"]]
    assert len(steps) >= 2 and len(set(steps)) == len(steps)
    assert set(steps) <= ids, journey["id"]
    assert all(step[1].strip() for step in journey["steps"])
print(f"Verified {len(methods)} methods and {len(journeys)} guided journeys.")
