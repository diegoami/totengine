#!/usr/bin/env python3
"""The unit AI's exploration targets: `0x50ee31` from `0x5156f5` to `0x515af3` (#114).

Entered at `0x5156f5` (after the own-city picker, `tools/ai_ferry_own_check.py`) from a sentinel frame
with the unit `-0x168`, the civ `-0x180`, the own-city distance `-0x38` and slot `-0x3c`, the water
body `-0xfc` and the unit's tile `-0xd0`/`-0xe4`; stops at `0x515af3` (the shared tail). The CRT
`rand(lo, hi)` `0x554aa0` returns the case's draws in turn (clamped to the range) and is logged; the
coast go-to `0x505b6f` runs natively (it ends in `0x505b1f`, logged).

What it does. **First target:** go-to orders (`0x0c`) or a type without hold skip it. A unit whose mission
byte `+0xe` is `0x56` aims at its destination words; any other draws a row `rand(0, height - 1)` and a
column `rand(0, width - 1)`, made to the grid's parity (odd column down one, odd row up one). The target's
landmass `0x5701fc` must be positive, below 255, with a landmass record word `0x61bcaa` above 16, not the
unit's, hold no cities of the civ (`0x5f6e70`), and be reachable (`0x435b65` from the own city at own
distance 0, else `0x570e6e` with the water body): then `0x505b6f(unit, 0x56, x, y)`. **Random walk:** unless
the orders are go-to, for `r` from 2 to 23 a direction `rand(0, 7)` of the ring tables times `r` from the
unit's tile (column wrapped) must be on the map, in rows 2..height - 3, not ocean (`0x57012c`), landable
(`0x57073a`), on a landmass with no cities of the civ and reachable: then `0x505b6f(unit, 0x36, x, y)`.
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

ENTRY = 0x5156F5
STOPS = {0x515AF3: "515af3"}
LM_RECORD = 0x61BCA8
B6E70 = 0x5F6E70


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.15, 0.3, 0.5)), edge=0.4, slot0_rate=0.5)
    mover = case["units"][0]
    tiles = list(sea.tiles_on_map())
    numbers = (1, 2, 2, 3, 4, 5, 9, 10, 17, 254, 255)
    for t in tiles:
        case["landmass_map"][t] = rng.choice(numbers)
    tids = sorted(au.UNIT_TYPES)
    case["holds"] = {t: rng.choice((0, 1, 3, 3, 0xFF)) for t in tids}
    case["own_dist"] = rng.choice((0, 0, 0, 1, 2, 5))
    case["own_slot"] = rng.choice(list(range(0, 2 + len(case["cities"]))))
    case["body"] = rng.choice((0, 1, 2, 3, 4, 5, 9, 10, 17))
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 0xFF, 0x0C, 3))
    case["mission"] = rng.choice((0, 0x56, 0x56, 0x41))
    case["goto"] = rng.choice((tuple(rng.choice(tiles)), tuple(rng.choice(tiles)), (-1, -1), (0, 0)))
    case["bits"] = [[rng.choice((0, 0, 0xFF, rng.randrange(256))) for _ in range(3)] for _ in range(21)]
    case["lm_cities"] = {lm: rng.choice((0, 5, 16, 17, 40)) for lm in list(range(21)) + [254, 255]}
    case["cities_by_lm"] = [rng.choice((0, 0, 0, 1, 3)) for _ in range(21)]
    case["draws"] = [rng.randrange(0, 40) for _ in range(rng.choice((1, 3, 30)))]
    # The coast go-to `0x505b6f` is ported under the engine's landing policy (-2 for ocean only).
    case["landing"] = {t: (0xFE if t == au.OCEAN else 0) for t in range(16)}
    case["work"] = 0xFF
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for lm, bits in enumerate(case["bits"]):
        o.cpu.mem_write(LM_RECORD + 40 * lm + 7, bytes(bits) + bytes(29))
        o.w(B6E70 + rc.STRIDE * me + lm, case["cities_by_lm"][lm], "<B")
    for lm, words in case["lm_cities"].items():
        o.w(LM_RECORD + 40 * lm + 2, words, "<h")
    for typ, hold in case["holds"].items():
        o.w(au.TYPES + 40 * typ + 0x11, hold, "<B")
    o.w(0x6705A0, 20, "<h")
    o.rand_seq = case["draws"]
    for t in sea.tiles_on_map():
        base = sea.TILE_BASE + sea.stored(*t) * 6
        o.w(base + 2, o.r(base + 2, "<B") & 0x1F, "<B")
        o.w(base + 5, o.r(base + 5, "<B") & 0xF0, "<B")
    locals_ = {
        0x168: mover["slot"], 0x180: me, 0x38: case["own_dist"], 0x3C: case["own_slot"],
        0xFC: case["body"], 0xD0: mover["at"][0], 0xE4: mover["at"][1],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    base = au.UNITS + 40 * mover["slot"]
    after = (f"0x{o.r(base + 0x11, '<B'):x},0x{o.r(base + 0x0E, '<B'):x},"
             f"{o.r(base + 0x14, '<h')},{o.r(base + 0x16, '<h')}")
    types = rc.j(f"{t}:{case['advanced'][t]:x}:{case['roles'][t]:x}:{case['holds'][t]:x}"
                 for t in sorted({u['type'] for u in case['units']}))
    line = " ".join(map(str, [
        f"{case['own_dist']},{case['own_slot']},{case['body']},{case['humans']},0x{case['orders']:x},"
        f"0x{case['mission']:x},{case['goto'][0]},{case['goto'][1]}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        ",".join("".join(f"{b:02x}" for b in bits) for bits in case["bits"]), types + ";0",
        ",".join(f"{lm}:{v}" for lm, v in case["lm_cities"].items() if v), ",".join(map(str, case["cities_by_lm"])),
        ",".join(map(str, case["draws"])), "->", stop, rc.enc_frame(o), after,
        "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5930)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ferry-explore.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ferry-explore-vectors.txt"))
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
        "probe": "tools/ai_ferry_explore_check.py",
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
