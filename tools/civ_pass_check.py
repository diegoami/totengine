#!/usr/bin/env python3
"""Governments, rates and research of a computer civ (row 6 of docs/codex-goal.md): what the unpatched
civ2.bak does in a civ's city pass 0x4709d1 besides running its cities, and with what comes of it.

* `city`       0x4cb01d(city): a whole city phase, for what it adds to the civ's words 0x5f7372, how the civ
               likes each government;
* `whole`      0x4709d1(civ): the civ's pass over its cities with the rates and the weighing at its end;
* `close`      0x470c9f..0x471900: that end alone, from any words, advances, wonders, ranks and tempers;
* `government` 0x5292d6..0x5294bb (anarchy and the second announcement) and 0x52588e(civ, government) with
               its setter 0x52522f, for computer civs;
* `research`   0x4a1ebf(civ, science): science received, the discovery, and the next advance taken up
               (0x49f98b with its valuation 0x49c95d and the cost 0x4a1ae0), the grant 0x49dedf with it.

Run unchanged: every rule on the way. Replaced, and declared in the report: notices, views and redraws; the
production chooser 0x47e26b after its call of the totals (answer 99) and the cities' choice after a
discovery 0x4357ec. The rules are docs/evidence/civ-pass-rules.txt, authored for
this check; nothing comes from the installation but the executable.

  CIVTOT_HOME=... python3 tools/civ_pass_check.py --report docs/evidence/civ-pass.json \\
      --vectors docs/evidence/civ-pass-vectors.txt
"""
import argparse
import hashlib
import json
import multiprocessing
import os
import random
import struct
from pathlib import Path

import pollution_turn_check as turn
from palace_waste_check import CITY, CIV, HEIGHT, STORED, TILES, UNIT, tile
from totctl import parse_rules_text

RULES = Path(__file__).resolve().parents[1] / "docs/evidence/civ-pass-rules.txt"
STRIDE, LIKED = 3348, 0x5F7372
PHASE, PASS, END, DONE = 0x4CB01D, 0x4709D1, 0x470C9F, 0x471900
STEP, STEP_DONE, CHANGE, SCIENCE, CHOOSE = 0x5292D6, 0x5294BB, 0x52588E, 0x4A1EBF, 0x4A1436
FRAME = 0x107000
CITIES_CHOOSE = 0x4357EC
PHILOSOPHY = 60
COST = 0x4A1AE0
KINDS = (("city", 1000), ("whole", 1000), ("close", 2000), ("government", 1000), ("research", 1000))
# Presentation of the pass, the announcements and the choice of an advance: address -> bytes popped.
QUIET = {0x4F004F: 0, 0x4F00AB: 0, 0x56E2C3: 0, 0x468ADE: 8, 0x41B050: 0, 0x41F4B8: 0, 0x40CEF0: 0,
         0x55822A: 0, 0x41B190: 0, 0x40106B: 0}
SECTIONS = ("city pass", 0x4709D1, 0x471905), ("government", 0x52588E, 0x525DB4), ("loss", 0x4C35A2, 0x4C3919)
PEOPLE = (4, 9, 15, 21, 24, 31, 32, 41, 55, 56, 67, 82)
BUILT = (1, 4, 5, 6, 7, 10, 11, 12, 14, 15, 16, 19, 22, 26, 33)


