#!/usr/bin/env python3
"""The nuclear blast 0x540a13 over land that the rules close to all units (#800).

The contexts of tools/nuclear_check.py (unpatched civ2.bak under Unicorn, the same original callees and
the same replaced presentation), with the per-map landing table 0x66f8c6 holding -2 for a random set of
land terrains as well as for the ocean. The tile effects 0x570b62 ask 0x5706e4 at 0x570e21 and skip the
fallout 0x570aba there; every other effect stays. That tool's own vectors have only the ocean closed.

Each line is a line of docs/evidence/nuclear-vectors.txt behind the mask of the closed land terrains
(bit t: terrain t). The vectors hold synthetic maps and numbers only.

  CIVTOT_HOME=... python3 tools/nuclear_impassable_check.py --report docs/evidence/nuclear-impassable.json \\
      --vectors docs/evidence/nuclear-impassable-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
from pathlib import Path

import air_units_check as au
import nuclear_check as nuclear

plain_setup = nuclear.setup


def closed_setup(o, case):
    plain_setup(o, case)
    for terrain in range(10):
        if case["closed"] >> terrain & 1:
            o.w(nuclear.LANDING + 24 * terrain, -2, "<b")


def run(binary, count, seed=800):
    nuclear.setup = closed_setup
    o = nuclear.Original(binary)
    rng = random.Random(seed)
    lines, reached = [], {"tiles hit": 0, "closed land": 0, "closed land left without fallout": 0,
                          "closed land polluted before": 0, "open land": 0, "open land with fallout": 0}
    for _ in range(count):
        case = nuclear.random_case(rng)
        case["closed"] = rng.randrange(1 << 10) if rng.random() < 0.9 else 0
        line = nuclear.run_case(o, case)
        lines.append(f"{case['closed']:#x} {line}")
        out = line.split(" -> ")[1].split(" ")
        if out[0] == "0":
            continue
        cities = {c["at"] for c in case["cities"]}
        for k, tile in enumerate(nuclear.block(case)):
            terrain = case["terrain"][tile]
            if terrain == au.OCEAN or tile in cities:
                continue
            reached["tiles hit"] += 1
            after = int(out[2][2 * k:2 * k + 2], 16) >> 7
            if case["closed"] >> terrain & 1:
                reached["closed land"] += 1
                before = case["flags"].get(tile, 0) >> 7
                assert after == before, line
                reached["closed land polluted before" if before else "closed land left without fallout"] += 1
            else:
                reached["open land"] += 1
                reached["open land with fallout"] += after
    return lines, reached


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=1000)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines, reached = run(binary, args.cases)
    text = "# closed_land_mask, then the fields of nuclear-vectors.txt:\n" + nuclear.HEADER + "\n".join(lines) + "\n"
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched",
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x540a13 (blast), 0x570b62 (tile effects), 0x5706e4 (closed terrain, called at 0x570e21), "
                    "0x570aba (fallout)",
        "command": "python3 tools/nuclear_impassable_check.py --report docs/evidence/nuclear-impassable.json "
                   "--vectors docs/evidence/nuclear-impassable-vectors.txt",
        "cases": len(lines),
        "supplied": "the landing table 0x66f8c6: -2 for the ocean and the masked land terrains, 0 elsewhere",
        "replacement_callees": "those of tools/nuclear_check.py: animation, notices, network messages, redraws",
        "reached": reached,
        "not_reached": "the current map's number 0x6762f8 other than 0; terrain numbers above 10",
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "reached", "vectors_sha256")}))


if __name__ == "__main__":
    main()
