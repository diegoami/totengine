#!/usr/bin/env python3
"""Treaties and talks of computer civs (row 21 of docs/codex-goal.md): what the unpatched civ2.bak does with
them in a civ's turn 0x5292d6 and when two civs meet.

* `hates`   0x525db4(a, b): whether `a` would rather have war with `b` than peace;
* `trade`   0x5263ac(a, b): the advances two computer civs exchange, or one gives an ally;
* `join`    0x52687e(a, target, b): `a` declares war on the target of a new alliance;
* `talk`    0x526aca(a, b, x, y, map): two civs meet: contact, war, advances, peace, alliance and its end;
* `age`     0x5294bb..0x529db8: the marks and treaties of a computer civ grow older, with the talks this calls;
* `turn`    0x5292d6(civ): the whole step, government and gifts to allies included;
* `gift`    0x5289a4(civ): units for an ally at war, on a map with cities and units. It never gives any: it passes
            over every unit on the map (0x528c98) and then over every one off it (0x57042e answers -1 there). The
            run asserts that nothing changes; no vectors are kept;

Run unchanged: every rule on the way, the grant of an advance 0x49dedf with it. Replaced: notices, names and
redraws, and the four routines that talk to a person, which are recorded as `border` (0x450421, 0x529fbd,
0x52b2a4, 0x44b355). After each context the program's whole image is compared: a byte changed outside the
fields named here is an error. The rules are docs/evidence/civ-pass-rules.txt.

  CIVTOT_HOME=... python3 tools/civ_talks_check.py --report docs/evidence/civ-talks.json \\
      --vectors docs/evidence/civ-talks-vectors.txt
"""
import argparse
import hashlib
import json
import multiprocessing
import os
import random
import struct
from pathlib import Path

import civ_pass_check as base
import pollution_turn_check as turn
from civ_pass_check import CIV, RULES, STRIDE, LANDS, bits, put_civs
from palace_waste_check import CITY, HEIGHT, STORED, TILES, UNIT, tile
from totctl import parse_rules_text

HATES, TRADE, JOIN, TALK, TURN, GIFT = 0x525DB4, 0x5263AC, 0x52687E, 0x526ACA, 0x5292D6, 0x5289A4
AGE, AGED = 0x5294BB, 0x529DB8
FRAME = base.FRAME
KINDS = (("hates", 2000), ("trade", 1000), ("join", 1000), ("talk", 1500), ("age", 1500), ("turn", 1000), ("gift", 1000))
BORDER = {0x450421: "window", 0x529FBD: "address", 0x52B2A4: "demand", 0x44B355: "plea"}
QUIET = {0x40CF90: 0, 0x47A074: 0, 0x479F00: 0, 0x40CFC0: 0, 0x467D19: 0, 0x4F0910: 0, 0x436000: 0, 0x45711A: 0,
         0x490851: 0, 0x5B0A5C: 0}
SECTIONS = (("hates", 0x525DB4, 0x5263AC), ("trade", 0x5263AC, 0x52687E), ("join", 0x52687E, 0x526ACA),
            ("talk", 0x526ACA, 0x528781), ("gift", 0x5289A4, 0x5292D6), ("turn", 0x5292D6, 0x529FBD))
# Where the image may change, by civ record offset.
OWN = [(0x00, 2), (0x12, 2), (0x18, 2), (0x1C, 2), (0x1E, 1), (0x27, 1), (0x28, 32), (0x48, 8), (0x60, 13), (0x7C, 100), (0xAE0, 16)]
GRANTED, NO_NOTICES = (0x526685, 0x52669D, 0x526781, 0x526865), 0x6031B8
# The advance that ends each wonder, None for never.
EXPIRY = [base.ADVANCES.index(name) if (name := row.split(";")[0].split(",")[0].strip()) in base.ADVANCES else None
          for row in RULES.read_text().split("@ENDWONDER\n")[1].split("@")[0].strip().splitlines()]
