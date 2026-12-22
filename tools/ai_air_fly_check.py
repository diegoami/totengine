#!/usr/bin/env python3
"""The AI air-unit routine `0x50d562`, the flight to a city near the target: `0x50e58b` and `0x50e969` to `0x50e989` (#114).

Entered at `0x50e58b` (a target is known, the distance to it `-0xc`, `tools/ai_air_approach_check.py`'s other exit) or at `0x50e969` (no target) from a frame
with the nine arguments (the seventh, `[ebp + 0x20]`, is the own-city distance) and the locals the block reads: the target
`-0x54`, the unit's civ `-0x58` and the budget `-0x10`; stops at the epilogue `0x50ee2c` (answers -1 after a go-to
`0x505b1f(unit, 0x61, x, y)` or the go-home `0x4a3a6f`, or 8 with mission byte `0x68`) or at `0x50e989` (the next block). Go-to
and go-home are logged (`goto:`, `home:`); everything else runs natively; the global `0x5e6f70` is not touched here.

What it does: with a target it looks for the city of a human civ (and with the city flag `+8` bit 1) nearest the target
(`0x566c40`; doubled for a civ without treaty bit `0x2000` towards the unit's civ, skipped with bit `4`, taken as is with bit
`0x10`), then for the nearest own city (from the unit, within the budget) to that point, and flies there with go-to `0x61`.
With no such city it goes home when the own distance is not 0, else it keeps mission byte `0x68` and answers 8. Without a target
it goes home when the own distance is not 0, else it carries on at `0x50e989`.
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

ENTRY = 0x50E58B
NO_TARGET = 0x50E969
STOPS = {ac.EPILOGUE: "50ee2c", 0x50E989: "50e989"}
GOTO = 0x505B1F


class Original(ac.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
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
    if rng.random() < 0.15:
        mover["owner"] = me = 0
    tids = sorted(au.UNIT_TYPES)
    tiles = list(sea.tiles_on_map())
    case["at"] = mover["at"] if rng.random() < 0.7 else rng.choice(tiles)
    near = [t for t in tiles if abs(t[0] - case["at"][0]) <= 5 and abs(t[1] - case["at"][1]) <= 4]
    target = rc.add_unit(case, rng.choice(tids), rng.choice([o for o in range(8) if o != me]), rng.choice(near), cap=au.SLOTS - 2)
    for c in case["cities"]:
        c["owner"] = rng.choice((me, me, 0, rng.randrange(8)))
        c["flags"] = rng.choice((0, 1, 1, 3, 2)) << 16  # the byte `+8` of the city record: bit 0 is the wanted flag
    case["strike"] = target
    case["entry"] = rng.choice(("58b", "58b", "58b", "969"))
    case["budget"] = rng.choice((0, 2, 5, 8, 12, 30))
    case["f0c"] = rng.choice((0, 1, 2, 4, 7, 12, 40, 9999))
    case["own_dist"] = rng.choice((0, 0, 1, 3))
    case["humans"] = rng.choice((0, 0xFE, 0xAA, 0x54, 0x80, 0x02, 0x03, rng.randrange(256)))
    case["words"] = {k: rng.choice((0, 0, 0x2000, 0x10, 0x4, 0x2004, 0x2010, 0x14, 0x2014)) for k in case["words"]}
    case["orders"] = mover["orders"] = 0xFF
    case["mission"] = 0
    case["flags"] = {}
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for c in case["cities"]:
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
    o.w(ac.X, case["at"][0], "<i")
    o.w(ac.Y, case["at"][1], "<i")
    o.w(ac.MISSION, 0, "<B")
    args = [mover["slot"], 0, ac.X, ac.Y, 3, ac.MISSION, case["own_dist"], 0, 0]
    positions = rc.stack_positions(o, case)
    at = ENTRY if case["entry"] == "58b" else NO_TARGET
    stop = o.run_air(args, {0x54: case["strike"], 0x58: me, 0x10: case["budget"], 0xC: case["f0c"]}, at=at)
    base = au.UNITS + 40 * mover["slot"]
    line = " ".join(map(str, [
        f"{case['entry']},{me},{case['strike']},{case['budget']},{case['own_dist']},{case['at'][0]},{case['at'][1]},{case['humans']},"
        f"{case['f0c']}",
        rc.enc_cities(case), rc.enc_units(case, positions),
        rc.enc_tiles(o), rc.enc_words(case), "->", stop, o.answer if stop == "50ee2c" else "-", rc.enc_frame(o),
        f"0x{o.r(base + 0x0E, '<B'):x}", "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5955)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-air-fly.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-air-fly-vectors.txt"))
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
        "probe": "tools/ai_air_fly_check.py",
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
