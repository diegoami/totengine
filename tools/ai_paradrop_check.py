#!/usr/bin/env python3
"""The original AI's use of Paradrop (#564, seventh slice).

The unpatched civ2.bak never uses Airlift in its AI (only the human command
0x54a474 calls the executor 0x4a8e2c; the AI's city-building and transport
code never reaches it), and calls the Paradrop executor 0x4a9014 from two
places: the paratrooper branch of the unit AI 0x50ee31, executed here, and
the post-victory reinforcement 0x540f35 (tools/reinforce_check.py). This probe runs the
paratrooper branch, the block 0x5115e7..0x511aa5 of 0x50ee31, from a manual
frame on the harness and 20x20 wrapping map of tools/airlift_paradrop_check.py:

* the unit must be a paratrooper (type flag byte +5 bit 0), standing in a city
  of its own civ (the nearest own city, 0x42fffc, at distance 0), with
  movement spent 0 and orders other than 0x0c;
* the first live city of the current map (slot order) that belongs to another
  civ the unit's civ is at war with (diplomacy word & 0x2000), within the
  paradrop range (@COSMIC row 19, 0x5f5ecb) and whose tile holds no units
  (0x57054f < 0) is the candidate (best = size + 999); its landing tiles are
  then scored from the offset tables 0x5d1600/0x5d1610 (ten entries, indices
  9 down to 0, the two last being the city tile itself): off the map, not
  landable for the type (0x57073a: type flag +0x24 & 0x10 or a per-map
  terrain table entry other than -2) or beyond the range are skipped; a tile
  held by a unit of the dropper's own civ gives up the city; any other
  occupied tile is skipped; a free tile scores 500 for index 8, 50 for a
  fortress without a city (flags & 0x42 == 0x40), three times the terrain's
  defence byte and its distance, and the strictly highest score wins (the
  first in the scan on a tie, since the score must exceed the best);
* a chosen tile is dropped on with the executor 0x4a9014(unit, x, y), whose
  result the AI ignores (exit 0x511aa5); a city with no landing tile goes on
  to the next city, and the end of the list leaves the block at 0x511ab1.

Original callees execute unchanged: the walks over cities and tiles, the
distance 0x566c40, the nearest-city search 0x435dd0, the tile accessors, the
stack placement and the executor with everything it calls. Replaced callees
are those of tools/airlift_paradrop_check.py (declared in its report). The
block is the original's, entered at its first instruction from a frame this
probe builds: only the code from 0x5115e7 to its exits runs, so what
precedes it in 0x50ee31 (earlier branches that might pre-empt it) is not
covered. The dropped flag 0x10 is left clear: the executor does not read it
(only the command 0x549316 does), and an AI unit that has dropped has either
left its city or, having taken one, spent its movement, so the block never
meets a unit with it set. The vectors hold synthetic maps and numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import sea_transport_check as sea  # noqa: E402

BLOCK = 0x5115E7
EXITS = {0x511AA5: "drop", 0x511AB1: "list-end", 0x511AE4: "not-home", 0x511BC6: "not-paratrooper"}
EXECUTOR = ap.EXECUTOR
NEAREST_CITY, NEAREST_DISTANCE = 0x42FFFC, 0x5E6F70
TERRAIN_LEGALITY = 0x66F8C6  # per-map table, 24 bytes a terrain: -2 = not landable
EBP = 0x10F800
LOCAL, ENEMY, THIRD = ap.LOCAL, ap.ENEMY, ap.THIRD
PARATROOPER = ap.PARATROOPER
OFFSETS = ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2), (0, 0), (0, 0))
KINDS = ("ai-drop",)


class Original(ap.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_EBP
        self.bp = UC_X86_REG_EBP
        self.exit = None
        self.dropped = None
        for address in EXITS:
            self.cpu.hook_add(UC_HOOK_CODE, self._leave, begin=address, end=address)
        self.cpu.hook_add(UC_HOOK_CODE, self._execute, begin=EXECUTOR, end=EXECUTOR)

    def _leave(self, cpu, address, _size, _):
        self.exit = EXITS[address]
        cpu.emu_stop()

    def _execute(self, cpu, _address, _size, _):
        self.dropped = tuple(self._arg(cpu, n) for n in (1, 2, 3))

    def block(self, slot, civ, at, distance):
        """Run the AI block from its first instruction for the unit."""
        self.popups, self.draws, self.exit, self.dropped = [], 0, None, None
        locals_ = {0x168: slot, 0x180: civ, 0xD0: at[0], 0xE4: at[1], 0x38: distance,
                   0x88: 0, 0x108: 0, 0x34: 0, 0x14: 0, 0x160: -1}
        for offset, value in locals_.items():
            self.w(EBP - offset, value, "<i")
        self.cpu.reg_write(self.bp, EBP)
        self.cpu.reg_write(self.sp, EBP - 0x400)
        self.cpu.emu_start(BLOCK, 0, count=5_000_000)
        assert self.exit, "the AI block left through an unknown exit"
        return self.exit


def random_case(rng):
    origin = (rng.randrange(5, 15), rng.randrange(5, 15))
    if (origin[0] + origin[1]) % 2:
        origin = (origin[0] + 1, origin[1])
    terrain = {t: au.OCEAN for t in sea.tiles_on_map()}
    for t in sea.window(origin):
        terrain[t] = rng.randrange(10) if rng.random() < 0.75 else au.OCEAN
    owner = rng.choice((LOCAL, ENEMY, ENEMY, THIRD))
    others = [c for c in (LOCAL, ENEMY, THIRD) if c != owner]
    units, cities = [], []
    cap = 12

    def unit(typ, who, at, orders=0xFF, spent=0):
        # One civ to a tile, as in every real game.
        if len(units) < cap and all(k["owner"] == who for k in units if k["at"] == at):
            units.append({"type": typ, "owner": who, "at": at, "orders": orders, "spent": spent,
                          "counter": 0, "damage": rng.choice((0, 0, 0, 1)),
                          "veteran": int(rng.random() < 0.25)})

    def city(at, who, ocean=False):
        terrain[at] = au.OCEAN if ocean else rng.randrange(10)
        cities.append({"at": at, "owner": who, "airport": False, "lifted": False})

    reach = rng.choice((3, 4, 5, 10, 10))
    terrain[origin] = rng.randrange(10)
    at_home = rng.random() < 0.93
    if at_home:
        city(origin, owner)
    typ = PARATROOPER if rng.random() < 0.93 else rng.choice((20, 21, 22))
    orders = rng.choice((0xFF,) * 8 + (0x0C, 3, 2))
    spent = rng.choice((0,) * 9 + (1, 3))
    unit(typ, owner, origin, orders, spent)
    if rng.random() < 0.2:
        unit(rng.choice(ap.LAND), owner, origin)
    spots = [t for t in ap.near(rng, origin, reach + 2) if t != origin]
    rng.shuffle(spots)
    for _ in range(rng.choice((1, 1, 2, 2, 3, 4))):
        if not spots:
            break
        at = spots.pop()
        who = rng.choice((others[0], others[0], others[1], others[1], owner))
        city(at, who, ocean=rng.random() < 0.25)
        if rng.random() < 0.3:
            for _ in range(rng.choice((1, 1, 2))):
                unit(rng.choice(ap.LAND), rng.choice(others), at)
    # Units around the cities: of the dropper's civ (it gives the city up) or
    # of another.
    for c in list(cities):
        for dx, dy in OFFSETS[:8]:
            if rng.random() < 0.13:
                at = (c["at"][0] + dx, c["at"][1] + dy)
                if at in terrain and at != origin and not any(k["at"] == at for k in cities):
                    unit(rng.choice(ap.LAND), rng.choice((owner, owner, *others)), at)
    case = {"kind": "ai-drop", "variant": "", "terrain": terrain, "units": units,
            "cities": cities, "seed": rng.randrange(1 << 31), "difficulty": rng.randrange(6),
            "humans": rng.choice((2, 6, 0x0A, 2, 0x0E, 0)) & ~(1 << owner), "net": 1, "range": reach,
            "treaties": {}, "verdict": 0, "answer": 0, "pick": -1, "target": origin,
            "origin_flags": rng.choice((0, 0, 0, 0x40)), "flag10": 0,
            "type_flag": rng.choice((0, 0, 0, 0, 0x10))}
    # Fortresses (flag 0x40, no city) on land tiles around the cities.
    case["fortress"] = sorted({(t, rng.choice((0x40, 0x40, 0x42))) for c in cities
                               for t in ap.near(rng, c["at"], 2)
                               if t in terrain and t != origin and terrain[t] != au.OCEAN
                               and not any(k["at"] == t for k in cities)
                               and rng.random() < 0.3})
    if rng.random() < 0.3:
        case["treaties"][(owner, owner)] = 0x2000
    for civ in others:
        case["treaties"][(owner, civ)] = rng.choice(
            (0x2000,) * 6 + (0x0004, 0x0002, 0x0000, 0x2008, 0x0008))
        case["treaties"][(civ, owner)] = rng.choice((0x2000, 0x0004, 0))
    case["variant"] = ("not_in_city" if not at_home else
                       "not_paratrooper" if typ != PARATROOPER else
                       "orders_12" if orders == 0x0C else
                       "moved" if spent else "paratrooper")
    order = list(range(len(units)))
    rng.shuffle(order)
    order.remove(0)
    order.insert(rng.randrange(len(order) + 1), 0)
    for slot, u in zip(rng.sample(range(2, au.SLOTS), len(units)), units):
        u["slot"] = slot
    case["placement"] = [units[i]["slot"] for i in order]
    return case


def prepare(o, case):
    """The harness world, with this probe's flag on the unit and type tables."""
    ap.setup(o, case)
    mover = case["units"][0]
    base = au.UNITS + 40 * mover["slot"]
    if case["flag10"]:
        o.w(base + 6, o.r(base + 6, "<H") | 0x10, "<H")
    for t, bits in case["fortress"]:
        i = sea.TILE_BASE + sea.stored(*t) * 6 + 1
        o.w(i, o.r(i, "<B") | bits, "<B")
    o.w(au.TYPES + 40 * PARATROOPER + 0x24, case["type_flag"], "<B")
    o.w(TERRAIN_LEGALITY + 24 * au.OCEAN, -2, "<b")
    return mover


