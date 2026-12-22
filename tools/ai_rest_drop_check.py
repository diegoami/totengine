#!/usr/bin/env python3
"""The unit AI's rest block, the non-role-5 paradrop path: `0x50ee31` from `0x5115e7` to the
exits `0x51b2ba`/`0x511ab1`/`0x511adf`/`0x511ae4`/`0x511bc6` (#114).

The probe class of part B again: the unit AI is entered at `0x5115e7` from a sentinel frame with
the locals this path reads (the unit `-0x168`, the owner `-0x180`, the tile `-0xd0`/`-0xe4`, the
own nearest city's distance `-0x38`), and stops at the drop exit `0x51b2ba` (a bare `ret` — the
block ends the whole unit AI), the loop-exhausted `0x511ab1`, the running-mission `0x511adf`, the
own-city `0x511ae4`, or the flag-clear `0x511bc6`. The paradrop `0x4a9014` is stubbed and
reported. This block is the one tools/ai_paradrop_check.py already probes (the seventh
slice of #564, ported as `engine::airdrop::ai_landing`): this second probe independently
re-verifies the block from the rest path's frame (the prologue locals, the five exits
beyond ai_paradrop_check's four) and its core matched the shipped decode throughout.
Harness note: this probe's base setup leaves the landing table `0x66f8c6` zeroed, so
`0x57073a` refuses nothing here and ocean-terrain ring tiles are scored - unlike a real
game, where the table holds -2 at ocean. The vectors are gate/exit/ring mechanics
evidence; the real-game landing semantics live in ai_paradrop_check's vectors.

What it does: a unit whose type flag dword has bit 8 (`0x5f4705 + 40*type` byte 1 bit 0) with the
own nearest city's distance nonzero, a zero record byte `+0xa` and no running go-to mission, scans
the civ's live cities of the active map — at war (the treaty word's `0x2000` bit), within the
global bound byte `0x5f5ecb` (the distance `0x566c40`, wrapped Manhattan halved), the city tile
free of units (`0x57054f < 0`) — and adopts the first one (score = the size byte `+0xb` + 999,
strictly greater; the tile coordinates tracked in `-0x88`/`-0x108`). For the adopted city a ring
over the offsets `0x5d1600`/`0x5d1610`, direction 9 down to 0, checks: on-map, landable
(`0x57073a`), within the bound again, the tile's owner nibble (`0x57054f`) — equal to the unit's
own civ aborts the ring for this city, owned by anyone skips the direction, unowned scores: +500
for direction 8, +50 for a fortress-alone flag byte (`& 0x42 == 0x40`), plus 3 x the terrain
table byte `0x5d11f1 + terrain*24` (zero for every real terrain), plus the distance again — the
highest score wins (`-0x34`, `-0x160` = the direction). A hit paradrops at
`(wrap(city.x + dx[j]), city.y + dy[j])` via `0x4a9014(unit, x, y)` — reported — and exits; no
hit continues the city loop; exhausting it falls through to `0x511ab1`.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_ring_gate_check as low  # noqa: E402
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import ai_rest_check as ar  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402

ENTRY = 0x5115E7
DROP = 0x4A9014
TYPE_FLAGS = 0x5F4705
TREATY = 0x5F68C8
BOUND = 0x5F5ECB


class Original(ub.Original):
    ENTRY = ENTRY
    STUB_GOTO = False
    STOPS = {
        0x51B2BA: "51b2ba",
        0x511AB1: "511ab1",
        0x511ADF: "511adf",
        0x511AE4: "511ae4",
        0x511BC6: "511bc6",
    }

    def __init__(self, binary):
        super().__init__(binary)
        self.dropped = False
        self.cpu.hook_add(UC_HOOK_CODE, self._drop, begin=DROP, end=DROP)

    def _drop(self, cpu, _address, _size, _):
        self.dropped = True
        self._return(cpu, 0)

    def run_part(self, locals_):
        self.dropped = False
        return super().run_part(locals_)


def random_case(rng, slots):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    case["slot0"] = 0
    case["type_flag"] = rng.choice((1, 1, 1, 0))
    case["own_dist"] = rng.choice((0, 3, 5, 9999))
    case["rec_a"] = rng.choice((0, 0, 0, 1))
    case["orders"] = rng.choice((0xFF, 0xFF, 0xFF, 0xC))
    case["bound"] = rng.choice((3, 5, 8, 12))
    case["war"] = rng.choice((0, 1, 1, 1))
    case["city_count"] = max(1, au.CITY_SLOT + len(case["cities"]) - rng.choice((0, 0, 0, 1)))
    case["abort_dir"] = rng.choice((-1, -1, 0, 2, 5, 8))
    case["ocean_dir"] = rng.choice((-1, -1, 1, 4, 7))
    case["fort_dir"] = rng.choice((-1, -1, 0, 3, 6, 9))
    if rng.random() < 0.2:
        mover["at"] = (rng.choice((1, 18)), mover["at"][1])
    low.low_unit(slots, case, [mover], 0.25)
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 9, me, "<B")
    o.w(base + 0xA, case["rec_a"], "<B")
    o.w(base + 0x11, case["orders"], "<B")
    o.w(TYPE_FLAGS + 40 * mover["type"], case["type_flag"], "<B")
    o.w(BOUND, case["bound"], "<B")
    for c in range(8):
        o.w(TREATY + 3348 * me + 4 * c, case["war"] * 0x2000, "<I")
    # The ring's neighbour specials: an own-claimed abort tile, an ocean tile,
    # a fortress flag.
    for tag, direction in (("abort_dir", None), ("ocean_dir", None), ("fort_dir", None)):
        d = case[tag]
        if d < 0:
            continue
        dx = o.r(0x5D1600 + d, "<b")
        dy = o.r(0x5D1610 + d, "<b")
        tx, ty = mover["at"][0] + dx, mover["at"][1] + dy
        tbase = sea.TILE_BASE + sea.stored(tx, ty) * 6
        if tag == "abort_dir":
            o.w(tbase + 5, (o.r(tbase + 5, "<B") & 0x0F) | (me << 4), "<B")
        elif tag == "ocean_dir":
            o.w(tbase + 0, (o.r(tbase, "<B") & 0xF0) | 10, "<B")
        else:
            o.w(tbase + 1, o.r(tbase + 1, "<B") | 0x40, "<B")
    o.w(sea.CITY_COUNT, case["city_count"], "<h")
    before = o.r(base + 0x11, "<B")
    locals_ = {0x38: case["own_dist"], 0x168: mover["slot"], 0x180: me,
               0xD0: mover["at"][0], 0xE4: mover["at"][1], 0xFC: 1}
    stop = o.run_part(locals_)
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') & 15:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}" for t in sea.tiles_on_map())
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    line = " ".join(map(str, [
        f"{case['type_flag']},{case['own_dist']},{case['rec_a']},{case['orders']:#x},"
        f"{case['bound']},{case['city_count']},{case['war']},{case['abort_dir']},"
        f"{case['ocean_dir']},{case['fort_dir']}",
        f"{mover['slot']},{mover['type']},{me},{mover['at'][0]},{mover['at'][1]},{before}",
        ua.j(f"{u['slot']},{u['owner']},{u['at'][0]},{u['at'][1]}" for u in case["units"]),
        ua.j(f"{c['at'][0]},{c['at'][1]},{c['owner']}" for c in case["cities"]),
        tiles, "->", stop, frame, int(o.dropped)]))
    return line, (stop, o.dropped)


HEADER = (
    "# unit AI rest paradrop, 0x5115e7 -> exits: flags(type flag bit8, own dist, record +0xa,"
    " orders, bound 0x5f5ecb, city count, war, abort dir, ocean dir, fort dir)"
    " unit(slot,type,owner,x,y,orders+0x11) placed_units(slot,owner,x,y)"
    " cities(x,y,owner) tiles(improvements,owner,fertility) -> stop frame_writes dropped\n")


def run(binary, count, seed=5825, tally=None):
    o = Original(binary)
    rng = random.Random(seed)
    slots = random.Random(f"slot0:{seed}")  # its own stream: the cases stay as they were
    results = []
    for _ in range(count):
        case = random_case(rng, slots)
        if tally is not None:
            low.tally(tally, case)
        results.append(run_case(o, case))
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=2000)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    slot0 = {}
    results = run(binary, args.cases, tally=slot0)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    stops = {}
    dropped = 0
    for _, (stop, d) in results:
        stops[stop] = stops.get(stop, 0) + 1
        dropped += int(d)
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x50ee31 (unit AI) from 0x5115e7 to the 0x511bc6 exits",
              "cases": len(results), "stops": dict(sorted(stops.items())),
              "dropped": dropped,
              "slot0": dict(sorted(slot0.items())), "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