ALIVE, OPTIONS, SCENARIO, VIEWER, REVEALED = 0x60765A, 0x607640, 0x5F5E50, 0x67A6E0, 0x607657
STATES = (0, 0x1, 0x2001, 0x2201, 0x202401, 0x5, 0x405, 0x5, 0x3, 0xD, 0xD, 0x40D)
SPRINKLE = (0x10, 0x20, 0x40, 0x80, 0x200, 0x400, 0x800, 0x1000, 0x4000, 0x10000, 0x40000, 0x80000, 0x200000, 0x800000)


class Original(base.Original):
    def __init__(self, binary, rules):
        from unicorn import UC_HOOK_CODE
        self.border = []
        super().__init__(binary, rules)
        for address, pop in QUIET.items():
            if address in {**turn.SILENT, **turn.LOADING, **base.QUIET}:
                continue                                # a second hook would return twice
            self.cpu.hook_add(UC_HOOK_CODE, lambda _c, _a, _s, _u, pop=pop: self.back(0, pop), begin=address, end=address)
        for address, name in BORDER.items():
            self.cpu.hook_add(UC_HOOK_CODE, lambda _c, _a, _s, _u, name=name: self._person(name), begin=address, end=address)
        # The grant's own notices want a window: it runs quiet, and the flag is put back at its four returns.
        self.quiet = None
        self.cpu.hook_add(UC_HOOK_CODE, self._quietly, begin=turn.DISCOVERY, end=turn.DISCOVERY)
        for address in GRANTED:
            self.cpu.hook_add(UC_HOOK_CODE, self._aloud, begin=address, end=address)
        self.starts = set()
        for _, first, last in SECTIONS:
            self.cpu.hook_add(UC_HOOK_CODE, lambda _c, a, _s, _u: self.starts.add(a), begin=first, end=last - 1)
        self.cpu.ctl_flush_tb()

    def _quietly(self, *_):
        if self.quiet is None:
            self.quiet = self.read(NO_NOTICES, "<h")
            self.write(NO_NOTICES, 1, "<h")

    def _aloud(self, *_):
        self.write(NO_NOTICES, self.quiet, "<h")
        self.quiet = None

    def _person(self, name):
        self.border.append(f"{name}:{self.arg(0)}:{self.arg(1)}")
        self.back(0)


def word(rng):
    w = rng.choice(STATES)
    for bit in SPRINKLE:
        if rng.random() < 0.08:
            w |= bit
    return w


def relations(rng):
    c = base.civs(rng, rng.choice((0, 0, 0, 2, 4, 6, 0x80, rng.randrange(256) & 0xFE)))
    c["alive"] = rng.choice((0xFF, 0xFF, 0xFF, 0xFF & ~(1 << rng.randrange(1, 8))))
    c["options"] = rng.choice((0, 0, 0, 1, 1, 0x80, 0x81))
    c["scenario"] = rng.choice((0, 0, 0x20, 0x8000, 0x8020, 1))
    c["viewer"], c["revealed"] = rng.choice((0, *range(8))), rng.choice((0, 0, 0, 1))
    c["player"] = rng.randrange(8)
    if rng.random() < 0.5:
        c["turn"] = rng.choice((1, 2, 4, 201, 202)) if rng.random() < 0.3 else 8 * rng.randrange(1, 70)
    pairs = {(a, b): word(rng) for a in range(8) for b in range(a, 8)}
    c["treaties"] = [[pairs[min(a, b), max(a, b)] for b in range(8)] for a in range(8)]
    for a in range(8):
        for b in range(8):
            if rng.random() < 0.15:
                c["treaties"][a][b] ^= rng.choice(SPRINKLE)
    c["attitudes"] = [[rng.choice((rng.randrange(101), 49, 50, 51)) for _ in range(8)] for _ in range(8)]
    c["stamps"] = [[rng.choice((-1, c["turn"], c["turn"] - rng.randrange(30), c["turn"] + rng.randrange(12)))
                    for _ in range(8)] for _ in range(8)]
    c["patience"] = [rng.choice((0, 0, 1, 3, 9)) for _ in range(8)]
    c["reputations"] = [rng.randrange(12) for _ in range(8)]
    top = rng.choice((5, 60, 900))
    c["power"] = [rng.randrange(1, top) for _ in range(8)]
    c["rockets"] = [rng.choice((0, 0, 0, 0, 0, 1, 3)) for _ in range(8)] if rng.random() < 0.4 else [0] * 8
    c["towns"] = [rng.choice((0, 1, 3, 4, 5, 9)) for _ in range(8)]
    weight = rng.choice((3, 12, 60))
    c["military"] = [[rng.choice((0, rng.randrange(weight))) for _ in LANDS] for _ in range(8)]
    c["strength"] = [[rng.choice((0, rng.randrange(weight))) for _ in LANDS] for _ in range(8)]
    # The exchange of advances wants civs that differ in few of them.
    if rng.random() < 0.5:
        common = bits(rng, range(89), 0.7)
        c["techs"] = [common ^ bits(rng, range(89), rng.choice((0, 0.01, 0.03))) for _ in range(8)]
    c["seed"] = rng.randrange(1 << 31)
    return c


