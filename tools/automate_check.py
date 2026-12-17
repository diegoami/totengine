#!/usr/bin/env python3
"""The original's Automate Settler command and the order-clearing helper (#560, Automate Settler first slice).

Executes the unpatched civ2.bak routines under Unicorn on the harness of
tools/pillage_check.py:

* `0x549c81()`, the command behind ORDERS/Automate Settler (called from the key
  handler `0x40f1c4` and the menu `0x4bd377`): for the active unit (word
  `0x60764e`), when its type's role byte (`0x5f4712`) is 5 (Settlers), it sets
  bit `0x8000` of the unit record's word `+6`; any other role changes nothing;
* `0x56d0eb(slot)`, the helper that stops a unit's automation: for a slot of 0
  or more it writes orders `0xff` (`+0x11`) and clears bit `0x8000` of word `+6`;
  a negative slot does nothing.

Bit `0x8000` is what the human's unit loop `0x473127` tests (`test ah,0x80` at
`0x47342c`) before it runs the unit AI dispatcher `0x51b2bf` for the unit: it is
the "automated" mark. The vectors hold synthetic numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import air_units_check as au  # noqa: E402
import pillage_check as pc  # noqa: E402

COMMAND, CLEAR = 0x549C81, 0x56D0EB
ACTIVE = 0x60764E
FLAG = 0x8000


def run_case(o, rng):
    case = pc.random_case(rng, "work")
    pc.setup(o, case)
    mover = case["units"][0]
    slot, typ = mover["slot"], mover["type"]
    role = rng.choice((5, 5, 5, 0, 1, 2, 3, 4, 6, 7, 8, 9, 0xFF))
    o.w(au.TYPES + 40 * typ + 0x12, role, "<B")
    base = au.UNITS + 40 * slot
    flags = rng.choice((0, FLAG, 0x2000, 0x2000 | FLAG, 0x40, 0x10, rng.randrange(0x10000)))
    orders = rng.choice((0xFF, 0x0C, 0x02, 0x04, 0x05, 0x1C, 0x00, 0x01))
    o.w(base + 6, flags, "<H")
    o.w(base + 0x11, orders, "<B")
    o.w(ACTIVE, slot, "<h")
    o.call(COMMAND)
    after_cmd = (o.r(base + 6, "<H"), o.r(base + 0x11, "<B"))
    target = rng.choice((slot, slot, slot, -1))
    o.call(CLEAR, target)
    after_clear = (o.r(base + 6, "<H"), o.r(base + 0x11, "<B"))
    line = (f"{role} {flags:#06x} {orders:#04x} -> {after_cmd[0]:#06x},{after_cmd[1]:#04x} "
            f"{target} -> {after_clear[0]:#06x},{after_clear[1]:#04x}")
    return line, (role, flags, after_cmd, after_clear, target)


HEADER = (
    "# automate 0x549c81 + clear 0x56d0eb: role(+0x12 of the type) flags_word_+6 orders_+0x11 -> "
    "after_command(flags,orders) clear_target_slot(-1: none) -> after_clear(flags,orders)\n")


def run(binary, count, seed=5601):
    o = pc.Original(binary)
    rng = random.Random(seed)
    return [run_case(o, rng) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=1500)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    results = run(binary, args.cases)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    set_by_command = sum(1 for _, (r, f, c, _, _) in results if c[0] & FLAG and not f & FLAG)
    cleared = sum(1 for _, (r, f, c, a, t) in results if t >= 0 and not a[0] & FLAG and c[0] & FLAG)
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x549c81 (Automate Settler command), 0x56d0eb (clear orders and automation)",
        "replacement_callees": {"as tools/pillage_check.py": "its harness's replacements"},
        "cases": len(results),
        "flag_set_by_command": set_by_command,
        "flag_cleared_by_helper": cleared,
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