class Original(turn.Original):
    def __init__(self, binary, rules):
        from unicorn import UC_HOOK_CODE
        self.loud = False
        super().__init__(binary, rules)
        fixed = {name: i for i, name in enumerate(ADVANCES)}

        def ref(raw):
            return {"nil": -1, "no": -2}.get(raw, fixed.get(raw))
        for i, row in enumerate(rules["CIVILIZE"]["rows"]):
            for offset, value in ((5, row[3] != "no"), (6, int(row[1])), (7, int(row[2])), (10, ref(row[3])), (11, ref(row[4]))):
                self.write(0x5D0A20 + 20 * i + offset, int(value), "<b")
            self.write(0x5D0A1C + 20 * i, int(rules["CIVILIZE2"]["rows"][i][0]), "<i")
        for i in range(80):
            self.write(0x5F4713 + 40 * i, -2, "<b")
        for i, row in enumerate(rules["UNITS"]["rows"]):
            self.write(0x5F4713 + 40 * i, ref(row[12]), "<b")
            self.write(0x5F470C + 40 * i, int(row[5][:-1]), "<b")
        for i, row in enumerate(rules["IMPROVE"]["rows"]):
            self.write(0x5F6686 + 8 * i, ref(row[3]), "<b")
        for i, row in enumerate(rules["ENDWONDER"]["rows"]):
            self.write(0x5F5C18 + i, ref(row[0]), "<b")
        for i, row in enumerate(rules["LEADERS"]["rows"]):
            self.cpu.mem_write(0x606F48 + 60 * i, struct.pack("<3b", *map(int, row[7:10])))
            self.cpu.mem_write(0x606F78 + 60 * i, bytes(int(v) for v in rules["LEADERS2"]["rows"][i][0]))
        self.data = bytes(self.cpu.mem_read(0x5CC000, 0xC0000))
        for address, pop in QUIET.items():
            self.cpu.hook_add(UC_HOOK_CODE, lambda _c, _a, _s, _u, pop=pop: self.back(0, pop), begin=address, end=address)
        self.cpu.hook_add(UC_HOOK_CODE, lambda *_: self.loud and self.back(0), begin=CITIES_CHOOSE, end=CITIES_CHOOSE)
        self.seen = set()
        for _, first, last in SECTIONS:
            self.cpu.hook_add(UC_HOOK_CODE, lambda _c, a, _s, _u: self.seen.add(a), begin=first, end=last - 1)
        self.cpu.ctl_flush_tb()

    def back(self, value, pop=0):
        # The next project and the grant are what `research` asks for.
        if self.loud and self.cpu.reg_read(self.ip) in (CHOOSE, turn.DISCOVERY):
            return
        super().back(value, pop)

    def _grant(self, *_):
        self.granted.append(self.arg(1))
        super()._grant()

    def words(self, civ):
        return [self.read(LIKED + STRIDE * civ + 2 * g, "<h") for g in range(7)]


def bits(rng, chosen, share):
    return sum(1 << a for a in chosen if rng.random() < share)


def civs(rng, humans=None):
    """Everything about the eight civs that any part reads."""
    share = rng.choice((0.1, 0.5, 0.9))
    every = [a for a in range(89)]
    c = {"humans": rng.choice((0, 2, 2, 4, 6, rng.randrange(256))) if humans is None else humans,
         "difficulty": rng.randrange(6), "turn": rng.choice((rng.randrange(1, 60), rng.randrange(1, 500), 4 * rng.randrange(1, 100))),
         "game": rng.choice((0, 0, 0, 0x80)), "options": rng.choice((0, 0, 4, 8)),
         "governments": [rng.choice((0, 1, 2, 3, 4, 5, 6)) for _ in range(8)],
         "leaders": [rng.randrange(21) for _ in range(8)],
         "treasury": [rng.choice((0, rng.randrange(300), rng.randrange(3000), rng.randrange(12000))) for _ in range(8)],
         "acquired": [rng.choice((base := rng.randrange(1, 90), max(0, base + rng.randrange(-9, 10)))) for _ in range(8)],
         "techs": [bits(rng, every, share) | bits(rng, PEOPLE, 0.5) for _ in range(8)],
         "ranks": rng.sample(range(8), 8), "leading": rng.randrange(8), "top": rng.randrange(8),
         "incited": [rng.choice((0, 0, 1, 3)) for _ in range(8)],
         "envoys": [rng.choice((0, 0, 1, 2, 5)) for _ in range(2)],
         "flags": [rng.randrange(256) for _ in range(8)]}
    if rng.random() < 0.6:
        near = rng.randrange(5, 80)
        c["acquired"] = [max(0, near + rng.randrange(-14, 15)) for _ in range(8)]
    c["science"], c["tax"] = [], []
    for _ in range(8):
        luxuries = rng.choice((0, 0, 1, 2, 2, 3, 4, 5))
        science = rng.randrange(11 - luxuries)
        c["science"].append(science)
        c["tax"].append(10 - luxuries - science)
    c["liked"] = [[rng.choice((0, rng.randrange(-60, 60), rng.randrange(-900, 900))) for _ in range(7)] for _ in range(8)]
    c["lands"] = [[rng.choice((0, 0, 1, 3)) for _ in range(4)] for _ in range(8)]
    c["policy"] = [[rng.choice((0, 1, 4, 4, 5, 5)) for _ in range(4)] for _ in range(8)]
    c["marks"] = [[rng.choice((0, 0, 1, 0x80)) for _ in range(4)] for _ in range(8)]
    return c


