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
# Guard the ten deep examples against accidental replacement with short stubs.
flagship = [
    "find-an-everyday-song",
    "draft-from-a-scene",
    "compare-hooks-for-one-listener",
    "build-a-lyric-turn",
    "draft-a-chorus",
    "place-music-in-a-scene",
    "revise-a-specific-line",
    "plan-a-song-arrangement",
    "check-brand-claims-in-lyrics",
    "write-a-production-brief",
]
for name in flagship:
    body = (ROOT / "methods" / f"{name}.md").read_text()
    for heading in ("## Procedure", "## Fictional walkthrough", "## Quality check"):
        assert heading in body, (name, heading)
    assert len(body.split()) >= 200, (name, "needs a complete method and example")
    assert "Handoff" in body, (name, "needs a continuation option")

studies = (ROOT / "examples/studio-demonstrations.md").read_text()
for title in ("The green bicycle", "The last train home", "Before the street wakes", "The empty stairwell"):
    assert title in studies, title
assert "not customer commissions" in studies.lower() or "not customer" in studies.lower()

worked = (ROOT / "examples/complete-journeys.md").read_text()
assert "## Journey A:" in worked and "## Journey B:" in worked
assert worked.count("### ") >= 13
worksheet = (ROOT / "examples/journey-worksheet.md").read_text()
for phrase in ("Starting material", "Angle and premise", "Draft", "Review", "Handoff"):
    assert phrase in worksheet
assert (ROOT / "LICENSE-DECISION.md").is_file()
print(f"Verified {len(methods)} methods, {len(journeys)} guided journeys, 10 flagship methods, 4 creative studies and 2 worked journeys.")
