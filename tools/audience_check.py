#!/usr/bin/env python3
"""An audience that a person asks a computer civ for (docs/tracks/audience-plan.md), from the unpatched civ2.bak under Unicorn:
0x450421(person, civ, -1, -1, 1, map), the talk of tools/whole_talks_check.py begun by the person, with

* the menu 0x450115, whose lines are read off as the original adds them;
* the civ's answers 0x44b755: alliance, peace, an ally's present, tribute, withdrawal, the end of the alliance;
* presents 0x44f361: an advance, gold, a unit;
* proposals 0x44dfb9: an exchange of knowledge, and a war for gold or for two advances.

What is chosen comes from the context. A choice is written KEY#SHOWN,SHOWN..=CHOSEN by the original's own numbers: lines of the
box, sums of gold, cities, units; -1 is never mind where 0 is a city or a unit. The exchange of maps (line 3 of the proposals) is not chosen. The list
of units 0x56d180 is a window; here it is the first nine of the stack the original hands it. Run unchanged besides what that
probe names: the search for the nearest city 0x42fffc and the moves 0x569afe, 0x569547, 0x569856. After each context the program's
whole image is compared: a byte changed outside the fields named here is an error.

  CIVTOT_HOME=... python3 tools/audience_check.py [--check]
"""
import argparse
import hashlib
import json
import multiprocessing
import os
import random
import struct
import sys
from collections import Counter
from pathlib import Path

import civ_talks_check as talks
import person_talks_check as person_talks
import pollution_turn_check as turn
import whole_talks_check as whole
from civ_pass_check import CIV, RULES, STRIDE
from palace_waste_check import CITY, UNIT, tile
from totctl import parse_rules_text

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
REPORT, VECTORS = EVIDENCE / "audience.json", EVIDENCE / "audience-vectors.txt"
ANSWERS, ANSWERS_END, GIFTS, GIFTS_END, SALE = 0x44B755, 0x44DFB9, 0x44F361, 0x450115, 0x449411
MENU_RUN, GOLD_RUN, CITY_RUN, CIV_RUN, UNITS = 0x4503CE, 0x44F707, 0x44F981, 0x44E19C, 0x56D180
PROPOSALS = 0x44DFB9
EVENTS_ON, NEGOTIATION = 0x5D0A0C, 0x4D3450            # tools/negotiation_check.py proves the answer itself
TYPES = 0xE0                                            # of a civ's record: how many units of each type it has
LISTS = {"FAVORMENU": 3, "GIFTMENU": 4, "TECHGIFT": 2, "TECHGIFT2": 3}
CONTEXTS = 4000
ROWS = [[field.strip() for field in row.split(",")] for row in RULES.read_text().splitlines() if row.startswith("Unit ")]
# The rules' types never go out of use; these do, with these advances.
UNTIL = {10: "Alp", 24: "Pot", 38: "Rad", 45: "Iro"}

whole.BOXES += ((ANSWERS, ANSWERS_END), (PROPOSALS, GIFTS), (GIFTS, 0x450064), (SALE, whole.ADVANCES))
whole.YES.update({f"{key}{i}": 1 for key in ("PERHAPSSECRET", "PERHAPSTHROWIN") for i in (0, 1)} | {"SELLTECH2": 1, "SELLTECH": 1, "ETERNALALLIES": 1, "MERCENARY": 1, "CYBERCOP": 1})
whole.PRICED += ("PERHAPSTHROWIN", "GIVEMOREALLY", "SELLTECH", "ETERNALALLIES", "MERCENARY")
whole.NAMED.update({"PERHAPSSECRET": ("a", whole.WANTED), "GIVEMORECIV": ("a", whole.OFFERED), "EXCHANGEGIFT2": ("a", whole.OFFERED),
                    "EXCHANGEGIFT": ("a", whole.OFFERED), "SELLTECH": ("a", whole.OFFERED)})


