#!/usr/bin/env python3
"""A computer civ talks to a person (row 9 of docs/codex-goal.md), from the unpatched civ2.bak under Unicorn.

* `drift`   0x529fbd(civ, person): the turn to speak, with no troops of the person's near the civ's cities: how
            the civ's attitude towards the person changes, once in each of its turns;
* `window`  0x450421(person, civ, x, y, 0, map): the whole talk that opens when units of the two meet: the
            emissary at the door, tribute, cease-fire, peace, money for them, war, the Great Wall, the United
            Nations and the Senate, up to the person's own menu, which is answered "goodbye";
* `leader`  0x46e354..0x46e6c8, the end of the ranking 0x46de84 at each round's close: the computer civs turn against
            a person who leads by far.

Every box is recorded with its key in Game.txt and answered from the context; so is the door 0x449032, whose own
second look at the situation 0x44729b runs. Every random number (0x5b11d0, 0x554aa0) comes from the context; the one
that only chooses the words of the greeting is left out.

**Left out, and sent the way the original goes when there is nothing to say:** the advances (0x449748: nobody has
any the other lacks), the demand to break with a third civ (0x450b2c: there is none), the offer of an alliance
(0x451f74), the last city's grovelling (0x4528f6) and troops near its cities (0x524d40: none). Pairs under an
alliance are in `drift` only.

**A local nothing writes.** Without troops near the cities 0x529fbd starts from [ebp-0x30], which nothing of it has set. `residue`
runs the whole turn 0x5292d6 around it and counts what the slot holds; `drift` runs with 0 there.

After each context the program's whole image is compared: a byte changed outside the fields named here is an error.
The rules are docs/evidence/civ-pass-rules.txt.

  CIVTOT_HOME=... python3 tools/person_talks_check.py --report docs/evidence/person-talks.json \\
      --vectors docs/evidence/person-talks-vectors.txt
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
import pollution_turn_check as turn
from civ_pass_check import CIV, RULES, STRIDE, LANDS
from palace_waste_check import CITY, HEIGHT, STORED, TILES, UNIT, tile
from totctl import parse_rules_text

DRIFT, WINDOW, WINDOW_END = 0x529FBD, 0x450421, 0x45438B
LIKED = 0x5F7372
LEADER, LEADER_END = 0x46E354, 0x46E6C8
KINDS = (("drift", 1500), ("window", 3500), ("leader", 1000))
# With `--ships`: the same two parts where civs have spaceships (0x5f739e.. of each; docs/evidence/ship-talks-vectors.txt).
SHIPS = (("leader with ships", 600), ("window with ships", 600))
SHIP = 0xAFE
# The boxes with an answer, and the row that says yes.
ASKS = {"GRANTCEASE": 0, "WALLCEASE": 0, "PROPOSECEASE": 0, "PROPOSEPEACE": 0, "GIVECASH": 1, "CASHFORPEACE": 1,
        **{f"TRIBUTE{i}": 1 for i in (0, 1, 2, 3, 8)}}
PRICED = ("TRIBUTE", "GIVECASH", "CASHFORPEACE")
TEXT = 0x62D3F0
HOLDERS = 8
# Names, pictures, sounds and redraws, with the bytes each pops.
SCREEN = {0x557B4B: 0, 0x4493AF: 0, 0x40D7E7: 0, 0x42F8D0: 4, 0x42095E: 0, 0x559254: 12, 0x47A54B: 0, 0x47A074: 0,
          0x40CFC0: 0, 0x479F00: 0, 0x479F98: 0, 0x40CEF0: 0, 0x41F4B8: 0, 0x5346BE: 0, 0x435FD0: 0, 0x426F3E: 0,
          0x55822A: 0, 0x448C78: 0, 0x44900E: 0, 0x47A4A5: 0, 0x467D19: 0, 0x40CF20: 0}
# Where each part left out is entered, and where the original goes on without it.
SKIP = {0x451F74: 0x4524E6, 0x4528F6: 0x452A9C}
SCRATCH = ((0x5F4640, 0x70), (0x5D0160, 0x30), (0x6673F8, 4), (0x65A380, 0x10), (0x5DC3A8, 4), (0x5F4678, 0x40))


def image_bytes(binary, first, last):
    """The program's bytes at the virtual addresses first..last."""
    pe = struct.unpack_from("<I", binary, 0x3C)[0]
    count, optional = struct.unpack_from("<H", binary, pe + 6)[0], struct.unpack_from("<H", binary, pe + 20)[0]
    for i in range(count):
        _, size, va, raw_size, raw = struct.unpack_from("<8sIIII", binary, pe + 24 + optional + 40 * i)
        if va <= first - 0x400000 < va + raw_size:
            return binary[raw + first - 0x400000 - va:raw + last - 0x400000 - va]
    raise ValueError(hex(first))


