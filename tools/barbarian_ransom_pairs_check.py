#!/usr/bin/env python3
"""Both answers to every ransom of tools/barbarian_unit_check.py (#876), each from the same position.

The contexts of that probe in which the original (unpatched civ2.bak, routine 0x509a51 under Unicorn) asks for a ransom are
run twice, once refused and once paid. The two runs draw the same numbers and ask the same amount. Two lines each, refused
first, in the format of docs/evidence/barbarian-unit-vectors.txt. The vectors hold synthetic numbers only.

  CIVTOT_HOME=/path/to/CIVTOT python3 tools/barbarian_ransom_pairs_check.py --report R.json --vectors V.txt"""
import argparse
import hashlib
import json
import os
import random
from pathlib import Path

from barbarian_unit_check import Original, encode, partisans, random_case


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=3000)
    p.add_argument("--seed", type=int, default=876)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, stacks = Original(binary), random.Random(a.seed), [], 0
    for k in range(a.count + a.count // 10):
        case = random_case(rng) if k < a.count else partisans(rng)
        o.visit(case)
        if "ransom" not in o.log:
            continue
        runs = []
        for pays in (0, 1):
            mine = {**case, "pays": pays}
            outcome = o.visit(mine)
            lines.append(encode(mine, outcome, o))
            runs.append((outcome, list(o.log), list(o.draws)))
        (no, no_log, no_draws), (yes, yes_log, yes_draws) = runs
        amount = next(e for e in no_log if e.startswith("amount:"))
        assert no_draws == yes_draws and amount in yes_log
        assert no[0] == 0 and yes[0] == 1 and no[2] == case["gold"]
        gone = [x - y for x, y in zip(no[2], yes[2]) if x != y]
        assert gone == [int(amount[7:])], gone
        stacks += sum(e.startswith("stack:") for e in yes_log)
        assert not any(e.startswith("stack:") for e in no_log)
    text = "# refused, then paid, from one position; fields as in barbarian-unit-vectors.txt\n" + "\n".join(lines) + "\n"
    report = {"probe": "tools/barbarian_ransom_pairs_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe", "routine": "0x509a51",
              "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "seed": a.seed, "positions": len(lines) // 2,
              "stacks_removed_when_paid": stacks, "stacks_removed_when_refused": 0,
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    print(json.dumps(report, indent=1))
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")


if __name__ == "__main__":
    main()
