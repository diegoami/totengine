#!/usr/bin/env python3
"""The unit AI's ferry ring-search tail: `0x50ee31` from `0x514287` to `0x514344` (#114).

Entered at `0x514287` (the ring exhausted, `tools/ai_ring_gate_check.py`'s other exit) from a sentinel
frame with the unit `-0x168`, its civ `-0x180` and its tile `-0xd0`/`-0xe4`; stops at `0x514344`
(the city picker, `tools/ai_ferry_city_check.py`). A unit whose movement left (`0x568f99`) is at most
the move unit `0x5f5eb8` and whose orders (`+0x11`) are go-to `0x0c` tells the AI where it is going:
the midpoint of its tile and its destination (`+0x14`/`+0x16`, halved with the arithmetic shift),
the column moved down by one when odd and the row's parity up by one when odd, in the note
`0x4796d0(me, x, y, 2, 3, map)`.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_ring_common as rc  # noqa: E402
import ai_ring_gate_check as low  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x514287
STOPS = {0x514344: "514344"}
MOVES_RETURN = 0x514293
MOVE_BYTE = 0x5F5EB8


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._moves_back, begin=MOVES_RETURN, end=MOVES_RETURN)

    def _moves_back(self, cpu, _address, _size, _):
        from unicorn.x86_const import UC_X86_REG_EAX
        self.log.append(f"moves={cpu.reg_read(UC_X86_REG_EAX) & 0xFFFFFFFF:x}")

    def run_part(self, locals_):
        self.popups = []
        stop = super().run_part(locals_)
        self.log += [p for p in self.popups if p.startswith("NOTE")]
        return stop


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.4)), edge=0.3, slot0_rate=0.5)
    mover = case["units"][0]
    mover["spent"] = rng.choice((0, 0, 1, 2, 3, 6, 9, 20, 30))
    mover["orders"] = rng.choice((0x0C, 0x0C, 0x0C, 0xFF, 3))
    case["orders"] = mover["orders"]
    case["move_byte"] = rng.choice((1, 2, 3, 3, 3, 4, 6))
    tiles = list(sea.tiles_on_map())
    case["goto"] = rng.choice((tuple(rng.choice(tiles)), tuple(rng.choice(tiles)), (-1, -1), (0, 0),
                               (19, 19), (1, 1), mover["at"]))
    case["mission"] = rng.choice((0, 0x41))
    case["work"] = 0xFF
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    o.w(au.UNITS + 40 * mover["slot"] + 0x0A, mover["spent"], "<B")
    o.w(au.UNITS + 40 * mover["slot"] + 0x11, mover["orders"], "<B")
    o.w(MOVE_BYTE, case["move_byte"], "<B")
    locals_ = {0x168: mover["slot"], 0x180: mover["owner"], 0xD0: mover["at"][0], 0xE4: mover["at"][1]}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    calls = "+".join(o.log) or "-"
    line = " ".join(map(str, [
        f"{case['move_byte']},{case['goto'][0]},{case['goto'][1]},{case['humans']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_types(case),
        f"{mover['spent']}", "->", stop, rc.enc_frame(o), calls]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5925)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ring-tail.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ring-tail-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    slot0: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        low.tally(slot0, case)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_ring_tail_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
        "count": args.count,
        "seed": args.seed,
        "slot0": dict(sorted(slot0.items())),
        "vectors_sha256": hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest(),
    }
    Path(args.out).write_text(json.dumps(report, indent=2) + "\n")
    Path(args.vectors).write_text("\n".join(lines) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "vectors_sha256"}))
    print("sha256", report["vectors_sha256"][:16], "…")


if __name__ == "__main__":
    main()