LANDS = (1, 2, 254, 255)


def put_civs(o, c):
    for address, value, fmt in ((0x60765B, c["humans"], "<B"), (0x607658, c["difficulty"], "<B"), (0x607648, c["turn"], "<h"),
                                (0x607640, c["options"], "<H"), (0x607770, c["leading"], "<B"), (0x607781, c["top"], "<B"),
                                (0x60766A, 90, "<h")):
        o.write(address, value, fmt)
    o.write(0x607638, o.read(0x607638, "<H") & 0x8000 | c["game"], "<H")
    o.cpu.mem_write(0x607772, bytes(c["ranks"]))
    masks = [sum((c["techs"][k] >> a & 1) << k for k in range(8)) for a in range(100)]
    o.cpu.mem_write(0x6076D2, bytes(masks))
    for k in range(8):
        base = CIV + STRIDE * k
        o.write(base, c["flags"][k], "<H")
        o.write(base + 0x0A, c["treasury"][k], "<i")
        o.write(base + 0x0E, c["leaders"][k], "<h")
        o.write(base + 0x18, c["acquired"][k], "<B")
        o.write(base + 0x1B, c["science"][k], "<B")
        o.write(base + 0x1C, c["tax"][k], "<B")
        o.write(base + 0x1D, c["governments"][k], "<B")
        o.write(base + 0x24, c["incited"][k], "<h")
        o.cpu.mem_write(base + 96, c["techs"][k].to_bytes(13, "little"))
        o.cpu.mem_write(base + 0x10E, bytes(c["envoys"]))
        o.cpu.mem_write(LIKED + STRIDE * k, struct.pack("<7h", *c["liked"][k]))
        for name, at in (("lands", 0x5F6E70), ("policy", 0x5F7270), ("marks", 0x5F7170)):
            o.cpu.mem_write(at + STRIDE * k, bytes(256) if name != "policy" else b"\x05" * 256)
            for land, value in zip(LANDS, c[name][k]):
                o.write(at + STRIDE * k + land, value, "<B")


def civ_text(c, civ, *every):
    """All of `c`; of the tables with a row for each civ only this one's, but for those in `every`."""
    out = []
    for key, value in c.items():
        if key in ("liked", "lands", "policy", "marks") and key not in every:
            value = value[civ]
        if key == "techs":
            value = ",".join(f"{v:x}" for v in value)
        elif isinstance(value, list) and isinstance(value[0], list):
            value = "+".join(turn.text(v) for v in value)
        elif isinstance(value, list):
            value = turn.text(value)
        out.append(f"{key}={value}")
    return " ".join(out)


def case_world(rng):
    case = turn.a_world(rng, rng.choice((0, 0.1)))
    case["improvements"] = [i & ~0x42 if i & 0x42 in (0x42, 0x40) else i for i in case["improvements"]]
    for k in range(STORED * HEIGHT):                    # fortresses, for the units abroad
        if case["terrain"][k] != turn.OCEAN and case["improvements"][k] & 2 == 0 and rng.random() < 0.1:
            case["improvements"][k] |= 0x40
    case["live"], case["row"] = [0, 0, 0, 0], [0, 0, 0, 0]
    for city in case["cities"]:
        city["built"] = bits(rng, BUILT, 0.25)
        city["owner"] = rng.choice((1, 1, 1, 2, 2, 3))
        city["flags"] = rng.choice((0, 0, 0, 1, 2, 2))
        city["production"] = rng.choice((-39, -39, -39, -1))
    case["civs"] = civs(rng, rng.choice((0, 0, 0, 2, 4)))
    case["wonders"] = [rng.randrange(len(case["cities"])) if rng.random() < 0.2 else -1 for _ in range(28)]
    case["units"] = []
    for _ in range(rng.choice((0, 4, 10, 25))):
        home = rng.randrange(len(case["cities"]))
        city, kind = case["cities"][home], rng.randrange(10)
        if rng.random() < 0.4:
            x, y = city["x"], city["y"]
        else:
            x = 2 * rng.randrange(STORED) + (y := rng.randrange(HEIGHT)) % 2
            if case["improvements"][tile(x, y)] & 2 or any((u[3], u[4]) == (x, y) for u in case["units"]):
                continue
        case["units"].append([kind, city["owner"], home, x, y])
        case["improvements"][tile(x, y)] |= 1
    return case