def put(o, rng, c):
    o.reset()
    o.border = []
    put_civs(o, c)
    wonders = base.owners(o, rng)
    for wonder, owner in c.pop("built", ()):
        wonders[wonder] = owner
        o.write(0x607736 + 2 * wonder, owner, "<h")
    for address, value, fmt in ((ALIVE, c["alive"], "<B"), (OPTIONS, c["options"], "<H"), (SCENARIO, c["scenario"], "<H"),
                                (VIEWER, c["viewer"], "<i"), (REVEALED, c["revealed"], "<B"), (0x607653, c["player"], "<B"),
                                (NO_NOTICES, 1 if c["viewer"] == 0 else 0, "<h"), (0x607652, 0, "<B"), (0x5D0A0C, 0, "<I"),
                                (0x6762F8, 0, "<I"), (0x607666, 0, "<h"), (turn.RAND, c["seed"], "<I")):
        o.write(address, value, fmt)
    for k in range(8):
        r = CIV + STRIDE * k
        o.cpu.mem_write(r + 0x28, struct.pack("<8I", *c["treaties"][k]))
        o.cpu.mem_write(r + 0x48, bytes(c["attitudes"][k]))
        o.cpu.mem_write(r + 0xAE0, struct.pack("<8h", *c["stamps"][k]))
        for at, name, fmt in ((0x26, "reputations", "<B"), (0x27, "patience", "<b"), (0x70, "towns", "<h"), (0x76, "power", "<H"),
                              (0x10D, "rockets", "<B")):
            o.write(r + at, c[name][k], fmt)
        o.write(r + 0x12, -1, "<h")
        for name, at in (("military", 0x5F6A70), ("strength", 0x5F6C70)):
            o.cpu.mem_write(at + STRIDE * k, bytes(512))
            for land, value in zip(LANDS, c[name][k]):
                o.write(at + STRIDE * k + 2 * land, value, "<H")
    return wonders


DROPPED = ("incited", "envoys", "liked", "policy", "marks", "science", "tax", "leading", "treasury", "game")
# What a routine does not read stays out of its lines.
UNREAD = {"hates": ("techs", "acquired", "stamps", "governments"),
          "trade": ("attitudes", "military", "strength", "power", "stamps", "governments"),
          "join": ("techs", "acquired", "attitudes", "military", "strength", "lands", "power", "governments", "reputations")}


def table(rows, show=str):
    return "+".join(",".join(map(show, row)) for row in rows)


