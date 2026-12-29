#!/usr/bin/env python3
"""Whom the original counts as lost in battle, for the score and the reports.

The 1,300 moves of `tools/unit_loss_check.py` again, in the unpatched civ2.bak under Unicorn: battles at sea and on
land, stacks, sunk ships with cargo, attacks out of ships and on coasts. After each the counters at 0x5f69d0, one
byte for each civilization (3,348 bytes apart) and unit type, are read. 0x53fd49 adds to them.
The counters start at 0, but for every seventh move, where they start at 254 and 255 by turns: a byte stays at 255.
"""

import argparse
import hashlib
import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import unit_loss_check as loss  # noqa: E402

COUNTERS, TYPES = 0x5F69D0, 80


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    seen, setup = {"n": 0}, loss.setup

    def prepared(o, case):
        dest = setup(o, case)
        n = seen["n"]
        seen["start"] = 0 if n % 7 else 254 + n // 7 % 2
        seen.update(o=o, n=n + 1)
        for civ in range(8):
            for kind in range(TYPES):
                o.w(COUNTERS + loss.CIV_STRIDE * civ + kind, seen["start"], "<B")
        return dest

    def counted(_case, _before, _outcome):
        out = []
        for civ in range(8):
            for kind in range(TYPES):
                count = seen["o"].r(COUNTERS + loss.CIV_STRIDE * civ + kind, "<B")
                if count != seen["start"]:
                    out.append(f"{civ},{kind},{count}")
        return f"{seen['start']} " + ("+".join(out) or "-")

    loss.setup, loss.encode = prepared, counted
    lines = loss.run(binary, 800)
    text = "# the counters' start -> civ,type,count where it has changed; a line for each of unit-loss-vectors.txt\n"
    text += "\n".join(lines) + "\n"
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x54c69b (flags 3), reaching 0x541425 and 0x53fd49",
        "cases": len(lines),
        "with_losses": sum(not line.endswith("-") for line in lines),
        "with_more_than_one": sum("+" in line or any(int(p.split(",")[2]) in range(2, 200) for p in
                                  line.split(" ")[1].split("+") if p != "-") for line in lines),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "with_losses", "with_more_than_one", "vectors_sha256")}))


if __name__ == "__main__":
    main()