def put_world(o, case):
    turn.setup(o, dict(case, humans=case["civs"]["humans"], difficulty=case["civs"]["difficulty"], turn=case["civs"]["turn"]))
    put_civs(o, case["civs"])
    for i, city in enumerate(case["cities"]):
        o.write(CITY + 92 * i + 59, city["production"], "<b")
    for k in range(8):
        o.write(CIV + STRIDE * k + 16, 0, "<h")
        o.write(CIV + STRIDE * k + 18, -1, "<h")
    o.cpu.mem_write(0x607736, struct.pack("<28h", *case["wonders"]))
    o.write(0x607666, len(case["units"]), "<h")
    stacks = {}
    for i, (kind, owner, home, x, y) in enumerate(case["units"]):
        base = UNIT + 40 * i
        o.cpu.mem_write(base, bytes(40))
        o.cpu.mem_write(base, struct.pack("<hh", x, y))
        o.cpu.mem_write(base + 8, bytes([kind, owner]))
        o.write(base + 18, home, "<B")
        o.write(base + 17, 0xFF, "<B")
        o.write(base + 26, -1, "<i")
        o.write(base + 30, i + 1, "<I")
        stacks.setdefault((x, y), []).append(i)
    for stack in stacks.values():
        for a, b in zip(stack, stack[1:]):
            o.write(UNIT + 40 * a + 28, b, "<h")
            o.write(UNIT + 40 * b + 26, a, "<h")


def world_text(case, civ):
    cities = "+".join(turn.text(c[k] for k in ("x", "y", "owner", "size", "flags", "built", "production")) for c in case["cities"])
    tiles = "".join(f"{t:x}{i:02x}{turn.SEEN.index(v)}" for t, i, v in zip(case["terrain"], case["improvements"], case["visible"]))
    units = "+".join(turn.text(u) for u in case["units"]) or "-"
    return (f"flat={case['flat']} seed={case['seed']} wonders={turn.text(case['wonders'])} cities={cities} units={units} "
            f"tiles={tiles} {civ_text(case['civs'], civ)}")


def run_city(o, rng):
    crowded = rng.random() < 0.3
    while True:
        case = case_world(rng)
        city = rng.randrange(len(case["cities"]))
        if crowded:                                     # more units than the city can keep
            here = case["cities"][city]
            here.update(size=rng.randrange(3, 13), built=0, flags=1)
            case["civs"]["governments"][here["owner"]] = rng.choice((1, 2, 3, 5))
            case["improvements"][tile(here["x"], here["y"])] |= 1
            case["units"] += [[rng.randrange(2), here["owner"], city, here["x"], here["y"]] for _ in range(rng.randrange(15, 30))]
        put_world(o, case)
        o.run(PHASE, city)
        balance = struct.unpack("<i", struct.pack("<I", o.cpu.reg_read(o.ax)))[0]
        if balance != -999:                             # the city died of hunger
            break
    civ = case["cities"][city]["owner"]
    out = {"liked": turn.text(o.words(civ)), "balance": balance, "size": o.read(CITY + 92 * city + 11, "<b"),
           "disorder": o.read(CITY + 92 * city + 6, "<I") & 1,
           "short": max(0, o.read(0x6537E8, "<i") - o.read(0x65384C, "<i"))}
    return f"civ={civ} city={city} {world_text(case, civ)}", out


