#!/usr/bin/env python3
"""Hold the whole Settler decisions of `original-units-1` games against the unpatched ToT unit AI.

The Rust test plays eight games of 300 rounds under the installed Original rules and exports the world before one
Settler decision in 47 and before every one of turns 50, 100, 150, 200, 250 and 300, with what the driver decides. The original's 0x50ee31 decides on the same bytes; its founding and
unit removal are recorded, not run. Compared: the unit's record (place, flags, movement spent, last direction, mission, work,
orders, destination), the random draws, and the changed orders, plans, notes, marks, treaties and attitudes.
"""

import argparse
import hashlib
import json
import os
import subprocess
import sys
import tempfile
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import ai_land_whole_check as land
from ai_settler_whole_check import Original

EVIDENCE = land.EVIDENCE / "ai-settler-live.json"
FIELDS = ("x", "y", "flags", "spent", "damage", "step", "mission", "work", "orders", "goto-x", "goto-y")


def native(job):
    binary, image, part, parts = job
    original = Original(binary)
    out = []
    for n, (world, key, civ, slot, slots) in enumerate(land.contexts(image)):
        if n % parts == part:
            row, _, _ = original.run(world, key, civ, slot, slots)
            out.append((n, row))
    return out


def differences(theirs, ours):
    """The parts of a decision that differ; nothing when the two agree."""
    key, rest = theirs.split(" ", 1)
    record, calls, effects = rest.split(" | ")[:3]
    done = [c.split(":")[0] for c in calls.split(";") if c.split(":")[0] in ("found-city", "remove-unit")]
    if done or ours in ("found-city", "remove-unit"):
        return [] if done[:1] == [ours] else ["effect"]
    ours_record, ours_effects = ours.split(" | ")
    a, b = record.split(" "), ours_record.split(" ")
    out = [] if a[0] == b[0] else ["answer"]
    out += [f for f, x, y in zip(FIELDS, a[1].split(","), b[1].split(",")) if x != y]
    if a[2:] != b[2:]:
        out.append("draws")
    kinds = ("order", "plans", "notes", "marks", "treaty", "attitude")
    pick = lambda text: [e for e in text.split(";") if e.split(":")[0].split("-")[0] in kinds]
    if pick(effects) != pick(ours_effects):
        out.append("effects")
    return out


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true", help="fail unless the committed report regenerates")
    p.add_argument("--image", type=Path, help="reuse an export")
    p.add_argument("--list", action="store_true", help="print every difference")
    a = p.parse_args()
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert hashlib.sha256(binary).hexdigest() == land.BINARY_SHA256
    scratch = land.ROOT / "target"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="settler-live-", dir=scratch) as directory:
        image = a.image or Path(directory) / "worlds.txt"
        if not image.exists():
            subprocess.run(["cargo", "test", "--release", "-p", "engine", "--lib", "export_settler_live_worlds",
                            "--", "--ignored"], cwd=land.ROOT, check=True, stdout=subprocess.DEVNULL,
                           env={**os.environ, "TOTENGINE_LIVE_EXPORT": str(image),
                                "TOTENGINE_LIVE_RULES": str(home / "Original/Rules.txt")})
        ours = Path(f"{image}.engine").read_text().splitlines()
        parts = os.cpu_count() or 1
        with ProcessPoolExecutor(parts) as pool:
            rows = sorted(r for part in pool.map(native, [(binary, image, i, parts) for i in range(parts)])
                          for r in part)
    assert len(rows) == len(ours) and [n for n, _ in rows] == list(range(len(rows)))
    classes, kinds, turns = Counter(), Counter(), Counter()
    for (_, theirs), mine in zip(rows, ours):
        found = differences(theirs, mine)
        classes["+".join(found) or "equal"] += 1
        turn = int(theirs.split("/")[1].split(":")[0])
        if turn % 50 == 0:
            turns[f"turn {turn}, {'different' if found else 'equal'}"] += 1
        kinds[mine if " " not in mine else f"orders {mine.split(' ')[1].split(',')[8]}"] += 1
        if found and a.list:
            print("+".join(found), "\n  native", theirs, "\n  engine", mine)
    report = {"source": "native probe against the driver", "binary_sha256": land.BINARY_SHA256,
              "declaration": " ".join(__doc__.split()), "contexts": len(rows),
              "equal": classes["equal"], "classes": dict(sorted(classes.items())),
              "whole_turns": dict(sorted(turns.items(), key=lambda t: int(t[0].split()[1].strip(",")))),
              "engine_decisions": dict(sorted(kinds.items()))}
    text = json.dumps(report, indent=2) + "\n"
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))
    if a.check:
        if EVIDENCE.read_text() != text:
            sys.exit(f"{EVIDENCE.name}: does not regenerate")
    else:
        EVIDENCE.write_text(text)


if __name__ == "__main__":
    main()
