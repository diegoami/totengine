#!/usr/bin/env python3
"""The AI air-unit routine `0x50d562` as a whole (#114): the glue between its blocks.

Calls the unpatched civ2.bak function from its first instruction after the prologue (`0x50d568`) over random worlds and
arguments, with the go-home `0x4a3a6f`, the go-to `0x505b1f` and the mover `0x569afe` logged and answered 0 (`home:unit`,
`goto:unit:mission:x:y`, `move:unit:x:y:map:flag`); everything else runs natively. The only exit is the epilogue `0x50ee2c`
(`eax` is the answer). The block probes (`tools/ai_air_{budget,target,land,bomb,approach,fly,raid}_check.py`) show each block;
this one shows that `engine::ai_ferry::air::air_routine` strings them together as the function does: which block follows
which, the locals one block leaves for the next, and the answer, the tile and the mission byte at the end.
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

ENTRY = 0x50D568
STOPS = {ac.EPILOGUE: "50ee2c"}
GOTO, MOVE = 0x505B1F, 0x569AFE
TERRAIN_TABLE = 0x5D11F0


class Original(ac.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._goto_stub, begin=GOTO, end=GOTO)
        self.cpu.hook_add(UC_HOOK_CODE, self._move_stub, begin=MOVE, end=MOVE)

    def _goto_stub(self, cpu, _address, _size, _):
        self.log.append("goto:" + ":".join(str(self._arg(cpu, n)) for n in range(1, 5)))
        self._return(cpu, 0)

    def _move_stub(self, cpu, _address, _size, _):
        self.log.append("move:" + ":".join(str(self._arg(cpu, n)) for n in range(1, 6)))
        self._return(cpu, 0)

    def _logged(self, cpu, address, size, user):
        if address != GOTO:
            super()._logged(cpu, address, size, user)


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.25, slot0_rate=0.25)
    mover = case["units"][0]
    if rng.random() < 0.15:
        mover["owner"] = 0
    me = mover["owner"]
    tids = sorted(au.UNIT_TYPES)
    tiles = list(sea.tiles_on_map())
    # One type table for every block: flags word (+4), domain (+9), fuel (+0xb), attack (+0xc), defence (+0xd), hit points (+0xe),
    # firepower (+0xf), cost (+0x10) and hold (+0x11).
    case["tb"] = {t: (rng.choice((0, 0x1000, 0x1000, 0x80, 0x1080)), rng.choice((0, 1, 2)), rng.choice((0, 0, 1, 2, 3, 4, 5)),
                      rng.choice((0, 1, 2, 4, 12, 98, 99, 100)), rng.choice((0, 1, 2, 4, 8)), rng.choice((1, 2, 3, 10, 20)),
                      rng.choice((1, 1, 2, 3)), rng.choice((0, 1, 2, 3, 5, 8, 30)), rng.choice((0, 0, 0, 1, 2, 8)))
                  for t in tids}
    case["terrain_def"] = [rng.choice((1, 2, 3, 4, 6)) for _ in range(11)]
    case["move_unit"] = rng.choice((1, 2, 3))
    mover["spent"] = rng.choice((0, 0, 1, 2, 3, 6, 9, 20))
    mover["damage"] = rng.choice((0, 0, 0, 3, 6))
    case["type_arg"] = rng.choice(tids)
    case["role"] = rng.choice((0, 0, 3, 3, 3, 1, 4))
    case["at"] = mover["at"] if rng.random() < 0.7 else rng.choice(tiles)
    case["own_dist"] = rng.choice((0, 0, 1, 2))
    case["landmass"] = rng.choice((1, 2, 3, 4, 5))
    case["f158"] = rng.choice((0, 1))
    case["work"] = rng.choice((0xFF, 0, 0, 1, 2, 3))
    for t in tiles:
        if rng.random() < 0.08:
            case["terrain"][t] = au.OCEAN
    near = [t for t in tiles if abs(t[0] - case["at"][0]) <= 6 and abs(t[1] - case["at"][1]) <= 5]
    for c in case["cities"]:
        c["owner"] = rng.choice((me, me, 0, rng.randrange(8), rng.randrange(8)))
        c["size"] = rng.choice((0, 1, 3, 5, 8, 12, 20))
        c["flags"] = rng.choice((0, 1, 1, 3, 2)) << 16
    for _ in range(rng.choice((0, 2, 4, 6, 8))):
        spot = rng.choice(near + [c["at"] for c in case["cities"]])
        owner = rng.choice((me, me, rng.randrange(8), rng.randrange(8)))
        for _ in range(rng.choice((1, 1, 2, 3))):
            rc.add_unit(case, rng.choice(tids), owner, spot, cap=au.SLOTS - 2)
    case["unit_bytes"] = {slot: (rng.choice((0, 0, 0x2000, 0x8000, 0xA000)), rng.choice((0xFF, 0xFF, 0, 1 << me, 0x0F)))
                          for slot in range(au.SLOTS)}
    case["words"] = {k: rng.choice((0, 0, 0, 0, 0x2000, 0x4, 0x2, 0x6, 0x10, 0x2010, 0x14, 0x2004)) for k in case["words"]}
    case["humans"] = rng.choice((0, 0xFE, 0xAA, 0x54, 0x80, 0x02, 0x03, rng.randrange(256)))
    case["gw"] = (rng.choice((0, 0x80)), rng.choice((0, 0x8000)), rng.choice((0, 1)), me if rng.random() < 0.5 else rng.randrange(8))
    case["fuel_note"] = 0
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 0xFF, 0x0C, 3))
    case["mission"] = rng.choice((0, 0x33))
    case["flags"] = {t: rng.choice((0, 0x01, 0x02, 0x40, 0x42, 0x04)) for t in near if rng.random() < 0.15}
    # Steer a share of the cases through each of the function's paths.
    pick = rng.random()
    mover_type = mover["type"]
    arg = case["type_arg"]
    tb = {t: list(v) for t, v in case["tb"].items()}
    if pick < 0.25:
        # The target search: a type with the carrier flag and a type argument of small attack.
        tb[mover_type][0] |= 0x1000
        tb[arg][3] = rng.choice((0, 1, 4, 12))
    elif pick < 0.7:
        # The later blocks: no carrier flag (the target search is skipped), fuel for the raid, role 3 or 0.
        tb[mover_type][0] &= ~0x1000
        tb[mover_type][2] = rng.choice((1, 2, 3, 5))
        tb[arg][3] = rng.choice((0, 1, 4, 12, 99))
        case["role"] = rng.choice((0, 3, 3)) if pick < 0.5 else 0
        if pick >= 0.5:
            # A raid: enemy cities holding units close by, no treaty bits, the moves to get there.
            case["orders"] = mover["orders"] = 0xFF
            case["move_unit"] = 1
            mover["spent"] = 0
            tb[arg][3] = rng.choice((0, 1, 4, 12))
            case["words"] = {k: 0 for k in case["words"]}
            for c in case["cities"]:
                c["owner"] = rng.choice((0, 1, 2, 3, 4, 5, 6, 7))
                if c["owner"] == me:
                    c["owner"] = (me + 1) % 8
                if rng.random() < 0.8:
                    rc.add_unit(case, rng.choice(tids), c["owner"], c["at"], cap=au.SLOTS - 2)
    case["tb"] = {t: tuple(v) for t, v in tb.items()}
    case["mission_in"] = rng.choice((0, 0, 1, 5))
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for c in case["cities"]:
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
        o.w(sea.CITIES + 92 * (1 + case["cities"].index(c)) + 0x0B, c["size"], "<B")
    for t, bits in case["flags"].items():
        off = sea.TILE_BASE + sea.stored(*t) * 6 + 1
        o.w(off, o.r(off, "<B") | bits, "<B")
    for t, (flags, domain, fuel, attack, defense, hp, fp, cost, hold) in case["tb"].items():
        base = au.TYPES + 40 * t
        o.w(base + 4, flags, "<I")
        o.w(base + 9, domain, "<b")
        o.w(base + 0x0B, fuel, "<b")
        o.w(base + 0x0C, attack, "<b")
        o.w(base + 0x0D, defense, "<b")
        o.w(base + 0x0E, hp, "<b")
        o.w(base + 0x0F, fp, "<b")
        o.w(base + 0x10, cost, "<b")
        o.w(base + 0x11, hold, "<b")
    for k, v in enumerate(case["terrain_def"]):
        o.w(TERRAIN_TABLE + 24 * k + 1, v, "<b")
    for slot, (word, seen) in case["unit_bytes"].items():
        base = au.UNITS + 40 * slot
        o.w(base + 6, word, "<H")
        o.w(base + 0x0B, seen, "<B")
    o.w(0x5F5EB8, case["move_unit"], "<B")
    o.w(0x607640, case["gw"][0], "<H")
    o.w(0x5F5E50, case["gw"][1], "<H")
    o.w(0x607648, case["gw"][2], "<h")
    o.w(0x5F5EAA, case["gw"][3], "<h")
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 0x0F, case["work"], "<B")
    o.w(ac.X, case["at"][0], "<i")
    o.w(ac.Y, case["at"][1], "<i")
    o.w(ac.MISSION, case["mission_in"], "<i")
    args = [mover["slot"], case["type_arg"], ac.X, ac.Y, case["role"], ac.MISSION, case["own_dist"], case["landmass"],
            case["f158"]]
    allowance = o.call(0x568DA2, mover["slot"])
    moves_left = o.call(0x568F99, mover["slot"])
    positions = rc.stack_positions(o, case)
    stop = o.run_air(args, {})
    tb = "+".join(f"{t}:" + ":".join(f"{x:x}" if i == 0 else str(x) for i, x in enumerate(v)) for t, v in sorted(case["tb"].items()))
    ub = "+".join(f"{s}:{w:x}:{b:x}" for s, (w, b) in sorted(case["unit_bytes"].items()))
    line = " ".join(map(str, [
        f"{mover['type']},{case['type_arg']},{me},{case['role']},0x{case['work']:x},{case['move_unit']},{case['at'][0]},{case['at'][1]},"
        f"{case['own_dist']},{case['landmass']},{case['f158']},{case['humans']},{allowance},{moves_left},"
        f"{case['gw'][0]},{case['gw'][1]},{case['gw'][2]},{case['gw'][3]},0x{case['orders']:x},0x{case['mission']:x},{case['mission_in']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case), tb,
        ",".join(map(str, case["terrain_def"])), ub, "->", stop, o.answer,
        f"{o.r(ac.X, '<i')},{o.r(ac.Y, '<i')},{o.r(ac.MISSION, '<i')},0x{o.r(base + 0x0E, '<B'):x},{o.r(base + 0x0B, '<B')}",
        "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5960)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-air.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-air-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    answers: dict[int, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        line, _stop = run_case(o, case)
        answers[o.answer] = answers.get(o.answer, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_air_check.py",
        "entry": hex(ENTRY),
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
