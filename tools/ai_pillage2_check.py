#!/usr/bin/env python3
"""The original AI's second use of the pillage worker (#561, #564), the block of the unit AI.

The unpatched civ2.bak calls the worker 0x4a35da (tools/pillage_check.py) from
three places: the human command 0x548c61 and two in the AI. The first AI one,
the block 0x50b3ca of the neighbour-scoring routine 0x509a51, is
tools/ai_pillage_check.py. This probe runs the second, the block
0x515af3..0x515cfa of the unit AI 0x50ee31, from a manual frame on the harness
and 20x20 wrapping map of tools/pillage_check.py. The block reads nine locals
of the unit AI's frame:

* the unit's slot (ebp-0x168), the AI's civ (-0x180) and a city slot (-0x84),
  the one the unit AI found nearest (taken as given here: how it came about is
  the unit AI's own business, thousands of instructions earlier);
* a tile (-0xd0, -0xe4) the block looks at, a landmass index (-0xfc), the unit's
  unit's type id (-0x104), a busy flag (-0x128) and a distance (-0x178).

What it does, in order: it leaves for 0x515d07 (the rest of the unit AI) when
the unit's movement allowance (0x568da2) exceeds the move unit [0x5f5eb8], when
there is no city, when the city's owner is not a human civ, when the AI civ's
treaty word towards that owner lacks bit 0x2000 (war), when the unit's type
has a domain other than 0 or no attack. Otherwise it decides whether to pillage:
yes when the tile (0x5704fa: its owner when the tile's flags & 0x82 == 0x82, else
-1) has an owner that is not the AI civ, or its flags hold irrigation/mine/fortress
(& 0x4c) with the distance under 4, or any of & 0x5c with the civ having no city
on the landmass (0x5f6e70) and the distance under 8, or the unit type 9, Partisans (the
road/rail bit 0x10 counts only in this second test). A busy flag then stops it;
else the worker 0x4a35da(unit, 0) runs (the auto choice) and the unit AI ends
for this unit (0x51b1bb).

Original callees run unchanged, the worker with everything it calls; replaced
callees are those of tools/pillage_check.py (declared in its report). The block
is entered at its first instruction from a frame this probe builds, so what
precedes it in 0x50ee31 is not covered. The vectors hold synthetic maps and
numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_pillage_check as ap1  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import air_units_check as au  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402

# One-move ships and flyers, so that the block's domain test is reachable (the harness's own
# have more than one move and leave at the allowance test).
au.UNIT_TYPES[46] = (2, 1, 0, 3, 1, 1, 1, 0, 0)
au.UNIT_TYPES[47] = (1, 1, 0, 3, 1, 1, 1, 0, 0)
BLOCK = 0x515AF3
EXITS = {0x51B1BB: "pillaged", 0x515D07: "pass"}
EBP = 0x10F800
LANDMASS_CITIES = 0x5F6E70
TREATY = ap.TREATY


class Original(ap1.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address in EXITS:
            self.cpu.hook_add(UC_HOOK_CODE, self._leave2, begin=address, end=address)

    def _leave2(self, cpu, address, _size, _):
        self.exit = EXITS[address]
        cpu.emu_stop()

    def block2(self, case):
        self.popups, self.draws, self.exit, self.worked = [], 0, None, None
        locals_ = {0x168: case["slot"], 0x84: case["city"], 0x180: case["civ"],
                   0xD0: case["at"][0], 0xE4: case["at"][1], 0xFC: case["landmass"],
                   0x104: case["unit_type"], 0x128: case["busy"], 0x178: case["distance"],
                   0xC8: 0, 0x10: 0, 0x134: 0}
        for offset, value in locals_.items():
            self.w(EBP - offset, value, "<i")
        self.cpu.reg_write(self.bp, EBP)
        self.cpu.reg_write(self.sp, EBP - 0x400)
        self.cpu.emu_start(BLOCK, 0, count=5_000_000)
        assert self.exit, "the AI block left through an unknown exit"
        return self.exit


def random_case(rng):
    case = pc.random_case(rng, "work")
    mover = case["units"][0]
    # Undamaged: the movement allowance with damage is its own slice (engine::movement).
    mover["damage"] = 0
    # Types: land with an attack, the attackless one, a ship and a flyer, and slow ones.
    mover["type"] = rng.choice(au.LAND * 4 + [pc.PARTISANS] * 3 + [pc.ATTACKLESS] * 2
                               + au.SHIPS[:1] + au.AIR[:1])
    case["humans"] = rng.choice((2, 2, 6, 14, 4, 0, 8, 12, 0xFE, 0x0A, 0x30))
    case["civ"] = mover["owner"]
    case["slot"] = mover["slot"]
    cities = case["cities"]
    # The nearest city as the unit AI found it: a real one, none, or any slot's record.
    base = 0 if case["slot0"] else 1  # pc.setup puts the first city here
    foreign = [i for i, c in enumerate(cities) if c["owner"] != case["civ"]]
    pick = rng.choice(foreign) if foreign and rng.random() < 0.8 else (
        rng.randrange(len(cities)) if cities else None)
    case["city"] = (pick + base if pick is not None and rng.random() < 0.93
                    else rng.choice((-1, -1, 0, 3)))
    if case["slot0"] and cities and rng.random() < 0.3:
        case["city"] = -1  # no city, with a real one in slot 0 beside it
    # Make the later conditions reachable: a human owner, a war word, a unit with one move.
    # (A city of -1 is also read as slot 0 by a careless port: open the gates for that city.)
    gate = case["city"] - base if base <= case["city"] < base + len(cities) else (
        0 if case["slot0"] and cities and case["city"] < 0 else None)
    if gate is not None:
        if rng.random() < 0.08:
            # A city of a civ number 8..15: never a human's (the mask is a byte, the shift is
            # not reduced), whatever civ number & 7 says.
            cities[gate]["owner"] = rng.randrange(8, 16)
        owner = cities[gate]["owner"]
        alias = owner & 7
        if rng.random() < 0.9:
            case["humans"] |= 1 << alias
        else:
            case["humans"] &= ~(1 << alias)
        if rng.random() < 0.85 and alias != case["civ"]:
            case["treaties"][(case["civ"], alias)] = rng.choice((0x2000, 0x2000, 0x2001, 0x2080, 0x3000))
        elif rng.random() < 0.5:
            case["treaties"][(case["civ"], alias)] = rng.choice((0, 0x1000, 8, 0x0E))
    if rng.random() < 0.6:
        mover["type"] = rng.choice([t for t in au.LAND if au.UNIT_TYPES[t][1] <= 1]
                                   + [pc.PARTISANS] * 3 + [pc.ATTACKLESS] + [46, 47])
    # The block's tile: the unit's, or another with flags of its own.
    here = mover["at"]
    case["at"] = here
    case["tile_flags"] = None
    if rng.random() < 0.2:
        case["at"] = rng.choice([t for t in ap.near(rng, here, 4) if t != here] or [here])
        case["tile_flags"] = rng.choice(pc.STATES + (0x82, 0xC2, 0x82, 0x92, 0x8E))
        case["tile_owner"] = rng.choice((15, 15, case["civ"], 1, 2, 3))
    case["landmass"] = rng.choice((0, 1, 1, 2, 3))
    case["counts"] = [rng.choice((0, 0, 1, 2, 5)) for _ in range(4)]
    case["unit_type"] = rng.choice((9, 9, 0, 1, 5, 7, 2, 4))
    case["busy"] = rng.choice((0, 0, 0, 0, 1, 2))
    case["distance"] = rng.choice((0, 1, 2, 3, 4, 5, 7, 8, 9, 12, 20))
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    at = case["at"]
    if case["tile_flags"] is not None:
        base = sea.TILE_BASE + sea.stored(*at) * 6
        o.w(base + 1, case["tile_flags"] & 0xFF, "<B")
        o.w(base + 5, (o.r(base + 5, "<B") & 0x0F) | (case["tile_owner"] << 4), "<B")
    for civ in range(4):
        o.w(LANDMASS_CITIES + 3348 * civ + case["landmass"], case["counts"][civ], "<B")
    here = mover["at"]
    index = sea.stored(*here)
    before_tile = ap.tile_word(o, here)
    block_flags = ap.tile_word(o, at)
    block_owner = o.r(sea.TILE_BASE + sea.stored(*at) * 6 + 5, "<B") >> 4
    exit_ = o.block2(case)
    worked = o.worked
    words = {f"{a}>{b}": o.r(TREATY + 3348 * a + 4 * b, "<I")
             for a in range(1, 4) for b in range(1, 4)}
    line = pc.encode(case, before_tile, {
        "popups": o.popups,
        "unit": ap.unit_state(o, mover["slot"]),
        "tile": ap.tile_word(o, here),
        "memory": [o.r(pc.KNOWN + 0x200 * civ + index, "<B") for civ in range(4)],
        "words": words})
    extra = (f"{case['civ']},{case['city']},{at[0]},{at[1]},{case['landmass']},{case['unit_type']},"
             f"{case['busy']},{case['distance']},{mover['damage']},"
             f"{','.join(map(str, case['counts']))},{block_flags},{block_owner}")
    return (f"{line} {extra} {exit_} {'work:%d,%d' % worked if worked else 'none'}"), exit_


HEADER = (
    "# ai-pillage block 2 0x515af3: kind(work) x,y(unit) slot type owner spent tile_flags(before, "
    "unit's tile) owner_nibble human_mask verdict,pick,choice,slot0 treaties(civ>civ:word) "
    "cities(x,y,owner) remembered(civ 0..3, before) -> popups unit_after(alive,x,y,orders,spent,"
    "damage,counter,flags) tile_flags(after, unit's tile) remembered(after) treaty_words_after "
    "locals(civ,city_slot,tile_x,tile_y,landmass,unit_type,busy,distance,unit_damage,"
    "landmass_city_counts_civ0..3,block_tile_flags,block_tile_owner_nibble) exit worker_call(work:unit,choice | none)\n"
    "# exits: pillaged (0x51b1bb, after the worker), pass (0x515d07)\n")


def run(binary, count, seed=5651):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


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
    results = run(binary, args.cases)
    lines = [line for line, _ in results]
    text = HEADER + "\n".join(lines) + "\n"
    exits = {}
    for _, label in results:
        exits[label] = exits.get(label, 0) + 1
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x50ee31 block 0x515af3..0x515cfa (the unit AI's second pillage block), "
                    "0x4a35da (worker), 0x568da2 (movement allowance), 0x5704fa (tile owner)",
        "replacement_callees": {"as tools/pillage_check.py": "its harness's replacements",
                                "frame": "the block is entered at its first instruction with the "
                                         "unit AI's nine locals set from the case; what precedes "
                                         "it in 0x50ee31 is not run"},
        "cases": len(lines),
        "exits": dict(sorted(exits.items())),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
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