def run_pass(o, case):
    mover = prepare(o, case)
    at = mover["at"]
    o.call(NEAREST_CITY, *at, mover["owner"], -1, -1)
    distance = o.r(NEAREST_DISTANCE, "<i")
    target = case["target"]
    watched = sorted({at, target} | {u["at"] for u in case["units"]}
                     | {c["at"] for c in case["cities"]}, key=lambda t: (t[1], t[0]))
    before = [sea.stack(o, t) for t in watched]
    label = o.block(mover["slot"], mover["owner"], at, distance)
    dropped = o.dropped
    after = {u["slot"]: ap.unit_state(o, u["slot"]) for u in case["units"]}
    cities = {i: ap.city_state(o, au.CITY_SLOT + i) for i in range(len(case["cities"]))}
    stacks = [sea.stack(o, t) for t in watched]
    line = ap.encode(case, before, {
        "popups": o.popups, "draws": o.draws, "seed": o.seed, "units": after, "cities": cities,
        "stacks": stacks, "tile": [(ap.tile_word(o, t), o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5,
                                                              "<B") >> 4) for t in watched],
        "watched": watched})
    return line, label, dropped, distance


def run_case(o, case):
    _, label, dropped, _ = run_pass(o, case)
    if dropped:
        case["target"] = (dropped[1], dropped[2])
    line, label, dropped, distance = run_pass(o, case)
    decision = f"drop:{dropped[1]},{dropped[2]}" if dropped else f"none:{label}"
    fortress = "+".join(f"{t[0]}:{t[1]}:{b}" for t, b in case["fortress"]) or "-"
    return f"{line} {decision} {distance} {case['type_flag']} {fortress}", label, dropped