def run_whole(o, rng):
    case = case_world(rng)
    for city in case["cities"]:                         # a finished Palace moves the capital (another rule)
        city["production"] = -39
    civ = rng.choice((1, 1, 2, 3))
    if case["civs"]["humans"] >> civ & 1 and case["civs"]["governments"][civ] == 6:
        case["civs"]["governments"][civ] = 5            # not_reached: a person's Democracy falling
    put_world(o, case)
    o.run(PASS, civ)
    base = CIV + STRIDE * civ
    return f"civ={civ} {world_text(case, civ)}", {"liked": turn.text(o.words(civ)), "science": o.read(base + 27, "<B"), "tax": o.read(base + 28, "<B")}


def owners(o, rng):
    """Wonders in one city for each civ."""
    wonders = [rng.randrange(8) if rng.random() < 0.3 else -1 for _ in range(28)]
    o.write(0x607668, 8, "<h")
    for k in range(8):
        o.cpu.mem_write(CITY + 92 * k, bytes(92))
        o.cpu.mem_write(CITY + 92 * k + 10, bytes([k, 1]))
        o.write(CITY + 92 * k + 86, k + 1, "<I")
    o.cpu.mem_write(0x607736, struct.pack("<28h", *wonders))
    return wonders


def run_close(o, rng):
    c = civs(rng)
    if rng.random() < 0.4:
        c["liked"] = [[abs(v) for v in row] for row in c["liked"]]
    civ, moods = rng.randrange(1, 8), rng.randrange(4)
    if rng.random() < 0.12:                             # all the parts of a spaceship known
        c["techs"][civ] |= (1 << 89) - 1
        if rng.random() < 0.6:                          # but for one
            c["techs"][civ] &= ~(1 << rng.choice((32, 41, *SPACESHIP)))
    o.reset()
    put_civs(o, c)
    wonders = owners(o, rng)
    o.write(FRAME + 8, civ, "<i")
    o.write(FRAME - 0x18, moods, "<i")
    enter(o, END, DONE)
    base = CIV + STRIDE * civ
    return (f"civ={civ} moods={moods} wonders={turn.text(wonders)} {civ_text(c, civ)}",
            {"liked": turn.text(o.words(civ)), "science": o.read(base + 27, "<B"), "tax": o.read(base + 28, "<B")})


def enter(o, start, stop):
    from unicorn.x86_const import UC_X86_REG_EBP
    o.cpu.reg_write(UC_X86_REG_EBP, FRAME)
    o.cpu.reg_write(o.sp, FRAME - 0x100)
    o.cpu.emu_start(start, stop, count=2_000_000)
    assert o.cpu.reg_read(o.ip) == stop


def run_government(o, rng):
    c = civs(rng)
    civ = rng.randrange(1, 8)
    c["humans"] &= ~(1 << civ)
    viewer = rng.choice([v for v in range(8) if v != civ])
    if rng.random() < 0.6:
        c["governments"][civ] = 0
    o.reset()
    put_civs(o, c)
    wonders = owners(o, rng)
    treaties = [[rng.choice((0, 0x10, 0x80, 0x90, 0x91, 0x2018)) for _ in range(8)] for _ in range(8)]
    for k in range(8):
        o.cpu.mem_write(0x5F68C8 + STRIDE * k, struct.pack("<8I", *treaties[k]))
    o.write(0x67A6E0, viewer, "<i")
    o.write(0x607657, 0, "<B")
    o.write(0x6031B8, 0, "<h")
    government = rng.choice((-1, -1, *range(7)))
    if government < 0:
        o.cpu.mem_write(FRAME + 4, struct.pack("<Ii", 0x100000, civ))
        o.cpu.reg_write(o.sp, FRAME + 4)
        o.cpu.emu_start(STEP, STEP_DONE, count=2_000_000)
        assert o.cpu.reg_read(o.ip) == STEP_DONE
    else:
        o.run(CHANGE, civ, government)
    base = CIV + STRIDE * civ
    column = [o.read(0x5F68C8 + STRIDE * k + 4 * civ, "<I") for k in range(8)]
    line = (f"civ={civ} viewer={viewer} to={government} wonders={turn.text(wonders)} "
            f"treaties={'+'.join(turn.text(t) for t in treaties)} {civ_text(c, civ)}")
    return line, {"government": o.read(base + 29, "<B"), "tax": o.read(base + 28, "<B"), "flags": o.read(base, "<H"), "column": turn.text(column)}


