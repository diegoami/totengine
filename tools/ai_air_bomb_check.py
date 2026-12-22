#!/usr/bin/env python3
"""The AI air-unit routine `0x50d562`, the role-3 target loop: `0x50dec5` to `0x50e288` (#114).

Entered at `0x50dec5` from a frame with the nine arguments (the role `[ebp + 0x18]` is 3 or not) and the locals the block
reads: the unit's civ `-0x58` and the budget `-0x10`; stops at `0x50e288` (the loop is done: the best target is `-0x54`, its
distance `-0x0c`, its score `-0x4c`) or at `0x50e989` (the role is not 3). Everything runs natively (`0x56b64b`, `0x5700ff`,
`0x566c40` over the harness world); the type table bytes (`+9`, `+0xb`..`+0x11`), the terrain defence bytes (`0x5d11f1`), the units'
flag words (`+6`) and seen-by bytes (`+0xb`) and the human mask `0x60765b` are random.

What it does: for every live unit on the active map owned by another civ, with no treaty bit `6` towards it and either seen by the
civ (its byte `+0xb` has the civ's bit) or ..., the target's strength is compared with the attacker's (the type argument's
attack * hit points * firepower times 2 or 3 by the unit's flag `0x2000`, against the target's defence * hit points *
firepower * 2 or 3, doubled for a carrier with a stack of 1, scaled by its terrain's defence byte and halved): a weaker
attacker (`2 * strength * ... < 3 * ...`) skips a land or sea target (an air target, domain 1, skips the test). The score is
twice the distance (`0x566c40` from `(*x, *y)`), halved for a human civ's unit, less 1 for a type with fuel and less 1
for a stack of 1; the best (the last on a tie: `<=`) is `-0x54`.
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

ENTRY = 0x50DEC5
STOPS = {0x50E288: "50e288", 0x50E989: "50e989", ac.EPILOGUE: "50ee2c"}
TERRAIN_TABLE = 0x5D11F0


class Original(ac.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.2, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    tids = sorted(au.UNIT_TYPES)
    tiles = list(sea.tiles_on_map())
    case["tb"] = {t: (rng.choice((0, 1, 2)), rng.choice((0, 0, 1, 2, 4)), rng.choice((0, 1, 2, 4, 8, 12)),
                      rng.choice((0, 1, 2, 4, 8)), rng.choice((1, 2, 3, 10, 20)), rng.choice((1, 1, 2, 3)),
                      rng.choice((0, 0, 0, 2, 8))) for t in tids}
    case["terrain_def"] = [rng.choice((1, 2, 3, 4, 6)) for _ in range(11)]
    case["move_unit"] = rng.choice((1, 2, 3))
    mover["spent"] = rng.choice((0, 0, 1, 3))
    case["type_arg"] = rng.choice(tids)
    case["role"] = rng.choice((3, 3, 3, 3, 3, 4))
    case["at"] = mover["at"] if rng.random() < 0.7 else rng.choice(tiles)
    case["budget"] = rng.choice((0, 3, 10, 30))
    for t in tiles:
        if rng.random() < 0.1:
            case["terrain"][t] = au.OCEAN
    near = [t for t in tiles if abs(t[0] - case["at"][0]) <= 5 and abs(t[1] - case["at"][1]) <= 4]
    for _ in range(rng.choice((0, 3, 5, 8))):
        spot = rng.choice(near)
        owner = rng.choice((me, rng.randrange(8), rng.randrange(8)))
        for _ in range(rng.choice((1, 1, 2))):
            rc.add_unit(case, rng.choice(tids), owner, spot, cap=au.SLOTS - 2)
    # Every slot, the dead ones too: a dead unit's seen-by byte is no reason to look at it.
    case["unit_bytes"] = {slot: (rng.choice((0, 0, 0x2000, 0x8000, 0xA000)), rng.choice((0xFF, 0xFF, 0, 1 << me, 0x0F)))
                          for slot in range(au.SLOTS)}
    case["words"] = {k: rng.choice((0, 0, 0, 0x2000, 0x4, 0x2, 0x6, 0x8)) for k in case["words"]}
    case["orders"] = mover["orders"] = 0xFF
    case["mission"] = 0
    case["flags"] = {}
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for t, (domain, fuel, attack, defense, hp, fp, hold) in case["tb"].items():
        base = au.TYPES + 40 * t
        o.w(base + 9, domain, "<b")
        o.w(base + 0x0B, fuel, "<b")
        o.w(base + 0x0C, attack, "<b")
        o.w(base + 0x0D, defense, "<b")
        o.w(base + 0x0E, hp, "<b")
        o.w(base + 0x0F, fp, "<b")
        o.w(base + 0x11, hold, "<b")
    for k, v in enumerate(case["terrain_def"]):
        o.w(TERRAIN_TABLE + 24 * k + 1, v, "<b")
    for slot, (word, seen) in case["unit_bytes"].items():
        base = au.UNITS + 40 * slot
        o.w(base + 6, word, "<H")
        o.w(base + 0x0B, seen, "<B")
    o.w(0x5F5EB8, case["move_unit"], "<B")
    o.w(ac.X, case["at"][0], "<i")
    o.w(ac.Y, case["at"][1], "<i")
    args = [mover["slot"], case["type_arg"], ac.X, ac.Y, case["role"], ac.MISSION, 0, 0, 0]
    positions = rc.stack_positions(o, case)
    stop = o.run_air(args, {0x58: me, 0x10: case["budget"]}, at=None)
    tb = "+".join(f"{t}:" + ":".join(str(x) for x in v) for t, v in sorted(case["tb"].items()))
    ub = "+".join(f"{s}:{w:x}:{b:x}" for s, (w, b) in sorted(case["unit_bytes"].items()))
    line = " ".join(map(str, [
        f"{mover['type']},{case['type_arg']},{me},{case['budget']},{case['role']},{case['at'][0]},{case['at'][1]},{case['humans']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case), tb,
        ",".join(map(str, case["terrain_def"])), ub, "->", stop, rc.enc_frame(o)]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5953)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-air-bomb.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-air-bomb-vectors.txt"))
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
        "probe": "tools/ai_air_bomb_check.py",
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
