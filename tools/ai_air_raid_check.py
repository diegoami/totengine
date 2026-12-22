#!/usr/bin/env python3
"""The AI air-unit routine `0x50d562`, the role-0 raid and the epilogue: `0x50e989` to `0x50ee2c` (#114).

Entered at `0x50e989` from a frame with the nine arguments (role `[ebp + 8 + 16]`, the landmass `[ebp + 0x24]`, `-0x158` at
`[ebp + 0x28]`) and the unit's civ `-0x58`; the only exit is the epilogue `0x50ee2c` (`eax` is the answer: -2, -1 or -99). The
go-to `0x505b1f` is logged (`goto:unit:mission:x:y`) and stubbed; everything else runs natively. The routine's tail: a role-0 unit
whose type uses fuel, with a type argument of attack below `0x63`, and without go-to orders, picks the enemy city to raid.

What it does: with go-to orders (`0x0c`) it answers -2 after writing `*mission = 1` when its fuel byte is 0 and `-0x158` is set,
else -99. Otherwise, in the one scenario map (flag `0x80` of `0x607640`, bit 15 of `0x5f5e50`, `0x607648 == 1`, `0x5f5eaa` equal to the
civ) with a unit on the tile (45, 53) (`0x57054f`; the harness's outside tile record is random so that a 20x20 map can show it) it
goes there (go-to `0x42`). Else it scores every live city of another civ without treaty bits `6` that is within its moves left of
`(*x, *y)` and holds a unit stack: twice the city size less the stack's count, 40 more on the unit's own landmass, 60 more for each
neighbour tile held by the unit's civ; the best (`>=`, the last on a tie) gets the go-to `0x42` (`*mission = 1` with `-0x158`),
answer -2 if `*mission` is nonzero else -1; without one the answer is -99.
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

ENTRY = 0x50E989
STOPS = {ac.EPILOGUE: "50ee2c"}
GOTO = 0x505B1F
OUTSIDE = 0x672860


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
    tids = sorted(au.UNIT_TYPES)
    tiles = list(sea.tiles_on_map())
    case["fuel"] = {t: rng.choice((0, 1, 2, 3, 4)) for t in tids}
    case["attack"] = {t: rng.choice((0, 1, 4, 12, 98, 99, 100)) for t in tids}
    case["type_arg"] = rng.choice(tids)
    case["work"] = rng.choice((0xFF, 0, 0, 1, 2))
    case["move_unit"] = rng.choice((1, 2, 3))
    mover["spent"] = rng.choice((0, 0, 1, 3, 9))
    case["at"] = mover["at"] if rng.random() < 0.7 else rng.choice(tiles)
    near = [t for t in tiles if abs(t[0] - case["at"][0]) <= 6 and abs(t[1] - case["at"][1]) <= 5]
    for c in case["cities"]:
        c["owner"] = rng.choice((0, me, rng.randrange(8), rng.randrange(8)))
        c["size"] = rng.choice((0, 1, 3, 5, 8, 12, 20, 130))
    for c in case["cities"]:
        if rng.random() < 0.7:
            for _ in range(rng.choice((1, 1, 2, 3))):
                rc.add_unit(case, rng.choice(tids), rng.choice((0, 1, 2, 3, 4)), c["at"], cap=au.SLOTS - 2)
    for t in near:
        if rng.random() < 0.05:
            rc.add_unit(case, rng.choice(tids), rng.choice((me, rng.randrange(8))), t, cap=au.SLOTS - 2)
    case["role"] = rng.choice((0, 0, 0, 0, 1))
    case["own_dist"] = rng.choice((0, 1))
    case["landmass"] = rng.choice((1, 2, 3, 4, 5))
    case["f158"] = rng.choice((0, 1))
    case["words"] = {k: rng.choice((0, 0, 0, 0, 0, 0, 0, 0, 0x4, 0x2, 0x6, 0x2000)) for k in case["words"]}
    # The scenario special case: its four words and a unit on the outside tile (the engine's `SiteMap::outside`).
    special = rng.random() < 0.25
    case["gw"] = (0x80 if special or rng.random() < 0.5 else 0, 0x8000 if special or rng.random() < 0.5 else 0,
                  1 if special or rng.random() < 0.5 else 0, me if special or rng.random() < 0.5 else rng.randrange(8))
    case["outside"] = (rng.choice((0, 1, 3, 0x41)), rng.choice((0x00, 0x10, 0x20, 0x30, 0xF0)))
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 0xFF, 0x0C))
    if rng.random() < 0.7:
        # The gates open: role 0, a type with fuel, a type argument of small attack, no go-to orders.
        case["role"] = 0
        case["fuel"][mover["type"]] = rng.choice((1, 2, 3))
        case["attack"][case["type_arg"]] = rng.choice((0, 1, 4, 12))
        case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 0xFF, 0x03))
        case["move_unit"] = 1
        mover["spent"] = 0
    case["mission"] = 0
    case["flags"] = {}
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for c in case["cities"]:
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
        o.w(sea.CITIES + 92 * (1 + case["cities"].index(c)) + 0x0B, c["size"], "<B")
    for t, v in case["fuel"].items():
        o.w(au.TYPES + 40 * t + 0x0B, v, "<b")
        o.w(au.TYPES + 40 * t + 0x0C, case["attack"][t], "<b")
    o.w(0x5F5EB8, case["move_unit"], "<B")
    o.w(0x607640, case["gw"][0], "<H")
    o.w(0x5F5E50, case["gw"][1], "<H")
    o.w(0x607648, case["gw"][2], "<h")
    o.w(0x5F5EAA, case["gw"][3], "<h")
    o.w(OUTSIDE + 1, case["outside"][0], "<B")
    o.w(OUTSIDE + 5, case["outside"][1], "<B")
    o.w(ac.X, case["at"][0], "<i")
    o.w(ac.Y, case["at"][1], "<i")
    o.w(ac.MISSION, 0, "<i")
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 0x0F, case["work"], "<B")
    args = [mover["slot"], case["type_arg"], ac.X, ac.Y, case["role"], ac.MISSION, case["own_dist"], case["landmass"],
            case["f158"]]
    positions = rc.stack_positions(o, case)
    moves_left = o.call(0x568F99, mover["slot"])
    stop = o.run_air(args, {0x58: me})
    sizes = ",".join(str(c["size"]) for c in case["cities"])
    tb = "+".join(f"{t}:{case['fuel'][t]}:{case['attack'][t]}" for t in sorted(case["fuel"]))
    line = " ".join(map(str, [
        f"{mover['type']},{case['type_arg']},{me},{case['role']},0x{case['work']:x},{case['move_unit']},{case['at'][0]},{case['at'][1]},"
        f"{moves_left},{case['landmass']},{case['f158']},{case['humans']},"
        f"{case['gw'][0]},{case['gw'][1]},{case['gw'][2]},{case['gw'][3]},{case['outside'][0]},{case['outside'][1]}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case), tb, "->", stop, o.answer,
        rc.enc_frame(o), f"{o.r(ac.MISSION, '<i')}", "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5956)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-air-raid.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-air-raid-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    answers: dict[int, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        answers[o.answer] = answers.get(o.answer, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_air_raid_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
        "answers": {str(k): v for k, v in sorted(answers.items())},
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