def run_research(o, rng):
    c = civs(rng)
    civ = rng.randrange(1, 8)
    c["humans"] &= ~(1 << civ)
    c["game"] = 0
    target = rng.choice((-1, -1, -1, rng.randrange(89), PHILOSOPHY))
    if target >= 0:
        c["techs"][civ] &= ~(1 << target)
    if rng.random() < 0.5:                              # nobody has it yet
        c["techs"] = [t & ~(1 << PHILOSOPHY) for t in c["techs"]]
    if rng.random() < 0.7:
        c["flags"][civ] &= ~0x20                        # no free advance waits
    o.reset()
    put_civs(o, c)
    wonders = owners(o, rng)
    cities = [[rng.randrange(1, 8), rng.randrange(1, 25)] for _ in range(8)]
    for k, (owner, size) in enumerate(cities):
        o.cpu.mem_write(CITY + 92 * k + 10, bytes([owner, size]))
    treaties = [rng.choice((0, 0x2000, 0x2000, 1)) for _ in range(8)]
    o.cpu.mem_write(0x5F68C8 + STRIDE * civ, struct.pack("<8I", *treaties))
    reputations = [rng.randrange(10) for _ in range(8)]
    for k in range(8):
        o.write(CIV + STRIDE * k + 0x26, reputations[k], "<B")
        o.write(CIV + STRIDE * k + 0x1A, 0, "<B")
    ships, seed = rng.choice((0, 0, 3, 9, 30)), rng.randrange(1 << 31)
    o.write(0x5F6912 + STRIDE * civ, ships, "<h")
    o.write(turn.RAND, seed, "<I")
    progress, science = rng.choice((0, 0, rng.randrange(900))), rng.choice((0, rng.randrange(1, 60), rng.randrange(1, 4000), rng.randrange(1, 9000)))
    if rng.random() < 0.2:                              # just enough, or one short of it
        o.run(COST, civ)
        progress, science = 0, max(1, o.cpu.reg_read(o.ax) - rng.randrange(2))
    base = CIV + STRIDE * civ
    o.write(base + 16, progress, "<h")
    o.write(base + 18, target, "<h")
    o.write(0x6031B8, 1, "<h")                         # no person watches: no notices
    o.loud, o.granted = True, []
    o.run(SCIENCE, civ, science)
    o.loud = False
    line = (f"civ={civ} target={target} progress={progress} received={science} ships={ships} seed={seed} "
            f"wonders={turn.text(wonders)} cities={'+'.join(turn.text(v) for v in cities)} treaties={turn.text(treaties)} "
            f"reputations={turn.text(reputations)} {civ_text(c, civ, 'lands')}")
    return line, {"target": o.read(base + 18, "<h"), "progress": o.read(base + 16, "<h"), "granted": turn.text(o.granted),
                  "rand": o.read(turn.RAND, "<I"), "flags": o.read(base, "<H"),
                  "acquired": turn.text(o.read(CIV + STRIDE * k + 0x18, "<B") for k in range(8)),
                  "techs": ",".join(f"{int.from_bytes(o.cpu.mem_read(CIV + STRIDE * k + 96, 13), 'little'):x}" for k in range(8))}


RUN = {"city": run_city, "whole": run_whole, "close": run_close, "government": run_government, "research": run_research}
SPACESHIP = ()
ADVANCES = [row.split(";")[1].strip() for row in RULES.read_text().split("@CIVILIZE\n")[1].split("@")[0].strip().splitlines()] \
    if RULES.exists() else []


if ADVANCES:
    SPACESHIP = tuple(ADVANCES.index(row.split(",")[3].strip()) for row in
                      RULES.read_text().split("@IMPROVE\n")[1].splitlines()[36:39] if row.split(",")[3].strip() in ADVANCES)


