#!/usr/bin/env python3
"""The whole talk of a computer civ with a person, allies' talks with it (row 9 of docs/codex-goal.md), from the
unpatched civ2.bak under Unicorn. tools/person_talks_check.py has the parts for two civs without an alliance.

* `window`  0x450421(person, civ, x, y, 0, map): the talk when units of the two meet, now with the advances 0x449748
            (the exchange and the person's choice 0x53b26b), the demand to break with a third civ, the ally's
            demands for gold and for an advance, the end of the alliance, the offer of one 0x44a7d8, an advance or all
            a last city has for a cease-fire, and what an ally says of its war;
* `demand`  0x52b2a4(civ, person): once in 32 turns a civ asks for help against one it has fought, for gold and an
            advance, or invites to a crusade;
* `plea`    0x44b355(ally, enemy): the person's ally went to war and calls for help.

Every box is recorded with its key in Game.txt, the third civ (.c), the advance (.a) and the gold it names, and answered from the
context. Two boxes of the original have more than two answers. They are written as the engine asks them, one after the other:
EXCHANGE (no, yes, the other advance instead) as EXCHANGE and EXCHANGEOTHER, and the list of advances the person may
take as one LEARN each, up to the one taken; the last one left is not asked for.

Run unchanged: all rules on the way, the grant of an advance 0x49dedf, its value 0x49c95d, the end of an alliance 0x454cc7 with
the units sent home 0x454917 and the broken treaty 0x44af04. Left out: troops near the civ's cities (0x524d40: none) and the
person's own menu (0x450115: goodbye). After each context the program's whole image is compared: a byte changed outside the
fields named here is an error. The rules are docs/evidence/civ-pass-rules.txt.

  CIVTOT_HOME=... python3 tools/whole_talks_check.py --report docs/evidence/whole-talks.json \\
      --vectors docs/evidence/whole-talks-vectors.txt
"""
import argparse
import hashlib
import json
import multiprocessing
import os
import random
import struct
from collections import Counter
from pathlib import Path

import civ_talks_check as talks
import person_talks_check as person_talks
import pollution_turn_check as turn
from civ_pass_check import CIV, RULES, STRIDE, LANDS
from palace_waste_check import CITY, UNIT
from totctl import parse_rules_text

WINDOW, WINDOW_END = person_talks.WINDOW, person_talks.WINDOW_END
DEMAND, DEMAND_END, PLEA, PLEA_END = 0x52B2A4, 0x52BB8C, 0x44B355, 0x44B6ED
ADVANCES, ADVANCES_END, CHOICE, CHOICE_END = 0x449748, 0x44A7D8, 0x53B26B, 0x53B6BA
KINDS = (("window", 5000), ("demand", 1500), ("plea", 750))
GRANT = 0x49DEDF
YES = {**person_talks.ASKS, **{f"CANCELTREATY{i}": 1 for i in range(3)}, **{f"TAKECIV{i}": 1 for i in (0, 1, 2, 8, 9)}, "TRIBUTE9": 1,
       "OVERABARREL": 1, "PROPOSEALLIANCE": 0, "PERHAPSSOLIDARITY": 1, "GIVECIV": 1, "GROVEL": 1, "DEMANDHELP": 1, "HELPBONUS": 1,
       "HELPME": 1, "HELPME2": 1, "HELPMEINSTEAD": 1, "HELPMEINSTEAD2": 1, "CRUSADE": 1, "JIHAD": 1}
PRICED = person_talks.PRICED + ("GROVEL", "HELPBONUS", "HELPME")
WANTED, OTHER, OFFERED, THIRD, FOE, PREY = 0x5F4680, 0x5F4668, 0x5F46A0, 0x5F4660, 0x5F4658, 0x5F465C
# What each box names, by the global that holds it.
PREREQUISITES = [row.split(",")[3].strip() for row in RULES.read_text().split("@IMPROVE\n")[1].split("\n@")[0].splitlines()[40:68]]
NAMED = {"CANCELTREATY": ("c", THIRD), "PERHAPSSOLIDARITY": ("c", THIRD), "ALLYPLEA": ("c", FOE), "ALLYBRAG": ("c", PREY),
         "TAKECIV": ("a", WANTED), "OVERABARREL": ("a", WANTED), "GIVECIV": ("a", OFFERED)}
