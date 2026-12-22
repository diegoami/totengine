#!/usr/bin/env python3
"""The unit AI's settler section, first block: `0x50ee31` from `0x5161da` to `0x51696c` (#114).

Entered at `0x5161da` (after the type-9 step, `tools/ai_ferry_hunt_check.py`) from a sentinel frame with the
locals the block reads: `-0x154`, the role `-0xe0`, the civ `-0x180`, the own-city distance `-0x38` and
slot `-0x3c`, the nearest city `-0x84`, `-0xb8`, the unit's tile `-0xd0`/`-0xe4` and its map `-0x10c`; stops
at `0x51696c`, where every early exit lands (`0x51b17a`..`0x51b1ac` are `jmp`s there). Nothing is stubbed;
the plan-slot write `0x479afc` runs natively and is logged.

What it does (a settler's look at a coastal tile it stands on, to ask for a ferry): `-0xf0` starts 0. It
continues only with `-0x154` set or role 1, the civ knowing advance `0x12` (`0x49c820`), at an own city
distance above 0 whose slot is the nearest city's, with `-0xb8` clear, on a tile that is no owned
fortress+city (`0x5704a5`) and no ocean. The eight ring tiles are scanned: a fortress without a city (flag
byte `& 0x42 == 0x40`) or a city tile ends it; ocean or landing-table "-2" tiles are counted (more than 3
ends it) and mark the side they lie on (`-0xb4` north, `-0x114` south, `-0x24` west, `-0x48` east); a tile
the AI-slot table `0x479509(me, x, y, map, 1)` holds ends it. Then `-0xf0 = 1` for a flag-byte bit `0x10`
at own distance 2..3 on the nearest city's slot; the five tiles two rows up/down and two columns left/right
raise the side marks to 2; two opposite sides with a free third set `-0xf0 = 2`; then the plan note
`0x479afc(me, x, y, map, 0x15, (-0x80 <= 3) + -0xf0)` (without `-0x154`) or `(.., 1, 2)`.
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
import ai_settler_dest_check as sd  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x5161DA
STOPS = {0x51696C: "51696c"}
PLAN, AI_SLOTS, TECHS = 0x479AFC, 0x5F73B2, 0x5F6900


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._plan, begin=PLAN, end=PLAN)

    def _plan(self, cpu, _address, _size, _):
        self.log.append("plan:" + ":".join(str(self._arg(cpu, n)) for n in range(1, 7)))


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3, 0.5)), edge=0.3, slot0_rate=0.5)
    mover = case["units"][0]
    me = mover["owner"]
    ring = [t for t in rc.neighbours(mover["at"]) if t in case["terrain"]]
    # Cities on the ring, fortress bits, ocean around: the mover is on land at the coast.
    case["terrain"][mover["at"]] = rng.choice((0, 2, 2, 4)) if rng.random() < 0.9 else au.OCEAN
    for t in ring:
        if rng.random() < 0.06 and len(case["cities"]) < 6 and t not in {c["at"] for c in case["cities"]}:
            case["cities"].append({"at": t, "owner": rng.randrange(0, 8), "airport": False,
                                   "lifted": False, "flags": 0, "size": 3, "routes": []})
            case["terrain"][t] = 2
    tiles = list(sea.tiles_on_map())
    wide = [t for t in tiles if abs(t[0] - mover["at"][0]) <= 4 and abs(t[1] - mover["at"][1]) <= 2]
    for t in wide:
        if t != mover["at"] and t not in {c["at"] for c in case["cities"]} and rng.random() < 0.35:
            case["terrain"][t] = au.OCEAN
    case["fort"] = {t: rng.choice((0, 0, 0, 0x40, 0x10, 0x50, 0x42)) for t in wide if rng.random() < 0.2}
    live = len(case["cities"])
    case["f154"] = rng.choice((0, 0, 1))
    case["role"] = rng.choice((1, 1, 1, 0, 4))
    case["own_dist"] = rng.choice((0, 1, 2, 2, 3, 3, 4, 6))
    case["own_slot"] = rng.choice([-1, 0] + list(range(1, 2 + live)))
    case["nearest"] = case["own_slot"] if rng.random() < 0.8 else rng.choice([-1, 0] + list(range(1, 2 + live)))
    case["b8"] = rng.choice((0, 0, 0, 1))
    case["map"] = 0
    case["techs"] = {civ: [rng.choice((0, 0xFF, 0x04, rng.randrange(256))) for _ in range(13)] for civ in range(8)}
    for civ in range(8):
        if rng.random() < 0.7:
            case["techs"][civ][2] |= 0x04  # advance 0x12 = byte 2, bit 2
    case["landing"] = {t: rng.choice((0, 0, 0xFE)) for t in range(16)}
    spots = [mover["at"]] + ring + wide[:6]
    case["slots"] = [(rng.choice(spots)[0], rng.choice(spots)[1], rng.choice((0, 0, 0, 1)), rng.choice((1, 1, 0, 2)),
                      rng.choice((-1, 0, 0, 1, 4, 127, -128))) for _ in range(48)]
    if rng.random() < 0.6:
        case["slots"] = [(7, 7, 5, 9, 0)] * 48  # mostly empty
    case["orders"] = mover["orders"] = 0xFF
    case["work"] = 0xFF
    case["mission"] = 0
    case["goto"] = (-1, -1)
    if rng.random() < 0.7:
        open_gates(rng, case, ring, wide)
    return case


def open_gates(rng, case, ring, wide):
    """Every gate of the look open: the scan then reaches the side marks and the plan note."""
    mover = case["units"][0]
    me = mover["owner"]
    live = len(case["cities"])
    case["f154"] = rng.choice((0, 1))
    case["role"] = 1
    case["techs"][me][2] |= 0x04
    case["b8"] = 0
    case["own_dist"] = rng.choice((1, 2, 2, 3, 3, 4))
    slot = rng.randrange(1, 1 + live)
    case["own_slot"] = case["nearest"] = slot
    case["cities"] = [c for c in case["cities"] if c["at"] not in ring]
    live = len(case["cities"])
    case["own_slot"] = case["nearest"] = rng.randrange(1, 1 + live) if live else 5
    case["terrain"][mover["at"]] = 2
    case["fort"] = {t: v for t, v in case["fort"].items() if t not in ring and t != mover["at"]}
    for t in ring:
        case["terrain"][t] = 2
    for t in rng.sample(ring, k=min(len(ring), rng.choice((1, 2, 2, 3, 3)))):
        case["terrain"][t] = au.OCEAN
    case["slots"] = [(7, 7, 5, 9, 0)] * 48
    case["mover_flags"] = rng.choice((0, 0x10, 0x10, 0x42, 0x52))
    case["owner_tile"] = rng.choice((0, 0, me, 15, 3))
    for t in wide:
        if t not in ring and t != mover["at"] and t not in {c["at"] for c in case["cities"]}:
            case["terrain"][t] = rng.choice((au.OCEAN, 2, 2, 0))
            if rng.random() < 0.15:
                case["fort"][t] = 0x40


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for t, bits in case["fort"].items():
        off = sea.TILE_BASE + sea.stored(*t) * 6 + 1
        o.w(off, o.r(off, "<B") | bits, "<B")
    if case.get("mover_flags"):
        off = sea.TILE_BASE + sea.stored(*mover["at"]) * 6 + 1
        o.w(off, o.r(off, "<B") | case["mover_flags"], "<B")
    for civ, row in case["techs"].items():
        for i, b in enumerate(row):
            o.w(TECHS + rc.STRIDE * civ + i, b, "<B")
    for k, (x, y, m, kind, value) in enumerate(case["slots"]):
        at = AI_SLOTS + me * rc.STRIDE + 8 * k
        o.w(at, x, "<h")
        o.w(at + 2, y, "<h")
        o.w(at + 4, m, "<h")
        o.w(at + 6, kind, "<b")
        o.w(at + 7, value, "<b")
    locals_ = {
        0x154: case["f154"], 0xE0: case["role"], 0x180: me, 0x38: case["own_dist"], 0x3C: case["own_slot"],
        0x84: case["nearest"], 0xB8: case["b8"], 0xD0: mover["at"][0], 0xE4: mover["at"][1],
        0x10C: case["map"],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    techs = ",".join(f"{case['techs'][c][2]:x}" for c in range(8))
    slots = "+".join("".join(f"{v & 0xFFFF:04x}" for v in e) for e in case["slots"])
    line = " ".join(map(str, [
        f"{case['f154']},{case['role']},{case['own_dist']},{case['own_slot']},{case['nearest']},{case['b8']},"
        f"{case['humans']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), techs, slots, "->", stop, rc.enc_frame(o), "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5933)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-settler-site.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-settler-site-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    lines = []
    slot0 = {"live": 0, "mover": 0, "stack_mate": 0}
    for _ in range(args.count):
        case = random_case(rng)
        sd.count_slot0(slot0, case)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_settler_site_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
        "slot0": slot0,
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