class Original(talks.Original):
    def __init__(self, binary, rules, watched):
        from unicorn import UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_EBP
        self.bp = UC_X86_REG_EBP
        self.words, self.draws, self.said, self.number = "", [], [], None
        kept = {address: talks.BORDER.pop(address) for address in (0x450421, 0x529FBD)}
        super().__init__(binary, rules)
        talks.BORDER.update(kept)

        def hook(address, action):
            self.cpu.hook_add(UC_HOOK_CODE, lambda *_: action(), begin=address, end=address)
        known = {**turn.SILENT, **turn.LOADING, **talks.base.QUIET, **talks.QUIET}
        for address, pop in SCREEN.items():
            if address not in known:
                hook(address, (lambda pop=pop: self._option(pop)) if address == 0x559254 else lambda pop=pop: self.back(0, pop))
        hook(0x4094D0, lambda: (setattr(self, "words", ""), self.back(0)))
        hook(0x4094F0, lambda: (setattr(self, "words", self.words + self.string(self.arg(0))), self.back(0)))
        hook(0x40CEC0, lambda: (setattr(self, "words", self.words + str(self.arg(0))), self.back(0)))
        hook(0x41B080, lambda: (setattr(self, "number", self.arg(1)), self.back(0)))
        # These two are quiet in the harness below, whose hook has returned already: the box is noted at the call.
        for address in self.calls(binary, (0x40CF90, 0x41B190)):
            hook(address, self._box)
        hook(0x409580, self._door)
        hook(0x5B11D0, lambda: self._draw(0, 0x7FFF))
        hook(0x554AA0, lambda: self._draw(self.arg(0), self.arg(1)))
        hook(0x449748, self._no_advances)
        hook(0x450B2C, lambda: self.write(0x5F4660, -1, "<i"))
        hook(0x524D40, lambda: self.inside and not self.troops and (self.cpu.mem_write(0x65A380, bytes(16)), self.write(0x5DC3A8, 0, "<I"), self.back(0)))
        hook(0x450115, lambda: self._menu())
        hook(0x52A8B2, lambda: self.inside and not self.troops and self.write(self.cpu.reg_read(self.bp) - 0x30, 0, "<i"))
        for address, to in SKIP.items():
            hook(address, lambda to=to: self.cpu.reg_write(self.ip, to))
        self.reached = set()
        for first, last in ((WINDOW, WINDOW_END), (DRIFT, 0x52B2A4), (0x44729B, 0x448C78), (LEADER, LEADER_END)) if watched else ():
            self.cpu.hook_add(UC_HOOK_CODE, lambda _c, a, _s, _u: self.reached.add(a), begin=first, end=last - 1)
        self.cpu.ctl_flush_tb()
        self.answer, self.inside = None, False

    troops = False                                      # tools/troops_check.py lets them be counted

    def _menu(self):
        self.back(0)                                    # goodbye

    def _option(self, pop):
        self.back(0, pop)

    @staticmethod
    def calls(binary, targets):
        """The call instructions of the talk to the box routines."""
        import capstone
        md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        out = []
        for first, last in ((0x448CEE, 0x4493D4), (WINDOW, WINDOW_END), (0x44A949, 0x44AB7D), (0x450064, 0x450115)):
            code, at = image_bytes(binary, first, last), first
            for i in md.disasm(code, at):
                if i.mnemonic == "call" and i.op_str in {hex(t) for t in targets}:
                    out.append(i.address)
        return out

    def string(self, address):
        if address == TEXT:
            return self.words
        raw = bytes(self.cpu.mem_read(address & 0xFFFFFFFF, 40))
        return raw[:raw.index(0)].decode("latin1")

    def _box(self):
        """At the call: the key is on top of the stack. The box itself is skipped with the call."""
        esp = self.cpu.reg_read(self.sp)
        key = self.string(struct.unpack("<I", self.cpu.mem_read(esp, 4))[0])
        value = 0
        said = key
        if any(key.startswith(p) for p in PRICED):
            said += f":{self.number}"
        if key in ASKS:
            yes = self.answer.random() < 0.6
            value = ASKS[key] if yes else 1 - ASKS[key]
            said += ":yes" if yes else ":no"
        self.said.append(said)
        self.cpu.reg_write(self.ax, value)
        self.cpu.reg_write(self.ip, self.cpu.reg_read(self.ip) + 5)

    def _door(self):
        """The run of a dialog: the emissary's at the door is answered, the greeting is not."""
        esp = self.cpu.reg_read(self.sp)
        value = 0
        if struct.unpack("<I", self.cpu.mem_read(esp, 4))[0] == 0x449322:
            yes = self.answer.random() < 0.8
            value = 0 if yes else 1
            self.said.append("EMISSARY:" + ("yes" if yes else "no"))
        self.back(value, 4)

    def _draw(self, low, high):
        if not self.inside:
            return
        if 0x448CEE <= struct.unpack("<I", self.cpu.mem_read(self.cpu.reg_read(self.sp), 4))[0] < 0x449032:
            return self.back(low)                       # which words greet
        value = self.answer.randint(low, high)
        self.draws.append(value)
        self.back(value)

    def _no_advances(self):
        for address in (0x5F4668, 0x5F4680, 0x5F46A0):
            self.write(address, -1, "<i")
        self.back(0)