def text(kind, c, wonders):
    out = [f"wonders={turn.text('' if v < 0 else v for v in wonders)}"]
    for key, value in c.items():
        if key in DROPPED or key in UNREAD.get(kind, ()):
            continue
        if key == "treaties":
            value = table(value, lambda v: f"{v:x}" if v else "")
        elif key == "attitudes":
            value = "".join(f"{v:02x}" for row in value for v in row)
        elif key == "stamps":
            value = table(value, lambda v: "" if v == -1 else str(v))
        elif key == "techs":
            value = ",".join(f"{v:x}" for v in value)
        elif isinstance(value, list) and isinstance(value[0], list):
            value = table(value, lambda v: str(v) if v else "")
        elif isinstance(value, list):
            value = turn.text(value)
        out.append(f"{key}={value}")
    return " ".join(out)


def world(o):
    """What the routines may change, and nothing else has."""
    out = {"treaties": [], "attitudes": [], "stamps": [], "techs": [], "acquired": [], "flags": [], "patience": []}
    for k in range(8):
        r = CIV + STRIDE * k
        out["treaties"].append(list(struct.unpack("<8I", o.cpu.mem_read(r + 0x28, 32))))
        out["attitudes"].append(list(o.cpu.mem_read(r + 0x48, 8)))
        out["stamps"].append(list(struct.unpack("<8h", o.cpu.mem_read(r + 0xAE0, 16))))
        out["techs"].append(int.from_bytes(o.cpu.mem_read(r + 96, 13), "little"))
        for name, at, fmt in (("acquired", 0x18, "<B"), ("flags", 0, "<H"), ("patience", 0x27, "<b")):
            out[name].append(o.read(r + at, fmt))
    return out


def changes(before, after):
    """`a.b:value` for each cell that changed."""
    out = {}
    for key, rows in after.items():
        cells = []
        for a, row in enumerate(rows):
            for b, value in enumerate(row if isinstance(row, list) else [row]):
                old = before[key][a][b] if isinstance(row, list) else before[key][a]
                if value != old:
                    cells.append(f"{a}.{b}:" + (f"{value:x}" if key in ("treaties", "techs") else str(value)))
        out[key] = "+".join(cells) or "-"
    return out


def run(kind, o, rng, c, go):
    wonders = put(o, rng, c)
    image = bytes(o.cpu.mem_read(0x5CC000, 0xC0000))
    before = world(o)
    o.loud, o.granted = True, []
    answer = go()
    o.loud = False
    out = changes(before, world(o))
    now = bytes(o.cpu.mem_read(0x5CC000, 0xC0000))
    allowed = {turn.RAND + i for i in range(4)} | {0x6076D2 + i for i in range(100)}
    allowed |= {0x60766E + i for i in range(100)}                   # who found an advance first
    allowed |= {0x65A360 + i for i in range(32)}                    # who a person met since: the windows' own
    allowed |= {0x5F4670 + i for i in range(4)}                     # the open talk's own sum of attitudes
    for k in range(8):
        for at, size in OWN:
            allowed |= set(range(CIV + STRIDE * k + at, CIV + STRIDE * k + at + size))
    if now != image:
        other = [0x5CC000 + i for i in range(len(now)) if now[i] != image[i] and 0x5CC000 + i not in allowed]
        assert not other, f"unnamed bytes changed: {[hex(a) for a in other[:12]]}"
    out["rand"] = o.read(turn.RAND, "<I")
    out["border"] = "+".join(o.border) or "-"
    return text(kind, c, wonders), {"answer": answer, **{k: v for k, v in out.items() if v != "-"}}


def two(rng, c):
    """Two civs, mostly computers'."""
    a, b = rng.sample(range(1, 8), 2)
    if rng.random() < 0.9:
        c["humans"] &= ~(1 << a | 1 << b)
    return a, b


def called(o, address, *args):
    o.run(address, *args)
    return struct.unpack("<i", struct.pack("<I", o.cpu.reg_read(o.ax)))[0]