class Original(whole.Original):
    def __init__(self, binary, rules, watched):
        from unicorn import UC_HOOK_CODE
        super().__init__(binary, rules, False)
        self.shown, self.rounds = [], 0

        def hook(address, action):
            self.cpu.hook_add(UC_HOOK_CODE, lambda *_: action(), begin=address, end=address)
        for address in (0x486659, 0x4866DC, 0x486300, 0x409520, 0x40CDF0, 0x42F7E0):
            hook(address, lambda: self.back(0))
        hook(0x4EE094, lambda: self.back(0, 4))
        hook(UNITS, self._units)
        hook(NEGOTIATION, lambda: self.back(not self.barred, 8))
        for first, last in ((ANSWERS, ANSWERS_END), (PROPOSALS, GIFTS), (GIFTS, GIFTS_END)):
            for address in self.sites(binary, {whole.GRANT}, first, last):
                hook(address + 5, self._aloud)
        if watched:
            for first, last in ((ANSWERS, ANSWERS_END), (PROPOSALS, GIFTS), (GIFTS, GIFTS_END), (person_talks.WINDOW, person_talks.WINDOW_END)):
                self.cpu.hook_add(UC_HOOK_CODE, lambda _c, a, _s, _u: self.reached.add(a), begin=first, end=last - 1)
        self.cpu.ctl_flush_tb()

    def _named(self, key):
        if key == "GIVEMORE":
            return f":{self.number}"
        if key in ("NOCONTACT", "ATWAR", "ETERNALALLIES", "MERCENARY", "CYBERCOP", "MERCDECLARE", "MERCBETRAY", "MERCBETRAYALLY"):
            two = f".a{self.read(whole.WANTED, '<i')}.o{self.read(whole.OTHER, '<i')}" if key == "CYBERCOP" else ""
            return f".c{self.read(self.cpu.reg_read(self.bp) - 0x6BC, '<i')}{two}"
        return super()._named(key)

    def _menu(self):
        self.shown = []                                 # it runs, and its lines come to _option

    def _option(self, pop):
        self.shown.append(self.arg(1))
        self.back(0, pop)

    def _chosen(self, key, shown, never):
        value = self.answer.choice(list(shown))
        if key == "DIPLOMACYMENU":
            self.rounds += 1
            if self.rounds > 6:
                value = 0
        elif value == never:                            # seldom
            value = self.answer.choice(shown)
        self.said.append(f"{key}#{','.join(map(str, shown))}={value}")
        return value

    def _asked(self, key):
        if key not in LISTS:
            return None
        value = self._chosen(key, list(range(LISTS[key])), 0)
        return value, self.said.pop()

    def _door(self):
        back = struct.unpack("<I", self.cpu.mem_read(self.cpu.reg_read(self.sp), 4))[0]
        shown = self.shown
        if back == MENU_RUN:
            self.back(self._chosen("DIPLOMACYMENU", shown, 0), 4)
        elif back == GOLD_RUN:
            self.back(self._chosen("MONEYGIFT", [0, *shown], 0), 4)
        elif back == CIV_RUN:
            self.back(self._chosen("MUSTATTACK", [0, *shown], 0), 4)
        elif back == CITY_RUN:
            self.back(self._chosen("MILITARYSOURCE", [-1, *shown], -1), 4)
        else:
            super()._door()
        self.shown = []

    def _units(self):
        at, units = self.arg(0), [-1]
        while (before := self.read(UNIT + 40 * at + 26, "<h")) >= 0:
            at = before
        while at >= 0 and len(units) < 10:
            units.append(at)
            at = self.read(UNIT + 40 * at + 28, "<h")
        self.back(self._chosen("MILITARYUNIT", units, -1))