def state(o):
    out = talks.world(o)
    out.update(gold=[], pair=[], reputation=[], governments=[])
    for k in range(8):
        r = CIV + STRIDE * k
        out["gold"].append(o.read(r + 0x0A, "<i"))
        out["pair"].append(list(struct.unpack("<8b", o.cpu.mem_read(r + 0x50, 8))))
        out["reputation"].append(o.read(r + 0x26, "<B"))
        out["governments"].append(o.read(r + 0x1D, "<B"))
    return out


def scene(rng, c, person, civ):
    """A few cities of the two and soldiers of the civ's, for who holds whose cities and who stands at the gates."""
    c["cities"], c["soldiers"] = [], []
    if rng.random() < 0.5:
        return
    free = [(2 * i + y % 2, y) for y in range(1, HEIGHT - 1) for i in range(STORED)]
    rng.shuffle(free)
    for _ in range(rng.choice((1, 2, 4, 7))):
        x, y = free.pop()
        c["cities"].append([x, y, rng.choice((person, person, person, civ)), rng.choice((person, civ, civ)), rng.choice((0, 0, 0, 1))])
    for _ in range(rng.choice((0, 1, 3))):
        x, y = free.pop()
        c["soldiers"].append([x, y, rng.choice((civ, civ, person))])


def put_scene(o, c):
    n = STORED * HEIGHT
    o.cpu.mem_write(TILES, bytes((2, 0, 0, 1, 0xFF, 0xF0)) * n)
    for address, value, fmt in ((0x6705A0, 2 * STORED, "<h"), (0x6705A2, HEIGHT, "<h"), (0x6705A4, n, "<h"), (0x5DEAA8, TILES, "<I"),
                                (0x5DE648, 0, "<I"), (0x607668, HOLDERS + len(c["cities"]), "<h")):
        o.write(address, value, fmt)
    o.cpu.mem_write(0x6762E8, struct.pack("<4I", *[TILES] * 4))
    units = list(c["soldiers"])
    for i in range(HOLDERS):                            # the wonders' cities, on another map
        o.write(CITY + 92 * i + 4, 1, "<h")
    for i, (x, y, owner, founder, garrison) in enumerate(c["cities"], HOLDERS):
        at = CITY + 92 * i
        o.cpu.mem_write(at, bytes(92))
        o.cpu.mem_write(at, struct.pack("<hhhIBBB", x, y, 0, 0, owner, 3, founder))
        o.write(at + 86, i + 1, "<I")
        o.cpu.mem_write(TILES + 6 * tile(x, y), bytes((2, 2, 0, 1, 0xFF, owner << 4)))
        if garrison:
            units.append([x, y, owner])
    o.write(0x607666, len(units), "<h")
    for i, (x, y, owner) in enumerate(units):
        at = UNIT + 40 * i
        o.cpu.mem_write(at, bytes(40))
        for offset, value, fmt in ((0, x, "<h"), (2, y, "<h"), (8, 2, "<B"), (9, owner, "<B"), (17, 0xFF, "<B"), (18, 0xFF, "<B"),
                                   (26, -1, "<h"), (28, -1, "<h"), (30, i + 1, "<I")):
            o.write(at + offset, value, fmt)
        here = TILES + 6 * tile(x, y)
        o.write(here + 1, o.read(here + 1, "<B") | 1, "<B")
        o.write(here + 5, owner << 4 | owner, "<B")