def run_hates(o, rng):
    c = relations(rng)
    a, b = two(rng, c)
    if rng.random() < 0.8:
        c["treaties"][a][b] &= ~0x810
    if rng.random() < 0.4:                              # a person allied with both, and a close call on land
        k = rng.choice([k for k in range(1, 8) if k not in (a, b)])
        c["humans"] = 1 << k
        for x, y in ((a, k), (k, a), (b, k), (k, b)):
            c["treaties"][x][y] = 0xD
        c["rockets"] = [0] * 8
        c["lands"][a] = [1] * 4
        c["military"][a], c["strength"][a] = [9] * 4, [rng.randrange(4, 12) for _ in LANDS]
        c["military"][b], c["strength"][b] = [rng.randrange(1, 5) for _ in LANDS], [rng.randrange(8) for _ in LANDS]
    line, out = run("hates", o, rng, c, lambda: called(o, HATES, a, b))
    return f"a={a} b={b} {line}", out


def run_trade(o, rng):
    c = relations(rng)
    a, b = two(rng, c)
    if rng.random() < 0.4:                              # one knows all the other does
        c["techs"][a] |= c["techs"][b]
        if rng.random() < 0.5:
            c["techs"][a], c["techs"][b] = c["techs"][b], c["techs"][a]
    if rng.random() < 0.5:
        for x, y in ((a, b), (b, a)):
            c["treaties"][x][y] = c["treaties"][x][y] & ~0x2006 | 0xD
    if rng.random() < 0.4:                              # a person far ahead
        k = rng.choice([k for k in range(1, 8) if k not in (a, b)])
        c["humans"] |= 1 << k
        c["top"], c["towns"][k], c["turn"] = k, rng.choice((4, 5, 6)), rng.choice((200, 201, 201, 202, 250))
        c["difficulty"] = rng.choice((0, 1, 2, 3, 4, 5))
        c["acquired"][k] = max(c["acquired"][a], c["acquired"][b]) + rng.randrange(3)
    line, out = run("trade", o, rng, c, lambda: called(o, TRADE, a, b))
    return f"a={a} b={b} {line}", out


def run_join(o, rng):
    c = relations(rng)
    a, b = two(rng, c)
    target = rng.choice([k for k in range(1, 8) if k not in (a, b)])
    if rng.random() < 0.7:
        c["treaties"][a][target] &= ~0x2008
    if rng.random() < 0.6:
        c["treaties"][b][target] |= 0x2000
    if rng.random() < 0.3:
        c["treaties"][a][target] |= 0x10
        c["treaties"][b][target] |= 0x10
    if rng.random() < 0.6:
        c["humans"] |= 1 << target
        c["stamps"][target][a] = c["turn"] + rng.randrange(4, 9)
    line, out = run("join", o, rng, c, lambda: called(o, JOIN, a, target, b))
    return f"a={a} target={target} b={b} {line}", out


def calm(rng, c, a, b):
    """Often: nothing against peace between the two, so that the later parts are reached."""
    if rng.random() < 0.7:
        for x, y in ((a, b), (b, a)):
            c["treaties"][x][y] = c["treaties"][x][y] & ~0x2810 | 1
            c["military"][y], c["strength"][y] = [2] * 4, [1] * 4
            c["lands"][y] = [1] * 4
    if rng.random() < 0.4:
        c["treaties"][a][b] |= 4
        c["treaties"][b][a] |= 4
    if rng.random() < 0.3:
        for k in rng.sample([k for k in range(1, 8) if k not in (a, b)], 1):
            for x in (a, b):
                c["treaties"][x][k] = 0x2001
                c["treaties"][k][x] = 0x2001
                c["ranks"][k], c["ranks"][x] = max(c["ranks"][k], c["ranks"][x]), min(c["ranks"][k], c["ranks"][x])


