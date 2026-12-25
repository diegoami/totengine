#!/usr/bin/env python3
"""The rest of the original's turn-start strategy pass (track E5, #117): `0x505df1..0x5063c6` and `0x50840f..0x509a51` of
`0x505df1(civ)`. The tables between them are `tools/strategy_tables_check.py` (track E3), whose harness this one extends.

Executes the unpatched `civ2.bak` under Unicorn on synthetic worlds. The parts:

* `drops`    `0x505df1..0x5063c6`, from the routine's own entry: paratroopers brought within range of empty cities;
* `stance`   `0x50840f..0x508595`: destroyed civs, the government (`0x528781`), the weights of the notes;
* `missions` `0x508595..0x50996c`: upgrades, disbanding, a note for each unit; a sixth on an 80x94 map for the one scenario branch;
* `close`    `0x50996c..0x509a4c`: city flags, the notes' ageing (`0x479d36`);
* `whole`    `0x505df1(civ)`, called and run to its return: these four with E3's tables between them, each on what the one before left.

`stance`, `missions` and `close` start from a frame filled with a sentinel, holding only the locals the preceding part leaves. The
outcome is **every byte that changed** in the program's image `0x400000..0x800000` and in the map's tile records, the frame variables
that pass on, the calls recorded and the moves left (`0x568f99`, asked natively afterwards) of the units for which they changed.
Not compared: the scratch words in `SCRATCH`, the count of unit slots `0x607666` (the engine keeps none) and the byte `+0x0a` of a unit
(movement spent; the moves left stand for it).

Replaced: the production chooser `0x434d81`, the end of a civ `0x48bb52` and the change of government `0x52588e` (recorded, answer 0),
the city totals `0x4c1bdf` (recorded; it writes only the shield-box rows `0x6537fc`, which it was asked for natively, on the same state,
before), and the CRT `rand()` `0x5b11d0` (the context's values, draws counted). The vectors hold synthetic maps and numbers only.
"""

import argparse
import collections
import hashlib
import json
import multiprocessing
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sea_transport_check as sea  # noqa: E402
import strategy_tables_check as tables  # noqa: E402

CIV, STRIDE, UNITS, CITIES, TYPES, FRAME = tables.CIV, tables.STRIDE, tables.UNITS, tables.CITIES, tables.TYPES, tables.FRAME
DESTROY, GOVERNMENT, TOTALS, ROWS = 0x48BB52, 0x52588E, 0x4C1BDF, 0x6537FC
ENTRY, MOVES_LEFT, ALLOWANCE = 0x505DF1, 0x568F99, 0x568DA2
PARTS = {"drops": (ENTRY, 0x5063C6), "stance": (0x50840F, 0x508595), "missions": (0x508595, 0x50996C),
         "close": (0x50996C, 0x509A4C), "whole": (ENTRY, sea.SENTINEL)}
COUNTS = {"drops": 1000, "stance": 1000, "missions": 2000, "close": 1000, "whole": 1000}
# Scratch: E3's two, the shield rows, the city totals' cache key, the unit count (above).
SCRATCH = tables.SCRATCH | set(range(ROWS, ROWS + 4)) | set(range(0x5D75B8, 0x5D75BC)) | {0x607666, 0x607667}
HUMAN, BASE, LOADS, SCENARIO, SLOT = 0x884, 0x958, 0x944, 0x85C, 0x95C
PLAN, LIKED = tables.NOTES + 8 * 48, 0xAD2
CENSUS = {"pass": (ENTRY, 0x5063C6), "stance and missions": (0x50840F, 0x509A51), "government": (0x528781, 0x5289A4),
          "ageing": (0x479D36, 0x479E8D)}
FLAGS = {"paradrops": 0x100, "special": 0x4000}
ADVANCES = (54, 15, 31, 71, 21)
PALETTE = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"