def context(rng, kind):
    c = talks.relations(rng)
    person, civ = rng.sample(range(1, 8), 2)
    c["humans"] = 1 << person
    c["viewer"] = c["player"] = person
    c["alive"] |= 1 << person | 1 << civ
    c["revealed"] = 0
    c["scenario"] = rng.choice((0, 0x20, 1, 1))
    c["options"] = rng.choice((0, 0, 0, 1, 2, 0x80))
    c["turn"] = rng.choice((rng.randrange(1, 60), rng.randrange(1, 200), rng.randrange(190, 420)))
    c["reputations"] = [rng.choice((0, 0, 0, 1, 2, 3, 5, 8, 12)) for _ in range(8)]
    c["patience"] = [rng.choice((0, 0, 1, 3, -1)) for _ in range(8)]
    c["pair"] = [[rng.choice((0, 0, 0, 0, 1, 2, -1, 5)) for _ in range(8)] for _ in range(8)]
    c["dice"] = [rng.randrange(100) for _ in range(8)]
    near = rng.choice((5, 60, 900))
    c["power"] = [rng.randrange(near) for _ in range(8)]
    if rng.random() < 0.5:
        c["rockets"] = [0] * 8
    c["treasury"][person] = rng.choice((0, 40, 49, 50, 90, 200, 500, rng.randrange(1500), rng.randrange(9000)))
    if kind == "leader":                                # mostly a person who leads, past turn 200
        if rng.random() < 0.85:
            c["top"], c["turn"], c["difficulty"] = person, rng.choice((200, 201, 210, 300, 450)), rng.choice((0, 1, 2, 3, 4, 5, 5))
            c["towns"][person], c["rockets"][person] = rng.choice((4, 5, 6, 9)), rng.choice((0, 0, 0, 0, 1))
        c["options"] &= ~1
        for k in range(1, 8):
            c["treaties"][k][person] = rng.choice((0, 1, 1, 3, 5, 5, 5, 0xD, 0x2001)) | rng.choice((0, 0, 0x10, 0x20))
        c["cities"], c["soldiers"] = [], []
        return c, person, civ
    if kind == "window":
        both = rng.choice((0, 0, 0x1, 0x1, 0x2001, 0x2001, 0x2001, 0x3, 0x3, 0x5, 0x5))
        for a, b in ((person, civ), (civ, person)):
            c["treaties"][a][b] = both | sum(bit for bit in talks.SPRINKLE + (0x100, 0x100000, 0x200000, 0x400000) if rng.random() < 0.06)
        if rng.random() < 0.4:                          # a balance in which the two may well agree
            c["reputations"][person] = rng.choice((0, 0, 1))
            c["attitudes"][civ][person] = rng.randrange(60)
        elif rng.random() < 0.5:                        # stronger, and out of patience
            c["attitudes"][civ][person] = rng.randrange(55, 100)
            c["power"][civ] = max(c["power"]) + rng.randrange(5)
            c["strength"][civ] = [rng.randrange(5, 60) for _ in LANDS]
            c["lands"][person] = [rng.randrange(3) for _ in LANDS]
            c["treasury"][person] = rng.choice((90, 200, 500, rng.randrange(6000)))
        elif rng.random() < 0.6:                        # afraid of the person
            c["lands"][civ] = [1] * 4
            c["military"][civ] = [rng.randrange(4) for _ in LANDS]
            c["strength"][person] = [rng.randrange(20) for _ in LANDS]
            c["treasury"][civ] = rng.randrange(5000)
        if rng.random() < 0.08:                         # a little afraid, under a treaty
            for a, b in ((person, civ), (civ, person)):
                c["treaties"][a][b] = rng.choice((3, 5))
            c["reputations"][person], c["rockets"] = 0, [0] * 8
            c["lands"][civ], c["towns"][civ] = [3, 0, 0, 0], 4
            c["military"][civ] = [army := rng.randrange(1, 5), 0, 0, 0]
            c["strength"][person] = [rng.randrange(army + 1, 3 * army + 3), 0, 0, 0]
        elif rng.random() < 0.1:                        # a stranger with a grievance and a price
            for a, b in ((person, civ), (civ, person)):
                c["treaties"][a][b] = 0
            c["reputations"][person], c["rockets"], c["pair"][civ][person] = 0, [0] * 8, 0
            c["attitudes"][civ][person], c["treasury"][person] = rng.randrange(26, 75), 5000
            c["lands"][civ], c["lands"][person] = [0] * 4, [1] * 4
            c["military"][civ], c["military"][person] = [3] * 4, [1] * 4
            c["strength"][civ], c["strength"][person] = [rng.randrange(20, 60)] * 4, [2] * 4
            c["power"][person], c["power"][civ] = 20, rng.randrange(20, 60)
            c["governments"][civ] = rng.randrange(1, 7)
        if rng.random() < 0.25:
            c["governments"][person] = rng.choice((5, 6))
        if rng.random() < 0.3:
            wonder = rng.choice((6, 24, 24, 20, 9))
            c["built"] = [(wonder, rng.choice((person, civ)))]
            if talks.EXPIRY[wonder] is not None:
                c["techs"] = [t & ~(1 << talks.EXPIRY[wonder]) for t in c["techs"]]
            if rng.random() < 0.3:                      # its ten points of calm decide
                c["attitudes"][civ][person], c["reputations"][person] = rng.choice((48, 49)), 0
                c["built"] = [(wonder := rng.choice((6, 24)), person)]
                c["techs"] = [t & ~(1 << talks.EXPIRY[wonder]) for t in c["techs"]] if talks.EXPIRY[wonder] is not None else c["techs"]
                c["military"][civ], c["strength"][person] = [0] * 4, [0] * 4
                c["power"][civ] = c["power"][person]
                for a, b in ((person, civ), (civ, person)):
                    c["treaties"][a][b] = 1
        scene(rng, c, person, civ)
    else:
        c["cities"], c["soldiers"] = [], []
    return c, person, civ