BOXES = ((0x44A7D8, 0x44A949), (ADVANCES, ADVANCES_END), (PLEA, PLEA_END), (DEMAND, DEMAND_END), (0x454CC7, 0x454F40))


class Original(person_talks.Original):
    def __init__(self, binary, rules, watched):
        from unicorn import UC_HOOK_CODE
        kept = {address: talks.BORDER.pop(address) for address in (DEMAND, PLEA)}
        skipped, person_talks.SKIP = person_talks.SKIP, {}
        super().__init__(binary, rules, False)
        person_talks.SKIP = skipped
        talks.BORDER.update(kept)
        self.rows, self.moved, self.asking = [], set(), (0, 0)

        def hook(address, action):
            self.cpu.hook_add(UC_HOOK_CODE, lambda *_: action(), begin=address, end=address)
        hook(0x532E2A, lambda: self.back(0))
        hook(0x467E21, lambda: self.back(0))
        hook(0x454390, lambda: (setattr(self, "number", self.arg(1)), self.back(0)))
        hook(0x56C174, lambda: self.inside and self.back(0))
        hook(0x569F41, lambda: self.inside and self._place())
        hook(0x53B4AD, lambda: self.rows.append(struct.unpack("<I", self.cpu.mem_read(self.cpu.reg_read(self.sp) + 4, 4))[0]))
        hook(0x53B541, lambda: self.write(self.cpu.reg_read(self.bp) - 0x594, 0, "<I"))     # the button "goal"
        for first, last in ((WINDOW, WINDOW_END), (0x449411, ADVANCES_END), (DEMAND, DEMAND_END), (CHOICE, CHOICE_END)):
            for address in self.sites(binary, {GRANT}, first, last):
                hook(address + 5, self._aloud)
        if watched:
            for first, last in ((WINDOW, WINDOW_END), (ADVANCES, ADVANCES_END), (DEMAND, DEMAND_END), (PLEA, PLEA_END)):
                self.cpu.hook_add(UC_HOOK_CODE, lambda _c, a, _s, _u: self.reached.add(a), begin=first, end=last - 1)
        self.cpu.ctl_flush_tb()

    @staticmethod
    def sites(binary, targets, first, last):
        import capstone
        md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        code = person_talks.image_bytes(binary, first, last)
        return [i.address for i in md.disasm(code, first) if i.mnemonic == "call" and i.op_str in {hex(t) for t in targets}]

    def calls(self, binary, targets):
        more = [a for first, last in BOXES for a in self.sites(binary, targets, first, last)]
        return person_talks.Original.__mro__[0].__dict__["calls"].__func__(binary, targets) + more

    def write(self, address, value, fmt):
        if address == THIRD and value == -1 and getattr(self, "inside", False) and self.cpu.reg_read(self.ip) == 0x450B2C:
            return                                      # the narrower probe leaves the third civ out here
        super().write(address, value, fmt)

    def _aloud(self, *_):
        if self.quiet is not None:
            super()._aloud()

    def _no_advances(self):
        pass

    def _place(self):
        unit, x, y = self.arg(0), self.arg(1), self.arg(2)
        self.write(UNIT + 40 * unit, x, "<h")
        self.write(UNIT + 40 * unit + 2, y, "<h")
        self.moved.add(unit)
        self.back(0)

    def _asked(self, key):
        """The answer to a box with more than two, and how it is written; None for the others."""
        return None

    def _named(self, key):
        """The third civ and the advance the box names."""
        frame = lambda at: self.read(self.cpu.reg_read(self.bp) - at, "<i")
        if key.startswith(("HELPME", "CRUSADE", "JIHAD")):
            return f".c{frame(0x60)}" + (f".a{frame(0x5C)}" if key.endswith("2") else "")
        if key in ("DEMANDHELP", "HELPBONUS"):
            return f".c{self.asking[1]}"
        for start, (kind, address) in NAMED.items():
            if key.startswith(start):
                return f".{kind}{self.read(address, '<i')}"
        return ""

    def _box(self):
        esp = self.cpu.reg_read(self.sp)
        key = self.string(struct.unpack("<I", self.cpu.mem_read(esp, 4))[0])
        said, value = key + self._named(key), 0
        if (more := self._asked(key)) is not None:
            value, said = more
        if key.startswith(PRICED):
            said += f":{self.number}"
        if key in YES:
            yes = self.answer.random() < 0.6
            value = YES[key] if yes else 1 - YES[key]
            said += ":yes" if yes else ":no"
        self.said.append(said)
        self.cpu.reg_write(self.ax, value)
        self.cpu.reg_write(self.ip, self.cpu.reg_read(self.ip) + 5)

    def _door(self):
        back = struct.unpack("<I", self.cpu.mem_read(self.cpu.reg_read(self.sp), 4))[0]
        if back == 0x44A562:
            wanted, other = self.read(WANTED, "<i"), self.read(OTHER, "<i")
            more = 0 <= other != wanted
            value = self.answer.choice((0, 1, 1, 2, 2) if more else (0, 1, 1))
            key = f"{self.words}.a{wanted}.o{self.read(OFFERED, '<i')}"
            self.said.append(key + (":yes" if value == 1 else ":no"))
            if more and value != 1:
                self.said.append(f"EXCHANGEOTHER.a{other}.o{self.read(OFFERED, '<i')}" + (":yes" if value == 2 else ":no"))
            self.back(value, 4)
        elif back == 0x53B53B:
            rows, self.rows = self.rows, []
            taken = self.answer.randrange(len(rows))
            for i in range(min(taken + 1, len(rows) - 1)):
                self.said.append(f"LEARN.a{rows[i]}" + (":yes" if i == taken else ":no"))
            self.back(rows[taken], 4)
        else:
            super()._door()