def header():
    text = ap.HEADER
    lines = text.split("\n")
    lines[0] = ("# AI paradrop block 0x5115e7: kind variant terrain(the dropper's 9x9 window, on-map "
                "tiles row-major, 'o' ocean; ocean elsewhere) active_slot target_x,target_y "
                "(the chosen tile, else the dropper's own) crt_seed difficulty,human_mask,"
                "net_mode,paradrop_range,alive_mask,origin_tile_flags,flag10_set,"
                "target_tile_owner(-1: none) incident_verdict,confirm_answer,listbox_pick "
                "treaties(civ>civ:word) units(slot,type,owner,x,y,orders,spent,damage,counter,"
                "veteran; the dropper first) cities(x,y,owner,airport,airlifted_flag; city slot "
                "1 first) stacks_before(per watched tile) -> popups rand_draws crt_after "
                "units_after(slot,alive[,x,y,orders,spent,damage,counter,flags word]) "
                "cities_after(index,owner,flags) watched_tiles tile_flag_byte:owner "
                "stacks_after decision(drop:x,y | none:exit) nearest_own_city_distance paratrooper_type_flag_0x24 fortress_tiles(x:y:bits+..; the bits 0x40 or 0x42 added to the tile flags)")
    lines.insert(1, "# unit type 23 carries the paratrooper flag; its type byte +0x24 bit 0x10 "
                    "(a type that may land anywhere) is set in some contexts; ocean tiles are "
                    "marked -2 in the per-map landing table, as in the Original rules")
    return "\n".join(lines).rstrip("\n")


def run(binary, count, seed=5647):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=1500, help="contexts")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    results = run(binary, args.cases)
    lines = [line for line, _, _ in results]
    text = header() + "\n" + "\n".join(lines) + "\n"
    exits = {}
    for _, label, _ in results:
        exits[label] = exits.get(label, 0) + 1
    drops = [d for _, _, d in results if d]
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x50ee31 block 0x5115e7..0x511aa5 (paratrooper branch of the unit AI), "
                    "0x4a9014 (paradrop executor), 0x42fffc/0x435dd0 (nearest own city)",
        "replacement_callees": {
            "as tools/airlift_paradrop_check.py": "its harness's replacements",
            "frame": "the block is entered at its first instruction with the unit's slot, civ, "
                     "position and the nearest own city's distance (0x42fffc run natively) in the "
                     "locals the block reads; what precedes it in 0x50ee31 is not run",
        },
        "cases": len(lines),
        "exits": dict(sorted(exits.items())),
        "drops": len(drops),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "airlift": "no AI routine calls 0x54a474 or the executor 0x4a8e2c; the AI never airlifts",
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"cases": report["cases"], "exits": report["exits"],
                      "vectors_sha256": report["vectors_sha256"]}))


if __name__ == "__main__":
    main()
