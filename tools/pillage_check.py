#!/usr/bin/env python3
"""Original Pillage (#561): the human command and the worker, executed from
the unpatched civ2.bak under Unicorn on the 20x20 wrapping map of
tools/air_units_check.py.

* ``cmd``  - the command 0x548c61 (Shift+P, Orders > Pillage) for the active
             unit: the silent refusals (attack strength 0, a unit type that is
             not land), the CANTDO refusals (a city tile; nothing to destroy),
             the menu of what the tile holds (@PILLAGEMENU: farmland,
             irrigation, mine, airbase, transporter, fortress, railroad, road;
             shown from two entries up, the list box 0x409580 answering with
             the case's pick), the incident check 0x53aede against the nearest
             city's owner, the treaty-break call 0x44af04 and the worker.
* ``work`` - the worker 0x4a35da(unit, choice) the command ends in (the AI
             calls it directly): the incident check for a human, the removal
             of the chosen improvement (or, with choice 0, one picked by the
             original's priority: partisans take road/rail only), the tile
             refresh for the pillager and the nearest city's owner (0x57027a),
             the war set 0x4545d2, the AI note 0x4796d0 and the loss of the
             unit's whole movement 0x56cddc.

Original callees run unchanged: the tile and city accessors, the nearest-city
search 0x435dd0, the tile writer 0x570f40, the remembered-tile writer
0x571819, the treaty helper 0x4545d2 and the movement routine 0x568da2.
Replaced callees (declared in the report): message boxes (0x41b190, recorded at
its call sites), the incident check 0x53aede (recorded, answers the case's verdict),
the treaty-break consequences 0x44af04 and the AI note 0x4796d0 (recorded), the
menu machinery (text loader 0x486659 and line reader 0x4866dc, answering
"found"; the list box answers with the case's pick) and UI redraws.
The vectors hold synthetic maps and numbers only.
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

COMMAND, WORKER = 0x548C61, 0x4A35DA
CANTDO_CITY, CANTDO_NOTHING = 0x5DD080, 0x5DD088
LOCAL, ENEMY, THIRD = 1, 2, 3
PARTISANS = 9  # the type id the worker's auto choice special-cases
ATTACKLESS = 24
au.UNIT_TYPES[PARTISANS] = (0, 1, 0, 2, 2, 1, 1, 0, 0)
au.UNIT_TYPES[ATTACKLESS] = (0, 1, 0, 0, 1, 1, 1, 0, 0)
KNOWN = sea.TILE_BASE + 0x2000  # per-civ remembered improvement bytes, 0x200 each
KINDS = ("cmd", "cmd", "cmd", "work")
STATES = (0, 0x04, 0x08, 0x0C, 0x10, 0x30, 0x14, 0x18, 0x1C, 0x3C, 0x40, 0x42, 0x50, 0x70, 0x80,
          0x82, 0x90, 0xC2, 0x12, 0x02, 0x0A, 0x20, 0x44, 0x4C, 0x60, 0xD0, 0x84, 0x8C)
MASKS = (0xC, 4, 8, 0x42, 0x82, 0x40, 0x20, 0x10)


class Original(ap.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address, (value, pop) in {0x486659: (0, 0), 0x4866DC: (1, 0)}.items():
            self.cpu.hook_add(UC_HOOK_CODE, self._fixed(value, pop), begin=address, end=address)
        for address, hook in ((0x44AF04, self._break), (0x4796D0, self._note_ai)):
            self.cpu.hook_add(UC_HOOK_CODE, hook, begin=address, end=address)
        # The CANTDO boxes (0x41b190 is stubbed by the base harness): recorded
        # where the command pushes their key, 0x5dd080 (a city) and 0x5dd088.
        for address, name in ((0x548D82, "MSG:city"), (0x548DF3, "MSG:nothing")):
            self.cpu.hook_add(UC_HOOK_CODE, self._seen(name), begin=address, end=address)

    def _seen(self, name):
        def hook(_cpu, _address, _size, _):
            self.popups.append(name)
        return hook

    def _break(self, cpu, _address, _size, _):
        a, b, c = (self._arg(cpu, n) for n in (1, 2, 3))
        self.popups.append(f"BREAK:{a}:{b}:{c}")
        self._return(cpu, 0)

    def _note_ai(self, cpu, _address, _size, _):
        values = [self._arg(cpu, n) for n in range(1, 7)]
        self.popups.append("NOTE:" + ":".join(map(str, values)))
        self._return(cpu, 0)


def random_case(rng, kind):
    origin = (rng.randrange(5, 15), rng.randrange(5, 15))
    if (origin[0] + origin[1]) % 2:
        origin = (origin[0] + 1, origin[1])
    terrain = {t: 2 for t in sea.tiles_on_map()}
    owner = rng.choice((LOCAL, LOCAL, LOCAL, ENEMY))
    others = [c for c in (LOCAL, ENEMY, THIRD) if c != owner]
    typ = rng.choice(au.LAND * 4 + [PARTISANS] * 3 + [ATTACKLESS] * 2 + au.SHIPS[:1] + au.AIR[:1])
    units = [{"type": typ, "owner": owner, "at": origin, "orders": 0xFF,
              "spent": rng.choice((0, 0, 1, 2)), "counter": 0, "damage": 0, "veteran": 0}]
    cities = []
    flags = rng.choice(STATES) if rng.random() < 0.8 else rng.randrange(256) & ~1
    in_city = rng.random() < 0.07
    if in_city:
        cities.append({"at": origin, "owner": rng.choice((owner, others[0])), "airport": False,
                       "lifted": False})
        flags |= 0x02
    # The tile's owner nibble: the nearest city's civ, another, or nobody.
    owner_tile = rng.choice((15, 15, owner, others[0], others[1]))
    nearby = rng.choice((0, 1, 1, 1, 2, 3, 4))
    spots = [t for t in ap.near(rng, origin, 5) if t != origin]
    rng.shuffle(spots)
    for _ in range(nearby):
        cities.append({"at": spots.pop(), "owner": rng.choice((owner, owner, others[0], others[1])),
                       "airport": False, "lifted": False})
    case = {"kind": kind, "terrain": terrain, "units": units, "cities": cities,
            "seed": rng.randrange(1 << 31), "difficulty": rng.randrange(6),
            "humans": rng.choice((2, 2, 6, 14)), "net": 1, "range": 4, "treaties": {},
            "verdict": rng.randrange(2), "answer": 0, "pick": rng.choice((-1, 0, 0, 1, 1, 2, 3, 99)),
            "target": origin, "origin_flags": flags, "variant": kind, "flag10": 0}
    if in_city:
        # A city's tile belongs to the city's civ, with now and then no owner or another.
        owner_tile = rng.choice((cities[0]["owner"],) * 4 + (15, others[1]))
    case["owner_tile"] = owner_tile
    foreign = [c["owner"] for c in cities if c["owner"] != owner]
    for civ in set(foreign) | {others[0]}:
        case["treaties"][(owner, civ)] = rng.choice((0, 0, 0x2000, 0x2000, 2, 4, 8, 6, 0x0E, 0x2004))
        case["treaties"][(civ, owner)] = rng.choice((0, 0x1000, 2, 4))
    # Seed the remembered bytes with a pattern, so every write is visible.
    case["memory"] = [rng.randrange(256) for _ in range(4)]
    case["choice"] = 0
    if kind == "work":
        case["choice"] = rng.choice((0, 0, 0, 0xC, 4, 8, 0x42, 0x82, 0x40, 0x20, 0x10))
    # City slot 0: the command tests ``> 0`` for a city on the tile, the worker ``>= 0``.
    case["slot0"] = int(bool(cities) and rng.random() < 0.15)
    case["slot"] = rng.randrange(2, au.SLOTS)
    units[0]["slot"] = case["slot"]
    case["placement"] = [case["slot"]]
    return case


def setup(o, case):
    au.CITY_SLOT = 0 if case["slot0"] else 1
    ap.setup(o, case)
    # The unit's placement claims its tile for its civ, after the base setup wrote
    # ``owner_tile``: write the owner nibble (the tile's byte +5, high half) again.
    here = sea.TILE_BASE + sea.stored(*case["target"]) * 6 + 5
    o.w(here, (o.r(here, "<B") & 0x0F) | (case["owner_tile"] << 4), "<B")
    if case["slot0"]:
        # The base harness zeroes 8 x 3348 bytes of diplomacy words from 0x5f68c8, which
        # ends 0x18 bytes into city slot 0 (a harness artifact: the game's tables do not
        # overlap), so write that part of the record again.
        city = case["cities"][0]
        record = bytearray(o.cpu.mem_read(sea.CITIES, 92))
        struct.pack_into("<hhh", record, 0, *city["at"], 0)
        record[0x0A], record[0x0B] = city["owner"], 3
        record[0x0F + city["owner"]] = 1
        o.cpu.mem_write(sea.CITIES, bytes(record))
    for civ in range(4):
        o.w(0x5DEAD0 + 4 * civ, KNOWN + 0x200 * civ, "<I")
        o.cpu.mem_write(KNOWN + 0x200 * civ, bytes([case["memory"][civ]]) * 0x200)


def run_case(o, case):
    setup(o, case)
    mover = case["units"][0]
    at = mover["at"]
    index = sea.stored(*at)
    before_tile = ap.tile_word(o, at)
    if case["kind"] == "cmd":
        o.call(COMMAND)
    else:
        o.call(WORKER, mover["slot"], case["choice"])
    words = {f"{a}>{b}": o.r(ap.TREATY + 3348 * a + 4 * b, "<I")
             for a in range(1, 4) for b in range(1, 4)}
    return encode(case, before_tile, {
        "popups": o.popups,
        "unit": ap.unit_state(o, mover["slot"]),
        "tile": ap.tile_word(o, at),
        "memory": [o.r(KNOWN + 0x200 * civ + index, "<B") for civ in range(4)],
        "words": words})


def joined(values):
    return "+".join(map(str, values)) or "-"


def encode(case, before_tile, outcome):
    mover = case["units"][0]
    cities = joined(f"{c['at'][0]},{c['at'][1]},{c['owner']}" for c in case["cities"])
    treaties = joined(f"{a}>{b}:{w:#x}" for (a, b), w in sorted(case["treaties"].items()))
    words = ",".join(f"{k}:{v:#x}" for k, v in sorted(outcome["words"].items()))
    return " ".join(map(str, [
        case["kind"], f"{mover['at'][0]},{mover['at'][1]}", mover["slot"], mover["type"],
        mover["owner"], mover["spent"], f"{before_tile:#x}", case.get("owner_tile", -1),
        case["humans"], f"{case['verdict']},{case['pick']},{case['choice']},{case['slot0']}", treaties, cities,
        joined(case["memory"]), "->", joined(outcome["popups"]),
        ",".join(map(str, outcome["unit"])), f"{outcome['tile']:#x}", joined(outcome["memory"]),
        words]))


HEADER = (
    "# kind x,y slot type owner spent tile_flags(before) owner_nibble human_mask "
    "verdict,pick,choice,slot0(first city in slot 0) treaties(civ>civ:word) cities(x,y,owner) remembered(civ 0..3, before) -> "
    "popups(MSG:city / MSG:nothing: the two CANTDO boxes; INCIDENT:a:b:mask=verdict; ADD:id "
    "menu entries; PICK:id; BREAK:a:b:c; NOTE:civ:x:y:0:4:map) unit_after(alive,x,y,orders,spent,"
    "damage,counter,flags) tile_flags(after) remembered(civ 0..3, after) treaty_words_after\n"
    "# civ 1 local; units: 9 partisans, 24 attack 0, 30 ship, 40 air, 20..23 land with attack\n"
    "# menu ids: farmland 0xc, irrigation 4, mine 8, airbase 0x42, transporter 0x82, fortress "
    "0x40, railroad 0x20, road 0x10\n")


def run(binary, count, seed=561):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng, KINDS[i % len(KINDS)])) for i in range(count)]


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
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x548c61 (Pillage command), 0x4a35da (worker), 0x4545d2 (treaty set), "
                    "0x57027a/0x571819 (remembered tile), 0x56cddc (movement spent)",
        "replacement_callees": {
            "0x41b190": "CANTDO message box (recorded at its two call sites)",
            "0x53aede": "incident check (recorded, answers the case's verdict)",
            "0x44af04": "treaty-break consequences (recorded)",
            "0x4796d0": "AI note of a destroyed improvement (recorded)",
            "0x486659/0x4866dc": "menu text loader and line reader (answer found)",
            "0x409580": "list box (answers the case's pick)",
            "0x467c89": "area redraw (UI)"},
        "cases": len(lines),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "vectors_sha256")}))


if __name__ == "__main__":
    main()
