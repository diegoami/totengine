#!/usr/bin/env python3
"""Treaties in the original's unit move (#564, eighteenth step).

Executes the unpatched civ2.bak unit move 0x54c69b(unit, direction, flags)
under Unicorn on the 20x20 wrapping contexts of tools/air_units_check.py, with
diplomacy words between the mover's civ and the civ it steps against, to see
what the move does about treaties: the diplomatic-incident check 0x53aede
(whose own logic tools/incident_check.py replays; here it is replaced by a
stub that records its arguments and answers the case's verdict, non-zero
meaning refuse) is called from 0x54e8e6 in the branch that follows a step onto
a tile held by a foreign city. The contexts cover:

* a unit of civ 1 (the local human), or of civ 2, steps onto a tile holding a
  city of civ 2 or 3, empty or defended by units of its owner, or onto a stack
  of civ 2 in the open, or an empty tile, or a city of its own civ;
* land units, ships and air units, damaged or not, with the city holding Barracks and
  a Port Facility or not;
* treaty words (cease-fire, peace, alliance, war, vassal and the word's other
  bits) in both directions, the move's flags argument (bit 0 asks the player,
  bit 1 allows the battle), the human mask and the verdict.

A step into a city of an ally (alliance bit 8 of the mover's word) is a rest, not a
move (ALLIEDREPAIR 0x54d1ca..0x54d2bd): `engine::treatymove::allied_rest`.
The result, the popups (INCIDENT:a:b:mask=verdict is the check), the units,
the CRT draws and the tiles are the vectors; the battle 0x541425 runs
natively up to the treaty word it sets before the dice (FIGHT:attacker civ:defender
civ:0x200 is recorded there and the emulation stops), so a context shows whether and why
the move gets to a fight; the replay is
engine::treatymove::tests::native_treaty_move_vectors. The vectors hold
synthetic maps and numbers only.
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

FIGHT, AGGRESSION = 0x541EF8, 0x5424CC
BARRACKS, PORT_FACILITY = 2, 34
LOCAL, ENEMY, THIRD = 1, 2, 3
DX, DY = sea.DX, sea.DY
VARIANTS = ("city-empty", "city-empty", "city-guarded", "city-guarded", "stack", "empty", "own-city")
WORDS_AB = (0, 0, 2, 4, 8, 6, 0x0E, 0x2000, 0x2004, 0x2002, 0x40002, 0x4004, 0x1000, 0x2008, 0x0A)
WORDS_BA = (0, 0, 2, 4, 0x1000, 0x2000, 8)


# Every ``call dword ptr [0x691a7c]`` (the key-state import) in the game: the move
# reads Shift at 0x54f34f and 0x55013c; no key is ever down here.
GET_KEY_STATE = (0x40DF55, 0x410189, 0x446F29, 0x446F40, 0x44703C, 0x447053, 0x47579C, 0x47639C,
                 0x4BD98E, 0x4BDA54, 0x4BDAB1, 0x4BDB17, 0x4BDB83, 0x4BDC0B, 0x4BE0D2, 0x524705,
                 0x54F34F, 0x55013C, 0x564072, 0x564E61, 0x572625, 0x5793FA, 0x57942D, 0x586DB9,
                 0x586DD9, 0x5878C6, 0x5878E1, 0x5AC4AE)


class Original(ap.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        # The per-civ map windows' redraws after a battle (0x466686, 0x467850: thiscall) and a sound (0x45a815).
        for address, pop in ((0x466686, 4), (0x467850, 8), (0x45A815, 0)):
            self.cpu.hook_add(UC_HOOK_CODE, self._fixed(0, pop), begin=address, end=address)
        # The battle 0x541425 runs natively up to its fight: the treaty word is set at
        # 0x541ef8 (0x4545d2(attacker civ, defender civ, 0x200)), just before the dice and
        # the losses (tools/unit_loss_check.py and air_units_check.py cover those), where
        # this probe records FIGHT and stops.
        self.cpu.hook_add(UC_HOOK_CODE, self._fight, begin=FIGHT, end=FIGHT)
        self.cpu.hook_add(UC_HOOK_CODE, self._aggression, begin=AGGRESSION, end=AGGRESSION)
        for address in GET_KEY_STATE:
            self.cpu.hook_add(UC_HOOK_CODE, self._shift, begin=address, end=address)

    def call(self, routine, *args):
        self.popups, self.draws, self.fought = [], 0, False
        frame = struct.pack("<I", sea.SENTINEL) + b"".join(struct.pack("<i", a) for a in args)
        self.cpu.mem_write(0x10F000, frame)
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.emu_start(routine, sea.SENTINEL, count=5_000_000)
        if self.fought:
            return -1  # stopped at the fight: no result
        assert self.cpu.reg_read(self.ip) == sea.SENTINEL, f"{routine:#x} did not return"
        return struct.unpack("<i", struct.pack("<I", self.cpu.reg_read(self.ax)))[0]

    def _fight(self, cpu, _address, _size, _):
        # Hooked on the call instruction: the arguments are still on the stack's top.
        a, b, mask = (self._arg(cpu, n) for n in (0, 1, 2))
        self.popups.append(f"FIGHT:{a}:{b}:{mask:#x}")

    def _aggression(self, cpu, _address, _size, _):
        # MAKEAGGRESSION 0x53ac50(attacker civ, defender civ), called for the fight
        # (effects.rs make_aggression replays it): its own probe is tools/incident_check.py's
        # neighbour, the capture's; here its call is recorded and the emulation stops.
        a, b = (self._arg(cpu, n) for n in (0, 1))
        self.popups.append(f"AGGRESSION:{a}:{b}")
        self.fought = True
        cpu.emu_stop()

    def _shift(self, cpu, address, _size, _):
        # The import's argument is popped by its callee (stdcall); the key
        # reads as up.
        cpu.reg_write(self.ax, 0)
        cpu.reg_write(self.sp, cpu.reg_read(self.sp) + 4)
        cpu.reg_write(self.ip, address + 6)


def random_case(rng, index):
    origin = (rng.randrange(5, 15), rng.randrange(5, 15))
    if (origin[0] + origin[1]) % 2:
        origin = (origin[0] + 1, origin[1])
    direction = rng.randrange(8)
    dest = (origin[0] + DX[direction], origin[1] + DY[direction])
    terrain = {t: au.OCEAN for t in sea.tiles_on_map()}
    for t in sea.window(origin):
        terrain[t] = rng.randrange(10) if rng.random() < 0.75 else au.OCEAN
    owner = LOCAL  # a battle another civ starts runs the battle animation, a UI left out
    other = rng.choice((ENEMY, ENEMY, THIRD))
    kind = rng.choice(("land", "land", "land", "ship", "air"))
    typ = rng.choice({"land": au.LAND, "ship": au.SHIPS, "air": au.AIR}[kind])
    variant = rng.choice(VARIANTS)
    if kind == "land":
        terrain[origin] = rng.randrange(10)
        terrain[dest] = rng.randrange(10)
    elif kind == "ship":
        terrain[origin] = au.OCEAN
        terrain[dest] = au.OCEAN if variant in ("stack", "empty") else rng.randrange(10)
    else:
        terrain[origin] = rng.randrange(10)
    moves = au.full_moves(typ)
    hurt = 10 * au.UNIT_TYPES[typ][5]
    units = [{"type": typ, "owner": owner, "at": origin, "orders": rng.choice((0xFF, 0xFF, 3)),
              "spent": rng.choice((0, 0, 0, moves - 3, 1)) if moves > 3 else 0, "counter": 0,
              "damage": rng.choice((0, 0, rng.randrange(hurt))), "veteran": int(rng.random() < 0.2)}]
    city_owner = -1
    if variant.startswith("city"):
        city_owner = other
        if variant == "city-guarded":
            for _ in range(rng.choice((1, 1, 2))):
                units.append({"type": rng.choice(au.LAND), "owner": other, "at": dest,
                              "orders": 0xFF, "spent": 0, "counter": 0, "damage": 0,
                              "veteran": int(rng.random() < 0.2)})
        if kind == "ship":
            terrain[dest] = rng.randrange(10)
    elif variant == "own-city":
        city_owner = owner
    elif variant == "stack":
        for _ in range(rng.choice((1, 2))):
            units.append({"type": rng.choice(au.LAND), "owner": other, "at": dest,
                          "orders": 0xFF, "spent": 0, "counter": 0, "damage": 0,
                          "veteran": int(rng.random() < 0.2)})
    # The mover is the human player (civ 1's bit), or now and then not: the AI's step.
    humans = rng.choice((0, 0, 4, 8, 0x0C)) | (2 if rng.random() < 0.85 else 0)
    case = {
        "kind": "step", "variant": f"{kind}-{variant}", "terrain": terrain, "units": units,
        "direction": direction, "improvement": 0, "city_owner": city_owner,
        "dest_owner": other if variant.startswith("city") else rng.choice((15, 15, other)),
        "origin_improvement": 0, "origin_city": False, "seed": rng.randrange(1 << 31),
        "difficulty": rng.randrange(6), "humans": humans, "flags": 3,
        "verdict": rng.randrange(2),
        # The destination city's Barracks (improvement 2) and Port Facility (34).
        "buildings": (rng.random() < 0.4, rng.random() < 0.4),
        # The mover's "tried to move" flag (unit flags 0x40), which the rest clears.
        "tried": rng.random() < 0.3,
        "treaties": {(owner, other): rng.choice(WORDS_AB), (other, owner): rng.choice(WORDS_BA)},
    }
    order = list(range(len(units)))
    rng.shuffle(order)
    order.remove(0)
    order.insert(rng.randrange(len(order) + 1), 0)
    for slot, u in zip(rng.sample(range(2, au.SLOTS), len(units)), units):
        u["slot"] = slot
    case["placement"] = [units[i]["slot"] for i in order]
    return case


def run_case(o, case):
    o.popups, o.draws = [], 0
    dest = au.setup(o, case)
    o.cpu.mem_write(ap.TREATY, bytes(3348 * 8))
    for (a, b), word in case["treaties"].items():
        o.w(ap.TREATY + 3348 * a + 4 * b, word, "<I")
    o.w(ap.ALIVE_MASK, 0xFF, "<B")
    o.verdict = case["verdict"]
    if case["city_owner"] >= 0:
        record = sea.CITIES + 92 * au.CITY_SLOT
        for building, present in zip((BARRACKS, PORT_FACILITY), case["buildings"]):
            if present:
                at = record + 0x36 + building // 8
                o.w(at, o.r(at, "<B") | 1 << building % 8, "<B")
    mover = case["units"][0]
    if case["tried"]:
        base = au.UNITS + 40 * mover["slot"]
        o.w(base + 6, o.r(base + 6, "<H") | 0x40, "<H")
    before = {"origin": sea.stack(o, mover["at"]), "dest": sea.stack(o, dest)}
    result = o.call(sea.MOVE, mover["slot"], case["direction"], case["flags"])
    after = {u["slot"]: au.unit_state(o, u["slot"]) for u in case["units"]}
    line = au.encode(case, before, {
        "result": result, "popups": o.popups, "draws": o.draws, "seed": o.seed, "units": after,
        "origin": sea.stack(o, mover["at"]), "dest": sea.stack(o, dest),
        "owner": o.r(sea.TILE_BASE + sea.stored(*dest) * 6 + 5, "<B") >> 4})
    cities = {c: o.r(sea.CITIES + 92 * (au.CITY_SLOT + c) + 0x0A, "<B") for c in range(2)}
    treaties = "+".join(f"{a}>{b}:{w:#x}" for (a, b), w in sorted(case["treaties"].items()))
    buildings = "".join(str(int(b)) for b in case["buildings"])
    return (f"{line} {case['flags']},{case['verdict']} {treaties} {cities[0]},{cities[1]} "
            f"{buildings},{int(case['tried'])}")


HEADER = (
    au.HEADER.split("\n")[0].replace("# kind", "# kind", 1)
    + " move_flags,verdict treaties(civ>civ:word) city_owner_after(slot 1, 2) "
    "destination_city_buildings(barracks,port facility),tried_to_move_flag_before\n"
    + "\n".join(au.HEADER.split("\n")[1:]))


def run(binary, count, seed=5648):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng, i)) for i in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=2000, help="contexts")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    incidents = sum(1 for line in lines if "INCIDENT:" in line)
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x54c69b (unit move) with the incident check 0x53aede replaced by a recording "
                    "stub, reaching the battle 0x541425 and the capture",
        "cases": len(lines),
        "incident_calls": incidents,
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "incident_calls", "vectors_sha256")}))


if __name__ == "__main__":
    main()