def work(job):
    kind, first, last = job
    o = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(), parse_rules_text(RULES.read_text()))
    lines = []
    for index in range(first, last):
        line, out = RUN[kind](o, random.Random(f"row 6 {kind} {index}"))
        lines.append((f"{kind} {line} -> " + " ".join(f"{k}={v}" for k, v in out.items()), out))
    return kind, lines, o.seen


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    args = parser.parse_args()
    jobs = [(kind, at, min(at + 125, count)) for kind, count in KINDS for at in range(0, count, 125)]
    with multiprocessing.Pool() as pool:
        parts = pool.map(work, jobs, chunksize=1)
    lines = [line for _, part, _ in parts for line, _ in part]
    seen = set().union(*(s for _, _, s in parts))
    outs = {kind: [out for k, part, _ in parts if k == kind for _, out in part] for kind, _ in KINDS}
    shares = {
        "city: a city in disorder": sum(o["disorder"] for o in outs["city"]),
        "city: support beyond its shields": sum(o["short"] > 0 for o in outs["city"]),
        "whole: science rates seen": sorted({o["science"] for o in outs["whole"]}),
        "close: science rates seen": sorted({o["science"] for o in outs["close"]}),
        "close: the Republic's and the Democracy's words 0": sum(o["liked"].endswith(",0,0") for o in outs["close"]),
        "government: governments left": sorted({o["government"] for o in outs["government"]}),
        "research: discoveries": sum(o["granted"] != "-" for o in outs["research"]),
        "research: two at once": sum("," in o["granted"] for o in outs["research"]),
        "research: different targets": len({o["target"] for o in outs["research"]}),
    }
    body = ("# kind inputs -> outputs (tools/civ_pass_check.py). Lists with commas, rows with +; tiles as in\n"
            "# pollution-turn-vectors.txt; units kind,owner,home,x,y; lands, policy and marks for landmasses 1, 2, 254, 255\n# of the civ at work (`research`: lands of all); techs are hexadecimal.\n"
            + "\n".join(lines) + "\n")
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched",
        "binary_sha256": hashlib.sha256((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()).hexdigest(),
        "rules_sha256": hashlib.sha256(RULES.read_bytes()).hexdigest(),
        "command": "python3 tools/civ_pass_check.py --report docs/evidence/civ-pass.json --vectors docs/evidence/civ-pass-vectors.txt",
        "routines": {"0x4cb01d": "city phase", "0x4709d1": "a civ's city pass", "0x470c9f..0x471900": "its end",
                     "0x5292d6..0x5294bb": "anarchy, second announcement", "0x52588e, 0x52522f": "change of government",
                     "0x4a1ebf": "science received", "0x49f98b, 0x49c95d": "the choice of an advance"},
        "replacement_callees": {"UI, sound, network": sorted(f"{a:#x}" for a in {**turn.SILENT, **QUIET} if a != CHOOSE),
                                "0x4a1436": "the next project, in `city` and `whole` only",
                                "0x49dedf": "what an advance grants, in `city` and `whole` only",
                                "0x4357ec": "what the civ's cities build after a discovery, in `research`",
                                "0x47e2b2": "0x47e26b left after its call of the totals, answer 99"},
        "cases": dict(KINDS, total=len(lines)), "shares": shares,
        "instruction_starts_reached": {name: sum(first <= a < last for a in seen) for name, first, last in SECTIONS},
        "not_reached": ["a person's Democracy falling in the pass: 0x52522f counts all its cities once more (`whole` avoids it)",
                        "a Palace finished in the pass (`whole` avoids it): it takes the old one away, which the engine does not",
                        "a launched spaceship (0x5f739e bit 2)", "the option bit 1 of 0x607640 with which 0x4c97a5 writes -999",
                        "the revealed map 0x607657 and the quiet game 0x6031b8 in `government`", "network games", "several maps",
                        "trade routes, an airbase or a transporter in a city's radius"],
        "vectors_sha256": hashlib.sha256(body.encode()).hexdigest(), "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(body)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "shares", "instruction_starts_reached", "vectors_sha256")}, indent=1))


if __name__ == "__main__":
    main()
