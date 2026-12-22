#!/usr/bin/env python3
"""The AI air-unit routine `0x50d562`, the approach to a target: `0x50e288` to `0x50e58b` (#114).

Entered at `0x50e288` (after the role-3 target loop, `tools/ai_air_bomb_check.py`) from a frame with the nine arguments and the
locals the block reads: the unit `-0x34`, the best target `-0x54`, its distance `-0x0c`, the budget `-0x10`, the nearest own
city's distance `-0x48` and the unit's civ `-0x58`; stops at the epilogue `0x50ee2c` (answer -1 after the go-to
`0x505b1f(unit, 0x41, x, y)` towards the target, logged `goto:`), at `0x50e58b` (the next block) or at `0x50e969` (no target).
Everything else runs natively; the global `0x5e6f70` (the distance scratch of the city search) is recorded.

What it does: without a target it leaves at `0x50e969`. With one farther than the budget but a city within it, it leaves at `0x50e58b`.
It attacks at once (go-to `0x41`) when, with the target within reach, the budget less the distance covers the city distance and the
target is 1 away, or when no city is within the budget. Otherwise it looks at the target's eight neighbours that hold no city
and no unit of another civ and are within the target's distance less 1 of `(*x, *y)`: for each it finds its nearest own city
(`0x5e6f70`, 0 when none) and keeps the nearest (`-0x4c`) with that city `-0x14`; a target and a neighbour together within the
budget attack, else the block ends at `0x50e58b`.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_air_common as ac  # noqa: E402
import ai_ring_common as rc  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x50E288
STOPS = {ac.EPILOGUE: "50ee2c", 0x50E58B: "50e58b", 0x50E969: "50e969"}
SCRATCH = 0x5E6F70
GOTO = 0x505B1F


class Original(ac.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        # The go-to is a stub here: logged and answered 0 (the block ends with answer -1 after it).
        self.cpu.hook_add(UC_HOOK_CODE, self._goto_stub, begin=GOTO, end=GOTO)

    def _goto_stub(self, cpu, _address, _size, _):
        self.log.append("goto:" + ":".join(str(self._arg(cpu, n)) for n in range(1, 5)))
        self._return(cpu, 0)

    def _logged(self, cpu, address, size, user):
        if address != GOTO:
            super()._logged(cpu, address, size, user)


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.25, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    if rng.random() < 0.2:
        mover["owner"] = me = 0
    tids = sorted(au.UNIT_TYPES)
    tiles = list(sea.tiles_on_map())
    case["at"] = mover["at"] if rng.random() < 0.7 else rng.choice(tiles)
    near = [t for t in tiles if abs(t[0] - case["at"][0]) <= 5 and abs(t[1] - case["at"][1]) <= 4]
    # The target: some foreign unit on a tile near the unit's own point.
    target = rc.add_unit(case, rng.choice(tids), rng.choice([o for o in range(8) if o != me]), rng.choice(near), cap=au.SLOTS - 2)
    for _ in range(rng.choice((0, 2, 4, 6))):
        rc.add_unit(case, rng.choice(tids), rng.choice((me, rng.randrange(8))), rng.choice(near), cap=au.SLOTS - 2)
    if rng.random() < 0.4:
        # Units on the target's own neighbours: civ 0's among them (a holder 0 is a holder, not "none").
        spot = [u["at"] for u in case["units"] if u["slot"] == target][0]
        for k, (dx, dy) in enumerate(rc.RING_OFFSETS):
            at = ((spot[0] + dx) % 20, spot[1] + dy)
            if at in case["terrain"] and rng.random() < 0.45:
                rc.add_unit(case, rng.choice(tids), rng.choice((0, me, rng.randrange(8))), at, cap=au.SLOTS - 2)
    for c in case["cities"]:
        if rng.random() < 0.6:
            c["owner"] = me
    case["strike"] = target if rng.random() < 0.85 else -1
    case["budget"] = rng.choice((0, 1, 2, 3, 5, 8, 12, 30))
    case["f0c"] = rng.choice((0, 1, 1, 2, 3, 4, 6, 9, 20, 9999))
    case["f48"] = rng.choice((0, 1, 2, 3, 5, 8, 12, 9999))
    case["f158"] = rng.choice((0, 1))
    case["orders"] = mover["orders"] = 0xFF
    case["mission"] = 0
    case["flags"] = {t: rng.choice((0, 0x01, 0x02, 0x40)) for t in near if rng.random() < 0.15}
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for c in case["cities"]:
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
    for t, bits in case["flags"].items():
        off = sea.TILE_BASE + sea.stored(*t) * 6 + 1
        o.w(off, o.r(off, "<B") | bits, "<B")
    o.w(ac.X, case["at"][0], "<i")
    o.w(ac.Y, case["at"][1], "<i")
    o.w(SCRATCH, 0x1234, "<i")
    args = [mover["slot"], 0, ac.X, ac.Y, 3, ac.MISSION, 0, 0, case["f158"]]
    positions = rc.stack_positions(o, case)
    stop = o.run_air(args, {0x34: mover["slot"], 0x54: case["strike"], 0xC: case["f0c"], 0x10: case["budget"],
                            0x48: case["f48"], 0x58: me})
    line = " ".join(map(str, [
        f"{me},{case['strike']},{case['f0c']},{case['budget']},{case['f48']},{case['at'][0]},{case['at'][1]},{case['f158']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), "->", stop,
        o.answer if stop == "50ee2c" else "-", rc.enc_frame(o), f"{o.r(SCRATCH, '<i') & 0xFFFFFFFF:x}",
        "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5954)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-air-approach.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-air-approach-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_air_approach_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
        "count": args.count,
        "seed": args.seed,
        "vectors_sha256": hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest(),
    }
    Path(args.out).write_text(json.dumps(report, indent=2) + "\n")
    Path(args.vectors).write_text("\n".join(lines) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "vectors_sha256"}))
    print("sha256", report["vectors_sha256"][:16], "…")


if __name__ == "__main__":
    main()