def run_talk(o, rng):
    c = relations(rng)
    a, b = two(rng, c)
    if rng.random() < 0.02:
        a = 0
    if rng.random() < 0.02:
        c["turn"] = 0
    calm(rng, c, a, b)
    if rng.random() < 0.15:                             # a war that a wonder of the other forbids, or one gone cold
        c["treaties"][a][b] |= 0x800
        c["treaties"][b][a] &= ~0x810
        c["built"] = [(wonder := rng.choice((6, 24)), b)]
        if EXPIRY[wonder] is not None:
            c["techs"] = [t & ~(1 << EXPIRY[wonder]) for t in c["techs"]]
        if rng.random() < 0.7:                          # `b` for its part wants none
            c["lands"][b], c["military"][b], c["strength"][a] = [1] * 4, [1] * 4, [9] * 4
    elif rng.random() < 0.15:                           # against a person who leads, with allies already
        rest = sorted(k for k in range(1, 8) if k not in (a, b))
        k, others = rest[-1], rest[:-1]
        c["humans"], c["turn"], c["difficulty"], c["towns"][k] = 1 << k, 4 * rng.randrange(51, 90), rng.randrange(1, 6), 6
        swap = c["ranks"].index(7)
        c["ranks"][swap], c["ranks"][k] = c["ranks"][k], 7
        for x, y in ((a, b), (b, a)):
            c["treaties"][x][y] = rng.choice((5, 5, 0xD))
            c["treaties"][x][k] = 0x2001
        for m in others:
            c["treaties"][a][m] = 0xD if rng.random() < 0.4 else 5
            c["treaties"][b][m] = 5
        c["power"][k] = 1000
        c["reputations"][c["player"]] = rng.randrange(4)
    elif rng.random() < 0.08:
        for x, y in ((a, b), (b, a)):
            c["treaties"][x][y] = c["treaties"][x][y] & ~0xF | 0x2010
    if rng.random() < 0.6 and c["turn"]:
        c["turn"] = c["turn"] // 4 * 4 + (-a - b) % 4
    line, out = run("talk", o, rng, c, lambda: called(o, TALK, a, b, 0, 0, 0) and 0)
    return f"a={a} b={b} {line}", out


def several(rng):
    c = relations(rng)
    civ = rng.randrange(1, 8)
    if rng.random() < 0.95:
        c["humans"] &= ~(1 << civ)
    if rng.random() < 0.6:
        c["turn"] = 16 * rng.randrange(1, 32)
    for _ in range(3):
        calm(rng, c, civ, rng.choice([k for k in range(1, 8) if k != civ]))
    return c, civ


def run_age(o, rng):
    c, civ = several(rng)
    if rng.random() < 0.02:
        civ = 0

    def go():
        from unicorn.x86_const import UC_X86_REG_EBP
        o.cpu.mem_write(FRAME, struct.pack("<IIi", 0, 0x100000, civ))
        o.cpu.reg_write(UC_X86_REG_EBP, FRAME)
        o.cpu.reg_write(o.sp, FRAME - 0x2C)
        o.cpu.emu_start(AGE, AGED if civ else 0x529FB8, count=40_000_000)
        assert o.cpu.reg_read(o.ip) == (AGED if civ else 0x529FB8)
        return 0
    line, out = run("age", o, rng, c, go)
    return f"civ={civ} {line} score={o.read(CIV + STRIDE * civ + 0x1E, '<B')}", out


def run_turn(o, rng):
    c, civ = several(rng)
    c["flags"][civ] &= ~1                               # no government announced: row 6 has those
    if c["humans"] >> civ & 1:
        c["flags"][civ] &= ~0x48                        # nor what a person's civ is told about it
    c["governments"][civ] = max(1, c["governments"][civ])
    line, out = run("turn", o, rng, c, lambda: called(o, TURN, civ) and 0)
    return f"civ={civ} {line}", out