def context(rng, kind):
    c, person, civ = person_talks.context(rng, "window")
    others = [k for k in range(1, 8) if k not in (person, civ)]
    c["groups"], c["works"], c["forbidden"] = [[rng.choice((0, 0, 1, 2)) for _ in range(4)] for _ in range(8)], [], []
    if rng.random() < 0.7:                              # advances they could teach each other
        common = talks.bits(rng, range(89), rng.choice((0.4, 0.7, 0.9)))
        for k in range(8):
            c["techs"][k] = common
        for k in (person, civ):
            c["techs"][k] ^= talks.bits(rng, range(89), rng.choice((0, 0.01, 0.03, 0.05)))
        if rng.random() < 0.3:                          # one of the two has nothing to offer
            a, b = rng.sample((person, civ), 2)
            c["techs"][a] &= c["techs"][b]
            c["acquired"][b] = min(99, c["acquired"][a] + rng.randrange(20))
        for wonder, _ in c.get("built", ()):
            if talks.EXPIRY[wonder] is not None:
                c["techs"] = [t & ~(1 << talks.EXPIRY[wonder]) for t in c["techs"]]
    if rng.random() < 0.6:                              # a war of the civ's
        k = rng.choice(others)
        c["alive"] |= 1 << k
        for a, b in ((civ, k), (k, civ)):
            c["treaties"][a][b] = rng.choice((0x2201, 0x2201, 0x2001))
        c["attitudes"][civ][k] = rng.randrange(40, 101)
        between = rng.choice((1, 1, 5, 0xD, 0x2001))
        for a, b in ((person, k), (k, person)):
            c["treaties"][a][b] = between
        if rng.random() < 0.5:                          # that goes one way or the other
            a, b = rng.sample((civ, k), 2)
            c["lands"][a], c["military"][a], c["strength"][b] = [2] * 4, [rng.randrange(5) for _ in LANDS], [rng.randrange(12) for _ in LANDS]
    if kind == "window":
        if rng.random() < 0.45:                         # allies
            for a, b in ((person, civ), (civ, person)):
                c["treaties"][a][b] = c["treaties"][a][b] & ~0x2003 | 0xD
            c["attitudes"][civ][person] = rng.choice((rng.randrange(101), rng.randrange(40), rng.randrange(60, 100)))
            if rng.random() < 0.4:
                c["reputations"][person] = rng.choice((5, 6, 8))
            if rng.random() < 0.3:                      # with a purse of which half is little
                c["treasury"][person], c["difficulty"] = rng.randrange(100, 200), rng.choice((3, 4, 5))
        elif rng.random() < 0.7:                        # friends enough for an alliance
            for a, b in ((person, civ), (civ, person)):
                c["treaties"][a][b] = 5
            for k in others:
                c["treaties"][person][k] &= ~8
            c["reputations"][person], c["attitudes"][civ][person] = rng.choice((0, 1, 3)), rng.choice((5, 20, 24, 25, 40, 49, 50))
            c["turn"] = rng.choice((150, 200, 201, 210, 300))
            order = sorted(c["ranks"])
            if rng.random() < 0.6:                      # neither of the two leads
                c["ranks"][person], c["ranks"][civ] = rng.sample(order[:rng.choice((4, 6, 7))], 2)
                rest = [r for r in order if r not in (c["ranks"][person], c["ranks"][civ])]
                rng.shuffle(rest)
                for k in [k for k in range(8) if k not in (person, civ)]:
                    c["ranks"][k] = rest.pop()
            if rng.random() < 0.5:
                c["power"][civ] = c["power"][person] = max(c["power"])
                c["rockets"] = [0] * 8
            shape = rng.choice(("", "", "third", "third", "strong", "leader", "afraid", "missiles"))
            if shape in ("third", "afraid", "missiles"):                        # several the two could stand against
                c["turn"], c["attitudes"][civ][person], c["alive"] = rng.choice((201, 260)), rng.choice((5, 20)), 0xFF
                for k in others:
                    for x, bound in ((person, 1), (civ, 1)):
                        c["treaties"][x][k] = c["treaties"][k][x] = bound
                    c["attitudes"][civ][k] = 10
                if shape == "missiles":                 # the person alone has them, and is not trusted
                    c["rockets"] = [0] * 8
                    c["rockets"][person] = rng.choice((1, 3))
                    c["attitudes"][civ][person], c["reputations"][person], c["pair"][civ][person] = 3, 3, rng.choice((0, 0, 1))
                if shape == "afraid":
                    c["attitudes"][civ][person], c["reputations"][person], c["pair"][civ][person] = 3, 0, rng.choice((-2, -3, 3, 3))
                    c["towns"][civ], c["lands"][civ], c["military"][civ] = 3, [2] * 4, [0] * 4
                    c["strength"][person], c["rockets"] = [3] * 4, [0] * 8
                    order = sorted(c["ranks"])
                    for k, rank in zip((person, civ, *others, 0), order):
                        c["ranks"][k] = rank
            elif shape in ("strong", "leader"):         # the strongest and its next, with a friend of the person's to fight
                k = rng.choice(others)
                swap = lambda x, rank: c["ranks"].__setitem__(c["ranks"].index(rank), c["ranks"][x]) or c["ranks"].__setitem__(x, rank)
                swap(person, 7 if shape == "leader" else 6)
                swap(civ, rng.choice((4, 5)))
                c["treaties"][person][k] = c["treaties"][k][person] = 5
                c["treaties"][civ][k] = c["treaties"][k][civ] = 0x2001
                c["alive"] |= 1 << k
                c["power"][k], c["power"][civ], c["power"][person], c["rockets"] = 900, 800, 700, [0] * 8
                c["attitudes"][civ][person] = 20
                if shape == "leader":
                    c["turn"], c["difficulty"], c["towns"][person], c["towns"][civ] = 230, 2, 6, 3
                    c["reputations"][person], c["pair"][civ][person] = 1, rng.choice((6, 9, 12))
        elif rng.random() < 0.5:                        # one city is left, and the war is lost
            for a, b in ((person, civ), (civ, person)):
                c["treaties"][a][b] = 0x2001
            c["towns"][civ], c["lands"][civ], c["reputations"][person] = rng.choice((0, 1, 1, 2)), [2, 0, 0, 0], rng.choice((0, 0, 1))
            c["military"][civ], c["strength"][person] = [0] * 4, [rng.randrange(1, 12), 0, 0, 0]
            c["treasury"][civ] = rng.choice((0, 30, 400))
    elif kind == "plea":
        for a, b in ((person, civ), (civ, person)):
            c["treaties"][a][b] = c["treaties"][a][b] & ~0x2003 | 0xD
        c["treasury"][civ] = rng.choice((30, 60, 400, 3000))
    else:
        for a, b in ((person, civ), (civ, person)):
            c["treaties"][a][b] = rng.choice((1, 1, 1, 5, 5, 3, 0, 0xD, 0x2001))
        if rng.random() < 0.9:
            c["turn"] = 32 * rng.randrange(14) + 4 * civ
        if rng.random() < 0.7:
            c["reputations"][person] = rng.randrange(4)
        c["attitudes"][person] = [rng.choice((10, 49, 50, 90)) for _ in range(8)]
        k = rng.choice(others)
        c["alive"] |= 1 << k
        for a, b in ((civ, k), (k, civ)):
            c["treaties"][a][b] = 0x2201
        c["treaties"][person][k] = c["treaties"][k][person] = rng.choice((1, 5, 5, 0xD, 3))
        if rng.random() < 0.5:                          # the enemy knows more, and the person may have an embassy
            c["techs"][k] |= talks.bits(rng, range(89), 0.1)
            c["treaties"][person][civ] |= rng.choice((0, 0x80))
        near = c["power"][k] = rng.choice((10, 100, 101))
        c["power"][civ] = rng.choice((near // 2, near // 2 + 1, near - 1, near, near // 3, 2 * near))
        c["treasury"][civ] = rng.choice((50, 300, 999, 5000))
    if kind == "window" and rng.random() < 0.15:        # the two could trade, but for one thing
        # (An alliance stands on both sides; the game writes no other, and the sides it reads differ.)
        c["treaties"][person][civ] = c["treaties"][civ][person] = rng.choice((5, 5, 1, 0xD))
        c["reputations"][person], c["attitudes"][civ][person], c["pair"][civ][person] = 0, rng.choice((5, 30, 60, 74, 75, 76)), 0
        c["treasury"][civ], c["options"], c["scenario"] = 100, 0, 0
        common = talks.bits(rng, range(89), 0.5)
        wonder = rng.randrange(28)
        name = PREREQUISITES[wonder]
        secret = 1 << talks.base.ADVANCES.index(name) if name in talks.base.ADVANCES else 1 << rng.randrange(89)
        mine, more = 1 << rng.randrange(89), 1 << rng.randrange(89)
        for k in range(8):
            c["techs"][k] = common & ~(secret | mine)
        c["techs"][civ] |= secret
        c["techs"][person] |= mine | more
        thing = rng.choice(("wonder", "wonder", "wronged", "offended", "forbidden", "forbidden", "nothing"))
        if thing == "wronged":
            c["treaties"][civ][person] |= rng.choice((0x10, 0x200))
        elif thing == "offended":
            c["treaties"][person][civ] |= 0x1000
        elif thing == "forbidden":                      # to one of the two, the advance of a group
            c["forbidden"] = [[c["leaders"][rng.choice((person, civ))], g] for g in range(8) if rng.random() < 0.5]
        elif thing == "wonder":
            c["cities"] = [city for city in c["cities"] if city[2] != civ] + [[4, 4, civ, civ, 1]]
            c["cities"] = [city for i, city in enumerate(c["cities"]) if i == len(c["cities"]) - 1 or city[:2] != [4, 4]]
            c["soldiers"] = [u for u in c["soldiers"] if u[:2] != [4, 4]]
            c["built"], c["difficulty"] = [(wonder, -1)], rng.choice((3, 4, 4, 5))
            c["groups"][person], c["groups"][civ] = [2] * 4, [rng.choice((1, 1, 2, 3))] * 4
            c["works"] = [[len(c["cities"]) - 1, wonder]]
        return c, person, civ
    # The civ at work on a wonder the person is ahead with.
    works = [i for i, city in enumerate(c["cities"]) if city[2] == civ]
    if works and rng.random() < 0.5:
        c["difficulty"] = rng.choice((3, 4, 5, 5))
        c["groups"][person] = [3] * 4
        c["works"] = [[i, rng.randrange(28)] for i in works]
    return c, person, civ


def positions(o, count):
    return [struct.unpack("<hh", o.cpu.mem_read(UNIT + 40 * i, 4)) for i in range(count)]


def run(o, kind, index):
    rng = random.Random(f"row 9 whole {kind} {index}")
    c, person, civ = context(rng, kind)
    o.answer, o.draws, o.said, o.words, o.number = random.Random(f"row 9 whole answers {kind} {index}"), [], [], "", None
    enemy = rng.choice([k for k in range(1, 8) if k not in (person, civ)])
    if kind == "plea" and rng.random() < 0.7:
        o_words = rng.choice((1, 5, 3, 0))
        c["treaties"][person][enemy] = c["treaties"][enemy][person] = o_words
    if kind == "plea":
        c["lands"][civ] = [rng.randrange(4) for _ in LANDS]
        c["military"][civ], c["strength"][enemy] = [rng.randrange(6) for _ in LANDS], [rng.randrange(8) for _ in LANDS]
    head = {k: c.pop(k) for k in ("groups", "works", "forbidden")}
    wonders = talks.put(o, rng, c)
    for k in range(8):
        r = CIV + STRIDE * k
        o.cpu.mem_write(r + 0x50, struct.pack("<8b", *c["pair"][k]))
        o.cpu.mem_write(r + 0x1F, bytes(head["groups"][k]))
        o.write(r + 0x1E, c["dice"][k], "<B")
    person_talks.put_scene(o, c)
    for leader, group in head["forbidden"]:
        o.write(0x606F78 + 60 * leader + group, 2, "<B")
    for i, wonder in head["works"]:
        o.write(CITY + 92 * (person_talks.HOLDERS + i) + 0x3B, -(wonder + 40), "<b")
    o.write(0x60763B, 0, "<B")
    o.write(0x6031B8, 0, "<h")
    soldiers = o.read(0x607666, "<h")
    image, before, stood = bytes(o.cpu.mem_read(0x5CC000, 0xC0000)), person_talks.state(o), positions(o, soldiers)
    o.loud, o.granted, o.inside, o.quiet, o.rows, o.moved, o.asking = True, [], True, None, [], set(), (civ, enemy)
    if kind == "window":
        o.run(WINDOW, person, civ, 0, 0, 0, 0)
    elif kind == "demand":
        o.run(DEMAND, civ, person)
    else:
        o.run(PLEA, civ, enemy)
    o.loud = o.inside = False
    assert o.quiet is None
    out = {k: v for k, v in talks.changes(before, person_talks.state(o)).items() if v != "-"}
    stands = positions(o, soldiers)
    if moves := [f"{i}.0:{x},{y}" for i, (x, y) in enumerate(stands) if (x, y) != stood[i]]:
        out["moves"] = "+".join(moves)
    now = bytes(o.cpu.mem_read(0x5CC000, 0xC0000))
    allowed = {at + i for at, size in person_talks.SCRATCH + ((0x6076D2, 100), (0x60766E, 100), (0x65A360, 32), (0x5E4690, 16), (0x62D3F0, 0x100), (0x5E6F70, 4)) for i in range(size)}
    allowed |= set(range(UNIT, UNIT + 40 * soldiers))
    for k in range(8):
        r = CIV + STRIDE * k
        for at, size in talks.OWN + [(0x0A, 4), (0x1D, 1), (0x26, 1), (0x50, 16)]:
            allowed |= set(range(r + at, r + at + size))
        allowed |= set(range(person_talks.LIKED + STRIDE * k, person_talks.LIKED + STRIDE * k + 14))
    other = [0x5CC000 + i for i in range(len(now)) if now[i] != image[i] and 0x5CC000 + i not in allowed]
    assert not other, f"unnamed bytes changed: {[hex(a) for a in other[:12]]}"
    head |= {k: c.pop(k) for k in ("cities", "soldiers", "pair", "dice")}
    line = talks.text(kind, dict(c, gold=c["treasury"], likes=c["liked"], bloodlust=c["game"], sciences=c["science"]), wonders)
    row = lambda rows: "+".join(",".join(map(str, r)) for r in rows) or "-"
    line = (f"person={person} civ={civ} enemy={enemy} {line} pair={row(head['pair'])} dice={turn.text(head['dice'])} "
            f"cities={row(head['cities'])} soldiers={row(head['soldiers'])} groups={row(head['groups'])} works={row(head['works'])} forbidden={row(head['forbidden'])}")
    out["draws"] = ",".join(map(str, o.draws)) or "-"
    out["said"] = "+".join(o.said) or "-"
    return f"{kind} {line} -> " + " ".join(f"{k}={v}" for k, v in out.items()), out


def work(job):
    kind, first, last = job
    o = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(), parse_rules_text(RULES.read_text()), first % 1000 == 0)
    lines = []
    for index in range(first, last):
        try:
            lines.append(run(o, kind, index))
        except Exception as error:
            raise RuntimeError(f"{kind} {index} at {o.cpu.reg_read(o.ip):#x}: {error}") from error
    return kind, lines, o.reached


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--scale", type=float, default=1.0)
    args = parser.parse_args()
    jobs = [(kind, at, min(at + 250, n)) for kind, total in KINDS for n in [int(total * args.scale)] for at in range(0, n, 250)]
    with multiprocessing.Pool() as pool:
        parts = pool.map(work, jobs, chunksize=1)
    lines = [line for _, part, _ in parts for line, _ in part]
    outs = [(kind, out) for kind, part, _ in parts for _, out in part]
    reached = set().union(*(r for _, _, r in parts))
    boxes = Counter()
    for _, out in outs:
        for said in out["said"].split("+"):
            key, *rest = said.split(":")
            boxes[key.split(".")[0] + (f": {rest[-1]}" if rest and rest[-1] in ("yes", "no") else "")] += 1
    body = ("# kind inputs -> changes, the random numbers drawn and the boxes in order (tools/whole_talks_check.py). The format is that of\n"
            "# person-talks-vectors.txt; a box is key[.cCIV][.aADVANCE][.oOFFERED][:gold][:answer]; groups are the wonders each civ has by seven, works city,wonder; forbidden leader,group of advances.\n"
            + "\n".join(lines) + "\n")
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched",
        "binary_sha256": hashlib.sha256((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()).hexdigest(),
        "rules_sha256": hashlib.sha256(RULES.read_bytes()).hexdigest(), "evidence": "native probe",
        "command": "python3 tools/whole_talks_check.py --report docs/evidence/whole-talks.json --vectors docs/evidence/whole-talks-vectors.txt",
        "cases": dict(Counter(kind for kind, _ in outs)), "boxes": dict(sorted(boxes.items())),
        "changed": dict(sorted(Counter(key for _, out in outs for key in out if key not in ("said", "draws")).items())),
        "instruction_starts_reached_by_a_sample": {name: sum(a <= x < b for x in reached) for name, a, b in
                                                   (("window", WINDOW, WINDOW_END), ("advances", ADVANCES, ADVANCES_END),
                                                    ("demand", DEMAND, DEMAND_END), ("plea", PLEA, PLEA_END))},
        "image_compared": "0x5cc000..0x68c000 before and after each context; a byte outside the named fields fails the run",
        "vectors_sha256": hashlib.sha256(body.encode()).hexdigest(), "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(body)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "boxes", "changed", "instruction_starts_reached_by_a_sample")}, indent=1))


if __name__ == "__main__":
    main()