class Original(tables.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.calls, self.rolls, self.drawn, self.rows, self.totals = [], [], 0, {}, []
        for at, hook in ((DESTROY, self._destroy), (GOVERNMENT, self._government), (TOTALS, self._totals)):
            self.cpu.hook_add(UC_HOOK_CODE, hook, begin=at, end=at)
        self.native_totals = False
        self.cpu.ctl_flush_tb()

    def _args(self, cpu, n):
        return struct.unpack(f"<{n}i", cpu.mem_read(cpu.reg_read(self.sp) + 4, 4 * n))

    def _destroy(self, cpu, _address, _size, _):
        civ, by = self._args(cpu, 2)
        assert civ == self.civ
        self.calls.append(f"d{by}")
        self._return(cpu, 0)

    def _government(self, cpu, _address, _size, _):
        civ, kind = self._args(cpu, 2)
        assert civ == self.civ
        self.calls.append(f"g{kind}")
        self._return(cpu, 0)

    def _totals(self, cpu, _address, _size, _):
        if self.native_totals:
            return
        city, = self._args(cpu, 1)
        self.totals.append(city)
        self.w(ROWS, self.rows.get(city, 0), "<i")
        self._return(cpu, 0)

    def _rand(self, cpu, _address, _size, _):
        value = self.rolls[self.drawn % len(self.rolls)] if self.rolls else 0
        self.drawn += 1
        self._return(cpu, value)

    def watch(self):
        from unicorn import UC_HOOK_BLOCK
        self.edges, self.last = collections.Counter(), 0

        def block(_cpu, address, size, _):
            self.edges[(self.last, address)] += 1
            self.last = address + size
        for low, high in CENSUS.values():
            self.cpu.hook_add(UC_HOOK_BLOCK, block, begin=low, end=high)
        self.cpu.ctl_flush_tb()

    def enter(self, start, stop, civ):
        from unicorn.x86_const import UC_X86_REG_EBP
        self.civ = civ
        self.w(FRAME + 8, civ, "<i")
        if start == ENTRY:
            # A real call: the routine's own prologue makes EBP the same frame.
            self.w(FRAME + 4, sea.SENTINEL, "<I")
            self.cpu.reg_write(self.sp, FRAME + 4)
            self.cpu.reg_write(UC_X86_REG_EBP, 0)
        else:
            self.cpu.reg_write(UC_X86_REG_EBP, FRAME)
            self.cpu.reg_write(self.sp, FRAME - 0x970 - 12)
        self.cpu.ctl_flush_tb()
        self.cpu.emu_start(start, stop, count=20_000_000)
        assert self.cpu.reg_read(self.ip) == stop, hex(self.cpu.reg_read(self.ip))


def spots_of(w, h):
    return [(x, y) for y in range(h) for x in range(y & 1, w, 2)]


def treaty_word(rng):
    return rng.choice((0, 1, 1, 2, 4, 5, 8, 0x20, 0x21, 0x2000, 0x2000, 0x2001, 0x2001, 0x2008, 0x2020))


def type_row(rng, kind):
    """domain, moves (thirds), range, attack, defence, hits, cost, role, flags, until, prereq, civs, advanced."""
    domain = rng.choice((0, 0, 0, 0, 1, 2))
    role = rng.choice({0: (0, 0, 1, 1, 1, 4, 5, 5, 6, 7, 7), 1: (3, 3, 0, 8), 2: (2, 2, 2, 4)}[domain])
    attack = rng.choice((0, 1, 2, 4, 6, 12, 98)) if rng.random() < 0.95 else rng.choice((99, 100, 200))
    if role == 0 and rng.random() < 0.6:
        attack = max(attack, 1)
    flags = (FLAGS["paradrops"] if rng.random() < (0.7 if kind == 13 else 0.15) else 0) \
        | (FLAGS["special"] if rng.random() < 0.3 else 0) | (0x20 if rng.random() < 0.1 else 0)
    return [domain, 3 * rng.choice((1, 1, 2, 3, 5, 8, 10, 12, 16)), rng.choice((0, 1, 1, 2)), attack, 0,
            rng.choice((1, 1, 1, 2, 3)), rng.choice((1, 3, 4, 5, 8, 16, 127, 201)), role, flags,
            rng.choice((-1, -1, 28, 36, 60)), rng.choice((-1, -2, 28, 36, 60, 60)), rng.choice((0xFF, 0xFF, rng.randrange(256))), 0]


def random_case(rng, part, index):
    if part == "whole":
        return whole_case(rng)
    big = part == "missions" and index % 6 == 5
    w, h = (80, 94) if big else (12, 12)
    c = {"part": part, "w": w, "h": h}
    civ = c["civ"] = 0 if part in ("drops", "close") and rng.random() < 0.05 else rng.randrange(1, 8)
    if big and rng.random() < 0.94:
        civ = c["civ"] = 3
    c["human"] = rng.choice((0, 0xFE, rng.randrange(256))) & ~(1 << civ)
    if rng.random() < (0.05 if big else 0.08 if part == "drops" else 0.18):
        c["human"] |= 1 << civ
    c["active"] = civ if rng.random() < 0.85 else rng.randrange(8)
    c["viewer"] = rng.choice((civ, *range(8), *range(8)))
    c["player"] = rng.randrange(8)
    c["game"] = (0x10 if rng.random() < 0.7 else 0) | (0x8000 if rng.random() < 0.25 else 0)
    c["options"] = (0x80 if rng.random() < 0.5 or big else 0) | (1 if rng.random() < 0.5 else 0) | (4 if rng.random() < 0.2 else 0)
    c["scenario"] = (0x8000 if rng.random() < 0.5 or big else 0) | (0x10 if rng.random() < 0.3 else 0)
    if big and rng.random() < 0.06:
        c[rng.choice(("options", "scenario"))] = 0
    turn = rng.choice((0, 1, 4, 16, 32, 48, 64, 128, 160, 161, rng.randrange(400), rng.randrange(400)))
    if big:
        turn = rng.choice((1, 2, 3, 4, 5, 7, 9, 12, 12, 13, 20))
    if part == "stance" and rng.random() < 0.6:
        turn = 8 * rng.randrange(1, 40) - civ
    c["turn"], c["difficulty"], c["strongest"] = turn, rng.randrange(6), rng.randrange(1, 8)
    c["leader"], c["expansion"], c["all_units"] = 0, 0, rng.choice((0, 1, 7, 300))
    c["treaty"] = [treaty_word(rng) for _ in range(8)]
    c["attitude"] = [0] * 8
    c["government"] = [0] * 8
    c["government"][civ] = rng.choice((0, 1, 1, 2, 3, 5, 6, 6))
    c["techs"] = [[0] * 13 for _ in range(8)]
    known = [t for t in (28, 36, 60, 59, 73, 58, 76) if rng.random() < 0.55]
    if part == "stance":
        known = [t for t in ADVANCES if rng.random() < 0.55]
    for t in known:
        c["techs"][civ][t >> 3] |= 1 << (t & 7)
    if rng.random() < 0.3:
        other = rng.randrange(1, 8)
        for t in (73, 58, 76):
            c["techs"][other][t >> 3] |= 1 << (t & 7)
    c["fundamentalism"] = int(rng.random() < 0.8)
    c["acquired"] = [rng.randrange(20) for _ in range(8)] if part == "stance" else [0] * 8
    c["ranks"] = [rng.randrange(8) for _ in range(8)] if part == "stance" else [0] * 8
    c["liked"] = [rng.choice((0, -1, 1, 2)), *(rng.choice((0, 0, 1, 2, -1, -5, 7)) for _ in range(6))] if part == "stance" else [0] * 7
    c["range"] = rng.choice((0, 1, 2, 2, 3, 3, 4, 5, 200)) if part == "drops" else 0
    c["rows4"] = rng.choice((10, 10, 10, 5, 15))
    c["records"], c["expiry"], c["wonders"] = {}, [-1] * 28, [-1] * 28

    # The land: one large landmass with a few tiles of others, so that notes and units meet.
    lands = rng.sample([0, 1, 2, 3, 254, 255, rng.randrange(4, 254)], 2)
    kinds = [[2, 0, lands[0], 15], [2, 0, lands[0], civ], [6, 0x10, lands[0], rng.randrange(8)],
             [3, 0x80, lands[0], 15], [2, 0, lands[1], 15], [10, 0, rng.choice((lands[0], 7)), 15], [10, 0, 7, 15]]
    if rng.random() < 0.3:
        kinds += [[2, rng.choice((0x42, 0xC2, 0x82)), lands[0], rng.choice((civ, 15))]]
    near = spots_of(w, h)
    if big:
        c["tiles"] = {t: list(kinds[0]) for t in near}
        near = [t for t in near if 36 <= t[1] <= 94 and 38 <= t[0] <= 60]
        for t in rng.sample(near, 40):
            c["tiles"][t] = list(rng.choice(kinds))
        for t in ((43, 53), (76, 34), (62, 72), (67, 91)):
            c["tiles"][t] = [2, 0, lands[0], civ if rng.random() < 0.6 else rng.choice((15, 1))]
    else:
        c["tiles"] = {t: list(rng.choice(kinds) if rng.random() < 0.4 else kinds[0]) for t in near}
    tiles = c["tiles"]

    ids = {13, 28, *rng.sample((0, 1, 2, 2, 5, 9, 10, 20, 22, 40, 41), 5)}
    if big:
        ids |= {10, 22}
    c["types"] = {k: type_row(rng, k) for k in sorted(ids)}
    if part == "missions" and not big:
        # A type each old one can become.
        for k in rng.sample(sorted(ids), 3):
            new = rng.choice(sorted(ids))
            c["types"][new][10], c["types"][k][9] = (rng.choice((28, 36, 60)),) * 2
            if rng.random() < 0.8:
                c["types"][new][7], c["types"][new][0] = c["types"][k][7], c["types"][k][0]
    if part == "drops" and rng.random() < 0.7:
        c["types"][13][10] = rng.choice((-1, 28, 36, 60))

    # Cities: a tile, an owner, and the tile's city bits with that owner.
    c["cities"] = []
    chosen = rng.sample(near, 10 if part == "drops" else 5)
    for i, at in enumerate(chosen[:rng.choice((4, 6, 8, 10)) if part == "drops" else rng.choice((0, 1, 2, 3, 5))]):
        owner = civ if rng.random() < 0.6 else rng.choice([k for k in range(8) if k != civ])
        live = rng.random() < 0.95
        if live:
            if rng.random() < 0.95:
                tiles[at][0] = 2
            tiles[at][1], tiles[at][3] = 2, owner
        c["cities"].append({"at": at, "owner": owner, "size": 3, "live": live, "known": 0, "walls": 0, "building": 0,
                            "flags": rng.choice((0, 0x200, 0x400, 0x600, 0x601, 0xFFFFFFFF)) if part == "close" else 0,
                            "box": rng.choice((0, 5, 40, 32760)) if part == "missions" else 0})
    live = [i for i, k in enumerate(c["cities"]) if k["live"]]
    if live and part == "stance" and rng.random() < 0.4:
        c["wonders"][19] = rng.choice(live)
    if live and part == "missions":
        for wonder in (23, 25):
            if rng.random() < 0.2:
                c["wonders"][wonder] = rng.choice(live)

    if part == "drops" and rng.random() < 0.6:
        drop_cities(rng, c)

    # Fortresses, and other tiles where units gather.
    posts = [t for t in rng.sample(near, 8) if tiles[t][1] & 0x42 == 0]
    for t in posts[:3]:
        if tiles[t][0] != 10 or rng.random() < 0.1:
            tiles[t][1] |= 0x40

    def owner_at(at):
        for k in c["cities"]:
            if k["live"] and k["at"] == at:
                return k["owner"]
        for u in c["units"]:
            if u["live"] and u["at"] == at:
                return u["owner"]
        return None
    c["units"] = []
    count = {"drops": (4, 7, 10), "stance": (0,), "missions": (3, 5, 7, 9), "close": (2, 4, 6)}[part]
    mine = [k["at"] for k in c["cities"] if k["owner"] == civ and k["live"]]
    for _ in range(rng.choice(count)):
        at = rng.choice(mine) if mine and rng.random() < (0.75 if part == "drops" else 0.3) else \
            rng.choice(posts) if posts and rng.random() < 0.6 else rng.choice(near)
        kind = 13 if part == "drops" and rng.random() < 0.6 else rng.choice(sorted(ids))
        if "aim" in c:
            at = rng.choice((*[c["aim"][2]] * 5, *[c["aim"][1]] * 2, c["aim"][0], *[at] * 4))
            if at == c["aim"][1] and kind == 13 and rng.random() < 0.7:
                continue
        if big and rng.random() < 0.75:
            kind = rng.choice((10, 22, 22))
            at = rng.choice(((43, 53), (43, 53), at, at, at, (44, 40), (44, 92), (43, 39), (43, 93)))
        owner = owner_at(at)
        if owner is None:
            owner = civ if rng.random() < 0.9 else rng.randrange(8)
        u = {"type": kind, "owner": owner, "live": rng.random() < 0.96, "at": at, "home": 0xFF,
             "flags": rng.choice((0, 0x200, 0x80, 0x2000, 0x2200, 1, 2, 3)) | (0x8000 if rng.random() < 0.6 else 0),
             "seen": rng.choice((0, 0, 1 << c["viewer"], rng.randrange(256))),
             "damage": rng.choice((0, 0, 0, 3, 7)), "spent": rng.choice((0, 0, 0, 1, 3, 5, 200)),
             "mission": rng.choice((0, 0, 0x37, 0x3F, 0x55)),
             "orders": rng.choice((0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 1, 2, 0x0C, 0x0C, 0, 3, 4, 5, 0x0F, 0x10, 0x11, 0x1B, 0x80))}
        if u["orders"] == 0x0C and c["cities"] and rng.random() < 0.7:
            u["word"] = rng.choice(c["cities"])["at"]
        else:
            u["word"] = rng.choice(((-1, -1), rng.choice(near)))
        if u["orders"] == 3:
            u["word"] = (rng.choice((-1, 0, 1, 2)), -1)
        elif rng.random() < 0.08:
            # Awake, with the ship it slept in still in its record.
            u.update(orders=rng.choice((0xFF, 0xFF, 1)), word=(rng.choice((0, 1, 2)), -1))
        if rng.random() < 0.03:
            u["at"] = (-2, at[1])
        c["units"].append(u)

    if part == "missions" and not big and rng.random() < 0.05:
        # High slots: dead ones before them.
        gone = {"type": 13, "owner": 0, "live": False, "at": (0, 0), "home": 0xFF, "flags": 0, "seen": 0, "damage": 0, "spent": 0,
                "mission": 0, "orders": 0xFF, "word": (-1, -1)}
        c["units"] = [dict(gone) for _ in range(14)] + c["units"]
        for u in c["units"]:
            if u["orders"] == 3 or u["word"][1] < 0:
                u["word"] = (-1, -1)
    fortified = part == "missions" and rng.random() < 0.15
    if fortified:
        for u in c["units"]:
            u["orders"] = rng.choice((1, 2)) if u["orders"] == 0xFF else u["orders"]
        # Attackers, whose notes weigh twice the base before anybody is sent.
        for row in c["types"].values():
            if row[0] == 0 and rng.random() < 0.5:
                row[7], row[3] = 0, max(row[3], 1)

    # Notes: near the units, of the roles they have.
    roles = [c["types"][u["type"]][7] for u in c["units"]] or [0, 1, 2, 5]
    places = posts + [k["at"] for k in c["cities"]] + [u["at"] for u in c["units"]] + rng.sample(near, 6)

    def note():
        kind = rng.choice((*roles, *roles, 0, 1, 2, 5, 0x12, 0x15, -1, 3))
        kind = 0x15 if kind == 5 and rng.random() < 0.6 else kind
        value = rng.choice((1, 1, 2, 2, 3, 4, 5, 6, 9, 127, 0, -1, -4, -128))
        at = rng.choice(places) if rng.random() < 0.97 else rng.choice(((-2, 4), (4, -2), (w, 2), (3, h + 1)))
        return (*at, int(rng.random() < 0.03), kind, rng.choice((2, 2, 2, 3, 5)) if fortified else value)
    share = rng.choice((0.05, 0.1, 0.3) if part == "stance" else (0.05, 0.2, 0.4))
    c["notes"] = {i: note() for i in range(48) if part != "drops" and rng.random() < share}
    if part == "missions":
        # One note takes the units of a stack from a city or a fortress often enough.
        for u in c["units"][:2]:
            row = c["types"][u["type"]]
            role = 0x15 if row[7] == 5 and u["flags"] & 0x200 else row[7]
            c["notes"][rng.randrange(48)] = (*rng.choice(places), 0, role, rng.choice((1, 2, 3, 5, 9)))
    c["plan"] = {i: note() for i in range(16) if rng.random() < {"missions": 0.1, "close": 0.4}.get(part, 0)}

    c["tables"] = {}

    def put(name, i, value):
        if value:
            c["tables"][(name, civ, i)] = value
    if part == "drops":
        put("types", 13, rng.choice((0, 1, 1, 2, 3, 255)))
    if part == "stance":
        put("cities", 0, rng.choice((0, 0, 1, 5)))
        put("military_units", 0, rng.choice((0, 7, 23, 31, 32, 39, 40, 791, 799, 800, 0xFFFF)))
    if part == "missions":
        put("cities", 0, rng.choice((0, 0, 1, 5)))
        put("military_units", 0, rng.choice((0, 1, 40)))
        for k in sorted({u["type"] for u in c["units"]}):
            put("types", k, rng.choice((0, 1, 1, 2, 3)))
        for land in (*lands, 7):
            put("policy", land, rng.choice((4, 4, 0, 1, 5)))
            put("marks", land, rng.choice((0, 0, 0, 1, 0x10, 0x91)))
    base = rng.choice((3, 3, 4, 7, 20, 99))
    c["frame"] = {"settlers": rng.choice((0, 0, 1)), "base": base, "scenario": int(big and civ == 3 and not c["human"] & 8
                                                                                  and bool(c["options"] & 0x80 and c["scenario"] & 0x8000)),
                  "loads": weights(c, base)}
    if part == "missions" and index % 12 == 1:
        edge(rng, c)
    if part == "missions":
        # What earlier units of the pass were sent to.
        for i in rng.sample(range(48), rng.choice((0, 3, 8))):
            c["frame"]["loads"][i] += rng.choice((1, 4))
    if "edge" in c:
        c["frame"]["loads"][c["edge"][0]] += c["edge"][1]
    c["rolls"] = [rng.randrange(0x8000) for _ in range(3)] if big else [0]
    c["order"] = rng.sample(range(len(c["units"])), len(c["units"]))
    return c


def half_distance(c, a, b):
    """`0x566c40`, to aim the contexts; the outcome is the original's."""
    dx = abs(a[0] - b[0])
    if not c["game"] & 0x8000 and c["w"] // 2 < dx:
        dx = c["w"] - dx
    return dx + abs(a[1] - b[1]) >> 1


def drop_cities(rng, c):
    """An empty city of an enemy, an own city about within range of it, and one about too far."""
    civ, r = c["civ"], rng.choice((2, 3, 3, 4))
    c["range"], c["human"] = r, c["human"] & ~(1 << civ) if rng.random() < 0.9 else c["human"] | 1 << civ
    enemy = rng.choice([k for k in range(8) if k != civ])
    c["treaty"][enemy] |= 0x2000
    if c["types"][13][10] == -2 and rng.random() < 0.9:
        c["types"][13][10] = -1
    c["types"][13][8] |= FLAGS["paradrops"]
    spots = [t for t in sorted(c["tiles"]) if t not in [k["at"] for k in c["cities"]]]
    for _ in range(400):
        target, base, far = rng.sample(spots, 3)
        slack = rng.choice((0, 0, 0, 1, -1))
        if half_distance(c, target, base) <= r + slack and half_distance(c, base, far) <= r and half_distance(c, target, far) > r + slack:
            break
    for at, owner in ((target, enemy), (base, civ), (far, civ)):
        c["tiles"][at][:2], c["tiles"][at][3] = [2, 2], owner
        c["cities"].insert(len(c["cities"]) if c["part"] == "whole" else rng.randrange(len(c["cities"]) + 1),
                           {"at": at, "owner": owner, "size": 3, "live": True, "known": 0, "walls": 0, "building": 0, "flags": 0, "box": 0})
    c["aim"] = (target, base, far)


def diamond(c, a, b):
    """`0x566dad`, to aim the contexts."""
    dx, dy = abs(a[0] - b[0]), abs(a[1] - b[1])
    if not c["game"] & 0x8000 and c["w"] // 2 < dx:
        dx = c["w"] - dx
    m = dx + dy >> 1
    return dy - (m - dx + 1 >> 1) if dy >= dx else dx - (m - dy + 1 >> 1)


def edge(rng, c):
    """One unit and one note of its role on open land, where a comparison of the choice is decided by one."""
    land = next(iter(c["tiles"].values()))[2]
    c["tiles"] = {t: [2, 0, land, 15] for t in c["tiles"]}
    c["cities"], base = [], 3
    u = next((u for u in c["units"] if u["live"] and u["at"][0] >= 0), None)
    if u is None:
        return
    row, i = c["types"][u["type"]], rng.randrange(48)
    c["units"], c["human"] = [u], c["human"] & ~(1 << c["civ"])
    u.update(owner=c["civ"], mission=0, word=(-1, -1))
    far = rng.choice((3, 4, 5, 5, 6, 7, 8))
    row[7], row[9], sent = rng.choice((0, 1, 3)), -1, 0
    row[3] = max(row[3] % 99, 1)
    if rng.random() < 0.5:
        # An aircraft at the end of its reach.
        row[0], row[1], row[2], value = 1, 3 * (far + rng.choice((0, 0, 1, -1))), rng.choice((0, 2)), rng.choice((1, 1, 3))
        c["turn"], u["orders"] = 2 * (2 * rng.randrange(20) + 1 - i % 2), 0xFF
    else:
        # A fortified unit, for a note somebody was sent to or not.
        row[0], value, sent, u["orders"] = 0, rng.choice((2, 2, 3)), rng.choice((0, 1, 1, 2, 4)), rng.choice((1, 2))
    spots = [t for t in sorted(c["tiles"]) if diamond(c, u["at"], t) == far]
    if spots:
        c["notes"], c["edge"] = {i: (*rng.choice(spots), 0, row[7], value)}, (i, sent)
    c["frame"]["base"], c["frame"]["loads"] = base, weights(c, base)


def weights(c, base):
    """The notes' weights as the stance part leaves them: the frame fields list what differs."""
    return [(2 if c["notes"].get(i, (0, 0, 0, -1))[3] == 0 else 1) * base for i in range(48)]


def whole_case(rng):
    """E3's context for its whole range, with what these parts read beside it."""
    c = tables.random_case(rng, "whole")
    del c["units"][12:]
    civ = c["civ"]
    c.update(w=12, h=12, viewer=rng.choice((civ, *range(8), *range(8))), player=rng.randrange(8), fundamentalism=int(rng.random() < 0.8),
             acquired=[rng.randrange(20) for _ in range(8)], ranks=[rng.randrange(8) for _ in range(8)], rows4=10,
             liked=[rng.choice((0, 0, 1)), *(rng.choice((0, 0, 1, 2, -1, 7)) for _ in range(6))], range=rng.choice((2, 3, 3, 4, 5)),
             rolls=[0])
    if rng.random() < 0.6:
        c["human"] &= ~(1 << civ)
    if rng.random() < 0.3:
        c["turn"] = 8 * rng.randrange(1, 40) - civ
    c["options"] |= rng.randrange(2)
    # Fewer kinds of tiles, and less of what E3's parts clear, than its own contexts have.
    for key in [k for k in c["tables"] if k[0] != "policy" and
                rng.random() < (0.65 if k[0] in ("military", "strength", "counts", "cities") else 0.9)]:
        del c["tables"][key]
    for k in range(8):
        c["techs"][k] = [v if i == 5 or k == civ and rng.random() < 0.5 else 0 for i, v in enumerate(c["techs"][k])]
    c["wonders"] = [v if rng.random() < 0.2 else -1 for v in c["wonders"]]
    c["expiry"] = [v if c["wonders"][i] >= 0 else -1 for i, v in enumerate(c["expiry"])]
    c["records"] = {l: r for l, r in c["records"].items() if l in c["lands"]}
    for t in c["tiles"].values():
        t[0] = 10 if t[0] & 15 == 10 else rng.choice((2, 2, 2, 6))
        t[1] = t[1] & 3 or rng.choice((0, 0, 0, 0, 0, 0x40, 0x80))
        t[3] = t[3] if t[1] & 2 else 15
    rows = {}
    for k, (domain, attack, defence, hits, role, advanced, moves) in enumerate(c["types"]):
        row = type_row(rng, k)
        row[0], row[1], row[3], row[4], row[5], row[7], row[12] = domain, moves, attack, defence, hits, role, advanced
        rows[k] = row
    rows[13], rows[28] = type_row(rng, 13), type_row(rng, 28)
    c["types"] = rows
    for adv in (28, 36, 60):
        if rng.random() < 0.6:
            c["techs"][civ][adv >> 3] |= 1 << (adv & 7)
    put = c["tables"]
    if rng.random() < 0.8:
        put[("types", civ, 13)] = rng.choice((1, 2))
        rows[13][10], rows[13][8] = -1, rows[13][8] | 0x100
        for k in range(1, 8):
            if rng.random() < 0.5:
                c["treaty"][k] |= 0x2000
    for k in c["cities"]:
        k["box"] = rng.choice((0, 30))
        k["at"] = k["at"] if k["at"][0] >= 0 else rng.choice([t for t in c["tiles"] if not c["tiles"][t][1] & 2])
        if k["live"]:
            c["tiles"][k["at"]][1], c["tiles"][k["at"]][3] = 2, k["owner"]
    if rng.random() < 0.35:
        drop_cities(rng, c)
        for u in c["units"]:
            if u["at"] == c["aim"][0] or u["type"] == 13 and u["at"] == c["aim"][1]:
                u["live"] = False
        for u in rng.sample(c["units"], 2):
            u.update(type=13, at=c["aim"][2], live=True)
    for t in c["tiles"].values():
        t[1] &= ~1
    # One civ's units on a tile, the city's own in a city.
    owners = {k["at"]: k["owner"] for k in c["cities"] if k["live"]}
    for u in c["units"]:
        u["mission"] = rng.choice((0, 0x37, 0x3F, 0x31))
        if rng.random() < 0.15:
            u["type"] = 13
        if u["live"] and u["at"][0] >= 0:
            u["owner"] = owners.setdefault(u["at"], u["owner"])
        if u["orders"] == 3:
            u["word"] = (u["word"][0], -1)
    c["plan"] = {i: (*rng.choice(sorted(c["tiles"])), 0, rng.choice((0, 1, 2, 5, 0x15, -1)), rng.choice((1, 2, 3, 5)))
                 for i in range(16) if rng.random() < 0.2}
    c["order"] = rng.sample(range(len(c["units"])), len(c["units"]))
    c["frame"] = {"settlers": 0, "base": 0, "scenario": 0, "loads": [0] * 48}
    return c


def setup(o, c):
    types, tiles = c["types"], c["tiles"]
    plain = dict(c, types=[], tiles={}, units=[dict(u, word=u["word"]) for u in c["units"]])
    tables.setup(o, plain)
    w, h, civ = c["w"], c["h"], c["civ"]
    for address, value, fmt in ((sea.MAP_W, w, "<h"), (sea.MAP_H, h, "<h"), (sea.MAP_AREA, w // 2 * h, "<h"),
                                (0x67A6E0, c["viewer"], "<i"), (0x607653, c["player"], "<b"), (0x5F5ECB, c["range"], "<B"),
                                (0x5F5EBC, c["rows4"], "<B"), (0x5D0C91, c["fundamentalism"], "<B")):
        o.w(address, value, fmt)
    o.cpu.mem_write(sea.TILE_BASE, bytes(0x10000))
    record = bytearray(w // 2 * h * 6)
    for (x, y), (b0, b1, land, owner) in tiles.items():
        at = (y * w // 2 + x // 2) * 6
        record[at:at + 6] = bytes((b0, b1, 0, land, 0xFF, owner << 4))
    o.cpu.mem_write(sea.TILE_BASE, bytes(record))
    for k in range(8):
        o.w(CIV + STRIDE * k + 0x18, c["acquired"][k], "<B")
        o.w(0x607772 + k, c["ranks"][k], "<B")
        o.cpu.mem_write(CIV + STRIDE * k + PLAN, struct.pack("<hhhbb", 0, 0, 0, -1, 0) * 16)
    # Who knows each advance, which `0x4c1bdf` reads for the shield rows.
    for t in range(100):
        o.w(0x6076D2 + t, sum((c["techs"][k][t >> 3] >> (t & 7) & 1) << k for k in range(1, 8)), "<B")
    o.cpu.mem_write(CIV + STRIDE * civ + LIKED, struct.pack("<7h", *c["liked"]))
    for i, note in c["plan"].items():
        o.cpu.mem_write(CIV + STRIDE * civ + PLAN + 8 * i, struct.pack("<hhhbb", *note))
    for k, (domain, moves, reach, attack, defence, hits, cost, role, flags, until, prereq, civs, advanced) in types.items():
        rec = bytearray(40)
        struct.pack_into("<I", rec, 4, flags)
        rec[8], rec[9], rec[0x0A], rec[0x0B], rec[0x0C], rec[0x0D], rec[0x0E] = until & 255, domain, moves, reach, attack, defence, 10 * hits
        rec[0x10], rec[0x12], rec[0x13], rec[0x14], rec[0x24] = cost, role, prereq & 255, civs, advanced
        o.cpu.mem_write(TYPES + 40 * k, bytes(rec))
    for i, k in enumerate(c["cities"]):
        o.w(CITIES + 92 * i + 0x1E, k["box"], "<h")
        # `0x4c1bdf` reads the worked tiles and the like; the city has none.
    for i, u in enumerate(c["units"]):
        o.w(UNITS + 40 * i + 0x0E, u["mission"], "<B")
    # The original's own placement makes the stacks, the tiles' unit bits and owners; until then the units are nowhere.
    placed = [i for i in c["order"] if c["units"][i]["live"] and c["units"][i]["at"][0] >= 0]
    for i in placed:
        o.w(UNITS + 40 * i, -1, "<h")
    for i in placed:
        o.call(sea.PLACE, i, *c["units"][i]["at"], 0, 0)
    for i, u in enumerate(c["units"]):
        if u["live"]:
            u["spent"] = min(u["spent"], o.call(ALLOWANCE, i))
            o.w(UNITS + 40 * i + 0x0A, u["spent"], "<B")
        depth, at = 0, o.r(UNITS + 40 * i + 0x1A, "<h")
        while at >= 0:
            depth, at = depth + 1, o.r(UNITS + 40 * at + 0x1A, "<h")
        u["depth"] = depth
    o.w(0x5DD1C8, 0, "<B")


def set_frame(o, c):
    o.cpu.mem_write(FRAME - 0x1000, b"\x5A" * 0x1000)
    f = c["frame"]
    if c["part"] == "stance":
        o.w(FRAME - tables.SETTLERS, f["settlers"], "<i")
    if c["part"] == "missions":
        for off, value in ((HUMAN, c["human"] & 1 << c["civ"]), (BASE, f["base"]), (SCENARIO, f["scenario"]), (SLOT, len(c["units"]) - 1)):
            o.w(FRAME - off, value, "<i")
        o.cpu.mem_write(FRAME - LOADS, struct.pack("<48i", *f["loads"]))


def runs(diff):
    """`address:bytes`, with `hh*n` for a byte repeated, and the address relative to the run before when it is near."""
    out, last, group = [], None, None
    for at in sorted(diff):
        if last is not None and at == last + 1:
            group.append(diff[at])
        else:
            group = bytearray([diff[at]])
            out.append((at, group))
        last = at
    texts, before = [], 0
    for at, data in out:
        text, i = "", 0
        while i < len(data):
            n = 1
            while i + n < len(data) and data[i + n] == data[i]:
                n += 1
            if n > 4:
                text += f"({data[i]:02x}*{n})"
            else:
                text += f"{data[i]:02x}" * n
            i += n
        texts.append(f"{at - before:x}:{text}")
        before = at
    return "+".join(texts) or "-"


def short(values, defaults):
    """A record, an entry at its default left empty and the empty ones at the end left out."""
    return ",".join("" if v == d else str(v) for v, d in zip(values, defaults, strict=True)).rstrip(",")


# A letter for each of the civ tables.
NAMES = dict(zip(tables.TABLES, "wmsdatbyrnzcqpeuf", strict=True))
GENERAL = (None, 0, None, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 1)
UNIT = (None, None, None, None, 1, 0, 0, 0, 255, 255, -1, -1, 0, 0, None)
CITY = (None, None, None, 3, 1, 0, 0, 0, 0, 0)
TYPE = (None, 0, 3, 1, 0, 0, 1, 1, 0, 0, -1, -1, 255, 0)
NOTE = (None, None, None, 0, None, None)


def j(values, sep=","):
    return sep.join(map(str, values)) or "-"


def rle(text):
    out, i = "", 0
    while i < len(text):
        n = 1
        while i + n < len(text) and text[i + n] == text[i]:
            n += 1
        out += text[i] + (str(n) if n > 1 else "")
        i += n
    return out


def encode(c, moves):
    """Fields `key=value`; one that holds its default is left out."""
    out = [c["part"]]

    def field(key, value, default="-"):
        if value != default:
            out.append(f"{key}={value}")
    civ, f = c["civ"], c["frame"]
    field("g", short((civ, c["human"], c["active"], c["game"], c["options"], c["scenario"], c["turn"], c["difficulty"], c["strongest"],
                  c["leader"], c["expansion"], c["all_units"], c["viewer"], c["player"], c["range"], c["rows4"], c["fundamentalism"]), GENERAL))
    kinds = {}
    text = "".join(kinds.setdefault(tuple(c["tiles"][t]), PALETTE[len(kinds)]) for t in spots_of(c["w"], c["h"]))
    field("m", f"{c['w']},{c['h']};{''.join('%02x%02x%02x%x' % k for k in kinds)};{rle(text)}")
    used = {u["type"] for u in c["units"]} | {13, 28}
    # A type no unit has matters only as what an old one becomes.
    keep = {k: v for k, v in c["types"].items()
            if k in used or v[11] >> civ & 1 and v[10] >= 0 and any(c["types"][u][7] == v[7] and c["types"][u][9] == v[10] for u in used)}
    if c["part"] == "stance":
        keep = {}
    field("t", j((short((k, *v), TYPE) for k, v in keep.items()), "+"))
    field("u", j((short((u["type"], u["owner"], *u["at"], int(u["live"]), u["flags"], u["seen"], u["damage"], u["orders"], u["home"],
                         *u["word"], u["mission"], u["depth"], m), UNIT) for u, m in zip(c["units"], moves)), "+"))
    field("c", j((short((*k["at"], k["owner"], k["size"], int(k["live"]), k["flags"], k["known"], k["walls"], k["building"], k["box"]), CITY)
                  for k in c["cities"]), "+"))
    field("w", j(f"{v:x}" for v in c["treaty"]), j([0] * 8))
    field("a", j(c["attitude"]), j([0] * 8))
    field("v", j(c["government"]), j([0] * 8))
    field("k", j(f"{k}:{i}:{v}" for k, row in enumerate(c["techs"]) for i, v in enumerate(row) if v))
    field("n", j(f"{i}:{v}" for i, v in enumerate(c["wonders"]) if v != -1))
    field("x", j(f"{i}:{v}" for i, v in enumerate(c["expiry"]) if v != -1))
    field("o", j((short((i, *n), NOTE) for i, n in sorted(c["notes"].items())), "+"))
    field("p", j((short((i, *n), NOTE) for i, n in sorted(c["plan"].items())), "+"))
    field("r", j((j((l, *r)) for l, r in sorted(c["records"].items())), "+"))
    counts = collections.defaultdict(list)
    for (name, k, i), value in sorted(c["tables"].items()):
        runs_of = counts[(name, k)]
        if runs_of and runs_of[-1][1] == i - 1 and runs_of[-1][2] == value:
            runs_of[-1][1] = i
        else:
            runs_of.append([i, i, value])
    field("b", j((f"{NAMES[name]}{k}:" + ",".join(f"{a}={v}" if a == b else f"{a}-{b}={v}" for a, b, v in entry)
                  for (name, k), entry in counts.items()), "+"))
    field("l", j(c["liked"]), j([0] * 7))
    field("q", j(c["acquired"]), j([0] * 8))
    field("h", j(c["ranks"]), j([0] * 8))
    field("d", j(c["rolls"]), "0")
    if c["part"] == "stance":
        field("s", str(f["settlers"]), "0")
    if c["part"] == "missions":
        field("f", f"{f['base']};{f['scenario']};{loads_text(weights(c, f['base']), f['loads'])}")
    return " ".join(out)


def loads_text(before, loads):
    return j(f"{i}:{v}" for i, (old, v) in enumerate(zip(before, loads)) if v != old)


def attempt(o, c):
    setup(o, c)
    live = [i for i, u in enumerate(c["units"]) if u["live"]]
    moves = [o.call(MOVES_LEFT, i) if i in live else 0 for i in range(len(c["units"]))]
    set_frame(o, c)
    o.calls, o.asks, o.totals, o.rolls, o.drawn = [], [], [], c["rolls"], 0
    size = c["w"] // 2 * c["h"] * 6
    before, map_before = o.image(), bytes(o.cpu.mem_read(sea.TILE_BASE, size))
    o.enter(*PARTS[c["part"]], c["civ"])
    diff = tables.changed(map_before, bytes(o.cpu.mem_read(sea.TILE_BASE, size)), sea.TILE_BASE)
    for at, value in tables.changed(before, o.image(), tables.IMAGE).items():
        if at in SCRATCH or UNITS <= at < UNITS + 40 * len(moves) and (at - UNITS) % 40 == 0x0A:
            continue
        diff[at] = value
    frame = "-"
    if c["part"] in ("stance", "missions"):
        base = o.r(FRAME - BASE, "<i")
        loads = struct.unpack("<48i", o.cpu.mem_read(FRAME - LOADS, 192))
        frame = f"{base};{int(o.r(FRAME - HUMAN, '<i') != 0)};{o.r(FRAME - SCENARIO, '<i')};{loads_text(c['frame']['loads'] if c['part'] == 'missions' else [base] * 48, loads)}"
    result = [runs(diff), j(o.calls), j(o.asks, "+"), str(o.drawn), frame]
    totals = o.totals
    now = [o.call(MOVES_LEFT, i) if o.r(UNITS + 40 * i + 0x1E, "<I") else 0 for i in range(len(moves))]
    result.append(j(f"{i}:{v}" for i, (v, m) in enumerate(zip(now, moves)) if v != m and o.r(UNITS + 40 * i + 0x1E, "<I")))
    return moves, totals, " ".join(result)


def run_case(o, c):
    o.rows = {}
    moves, totals, result = attempt(o, c)
    if totals:
        # Ask the original for the shield-box rows of those cities on the untouched state, then run again with them.
        setup(o, c)
        o.native_totals = True
        for city in set(totals):
            o.call(TOTALS, city)
            o.rows[city] = o.r(ROWS, "<i")
        o.native_totals = False
        moves, totals, result = attempt(o, c)
        assert set(totals) == set(o.rows)
    return f"{encode(c, moves)} -> {result}"


def work(task):
    seed, jobs = task
    o = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes())
    o.watch()
    out = []
    for part, i in jobs:
        c = random_case(random.Random(f"{seed}:{part}:{i}"), part, i)
        try:
            out.append(((i / COUNTS[part], part, i), run_case(o, c)))
        except Exception as e:
            raise RuntimeError(f"{part} {i}: {e!r}") from e
    return out, o.edges


def branches(edges, image):
    """The conditional branches of the ranges with a side no context took."""
    import capstone
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    report = {}
    for name, (low, high) in CENSUS.items():
        total, missing = 0, []
        for i in md.disasm(image[low - tables.IMAGE:high - tables.IMAGE], low):
            if i.mnemonic.startswith("j") and i.mnemonic != "jmp":
                total += 1
                for side, at in (("taken", int(i.op_str, 16)), ("not taken", i.address + i.size)):
                    if not edges[(i.address + i.size, at)]:
                        missing.append(f"{i.address:x} {side}")
        report[name] = {"conditional_branches": total, "sides_not_reached": missing}
    return report


HEADER = """\
# part key=value... -> changed bytes; calls (d: 0x48bb52's second argument, g: the government of 0x52588e); production asks (land:city); draws; frame (base;human;scenario;loads: in `stance` that are not base, in `missions` that changed); moves left where changed (slot:thirds)
# g civ,human,active,game_flags,options,scenario_flags,turn,difficulty,strongest,leader,expansion,all_units,viewer,player,paradrop_range,cosmic_row_4,fundamentalism_enabled
# m width,height;palette of (terrain,bits,landmass,owner);tiles in stored order, a letter of the palette and its repeat count. The units' own bits and owners come from their placement
# in g, t, u, c, o and p an entry left empty (or out, at the end) has its default: g 0, but cosmic_row_4 10 and the last 1; t 0,3,1,0,0,1,1,0,0,-1,-1,255,0 after the id; u live 1, orders and home 255, words -1, else 0; c size 3, live 1, else 0; o and p map 0
# t types(id,domain,moves in thirds,range,attack,defence,hits,cost,role,flags,until,prereq,civs,advanced); u units(type,owner,x,y,live,flags,seen,damage,orders,home,word14,word16,mission,place in the stack,moves_left)
# c cities(x,y,owner,size,live,flags,known,improvements1,building,shield_box); w a the civ's own treaty and attitude rows (another row k holds 0x2000 and 100 where k + j is odd, else 8 and 0); v governments; k techs(civ:byte:value); n wonders; x expiry
# o AI notes, p plan notes (slot,x,y,map,kind,value); r landmass_records(land,+0,+2); b tables(letter civ:entries=value; w wonders, m military units, s ships, d attack and defence, a attack, t types, b items in production; per landmass y military units, r strength, n cities, z sizes, c caravans, q marks, p policy; e cities, u population, f the civ word); l liked governments 0..6; q advances; h power ranks; d rand() values; s settlers; f frame (base;scenario;loads that are not base, twice base for a note of kind 0)
# changed bytes: address:bytes, `+` between runs, each address after the first relative to the one before, (hh*n) a byte repeated; the tile records are at 0x200000
"""


def main():
    here = Path(__file__).resolve().parent.parent
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--share", type=float, default=1.0, help="part of the contexts to run, for a quick look")
    p.add_argument("--only", help="one part")
    p.add_argument("--seed", type=int, default=117)
    p.add_argument("--jobs", type=int, default=os.cpu_count())
    p.add_argument("--out", default=str(here / "docs/evidence/strategy-missions.json"))
    p.add_argument("--vectors", default=str(here / "docs/evidence/strategy-missions-vectors.txt"))
    args = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    # Each context has a generator of its own, so the result does not depend on the number of processes.
    jobs = [(part, i) for part, n in COUNTS.items() if args.only in (None, part) for i in range(round(n * args.share))]
    n = max(1, args.jobs)
    with multiprocessing.Pool(n) as pool:
        parts = pool.map(work, [(args.seed, jobs[k::4 * n]) for k in range(4 * n) if jobs[k::4 * n]], chunksize=1)
    edges = sum((e for _, e in parts), collections.Counter())
    lines = [line for _, line in sorted(sum((out for out, _ in parts), []))]
    text = HEADER + "\n".join(lines) + "\n"
    report = {
        "probe": "tools/strategy_missions_check.py",
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "edition": "ToT 1.1 (civ2.bak, unpatched)",
        "routines": {"drops": "0x505df1..0x5063c6", "stance": "0x50840f..0x508595", "missions": "0x508595..0x50996c",
                     "close": "0x50996c..0x509a4c", "whole": "0x505df1(civ)"},
        "replaced_callees": {"0x434d81": "the production chooser, recorded, answers 0", "0x48bb52": "the end of a civ, recorded, answers 0",
                             "0x52588e": "the change of government, recorded, answers 0",
                             "0x4c1bdf": "the city totals, recorded; writes the shield-box rows they gave natively on the same state",
                             "0x5b11d0": "the CRT rand(), the context's values, draws counted"},
        "contexts": dict(collections.Counter(line.split(" ", 1)[0] for line in lines)),
        "seed": args.seed,
        "branches": branches(edges, Original(binary).pristine),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    Path(args.out).write_text(json.dumps(report, indent=2) + "\n")
    Path(args.vectors).write_text(text)
    print(json.dumps(report["branches"], indent=1), report["vectors_sha256"][:16], len(text))


if __name__ == "__main__":
    main()
