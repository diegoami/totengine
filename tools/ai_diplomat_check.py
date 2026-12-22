#!/usr/bin/env python3
"""The original unit AI's role-6 section, the diplomat-target selection: `0x50ee31` from
`0x50fe86` to the tails `0x51b242`..`0x51b25b` (#560, #561, #114).

The probe class of part B again: the unit AI is entered at `0x50fe86` from a sentinel-filled
frame with the locals this block reads (the effective role `-0xe0` (always 6, the dispatch's
branch), the unit `-0x168`, the owner `-0x180`, the unit tile `-0xd0`/`-0xe4` and its landmass
`-0xfc`), and stops at the shared tails `0x51b242` (go-to orders issued), `0x51b247` (the best
city is mine and the unit already has go-to orders), `0x51b24c` (no candidate: the useless
diplomat is disbanded, `0x56c652` — stubbed and reported), `0x51b251` (no candidate but go-to
orders stand), `0x51b256` (the unit's tile is ocean, `0x57012c`) and `0x51b25b` (go-to orders
into a foreign city without treaty bits `0xe`: the mission stands). A write hook on the frame
lists every local written. `0x5537c9(me)` — a compound AI-mode test the engine does not model —
is answered per case; `0x505b1f` runs natively and writes the unit's go-to orders. The vectors
hold synthetic maps and numbers only.

What it does: a unit with go-to orders (`+0x11 == 0xc`) whose destination city (`0x42fe9b`) is
foreign and untreatied (`& 0xe == 0`) keeps its mission (`-0xa0 = 1`). Otherwise a diplomat on
land scores every live city it can reach (its own landmass, or a neighbour tile of another
landmass its type may stand on, `0x57073a`): 99 - distance for its own cities, else 100
adjusted for treaties, ranks, governments, the civ bytes `0x5f68b8`, attitudes, the AI's
wants/fears tables and the distance (parity-class mismatches pay 8 unless the tile has a road
and the city is close), Spies (`type 0x2f`) skipping the goodwill checks; the best city takes
the unit via `0x505b1f(unit, 0x53, x, y)`, a useless diplomat is disbanded.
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
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402

ENTRY = 0x50FE86
STUB_5537C9 = 0x5537C9
DISBAND = 0x56C652
RANK, GOVERNMENT, BYTE_68B8 = 0x607772, 0x5F68BD, 0x5F68B8
ATTITUDE, WANTS, FEARS, LAND_COUNTS = 0x5F68E8, 0x5F6A70, 0x5F6C70, 0x5F6E70


class Original(ub.Original):
    ENTRY = ENTRY
    STOPS = {
        0x51B242: "51b242",
        0x51B247: "51b247",
        0x51B24C: "51b24c",
        0x51B251: "51b251",
        0x51B256: "51b256",
        0x51B25B: "51b25b",
    }
    STUB_GOTO = False

    def __init__(self, binary):
        super().__init__(binary)
        self.stub = 0
        self.disband = False
        self.cpu.hook_add(UC_HOOK_CODE, self._stub_5537c9, begin=STUB_5537C9, end=STUB_5537C9)
        self.cpu.hook_add(UC_HOOK_CODE, self._disband, begin=DISBAND, end=DISBAND)

    def _stub_5537c9(self, cpu, _address, _size, _):
        self._return(cpu, self.stub)

    def _disband(self, cpu, _address, _size, _):
        self.disband = True
        self._return(cpu, 0)

    def run_part(self, locals_):
        self.disband = False
        return super().run_part(locals_)


def random_case(rng, slots):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    mover["type"] = 0x2F if rng.random() < 0.3 else rng.choice(au.LAND)
    case["slot0"] = 0
    case["orders"] = rng.choice((0xFF, 0xFF, 0xC))
    for c in case["cities"]:
        c["flags6"] = rng.choice((0, 0, 8, 8))
    # The ocean-tile exit (0x57012c) now and then: a land unit reported on water.
    if rng.random() < 0.06:
        case["terrain"][mover["at"]] = au.OCEAN
        case["ocean_tile"] = True
    else:
        case["ocean_tile"] = False
    # The go-to destination: a city's tile half of the time, else any tile.
    if case["cities"] and rng.random() < 0.5:
        case["goto"] = rng.choice(case["cities"])["at"]
    else:
        case["goto"] = (rng.randrange(2, 18), rng.randrange(2, 18))
    case["stub"] = rng.choice((0, 0, 1, 2))
    case["b12"] = rng.choice((6, 7, 8))  # the parity classes mod 3
    # The gates: a candidate needs rank[c] >= rank[me], rank[c] >= 7, a human
    # holder and my government below 5 — aim the tables at those boundaries.
    case["rank"] = [7 if rng.random() < 0.45 else rng.choice((0, 1, 2, 6, 6)) for _ in range(8)]
    case["rank"][mover["owner"]] = rng.randrange(3)
    case["governments"] = [rng.choice((0, 1, 2, 3, 4)) for _ in range(8)]
    case["rates"] = [rng.randrange(20) for _ in range(8)]
    case["attitudes"] = [rng.choice((0, 10, 50, 90, 100)) for _ in range(8)]
    case["wants"] = rng.randrange(20)
    case["fears"] = [rng.randrange(20) for _ in range(8)]
    case["count_me"] = rng.choice((0, 0, 1, 3))
    case["humans"] = rng.choice((0, 0xFF, rng.randrange(256)))
    case["city_count"] = max(1, au.CITY_SLOT + len(case["cities"]) - rng.choice((0, 0, 0, 1)))
    # A road under the unit now and then: the parity penalty's road escape.
    case["road"] = rng.random() < 0.3
    # Treaty words with the bits the block reads: 0x2/0x4/0x8 (ceasefire,
    # peace, alliance), 0x10, the embassy 0x100 and the marks.
    case["treaties"] = {}
    me = mover["owner"]
    for c in range(8):
        if c == me:
            continue
        word = (0x100 if rng.random() < 0.55 else 0) | (0x4 if rng.random() < 0.25 else 0) \
            | (0x10 if rng.random() < 0.3 else 0) | (0x8 if rng.random() < 0.2 else 0) \
            | rng.choice((0, 0x2, 0x2000, 0x10000, 0x20000))
        case["treaties"][(me, c)] = word
        case["treaties"][(c, me)] = word if rng.random() < 0.5 else \
            rng.choice((0, 0x10, 0x100, 0x104))
    # A crafted duel (p ~ 0.18): a Spy (or, for the rates gap, a land unit)
    # whose candidate's fate hinges on the alliance halve, the holder
    # government, the wants/fears boundary or the land-count gate. Two
    # competing cities: A wins the adoption when halved, B wins when A is
    # dropped — the mutant flips the goto.
    if rng.random() < 0.18:
        mode = rng.randrange(5)
        case["cities"] = []
        case["slot0"] = 0
        cA = rng.choice([x for x in range(1, 8) if x != me])
        cB = rng.choice([x for x in range(1, 8) if x not in (me, cA)])
        tiles_free = [t for t in sea.tiles_on_map()
                      if all(abs(t[0] - u["at"][0]) + abs(t[1] - u["at"][1]) >= 6
                             for u in case["units"])]
        if len(tiles_free) >= 2:
            tA = tiles_free[0]
            tB = tiles_free[len(tiles_free) // 2]
            if tA == tB:
                tB = tiles_free[1]
            case["cities"] = [
                {"at": tB, "owner": cB, "airport": False, "lifted": False, "flags6": 0},
                {"at": tA, "owner": cA, "airport": False, "lifted": False, "flags6": 0},
            ]
            case["city_count"] = au.CITY_SLOT + 2
            case["stub"] = 0
            case["wants"] = 0
            case["count_me"] = 3
            case["rank"] = [7 if c in (cA, cB) else 1 for c in range(8)]
            case["rank"][me] = 0
            case["governments"] = [3] * 8
            case["rates"] = [0] * 8
            case["rates"][cA] = 9
            case["attitudes"] = [0] * 8
            case["fears"] = [0] * 8
            if mode == 0:
                # allied: the halve comes from the alliance bit — the other
                # halve conditions stay false so the mutant's drop shows.
                case["governments"][cA] = 6
                case["fears"][cA] = 15
            elif mode == 1:
                case["governments"][cA] = 4  # < 5: the halve; < 4 (mutant): drop
            elif mode == 2:
                case["governments"][cA] = 6  # >= 5: no gov halve
                case["wants"] = 5  # the strategic field
                case["fears"][cA] = 5  # wants == fears: >= halves, > drops
            elif mode == 3:
                case["governments"][cA] = 6
                case["fears"][cA] = 15  # wants < fears: no strategic halve
                case["count_me"] = 1  # == 1: the mutant's gate halve; == 0: drop
            elif mode == 4:
                case["governments"][me] = 6  # the goodwill drops the candidate
                mover["type"] = rng.choice(au.LAND)  # not a Spy: the goodwill path
            word_a = {0: 0x108, 1: 0x102, 2: 0x102, 3: 0x102, 4: 0x2108}[mode]
            case["treaties"] = {(me, cA): word_a, (cA, me): word_a,
                                (me, cB): 0x104, (cB, me): 0x104}
            # The Block A tile-flag test: aim the go-to at A's tile and strip
            # the tile's city flag — the city stays in the table, the tile
            # stops saying city, and the two searches disagree. The candidate
            # untreatied: the original's Block A finds no city (the tile flag
            # is gone) and falls to the loop, while the mutant finds the city
            # and the mission stands.
            if rng.random() < 0.5:
                case["goto"] = tA
                case["strip_goto_flag"] = True
                case["treaties"][(me, cA)] = 0x100
                case["treaties"][(cA, me)] = 0x100
    low.low_unit(slots, case, [mover], 0.25)
    return case


def joined(values):
    return "+".join(map(str, values)) or "-"


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    o.w(au.UNITS + 40 * mover["slot"] + 9, me, "<B")
    o.w(au.UNITS + 40 * mover["slot"] + 0x11, case["orders"], "<B")
    o.w(au.UNITS + 40 * mover["slot"] + 0x14, case["goto"][0], "<h")
    o.w(au.UNITS + 40 * mover["slot"] + 0x16, case["goto"][1], "<h")
    o.w(au.UNITS + 40 * mover["slot"] + 0x12, case["b12"], "<B")
    if case["road"]:
        here = sea.TILE_BASE + sea.stored(*mover["at"]) * 6 + 1
        o.w(here, o.r(here, "<B") | 0x10, "<B")
    if case.get("strip_goto_flag"):
        there = sea.TILE_BASE + sea.stored(*case["goto"]) * 6 + 1
        o.w(there, o.r(there, "<B") & ~0x02, "<B")
    # The city record's flags byte +6 (bit 0x8) and the city count word.
    for k, c in enumerate(case["cities"]):
        rec = sea.CITIES + 92 * (au.CITY_SLOT + k)
        o.w(rec + 6, c.get("flags6", 0), "<B")
    o.w(sea.CITY_COUNT, case["city_count"], "<h")
    o.stub = case["stub"]
    for civ in range(8):
        o.w(RANK + civ, case["rank"][civ], "<B")
        o.w(GOVERNMENT + 3348 * civ, case["governments"][civ], "<B")
        o.w(BYTE_68B8 + 3348 * civ, case["rates"][civ], "<B")
        o.w(ATTITUDE + 3348 * me + civ, case["attitudes"][civ], "<B")
        o.w(FEARS + 3348 * civ + 2, case["fears"][civ], "<h")
    o.w(ua.HUMANS, case["humans"], "<B")
    o.w(WANTS + 3348 * me + 2, case["wants"], "<h")
    o.w(LAND_COUNTS + 3348 * me + 1, case["count_me"], "<B")
    for (a, b), word in case["treaties"].items():
        o.w(ua.TREATY + a * ua.CIV_STRIDE + 4 * b, word, "<I")
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}" for t in sea.tiles_on_map())
    base = au.UNITS + 40 * mover["slot"]
    before = (o.r(base + 0x11, "<B"), o.r(base + 0xE, "<B"), o.r(base + 0x14, "<h"),
              o.r(base + 0x16, "<h"))
    lm = 2 if case["ocean_tile"] else 1  # the harness's landmass: 2 ocean, 1 land
    locals_ = {0xE0: 6, 0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0],
               0xE4: mover["at"][1], 0xFC: lm}
    stop = o.run_part(locals_)
    after = (o.r(base + 0x11, "<B"), o.r(base + 0xE, "<B"), o.r(base + 0x14, "<h"),
             o.r(base + 0x16, "<h"))
    return encode(case, stop, o, before, after, tiles), (stop, after, o.disband)


def encode(case, stop, o, before, after, tiles):
    mover = case["units"][0]
    j = ua.j
    cities = j(f"{c['at'][0]},{c['at'][1]},{c['owner']},{c.get('flags6', 0)}" for c in case["cities"])
    treaties = j(f"{a}>{b}:{case['treaties'][(a, b)]:#x}" for (a, b) in sorted(case["treaties"]))
    frame = j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    return " ".join(map(str, [
        f"{case['city_count']},{case['stub']},{case['humans']}",
        joined(case["rank"]), joined(case["governments"]), joined(case["rates"]),
        joined(case["attitudes"]), f"{case['wants']},{joined(case['fears'])},{case['count_me']}",
        f"{mover['slot']},{mover['type']},{mover['owner']},{mover['at'][0]},{mover['at'][1]},"
        f"{before[0]:#x},{before[1]:#x},{before[2]},{before[3]},{case['orders']:#x},{case['b12']}",
        f"{case['goto'][0]},{case['goto'][1]}", case["slot0"], cities, treaties, tiles, "->",
        stop, frame, ",".join(map(str, after)), int(o.disband)]))


HEADER = (
    "# unit AI role 6, 0x50fe86 -> tails: globals(city_count, stub 0x5537c9, humans) rank(8) "
    "governments(0x5f68bd) rates(0x5f68b8) attitudes[me] wants,fears(8),land_count unit"
    "(slot,type,owner,x,y, orders+0x11,+0xe,goto x+0x14,y+0x16, orders arg, record byte +0x12) "
    "goto(x,y) "
    "slot0 cities(x,y,owner,flags+6) treaties(a>b:word) tiles(before) -> stop frame_writes "
    "unit_after(+0x11,+0xe,+0x14,+0x16) disband\n")


def run(binary, count, seed=5675, tally=None):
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
    disbanded = 0
    for _, (stop, _, disband) in results:
        stops[stop] = stops.get(stop, 0) + 1
        disbanded += int(disband)
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x50ee31 (unit AI) from 0x50fe86 to the 0x51b2xx tails",
              "cases": len(results), "stops": dict(sorted(stops.items())),
              "disbanded": disbanded,
              "slot0": dict(sorted(slot0.items())), "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