def run_gift(o, rng):
    """An ally at war, a strong unit of the giver's and a city of the ally's that asks for help."""
    c = relations(rng)
    civ, ally, foe = rng.sample(range(1, 8), 3)
    c["treaties"][civ][ally] |= 0xD
    c["treaties"][ally][civ] |= 0xD
    c["treaties"][ally][foe] |= 0x2201
    order = sorted((c["ranks"][foe], c["ranks"][ally]))
    c["ranks"][ally], c["ranks"][foe] = order
    c["power"][ally], c["power"][foe], c["power"][civ] = sorted((c["power"][ally], c["power"][foe], c["power"][civ]))
    inside = rng.random() < 0.8                         # the control: units off the map
    n = STORED * HEIGHT
    grid = bytes(v for _ in range(n) for v in (2, 0, 0, 1, 0xFF, 0xF0))

    def go():
        o.cpu.mem_write(TILES, grid)
        for address, value, fmt in ((0x6705A0, 2 * STORED, "<h"), (0x6705A2, HEIGHT, "<h"), (0x6705A4, n, "<h"), (0x5DEAA8, TILES, "<I"),
                                    (0x5DE648, 0, "<I"), (0x607666, 3, "<h"), (0x607668, 2, "<h")):
            o.write(address, value, fmt)
        o.cpu.mem_write(0x6762E8, struct.pack("<4I", *[TILES] * 4))
        o.write(0x5F7270 + STRIDE * civ + 1, 4, "<B")
        o.write(0x5F7270 + STRIDE * ally + 1, 1, "<B")
        for i, (owner, x, y) in enumerate(((civ, 4, 4), (ally, 12, 8))):
            o.cpu.mem_write(CITY + 92 * i, bytes(92))
            o.cpu.mem_write(CITY + 92 * i, struct.pack("<hhhIBB", x, y, 0, 0x80, owner, 5))
            o.write(CITY + 92 * i + 86, i + 1, "<I")
            o.cpu.mem_write(TILES + 6 * tile(x, y), bytes((2, 2, 0, 1, 0xFF, owner << 4)))
        for i in range(3):
            o.cpu.mem_write(UNIT + 40 * i, bytes(40))
            for offset, value, fmt in ((0, 4 if inside else -4, "<h"), (2, 4, "<h"), (8, 2, "<B"), (9, civ, "<B"), (18, 0xFF, "<B"),
                                       (17, 0xFF, "<B"), (26, i - 1, "<h"), (28, i + 1 if i < 2 else -1, "<h"), (30, i + 1, "<I")):
                o.write(UNIT + 40 * i + offset, value, fmt)
        before = bytes(o.cpu.mem_read(UNIT, 120))
        o.run(GIFT, civ)
        assert bytes(o.cpu.mem_read(UNIT, 120)) == before
        return 0
    wonders = put(o, rng, c)
    rand = o.read(turn.RAND, "<I")
    state = world(o)
    go()
    assert world(o) == state and o.read(turn.RAND, "<I") == rand
    return f"civ={civ} ally={ally} foe={foe} inside={int(inside)} {text("gift", c, wonders)}", {"answer": 0}


RUN = {"hates": run_hates, "trade": run_trade, "join": run_join, "talk": run_talk, "age": run_age, "turn": run_turn, "gift": run_gift}


def work(job):
    kind, first, last = job
    o = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(), parse_rules_text(RULES.read_text()))
    lines = []
    for index in range(first, last):
        try:
            line, out = RUN[kind](o, random.Random(f"row 21 {kind} {index}"))
        except Exception as error:
            raise RuntimeError(f"{kind} {index} at {o.cpu.reg_read(o.ip):#x}: {error}") from error
        lines.append((f"{kind} {line} -> " + " ".join(f"{k}={v}" for k, v in out.items()), out))
    return kind, lines, o.starts


def count(outs, kind, test):
    return sum(bool(test(o)) for o in outs[kind])


