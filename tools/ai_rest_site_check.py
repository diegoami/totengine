#!/usr/bin/env python3
"""The unit AI's rest block, the shared site-search path: `0x50ee31` from `0x5110d3` to the
exits `0x51b21f`/`0x51b215`/`0x51b21a`/`0x511491` (#114).

The probe class of part B again: the unit AI is entered at `0x5110d3` from a sentinel frame with
the locals this path reads (the role `-0xe0`, the role-5 flag `-0x150`, the type-role-5 flag
`-0x154`, the busy flag `-0x128`, the head's tile value `-0x34`, the nearest city `-0x84`, its
distance `-0x178`, the busy-city flag `-0x158`, the unit `-0x168`, the owner `-0x180`, the tile
`-0xd0`/`-0xe4`, the landmass `-0xfc`), and stops at the hut-orders exit `0x51b21f`, the goto-site
exit `0x51b215`, the founder exit `0x51b21a`, or the fall-through `0x511491` (the next section's
entry). The founding `0x4a3201` and the plan-slot writer `0x479afc` are stubbed and reported; the
hut test `0x57093f` is stubbed with a per-case answer; `0x505b1f` runs natively (it writes the
unit's go-to orders).

What it does: gates (the head's value 0, or role >= 2 without a Settlers-role type, or busy) fall
through; otherwise a ring search over the static offset tables `0x5d1620`/`0x5d1650` — 20 entries
for role 5, 8 otherwise — finds the neighbour with the highest quality (`0x5703be`), replacing the
head's value with it and `-0xc4` with the direction; a hut neighbour (`0x57093f`) with role < 2
and direction < 8 issues the record orders byte `0x55` (tail `51b21f`). After the loop a value
under 8 or the busy-city flag `-0x158` falls through; then, when `15 - nearest distance` exceeds
the value: role 5 with no direction and an empty land count skips the wait; role 5 with no
direction increments the record's wait counter byte `+0x10` and keeps waiting while it is at most
4. The end block: role 5 with no direction founds (`0x4a3201(unit, -1, 0)`, tail `51b21a`); role 5
with a direction writes the record orders byte `0x32` and either takes the short hop (direction
< 8, tail `51b215`) or issues `0x505b1f(unit, 0x32, x, y)` (the fall-through); a non-role-5 unit
with a direction under 8 writes a role-5 plan slot at the site (`0x479afc(me, x, y, ..., 5, 2)` —
reported).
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

ENTRY = 0x5110D3
FOUND = 0x4A3201
PLAN_WRITE = 0x479AFC
HUT = 0x57093F
TILE_FLAGS = 0x570F15


class Original(ub.Original):
    ENTRY = ENTRY
    STUB_GOTO = False
    STOPS = {
        0x51B21F: "51b21f",
        0x51B215: "51b215",
        0x51B21A: "51b21a",
        0x511491: "511491",
    }

    def __init__(self, binary):
        super().__init__(binary)
        self.founded = False
        self.plan_write = False
        self.cpu.hook_add(UC_HOOK_CODE, self._found, begin=FOUND, end=FOUND)
        self.cpu.hook_add(UC_HOOK_CODE, self._plan, begin=PLAN_WRITE, end=PLAN_WRITE)
        self.cpu.hook_add(UC_HOOK_CODE, self._hut, begin=HUT, end=HUT)

    def _found(self, cpu, _address, _size, _):
        self.founded = True
        self._return(cpu, 1)

    def _plan(self, cpu, _address, _size, _):
        self.plan_write = True
        self._return(cpu, 1)

    def _hut(self, cpu, _address, _size, _):
        self._return(cpu, self.case_hut)

    def run_part(self, locals_, hut=0):
        self.founded = False
        self.plan_write = False
        self.case_hut = hut
        return super().run_part(locals_)


def random_case(rng, slots):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    case["slot0"] = 0
    case["role"] = rng.choice((5, 5, 5, 4, 2, 1, 0))
    case["type_role"] = rng.choice((5, 5, 0, 5))
    case["busy"] = rng.choice((0, 0, 0, 1))
    case["busy_city"] = rng.choice((0, 0, 0, 1))
    case["head_value"] = rng.choice((0, 0, 4, 8, 8, 12, 15))
    case["near_dist"] = rng.choice((0, 2, 4, 6, 7, 8, 14, 9999))
    case["counter"] = rng.choice((0, 0, 2, 3, 4, 4, 5, 9))
    case["land_count"] = rng.choice((0, 0, 1, 3))
    case["hut"] = rng.choice((0, 0, 0, 1))
    # A neighbour direction (1-based offset from the ring) whose tile gains
    # fertility, so the ring search finds quality.
    case["fert_dir"] = rng.choice((-1, -1, 0, 1, 2, 5, 8, 9, 11))
    # Near the east-west edges the ring's x wrap is exercised.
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
    o.w(base + 0x10, case["counter"], "<b")
    o.w(0x5F6E70 + 3348 * me + 1, case["land_count"], "<B")
    tbase = sea.TILE_BASE + sea.stored(*mover["at"]) * 6
    o.w(tbase + 1, 0, "<B")
    if case["fert_dir"] >= 0:
        dx = o.r(0x5D1620 + case["fert_dir"], "<b")
        dy = o.r(0x5D1650 + case["fert_dir"], "<b")
        tx, ty = mover["at"][0] + dx, mover["at"][1] + dy
        tf = sea.TILE_BASE + sea.stored(tx, ty) * 6
        o.w(tf + 5, (o.r(tf + 5, "<B") & 0xF0) | 3, "<B")
    locals_ = {0xE0: case["role"], 0x150: int(case["role"] == 5),
               0x154: int(case["type_role"] == 5), 0x128: case["busy"],
               0x34: case["head_value"], 0x84: case.get("near_slot", 1),
               0x178: case["near_dist"], 0x158: case["busy_city"],
               0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0],
               0xE4: mover["at"][1], 0xFC: 1, 0x10C: 0}
    before = (o.r(base + 0x11, "<B"), o.r(base + 0xE, "<B"), o.r(base + 0x14, "<h"),
              o.r(base + 0x16, "<h"), o.r(base + 0x10, "<b"))
    stop = o.run_part(locals_, hut=case["hut"])
    after = (o.r(base + 0x11, "<B"), o.r(base + 0xE, "<B"), o.r(base + 0x14, "<h"),
             o.r(base + 0x16, "<h"), o.r(base + 0x10, "<b"))
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    line = " ".join(map(str, [
        f"{case['role']},{case['type_role']},{case['busy']},{case['busy_city']},"
        f"{case['head_value']},{case['near_dist']},{case['land_count']},{case['hut']}",
        f"{mover['slot']},{mover['type']},{me},{mover['at'][0]},{mover['at'][1]},"
        f"{case['counter']},{before[1]},{before[4]}",
        tiles_of(o), "->", stop, frame, ",".join(map(str, after)),
        int(o.founded), int(o.plan_write)]))
    return line, (stop, o.founded, o.plan_write)


def tiles_of(o):
    # `improvements(2) owner(1) fertility(1)` per tile: the ring's quality
    # reads the fertility nibble, so it rides in the tiles field.
    return ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') & 15:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}" for t in sea.tiles_on_map())


HEADER = (
    "# unit AI rest site search, 0x5110d3 -> exits: flags(role, type role, busy, busy city,"
    " head value, nearest dist, land count, hut) unit(slot,type,owner,x,y, counter+0x10,"
    " orders+0xe before, counter before) tiles(improvements,owner,fertility) -> stop frame_writes"
    " unit_after(+0x11,+0xe,+0x14,+0x16,+0x10) founded plan_write\n")


def run(binary, count, seed=5805, tally=None):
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
    founded = plan_writes = 0
    for _, (stop, f, p) in results:
        stops[stop] = stops.get(stop, 0) + 1
        founded += int(f)
        plan_writes += int(p)
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x50ee31 (unit AI) from 0x5110d3 to the 0x511491 exits",
              "cases": len(results), "stops": dict(sorted(stops.items())),
              "founded": founded, "plan_writes": plan_writes,
              "slot0": dict(sorted(slot0.items())), "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