def context(rng):
    c, person, civ = whole.context(rng, "window")
    c["patience"][civ] = rng.choice((0, 0, 0, 0, 1, 1, 2, 3, 4, 5, -1))
    c["stamps"][person][civ] = rng.choice((-1, max(0, c["turn"] - rng.choice((1, 5, 7, 8, 12, 15, 16, 40)))))
    for a, b in ((person, civ), (civ, person)):         # marks that end an audience before it begins are rare
        if rng.random() < 0.9:
            c["treaties"][a][b] &= ~0xA00000
        if rng.random() < 0.8:
            c["treaties"][a][b] &= ~0x60
    third = rng.choice([k for k in range(1, 8) if k not in (person, civ)])
    shape = rng.random()
    if shape < 0.25:                                    # one who is heard with goodwill
        c["attitudes"][civ][person], c["reputations"][person] = rng.choice((5, 20, 25, 26, 45, 50, 51, 74)), rng.choice((0, 0, 1, 2, 3, 5))
        c["pair"][civ][person] = rng.choice((0, 0, 1, 2))
        c["turn"] = rng.choice((50, 99, 100, 150, 201, 260))
        c["stamps"][person][civ] = max(0, c["turn"] - rng.choice((5, 10, 20, 40)))
        for a, b in ((person, civ), (civ, person)):
            c["treaties"][a][b] &= ~0x10
    elif shape < 0.4:                                   # an enemy of both, or a friend of one
        c["alive"] |= 1 << third
        for a, b, word in ((civ, third, 0x2201), (third, civ, 0x2201), (person, third, rng.choice((1, 5, 0xD))), (third, person, 5)):
            c["treaties"][a][b] = word
        c["attitudes"][person][third] = rng.choice((10, 60))
        c["power"][third] = rng.choice((5, 200, 1000))
        c["attitudes"][civ][person] = rng.choice((5, 20, 40, 60))
    elif shape < 0.55:                                  # an ally who knows more, or is sour
        for a, b in ((person, civ), (civ, person)):
            c["treaties"][a][b] = 0xD
        c["attitudes"][civ][person] = rng.choice((10, 40, 50, 51, 60, 76))
        c["techs"][civ] |= talks.bits(rng, range(89), 0.2)
        c["techs"][person] &= c["techs"][civ]
        c["acquired"][person], c["acquired"][civ] = rng.choice(((10, 30), (10, 17), (30, 33), (40, 20)))
        c["treasury"][person] = rng.choice((50, 150, 1501, 3001, 20000))
    elif shape < 0.75:                                  # neither peace nor alliance, and it does not speak of peace itself
        for a, b in ((person, civ), (civ, person)):
            c["treaties"][a][b] = c["treaties"][a][b] & ~0xE | rng.choice((1, 1, 0x2001))
        c["attitudes"][civ][person], c["reputations"][person] = rng.choice((20, 26, 50, 51, 62, 63, 74, 76)), rng.choice((0, 1, 2, 3, 5, 7))
        c["pair"][civ][person] = rng.choice((0, 0, 1, 2))
        c["power"][civ] = rng.choice((c["power"][person], 2 * c["power"][person], 3 * c["power"][person] // 2 + 1))
        c["governments"][person] = rng.choice((1, 2, 3, 4, 5))
    if rng.random() < 0.06:                             # no patience left, or a war just declared
        c["treaties"][person][civ] |= 0x800000
        c["patience"][civ] = rng.choice((1, 2, 3, 4, 6))
        c["treaties"][civ][person] |= rng.choice((0, 0x200000, 0x800, 0x10000))
    if rng.random() < 0.3:                              # strong and trusted enough to be given a unit
        c["acquired"][person] = max(c["acquired"])
        c["ranks"][person], c["ranks"][civ] = sorted((c["ranks"][person], c["ranks"][civ]), reverse=True)
        c["power"][person] = max(c["power"][person], c["power"][civ])
        c["attitudes"][civ][person] = min(c["attitudes"][civ][person], rng.choice((40, 61, 62)))
    if not c["cities"] and rng.random() < 0.7:
        c["cities"] = [[6, 4, person, person, 1], [2, 8, civ, civ, 0], *([[14, 6, person, civ, 1]] if rng.random() < 0.5 else [])]
        c["works"] = []
    # Units of all kinds: in the person's cities, and the civ's about them.
    for x, y, owner, _, _ in list(c["cities"]):
        if owner == person:
            for _ in range(rng.choice((0, 0, 1, 2, 10))):
                c["soldiers"].append([x, y, person])
            for _ in range(rng.choice((0, 0, 1, 2))):
                dx, dy = rng.choice(((1, 1), (2, 0), (0, 2), (-1, 1), (3, 1), (4, 0), (2, 2), (1, 3)))
                place = [(x + dx) % (2 * person_talks.STORED), min(y + dy, person_talks.HEIGHT - 2)]
                if (sum(place)) % 2 == 0 and all(city[:2] != place for city in c["cities"]):
                    c["soldiers"].append([*place, civ])
    c["kinds"] = [rng.choice((rng.randrange(48), rng.randrange(48), *UNTIL)) if rng.random() < 0.9 else 2 for _ in range(200)]
    c["sea"] = [u[:2] for u in c["soldiers"] if rng.random() < 0.1 and all(city[:2] != u[:2] for city in c["cities"])]
    # What only the price and the refusal of a war ask for: bribes, and a person it has just reason enough to doubt.
    hire = random.Random(f"hire {c['seed']}")
    for third in range(1, 8):
        for a, b in ((third, person), (person, third)):
            if third not in (person, civ) and hire.random() < 0.3:
                c["treaties"][a][b] |= 0x20000
    if hire.random() < 0.2:
        c["treaties"][civ][person] |= 0x10
        c["reputations"][person], c["pair"][civ][person] = hire.choice((2, 3, 4, 5, 6, 7)), 0
    # A scenario may settle whom its third and its sixth civ hate (0x8000), and may let a civ address nobody.
    stage = random.Random(f"stage {c['seed']}")
    if stage.random() < 0.3:
        c["options"] |= 0x80
        c["scenario"] = stage.choice((0x8000, 0x8000, 0x8001, 0x8020))
    c["barred"] = int(stage.random() < 0.02)
    return c, person, civ


def put_units(o, c):
    """The kinds, and the stacks linked as the game links them, the last to come first."""
    heads = {}
    for kind in range(80):
        o.write(0x5F4700 + 40 * kind + 8, talks.base.ADVANCES.index(UNTIL[kind]) if kind in UNTIL else -1, "<b")
    for kind, row in enumerate(ROWS):
        o.write(0x5F4700 + 40 * kind + 16, int(row[9]), "<B")     # the cost, which no other probe asks for
    count = o.read(0x607666, "<h")
    for i in range(count):
        at = UNIT + 40 * i
        o.write(at + 8, c["kinds"][i], "<B")
        o.write(at + 17, 3, "<B")
        o.write(at + 18, i % 3, "<B")     # at home in one of the first cities
        place = tuple(struct.unpack("<hh", o.cpu.mem_read(at, 4)))
        if place in heads:
            o.write(at + 28, heads[place], "<h")
            o.write(UNIT + 40 * heads[place] + 26, i, "<h")
        heads[place] = i
    for x, y in c["sea"]:
        o.write(person_talks.TILES + 6 * tile(x, y), 10, "<B")
    return count


def units_of(o, count):
    out = []
    for i in range(count):
        at = UNIT + 40 * i
        out.append((*struct.unpack("<hh", o.cpu.mem_read(at, 4)), o.read(at + 9, "<B"), o.read(at + 17, "<B"), o.read(at + 18, "<B")))
    return out


def counts_of(o):
    return [list(o.cpu.mem_read(CIV + STRIDE * k + TYPES, 80)) for k in range(8)]


def run(o, index, near=None):
    """One audience; `near` (tools/troops_check.py) puts troops about the cities and may run the civ's turn to speak instead."""
    kind = near.KIND if near else "audience"
    rng = random.Random(f"{kind} {index}")
    c, person, civ = context(rng)
    if near:
        near.context(rng, c, person, civ)
    o.answer, o.draws, o.said, o.words, o.number = random.Random(f"{kind} answers {index}"), [], [], "", None
    fleet = person_talks.ships(rng, c, person, civ) if rng.random() < 0.15 else []
    head = {k: c.pop(k) for k in ("groups", "works", "forbidden", "barred")}
    o.barred = head["barred"]
    wonders = talks.put(o, rng, c)
    for k in range(8):
        r = CIV + STRIDE * k
        o.cpu.mem_write(r + 0x50, struct.pack("<8b", *c["pair"][k]))
        o.cpu.mem_write(r + 0x1F, bytes(head["groups"][k]))
        o.write(r + 0x1E, c["dice"][k], "<B")
    person_talks.put_scene(o, c)
    for k in range(8):                                  # the counts of envoys the other probes give
        o.cpu.mem_write(CIV + STRIDE * k + TYPES + 46, bytes(2))
    soldiers = put_units(o, c)
    if near:
        near.put(o, c, soldiers)
    for k, (flags, arrival, *parts) in enumerate(fleet):
        at = CIV + STRIDE * k + person_talks.SHIP
        o.write(at, flags, "<B")
        for i, value in enumerate((arrival, 0, 0, *parts)):
            o.write(at + 2 + 2 * i, value, "<h")
    for i, cost in enumerate((8, 16, 32) if fleet else ()):
        o.write(0x5F67A4 + 8 * i, cost, "<B")
    for leader, group in head["forbidden"]:
        o.write(0x606F78 + 60 * leader + group, 2, "<B")
    for i, wonder in head["works"]:
        o.write(CITY + 92 * (person_talks.HOLDERS + i) + 0x3B, -(wonder + 40), "<b")
    o.write(0x60763B, 0, "<B")
    o.write(EVENTS_ON, o.barred, "<I")                    # asked for a scenario's events alone
    o.write(0x6031B8, 0, "<h")
    image, before = bytes(o.cpu.mem_read(0x5CC000, 0xC0000)), person_talks.state(o)
    stood, counted = units_of(o, soldiers), counts_of(o)
    o.loud, o.granted, o.inside, o.quiet, o.rows, o.moved, o.asking, o.shown, o.rounds = True, [], True, None, [], set(), (civ, 0), [], 0
    if near and near.turn(index):
        o.run(person_talks.DRIFT, civ, person)
    else:
        o.run(person_talks.WINDOW, person, civ, -1, -1, 1, 0)
    o.loud = o.inside = False
    assert o.quiet is None
    out = {k: v for k, v in talks.changes(before, person_talks.state(o)).items() if v != "-"}
    if units := [f"{i}.0:{','.join(map(str, now))}" for i, (now, was) in enumerate(zip(units_of(o, soldiers), stood)) if now != was]:
        out["units"] = "+".join(units)
    if counts := [f"{k}.{t}:{n}" for k, row in enumerate(counts_of(o)) for t, n in enumerate(row) if n != counted[k][t]]:
        out["counts"] = "+".join(counts)
    if near:
        near.after(o, out, soldiers)
    now = bytes(o.cpu.mem_read(0x5CC000, 0xC0000))
    allowed = {at + i for at, size in person_talks.SCRATCH + ((0x6076D2, 100), (0x60766E, 100), (0x65A360, 32), (0x5E4690, 16),
               (0x62D3F0, 0x100), (0x5E6F70, 4), (0x65BE38, 8), (0x5DE64C, 4)) for i in range(size)}
    allowed |= set(range(UNIT, UNIT + 40 * soldiers)) | (near.ALLOWED if near else set())
    for k in range(8):
        r = CIV + STRIDE * k
        for at, size in talks.OWN + [(0x0A, 4), (0x1D, 1), (0x26, 1), (0x50, 16), (TYPES, 80)]:
            allowed |= set(range(r + at, r + at + size))
        allowed |= set(range(person_talks.LIKED + STRIDE * k, person_talks.LIKED + STRIDE * k + 14))
    other = [0x5CC000 + i for i in range(len(now)) if now[i] != image[i] and 0x5CC000 + i not in allowed]
    assert not other, f"unnamed bytes changed: {[hex(a) for a in other[:12]]}"
    kinds, sea = c.pop("kinds")[:soldiers], c.pop("sea")
    head |= {k: c.pop(k) for k in ("cities", "soldiers", "pair", "dice")}
    barred = head.pop("barred")
    line = talks.text(kind, dict(c, gold=c["treasury"], likes=c["liked"], bloodlust=c["game"], sciences=c["science"]), wonders)
    row = lambda rows: "+".join(",".join(map(str, r)) for r in rows) or "-"
    line = (f"person={person} civ={civ} {line} pair={row(head['pair'])} dice={turn.text(head['dice'])} "
            f"cities={row(head['cities'])} soldiers={row(head['soldiers'])} groups={row(head['groups'])} works={row(head['works'])} "
            f"forbidden={row(head['forbidden'])} kinds={','.join(map(str, kinds)) or '-'} sea={row(sea)}" + (f" ships={row(fleet)}" if fleet else ""))
    out["draws"] = ",".join(map(str, o.draws)) or "-"
    out["said"] = "+".join(o.said) or "-"
    line += " barred=1" if barred else ""
    if near:
        line += near.text(index)
    return f"{kind} {line} -> " + " ".join(f"{k}={v}" for k, v in out.items()), out


def work(job):
    first, last = job
    o = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(), parse_rules_text(RULES.read_text()), first % 1000 == 0)
    lines = []
    for index in range(first, last):
        try:
            lines.append(run(o, index))
        except Exception as error:
            raise RuntimeError(f"{index} at {o.cpu.reg_read(o.ip):#x}: {error}; {o.said}") from error
    return lines, o.reached


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="fail unless the committed files regenerate")
    parser.add_argument("--count", type=int, default=CONTEXTS)
    args = parser.parse_args()
    with multiprocessing.Pool() as pool:
        parts = pool.map(work, [(at, min(at + 250, args.count)) for at in range(0, args.count, 250)], chunksize=1)
    lines = [line for part, _ in parts for line, _ in part]
    boxes, reached = Counter(), set().union(*(r for _, r in parts))
    for _, out in (one for part, _ in parts for one in part):
        for said in out["said"].split("+"):
            key, _, chosen = said.partition("#")
            key, *rest = key.split(":")
            boxes[key.split(".")[0] + (f": {rest[-1]}" if rest and rest[-1] in ("yes", "no") else "") +
                  (f" {chosen.split('=')[1]}" if key in ("DIPLOMACYMENU", *LISTS) else "")] += 1
    body = ("# kind inputs -> changes, the random numbers drawn and the boxes in order (tools/audience_check.py). The format is that of\n"
            "# whole-talks-vectors.txt; kinds are the units' types, those of the cities' garrisons behind the soldiers'; sea the ocean tiles; units\n"
            "# x,y,owner,orders,home (before: its number modulo 3); counts how many units of a type a civ has; a choice is KEY#SHOWN,..=CHOSEN.\n" + "\n".join(lines) + "\n")
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    report = {"source": "native probe", "binary_sha256": hashlib.sha256(binary).hexdigest(), "declaration": " ".join(__doc__.split()),
              "contexts": len(lines), "boxes": dict(sorted(boxes.items())),
              "instruction_starts_reached_by_a_sample": {name: sum(a <= x < b for x in reached) for name, a, b in
                                                         (("answers", ANSWERS, ANSWERS_END), ("proposals", PROPOSALS, GIFTS), ("gifts", GIFTS, GIFTS_END))},
              "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    for path, content in ((REPORT, json.dumps(report, indent=1) + "\n"), (VECTORS, body)):
        if not args.check:
            path.write_text(content)
        elif path.read_text() != content:
            sys.exit(f"{path.name}: does not regenerate")
    print(json.dumps({k: report[k] for k in ("contexts", "boxes", "instruction_starts_reached_by_a_sample")}))


if __name__ == "__main__":
    main()