def ships(rng, c, person, civ):
    """Eight ships: flags, year of arrival, six counts. Mostly in a race that is on, on the levels where they matter."""
    c["difficulty"] = rng.choice((1, 3, 4, 4, 5, 5))
    c["options"] &= ~2
    if rng.random() < 0.5:                              # more people than one
        c["humans"] |= 1 << rng.choice([k for k in range(1, 8) if k != civ])
    out = []
    for k in range(8):
        flags = rng.choice((0, 0, 1, 3)) if k else 0
        if k in (person, civ) and rng.random() < 0.5:
            flags = 3
        parts = [rng.randrange(8), *(rng.randrange(3) for _ in range(5))] if flags else [0] * 6
        out.append([flags, 1990 + rng.randrange(3) if flags else 0, *parts])
    return out


def run(o, kind, index):
    rng = random.Random(f"row 9 {kind} {index}")
    kind, *flying = kind.split(" with ")
    c, person, civ = context(rng, kind)
    fleet = ships(rng, c, person, civ) if flying else []
    o.answer, o.draws, o.said, o.words, o.number = random.Random(f"row 9 answers {kind} {index}"), [], [], "", None
    wonders = talks.put(o, rng, c)
    for k in range(8):
        r = CIV + STRIDE * k
        o.cpu.mem_write(r + 0x50, struct.pack("<8b", *c["pair"][k]))
        o.write(r + 0x1E, c["dice"][k], "<B")
    put_scene(o, c)
    for k, (flags, arrival, *parts) in enumerate(fleet):
        at = CIV + STRIDE * k + SHIP
        o.write(at, flags, "<B")
        for i, value in enumerate((arrival, 0, 0, *parts)):
            o.write(at + 2 + 2 * i, value, "<h")
    if fleet:
        for i, cost in enumerate((8, 16, 32)):
            o.write(0x5F67A4 + 8 * i, cost, "<B")
    o.write(0x60763B, 0, "<B")
    o.write(0x6031B8, 0, "<h")
    image, before = bytes(o.cpu.mem_read(0x5CC000, 0xC0000)), state(o)
    o.loud, o.granted, o.inside = True, [], True
    if kind == "drift":
        o.run(DRIFT, civ, person)
    elif kind == "leader":
        o.cpu.reg_write(o.bp, 0x107000)
        o.cpu.reg_write(o.sp, 0x106E00)
        o.cpu.emu_start(LEADER, LEADER_END, count=1_000_000)
        assert o.cpu.reg_read(o.ip) == LEADER_END
    else:
        o.run(WINDOW, person, civ, 0, 0, 0, 0)
    o.loud = o.inside = False
    out = {k: v for k, v in talks.changes(before, state(o)).items() if v != "-"}
    if o.read(0x607640, "<H") != struct.unpack_from("<H", image, 0x607640 - 0x5CC000)[0]:
        out["against"] = o.read(0x607640, "<H")
    now = bytes(o.cpu.mem_read(0x5CC000, 0xC0000))
    allowed = {0x607640} | {at + i for at, size in SCRATCH for i in range(size)}
    for k in range(8):
        r = CIV + STRIDE * k
        for at, size in talks.OWN + [(0x0A, 4), (0x1D, 1), (0x26, 1), (0x50, 16)]:
            allowed |= set(range(r + at, r + at + size))
        allowed |= set(range(LIKED + STRIDE * k, LIKED + STRIDE * k + 14))
    other = [0x5CC000 + i for i in range(len(now)) if now[i] != image[i] and 0x5CC000 + i not in allowed]
    assert not other, f"unnamed bytes changed: {[hex(a) for a in other[:12]]}"
    head = {k: c.pop(k) for k in ("cities", "soldiers", "pair", "dice")}
    line = talks.text(kind, dict(c, gold=c["treasury"], likes=c["liked"], bloodlust=c["game"], sciences=c["science"]), wonders)
    row = lambda rows: "+".join(",".join(map(str, r)) for r in rows) or "-"
    line = (f"person={person} civ={civ} {line} pair={row(head['pair'])} dice={turn.text(head['dice'])} "
            f"cities={row(head['cities'])} soldiers={row(head['soldiers'])}" + (f" ships={row(fleet)}" if fleet else ""))
    out["draws"] = ",".join(map(str, o.draws)) or "-"
    out["said"] = "+".join(o.said) or "-"
    return f"{kind} {line} -> " + " ".join(f"{k}={v}" for k, v in out.items()), out