def gained(out, bit):
    """Whether a treaty word that changed now holds the bit."""
    return any(int(cell.split(":")[1], 16) & bit for cell in out.get("treaties", "").split("+") if cell)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    args = parser.parse_args()
    jobs = [(kind, at, min(at + 125, n)) for kind, n in KINDS for at in range(0, n, 125)]
    with multiprocessing.Pool() as pool:
        parts = pool.map(work, jobs, chunksize=1)
    lines = [line for _, part, _ in parts for line, _ in part]
    seen = set().union(*(s for _, _, s in parts))
    outs = {kind: [out for k, part, _ in parts if k == kind for _, out in part] for kind, _ in KINDS}
    shares = {"hates: war": count(outs, "hates", lambda o: o["answer"]),
              "trade: a deal": count(outs, "trade", lambda o: o["answer"]),
              "trade: an ally's gift": count(outs, "trade", lambda o: gained(o, 0x40000)),
              "join: war": count(outs, "join", lambda o: o["answer"])}
    for kind in ("talk", "age", "turn"):
        shares[f"{kind}: war"] = count(outs, kind, lambda o: gained(o, 0x2000))
        shares[f"{kind}: peace or alliance"] = count(outs, kind, lambda o: gained(o, 4))
        shares[f"{kind}: alliance"] = count(outs, kind, lambda o: gained(o, 8))
        shares[f"{kind}: advances"] = count(outs, kind, lambda o: "techs" in o)
        shares[f"{kind}: a person is asked or told"] = count(outs, kind, lambda o: "border" in o)
        shares[f"{kind}: stamps"] = count(outs, kind, lambda o: "stamps" in o)
        shares[f"{kind}: attitudes"] = count(outs, kind, lambda o: "attitudes" in o)
    lines = [line for line in lines if not line.startswith("gift ")]     # nothing ever changes
    body = ("# kind inputs -> answer and changes (tools/civ_talks_check.py). Lists with commas, rows with +; treaties and\n"
            "# techs hexadecimal, attitudes two digits a civ, nothing for 0 (stamps, wonders: -1); changes are civ.other:value; lands, military and strength for landmasses 1, 2, 254, 255.\n"
            + "\n".join(lines) + "\n")
    home = Path(os.environ["CIVTOT_HOME"])
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched",
        "binary_sha256": hashlib.sha256((home / "civ2.bak").read_bytes()).hexdigest(),
        "rules_sha256": hashlib.sha256(RULES.read_bytes()).hexdigest(),
        "command": "python3 tools/civ_talks_check.py --report docs/evidence/civ-talks.json --vectors docs/evidence/civ-talks-vectors.txt",
        "routines": {name: f"{a:#x}..{b:#x}" for name, a, b in SECTIONS},
        "replacement_callees": {"notices, names, redraws": sorted(f"{a:#x}" for a in {**turn.SILENT, **base.QUIET, **QUIET}),
                                "what a person is asked or told, recorded as border": {f"{a:#x}": n for a, n in BORDER.items()},
                                "0x4357ec": "what the civ's cities build after a discovery",
                                "0x6031b8": "the grant 0x49dedf runs as in a quiet game"},
        "cases": dict(KINDS, total=sum(n for _, n in KINDS)), "shares": shares,
        "instruction_starts_reached": {name: sum(first <= a < last for a in seen) for name, first, last in SECTIONS},
        "image_compared": "0x5cc000..0x68c000 before and after each context; a byte outside the named fields fails the run",
        "not_reached": ["network games (0x607652 of 3 or more)", "scenario events that forbid a talk (0x5d0a0c, 0x4d3450)",
                        "the windows of a person (border)", "several maps", "a launched spaceship"],
        "vectors_sha256": hashlib.sha256(body.encode()).hexdigest(), "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(body)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "shares", "instruction_starts_reached", "vectors_sha256")}, indent=1))


if __name__ == "__main__":
    main()
