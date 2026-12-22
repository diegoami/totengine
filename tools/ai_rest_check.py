#!/usr/bin/env python3
"""The unit AI's rest block, the head and the role-5 turn-1 founder branch:
`0x50ee31` from `0x510ee4` to the exits `0x51b224`/`0x51b0bb`/`0x5110d3` (#114).

The probe class of part B again: the unit AI is entered at `0x510ee4` from a sentinel frame
with the locals the head reads (the effective role `-0xe0`, the unit `-0x168`, the owner
`-0x180`, the tile `-0xd0`/`-0xe4`, the landmass `-0xfc`, the nearest city's distance `-0x178`
and its landmass-like `-0x100`), and stops at the role-5 branch's exits `0x51b224` (the founding
issued) and `0x51b0bb` (its dead pad), or at the shared continuation `0x5110d3` (the next
sub-slice's entry). The founding `0x4a3201` is stubbed and reported; the plan-slot consumer
`0x4792e5` runs natively (the harness's plan table is zero, so it clears nothing).

What it does: the head writes `-0x150` (role == 5), `-0x154` (the type's role byte
`0x5f4712 + 40*type` == 5) and `-0x34` — the tile quality `0x5703be` clamped to 8 when the
nearest city is within 3 on the unit's landmass, zeroed by an ocean tile (`0x57012c`) or a
polluted flag byte (`0x570f15 & 0x82 == 0x80`). A role-5 unit then founds (`0x4a3201(unit, -1, 0)`,
tail `51b224`) only when the civ's city-count word `0x5f6910` is 0, the turn `0x607648` is 1, the
unit stands exactly on its leader's preset (`0x5d1508`/`0x5d1538` at the leader id `0x5f68ae`) and
`-0x34 >= 8`; otherwise the branch leaves at `51b0bb` (a dead pad). Any other role passes straight
to `0x5110d3`.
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
import ai_caravan_check as ac  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402

ENTRY = 0x510EE4
FOUND = 0x4A3201
TILE_FLAGS = 0x570F15
CIV_CITY_COUNTS = 0x5F6910
LEADER_IDS = 0x5F68AE
PRESET_X, PRESET_Y = 0x5D1508, 0x5D1538
TURN = 0x607648
TYPE_ROLE = 0x5F4712


class Original(ub.Original):
    ENTRY = ENTRY
    STOPS = {
        0x51B224: "51b224",
        0x5110D3: "5110d3",
    }

    def __init__(self, binary):
        super().__init__(binary)
        self.founded = False
        self.cpu.hook_add(UC_HOOK_CODE, self._found, begin=FOUND, end=FOUND)

    def _found(self, cpu, _address, _size, _):
        self.founded = True
        self._return(cpu, 1)

    def run_part(self, locals_):
        self.founded = False
        return super().run_part(locals_)


def random_case(rng, slots):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    case["slot0"] = 0
    case["role"] = rng.choice((5, 5, 5, 4, 2, 0))
    case["type_role"] = rng.choice((5, 5, 0, 5))
    case["near_dist"] = rng.choice((0, 1, 2, 3, 3, 4, 8, 9999))
    case["near_lm"] = rng.choice((1, 1, 1, 2, -1))
    case["turn"] = rng.choice((1, 1, 1, 2, 30))
    case["civ_cities"] = rng.choice((0, 0, 0, 1, 4))
    case["leader_id"] = rng.randrange(0, 8)
    case["preset"] = rng.choice(("tile", "tile", "tile", "off"))
    case["pollute"] = rng.choice((0, 0, 0, 0x80, 0x82))
    # The tile's fertility nibble: `0x5703be` returns 0 when it is 0, else
    # max(fertility, 8), so the founder branch needs a nonzero value.
    case["fert"] = rng.choice((0, 0, 0, 1, 1, 3, 15))
    low.low_unit(slots, case, [mover], 0.25)
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 9, me, "<B")
    o.w(base + 0x10, mover["type"], "<B")
    o.w(TYPE_ROLE + 40 * mover["type"], case["type_role"], "<B")
    o.w(TURN, case["turn"], "<h")
    o.w(CIV_CITY_COUNTS + 3348 * me, case["civ_cities"], "<h")
    o.w(LEADER_IDS + 3348 * me, case["leader_id"], "<h")
    px, py = mover["at"]
    if case["preset"] == "off":
        px, py = px + 3, py + 3
    o.w(PRESET_X + 2 * case["leader_id"], px, "<h")
    o.w(PRESET_Y + 2 * case["leader_id"], py, "<h")
    # The pollution test zeroing `-0x34`: the tile's flag byte. The fertility
    # nibble of byte +5 feeds `0x5703be` (the high nibble stays the owner).
    tbase = sea.TILE_BASE + sea.stored(*mover["at"]) * 6
    o.w(tbase + 1, case["pollute"], "<B")
    o.w(tbase + 5, (o.r(tbase + 5, "<B") & 0xF0) | case["fert"], "<B")
    before = o.r(base + 0x11, "<B")
    locals_ = {0xE0: case["role"], 0x168: mover["slot"], 0x180: me,
               0xD0: mover["at"][0], 0xE4: mover["at"][1], 0xFC: 1,
               0x178: case["near_dist"], 0x100: case["near_lm"]}
    stop = o.run_part(locals_)
    after = o.r(base + 0x11, "<B")
    tiles = ",".join(
        f"{ac.ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}" for t in sea.tiles_on_map())
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    line = " ".join(map(str, [
        f"{case['turn']},{case['civ_cities']},{case['leader_id']},{case['type_role']},"
        f"{int(case['preset'] == 'tile')}",
        f"{mover['slot']},{mover['type']},{me},{mover['at'][0]},{mover['at'][1]},"
        f"{case['role']},{case['near_dist']},{case['near_lm']},{case['pollute']},{before},"
        f"{case['fert']}",
        tiles, "->", stop, frame, after, int(o.founded)]))
    return line, (stop, o.founded)


HEADER = (
    "# unit AI rest head, 0x510ee4 -> exits: globals(turn, civ city count, leader id, type role, preset on tile)"
    " unit(slot,type,owner,x,y, role,nearest dist,nearest lm,tile flag byte,orders+0x11,"
    "mover fertility) tiles(before) -> stop frame_writes orders_after founded\n")


def run(binary, count, seed=5795, tally=None):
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
    founded = 0
    for _, (stop, f) in results:
        stops[stop] = stops.get(stop, 0) + 1
        founded += int(f)
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x50ee31 (unit AI) from 0x510ee4 to the 0x5110d3 exits",
              "cases": len(results), "stops": dict(sorted(stops.items())),
              "founded": founded,
              "slot0": dict(sorted(slot0.items())), "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