def work(job):
    kind, first, last = job
    o = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(), parse_rules_text(RULES.read_text()), first % 2000 == 0)
    lines = []
    for index in range(first, last):
        try:
            lines.append(run(o, kind, index))
        except Exception as error:
            raise RuntimeError(f"{kind} {index} at {o.cpu.reg_read(o.ip):#x}: {error}") from error
    return kind, lines, o.reached


def tables():
    """0x454716 for every attitude, and 0x44b6ed for sums of gold."""
    o = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(), parse_rules_text(RULES.read_text()), False)
    lines = [f"degree -> {','.join(str(talks.called(o, 0x454716, v)) for v in range(-5, 130))}",
             f"favour -> {','.join(str(talks.called(o, 0x44B6ED, 10 * v)) for v in range(-1, 120))}"]
    return lines


def residue(count):
    """What [ebp-0x30] holds when 0x529fbd starts to count, in whole turns 0x5292d6."""
    from unicorn import UC_HOOK_CODE
    o = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(), parse_rules_text(RULES.read_text()), False)
    held = []
    o.cpu.hook_add(UC_HOOK_CODE, lambda *_: held.append(o.read(o.cpu.reg_read(o.bp) - 0x30, "<i")), begin=0x52A90E, end=0x52A90E)
    o.cpu.ctl_flush_tb()
    for i in range(count):
        rng = random.Random(f"row 9 residue {i}")
        c, civ = talks.several(rng)
        person = next(k for k in range(1, 8) if k != civ)
        c["flags"][civ] &= ~1
        c["humans"], c["viewer"], c["player"] = 1 << person, person, person
        c["alive"] |= 1 << person
        c["treaties"][civ][person] |= 1
        talks.put(o, rng, c)
        o.loud, o.granted = True, []
        o.run(talks.TURN, civ)
        o.loud = False
    return {"turns": len(held), "zero": held.count(0), "else": sorted(set(held) - {0})[:20]}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--scale", type=float, default=1.0)
    parser.add_argument("--ships", action="store_true", help="only the parts with spaceships, for --vectors")
    args = parser.parse_args()
    if args.ships:
        with multiprocessing.Pool() as pool:
            parts = pool.map(work, [(kind, at, at + 200) for kind, total in SHIPS for at in range(0, total, 200)], chunksize=1)
        body = ("# As person-talks-vectors.txt, where civs have spaceships: flags, arrival and parts of civs 0..7. Structurals,\n"
                "# components and modules cost 8, 16 and 32 (tools/person_talks_check.py --ships).\n"
                + "\n".join(line for _, part, _ in parts for line, _ in part) + "\n")
        args.vectors.write_text(body)
        print(body.count("\n") - 2)
        return
    jobs = [(kind, at, min(at + 250, n)) for kind, total in KINDS for n in [int(total * args.scale)] for at in range(0, n, 250)]
    with multiprocessing.Pool() as pool:
        slot = pool.apply_async(residue, (400,))
        parts = pool.map(work, jobs, chunksize=1)
        left_over = slot.get()
        small = pool.apply(tables)
    lines = [line for _, part, _ in parts for line, _ in part]
    outs = [(kind, out) for kind, part, _ in parts for _, out in part]
    reached = set().union(*(r for _, _, r in parts))
    said = Counter(s for _, out in outs for s in out["said"].split("+"))
    boxes = Counter()
    for s, n in said.items():
        key, *rest = s.split(":")
        boxes[key + (f": {rest[-1]}" if rest and rest[-1] in ("yes", "no") else "")] += n
    body = ("# kind inputs -> changes, the random numbers drawn and the boxes in order (tools/person_talks_check.py). The format is that of\n"
            "# civ-talks-vectors.txt; cities are x,y,owner,founder,garrison and soldiers x,y,owner; a box is key[:gold][:answer]. The first two\n"
            "# lines are 0x454716 for -5..129 and 0x44b6ed for -10, 0, 10 .. 1190.\n"
            + "\n".join(small + lines) + "\n")
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched",
        "binary_sha256": hashlib.sha256((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()).hexdigest(),
        "rules_sha256": hashlib.sha256(RULES.read_bytes()).hexdigest(), "evidence": "native probe",
        "command": "python3 tools/person_talks_check.py --report docs/evidence/person-talks.json --vectors docs/evidence/person-talks-vectors.txt",
        "cases": dict(Counter(kind for kind, _ in outs)), "boxes": dict(sorted(boxes.items())),
        "local [ebp-0x30] of 0x529fbd": left_over, "attitude changed": sum("attitudes" in o for _, o in outs), "treaties changed": sum("treaties" in o for _, o in outs),
        "instruction_starts_reached_by_a_sample": {name: sum(a <= x < b for x in reached) for name, a, b in
                                       (("window", WINDOW, WINDOW_END), ("drift", DRIFT, 0x52B2A4), ("assessment", 0x44729B, 0x448C78), ("leader", LEADER, LEADER_END))},
        "image_compared": "0x5cc000..0x68c000 before and after each context; a byte outside the named fields fails the run",
        "vectors_sha256": hashlib.sha256(body.encode()).hexdigest(), "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(body)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "boxes", "local [ebp-0x30] of 0x529fbd", "attitude changed", "treaties changed", "instruction_starts_reached_by_a_sample")}, indent=1))


if __name__ == "__main__":
    main()
