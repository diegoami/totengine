#!/usr/bin/env python3
"""The unit AI's role-1 block: `0x50ee31` from `0x518588` to `0x51890d` (#114).

Entered at `0x518588` (after the go-to block, `tools/ai_role1_check.py`) from a sentinel frame with the locals the block
reads; stops at `0x51890d` (the next block, where every closed gate lands), at `0x51b0e4` (the walk set-up `0x518a71`)
or at `0x51b0df` (the direction apply `0x51aca2`, `-0xc4 = 8`). The plan-note clear `0x4792e5` is recorded
(`req:civ:kind:x:y:radius`); every other callee runs natively.

What it does: a role 1 unit (`-0xe0`) with `-0x7c` not 10, `-0xa0` and `-0x128` clear builds a want mask in `-0xc0`: bit 1 when its
stack counts at most 1 (`0x56b64b(unit, 2)`) and `-0x38` is at most 3; bit 2 when it is alone of role 1 in the stack
(`0x56b92f(unit, 1)`), `-0x158` is set, and the nearest city `-0x84` is not valid, is the home city `-0x3c`, is far (`-0x178` above 4),
has a treaty bit `0x2000` or a reputation (`0x5f68c6`) above the pair counter (`0x5f68f0`) by at most 6; bit 4 for `-0xf0`
or `-0xb8` when alone of role 1; bit 8 when the mask is not empty or the flag word has bit `0x100`. A best type `-0x104` with
attack at least defense clears bit 1 (and bits 8 and 2 when its attack is higher). A tile claimed (`0x57024c`) by another civ with a treaty
bit 4 and a reputation within 6 of the pair counter empties the mask. An empty mask leaves; else bits 4 or 8 clear the plan
notes of the tile (`0x4792e5(me, 1, x, y, 1)`); the mission byte becomes `0x46`, and a type with attack at least defense sets `-0x8c` and
takes the walk (`0x518a71`), else direction 8 is applied.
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
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x518588
STOPS = {0x51890D: "51890d", 0x51B0E4: "51b0e4", 0x51B0DF: "51b0df"}
REQUEST = 0x4792E5


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._request, begin=REQUEST, end=REQUEST)

    def _request(self, cpu, _address, _size, _):
        self.log.append("req:" + ":".join(str(self._arg(cpu, n)) for n in range(1, 6)))
        self._return(cpu, 0)


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.2, slot0_rate=0.5)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    case["cities"] = [c for c in case["cities"] if c["at"] != here]
    for _ in range(rng.choice((0, 0, 1, 2, 3))):
        rc.add_unit(case, rng.choice(sorted(au.UNIT_TYPES)), me, here)
    n = len(case["cities"])
    if rng.random() < 0.7:
        # The mover's type is a role 1 type (`0x56b92f(unit, 1)` counts it), and its mates mostly are not.
        case["roles"][mover["type"]] = 1
        for u in case["units"][1:]:
            if u["type"] != mover["type"] and rng.random() < 0.85:
                case["roles"][u["type"]] = rng.choice((0, 2, 3, 5))
    case["role"] = 1 if rng.random() < 0.85 else rng.choice((0, 2, 4, 5))
    case["f7c"] = 10 if rng.random() < 0.1 else rng.randrange(0, 13)
    case["fa0"] = 0 if rng.random() < 0.88 else 1
    case["f128"] = 0 if rng.random() < 0.88 else 1
    case["f38"] = rng.choice((0, 1, 2, 3, 3, 4, 6))
    case["f158"] = rng.choice((0, 1, 1))
    case["f84"] = rng.choice((-1, -1, 0, *range(1, n + 1), *range(1, n + 1), n + 1))
    pool = [0, *range(1, n + 1)]
    case["f3c"] = rng.choice(pool + [-1] + [case["f84"]] * 2) if case["f84"] >= 0 else rng.choice(pool * 3 + [-1])
    case["f178"] = rng.choice((0, 1, 3, 4, 5, 8))
    case["ff0"] = rng.choice((0, 0, 1))
    case["fb8"] = rng.choice((0, 0, 1))
    case["f104"] = rng.choice(sorted(au.UNIT_TYPES))
    case["attack"] = rng.randrange(0, 9)
    case["defense"] = rng.choice((case["attack"], case["attack"], rng.randrange(0, 9), max(0, case["attack"] - 1), case["attack"] + 1))
    case["rep"] = [rng.choice((0, 0, 5, 10, 20, 100, 255, rng.randrange(256))) for _ in range(8)]
    case["pair"] = [rng.choice((0, 0, -3, 3, 5, 10, 20, rng.randrange(-128, 128))) for _ in range(8)]
    case["quality"] = rng.choice((0, 0, me, rng.randrange(8), rng.randrange(8)))
    # The reputation just at, below and above the pair counter plus 6 (the equalities of both tests).
    owners = []
    if 1 <= case["f84"] <= n:
        owners.append(case["cities"][case["f84"] - 1]["owner"])
    if case["quality"]:
        owners.append(case["quality"])
    for t in owners:
        if rng.random() < 0.6:
            case["rep"][t] = max(0, min(255, case["pair"][t] + 6 + rng.choice((-1, 0, 0, 1))))
    case["flags6"] = rng.choice((0, 0, 0x100, 0x80, 0x180))
    case["mission"] = rng.choice((0, 0x33))
    case["work"] = 0xFF
    for _ in range(3):
        (a, b) = rng.choice(sorted(case["words"]))
        case["words"][(a, b)] |= rng.choice((0, 0, 0x2000, 0x4, 0x2004))
    mates = [u for u in case["units"][1:] if u["at"] == mover["at"]]
    if mates and rng.random() < 0.25 and all(u["slot"] != 0 for u in case["units"]):
        rc.move_to_low_slot(case, rng.choice(mates), 0)
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    base = au.UNITS + 40 * mover["slot"]
    for c in case["cities"]:
        # The city lookup `0x57042e` needs an owner nibble on the city tile.
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
    o.w(base + 0x06, case["flags6"], "<H")
    o.w(sea.TILE_BASE + sea.stored(*mover["at"]) * 6 + 2, (case["quality"] << 5) | 0x0B, "<B")
    o.w(au.TYPES + 40 * case["f104"] + 0x0C, case["attack"], "<B")
    o.w(au.TYPES + 40 * case["f104"] + 0x0D, case["defense"], "<B")
    for t in range(8):
        o.w(0x5F68C6 + 3348 * t, case["rep"][t], "<B")
        o.w(0x5F68F0 + 3348 * me + t, case["pair"][t] & 0xFF, "<B")
    locals_ = {
        0xE0: case["role"], 0x7C: case["f7c"], 0xA0: case["fa0"], 0x128: case["f128"], 0x38: case["f38"],
        0x158: case["f158"], 0x84: case["f84"], 0x3C: case["f3c"], 0x178: case["f178"], 0xF0: case["ff0"],
        0xB8: case["fb8"], 0x104: case["f104"], 0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0],
        0xE4: mover["at"][1],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    head = (f"{case['role']},{case['f7c']},{case['fa0']},{case['f128']},{case['f38']},{case['f158']},{case['f84']},"
            f"{case['f3c']},{case['f178']},{case['ff0']},{case['fb8']},{case['humans']}")
    env = (f"{case['attack']},{case['defense']},{case['quality']},0x{case['flags6']:x},0x{case['mission']:x},"
           f"{'/'.join(map(str, case['rep']))},{'/'.join(map(str, case['pair']))}")
    line = " ".join(map(str, [
        head, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), env, "->", stop, rc.enc_frame(o), f"0x{o.r(base + 0x0E, '<B'):x}", "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5972)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-role1.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-role1-vectors.txt"))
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
        "probe": "tools/ai_role1_check.py",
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
