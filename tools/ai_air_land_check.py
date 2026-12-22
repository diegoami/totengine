#!/usr/bin/env python3
"""The AI air-unit routine `0x50d562`, strike and landing: `0x50dbca` to the epilogue `0x50ee2c` (#114).

Entered at `0x50dbca` (after the target search, `tools/ai_air_target_check.py`) from a frame with the nine arguments and the
locals the block reads: the unit `-0x34`, the best target `-0x54` and the unit's civ `-0x58`; stops at the epilogue `0x50ee2c`
(answer `k ^ 4` for a strike from neighbour `k`, else 8) or at `0x50dec5` (never from here). The mover routine `0x569afe` is
logged (`move:unit:x:y:map:flag`) and answered 0; everything else runs natively over the harness world.

What it does: with a target (`-0x54 >= 0`) the unit takes the first of the target's eight neighbours that is on the map and holds
neither a city nor a unit (`0x570599 < 0`): the move, the unit's byte `+0xb` cleared, `*x`/`*y` set, answer `k ^ 4`. Without
one, a unit whose stack counts above 1 in mode 8 (`0x56b64b(unit, 8)`, the types with flag `0x1000`) looks for an own live city
on the active map whose stack counts fewer in mode 8 and that is within the allowance (`0x568da2` over the move unit): the
move there, byte `+0xb` cleared, `*x`/`*y` set. Both end with the answer 8 (no city: 8 too).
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

ENTRY = 0x50DBCA
STOPS = {ac.EPILOGUE: "50ee2c", 0x50DEC5: "50dec5"}
MOVE, MOVE_UNIT = 0x569AFE, 0x5F5EB8


class Original(ac.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._move, begin=MOVE, end=MOVE)

    def _move(self, cpu, _address, _size, _):
        self.log.append("move:" + ":".join(str(self._arg(cpu, n)) for n in range(1, 6)))
        self._return(cpu, 0)


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.2, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    tids = sorted(au.UNIT_TYPES)
    tiles = list(sea.tiles_on_map())
    case["flags_word"] = {t: rng.choice((0, 0x1000, 0x1000, 0x80, 0x1080)) for t in tids}
    case["move_unit"] = rng.choice((1, 2, 3))
    mover["spent"] = rng.choice((0, 0, 1, 3))
    case["at"] = mover["at"] if rng.random() < 0.7 else rng.choice(tiles)
    for c in case["cities"]:
        if rng.random() < 0.5:
            c["owner"] = me
    near = [t for t in tiles if abs(t[0] - case["at"][0]) <= 4 and abs(t[1] - case["at"][1]) <= 3]
    for _ in range(rng.choice((0, 2, 4, 6, 8))):
        spot = rng.choice(near + [c["at"] for c in case["cities"]] + [mover["at"]])
        owner = rng.choice((me, me, rng.randrange(8)))
        for _ in range(rng.choice((1, 2, 3))):
            rc.add_unit(case, rng.choice(tids), owner, spot, cap=au.SLOTS - 2)
    if rng.random() < 0.6:
        # A landing: a stack on the mover's tile holding several flag-0x1000 types, own cities near.
        for _ in range(rng.choice((1, 2, 3))):
            rc.add_unit(case, rng.choice(tids), me, case["at"] if case["at"] == mover["at"] else mover["at"], cap=au.SLOTS - 2)
        for c in case["cities"]:
            if rng.random() < 0.8:
                c["owner"] = me
        case["strike"] = -1
        own = [c for c in case["cities"] if c["owner"] == me]
        if own and all(u["slot"] != 0 for u in case["units"]) and rng.random() < 0.25:
            # The first own city, next to the unit's point, already holds as many landing types as the mover's stack,
            # with slot 0 among them (the city the block must pass over).
            city = own[0]
            beside = [t for t in rc.neighbours(case["at"])
                      if t in case["terrain"] and t != mover["at"] and t not in {c["at"] for c in case["cities"]}]
            if beside:
                city["at"] = rng.choice(beside)
            case["units"], case["placement"] = [mover], [mover["slot"]]  # room under the unit cap
            kind = rng.choice(tids)
            case["flags_word"][kind] = 0x1000
            for _ in range(2):
                rc.add_unit(case, kind, me, mover["at"], cap=au.SLOTS - 2)
            for _ in range(rng.choice((3, 4, 5))):
                rc.add_unit(case, kind, me, city["at"], cap=au.SLOTS - 2)
            held = [u for u in case["units"][1:] if u["at"] == city["at"]]
            if held and all(u["slot"] != 0 for u in case["units"]):  # `add_unit` may have used it
                rc.move_to_low_slot(case, held[-1], 0)
        # Slot 0 as a stack mate: of the mover (the landing count walks its stack) or in an own city (its head).
        if all(u["slot"] != 0 for u in case["units"]) and rng.random() < 0.3:
            homes = {c["at"] for c in case["cities"]} | {mover["at"]}
            mates = [u for u in case["units"][1:] if u["at"] in homes]
            if mates:
                rc.move_to_low_slot(case, rng.choice(mates), 0)
    else:
        case["strike"] = rng.choice([-1] + [u["slot"] for u in case["units"]])
    case["orders"] = mover["orders"] = 0xFF
    case["mission"] = 0
    case["flags"] = {t: rng.choice((0, 0x01, 0x02, 0x40)) for t in near if rng.random() < 0.2}
    if rng.random() < 0.2:
        for u in case["units"]:  # the whole stack: a mixed one would not count above 1
            if u["at"] == mover["at"]:
                u["owner"] = 0
        mover["owner"] = 0  # civ 0 owns the dead city slot 0 too: its live word must be tested
        if rng.random() < 0.4:  # within reach of the dead city's tile
            case["at"] = rng.choice(((0, 0), (1, 1), (2, 0), (0, 2)))
    if rng.random() < 0.25:
        # A strike onto a boxed-in target: its neighbours hold units, except (sometimes) one, perhaps the last.
        case["units"] = [mover]
        case["placement"] = [mover["slot"]]
        spot = rng.choice(near)
        target = rc.add_unit(case, rng.choice(tids), rng.randrange(8), spot, cap=au.SLOTS - 2)
        free = rng.choice((None, 7, 7, rng.randrange(8)))
        for k, (dx, dy) in enumerate(rc.RING_OFFSETS):
            at = ((spot[0] + dx) % 20, spot[1] + dy)
            if k != free and at in case["terrain"] and at != mover["at"]:
                rc.add_unit(case, rng.choice(tids), rng.randrange(8), at, cap=au.SLOTS - 2)
        case["strike"] = target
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
    for t, word in case["flags_word"].items():
        o.w(au.TYPES + 40 * t + 4, word, "<I")
    o.w(MOVE_UNIT, case["move_unit"], "<B")
    o.w(ac.X, case["at"][0], "<i")
    o.w(ac.Y, case["at"][1], "<i")
    args = [mover["slot"], 0, ac.X, ac.Y, 0, ac.MISSION, 0, 0, 0]
    allowance = o.call(0x568DA2, mover["slot"])
    positions = rc.stack_positions(o, case)
    base = au.UNITS + 40 * mover["slot"]
    b_before = o.r(base + 0x0B, "<B")
    stop = o.run_air(args, {0x34: mover["slot"], 0x54: case["strike"], 0x58: me})
    fw = "+".join(f"{t}:{w:x}" for t, w in sorted(case["flags_word"].items()))
    line = " ".join(map(str, [
        f"{mover['type']},{me},{case['strike']},{case['move_unit']},{case['at'][0]},{case['at'][1]},{allowance},{b_before}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), fw, "->", stop,
        o.answer, rc.enc_frame(o), f"{o.r(ac.X, '<i')},{o.r(ac.Y, '<i')},{o.r(base + 0x0B, '<B')}",
        "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5952)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-air-land.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-air-land-vectors.txt"))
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
        "probe": "tools/ai_air_land_check.py",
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
