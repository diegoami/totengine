#!/usr/bin/env python3
"""What goes down with a unit that a person disbands (0x56c376(unit, 1), called by the command 0x547c1d after its "Yes").

Executes the unpatched civ2.bak routine under Unicorn on the contexts of tools/unit_loss_check.py (a 20x20 map, units put
down by the original's own 0x569856), with the deletions 0x56b9a4, 0x56ad46 and 0x56a8c2 as they are. The unit is a ship or a
land unit, at sea, aboard or on land; cargo is loaded on the ship, on another ship of the square, or on none; units of another
civ never share the square.

  python3 tools/ship_disband_check.py [--check]
"""
import argparse
import hashlib
import json
import os
import random
from pathlib import Path

import sea_transport_check as sea
import unit_loss_check as loss

EVIDENCE = Path(__file__).resolve().parents[1] / "docs/evidence"
VECTORS, REPORT = (EVIDENCE / f"ship-disband{end}" for end in ("-vectors.txt", ".json"))
DISBAND, COUNT = 0x56C376, 400
HEADER = "# tools/ship_disband_check.py. ground(sea or land) the unit's slot, then the square's units before " \
    "(slot,type,the ship it is loaded on or -1) and the slots alive after; types as in unit-loss-vectors.txt\n"


def context(rng, number):
    """One of the losses' contexts, with the first unit where it is, at sea or ashore."""
    case = loss.random_case(rng, ("trireme", "sea", "trireme", "land")[number % 4])
    unit = case["units"][0]
    ashore = number % 4 == 2 or number % 4 == 3
    case["terrain"][unit["at"]] = 2 if ashore else loss.OCEAN
    aboard = [u for u in case["units"][1:] if u["at"] == unit["at"] and u["type"] in loss.LAND]
    if number % 8 in (0, 1) and aboard:
        unit = rng.choice(aboard)
    return case, unit["slot"], ashore


def build(binary):
    original, rng, lines = loss.Original(binary), random.Random(0x56C376), []
    for number in range(COUNT):
        case, slot, ashore = context(rng, number)
        loss.setup(original, case)
        here = [u for u in case["units"] if u["at"] == case["units"][0]["at"]]
        before = " ".join(f"{u['slot']},{u['type']},{u['word14']}" for u in sorted(here, key=lambda u: u["slot"]))
        others = [u["slot"] for u in case["units"] if u not in here]
        original.call(DISBAND, slot, 1)
        alive = [u["slot"] for u in case["units"] if loss.unit_state(original, u["slot"])[0]]
        assert set(others) <= set(alive), "a unit of another square is gone"
        after = ",".join(str(s) for s in sorted(alive) if s not in others) or "-"
        lines.append(f"{'land' if ashore else 'sea'} {slot} {before} -> {after}")
    text = HEADER + "\n".join(lines) + "\n"
    return text, json.dumps({
        "source": "native probe", "command": "python3 tools/ship_disband_check.py --check",
        "binary_sha256": hashlib.sha256(binary).hexdigest(), "routine": hex(DISBAND), "contexts": len(lines),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}, indent=1) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true")
    check = parser.parse_args().check
    made = build((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes())
    for path, text in zip((VECTORS, REPORT), made):
        if not check:
            path.write_text(text)
        elif path.read_text() != text:
            raise SystemExit(f"{path.name} differs")
    print("ship disband evidence " + ("matches" if check else "written"))


if __name__ == "__main__":
    main()
