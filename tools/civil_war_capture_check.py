#!/usr/bin/env python3
"""What a capture does after a civil war (backlog row 12): the capture routine 0x53c765(city, captor, mode) of
the unpatched civ2.bak under Unicorn, from its first instruction to 0x53d8c5, just after the loot is paid,
with the civil war 0x53b99f run inside it.

It settles, on whole captures, when the loot 0x53adc6 is worked out (after the war, from what it leaves), what
happens when no civ is free (the victim's central city 0x53b6ba starts a Palace), and what the search for a
new Palace does after a real war.

Run unchanged: the war with its gate 0x4d38ef (no events), the civ creation 0x488499 as the war calls it, the
city transfer 0x53b87a, the central city, the Palace bits 0x43002e/0x4300af, the landmass 0x5701d1, the unit at
a tile 0x5691ed and its stack count 0x56b64b, the city at a tile 0x42fe9b, the distances, the loot, its clamp
0x566a30 and the treaty helpers. Replaced: MAKEAGGRESSION 0x53ac50 and the computer's rebuild 0x434d81
(recorded), texts, boxes and redraws, the knowledge mark 0x42fa90, the tile claim 0x57145c and the tile sweep
(silent), the AI note 0x4796d0, the technology filter 0x4a2098 (0), rand() (a fixed sequence), the player flags
0x487ccf/0x487cfd (0), the wonder tests 0x444a61 (0) and 0x444a28 (-1). The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/civil_war_capture_check.py --report docs/evidence/civil-war-capture.json \\
      --vectors docs/evidence/civil-war-capture-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import no_schism_check as events
from map_transit_check import SENTINEL, STACK

ROUTINE, SEARCHED, STOP = 0x53C765, 0x53D2EE, 0x53D8C5
WAR, LOOT, CREATE = 0x53B99F, 0x53ADC6, 0x488499
CITIES, CITY_COUNT, UNITS, UNIT_COUNT, CIVS, CIV = 0x5FD150, 0x607668, 0x607C58, 0x607666, 0x5F68A0, 3348
UNIT_WORD, CITY_WORD, POPULATION, TREATY = CIVS + 0x6E, CIVS + 0x70, CIVS + 0x74, CIVS + 0x28
RANK, TILES, ACTIVE, TABLE = 0x607772, 0x230000, 0x5DEAA8, 0x6762E8
W, H, PALACE = 40, 30, 1
SILENT = {0x5B1220: 0, 0x487CCF: 0, 0x487CFD: 0, 0x444A61: 0, 0x411C20: 0, 0x557B4B: 4, 0x40CFC0: 0, 0x40CEF0: 0,
          0x42FA90: 0, 0x57145C: 0, 0x571972: 0, 0x5711C9: 0, 0x5719C8: 0, 0x467E21: 0, 0x468ADE: 8, 0x58FA3B: 0,
          0x40893E: 0, 0x4796D0: 0, 0x4A2098: 0, 0x487D82: 0}


class Original(events.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn.x86_const import UC_X86_REG_EBP
        self.bp = UC_X86_REG_EBP
        self.cpu.mem_map(0, 0x1000)                               # fs:[0], the exception chain
        for address, pop in SILENT.items():
            self.hook(address, lambda *_, pop=pop: self.back(0, pop))
        self.hook(0x444A28, lambda *_: self.back(-1))
        self.hook(0x5B11D0, lambda *_: self.rand())
        for address, name, n in ((0x53AC50, "aggression", 2), (0x434D81, "palace", 1)):
            self.hook(address, lambda *_, name=name, n=n: self.note(name, n))
        for address, name in ((WAR, "war"), (LOOT, "loot"), (CREATE, "new")):
            self.hook(address, lambda *_, name=name: self.steps.append(f"{name}:{self.args(1)[0]}"))
        self.hook(SEARCHED, lambda *_: self.searched())
        self.hook(STOP, lambda *_: self.finish())
        self.cpu.ctl_flush_tb()

    def rand(self):
        self.seed = (self.seed * 214013 + 2531011) & 0xFFFFFFFF
        self.back(self.seed >> 16 & 0x7FFF)

    def note(self, name, n):
        self.steps.append(":".join(map(str, (name, *self.args(n)))))
        self.back(0)

    def gold(self):
        return [self.r(events.GOLD + CIV * c) for c in range(8)]

    def searched(self):
        """At 0x53d2ee: the war, the loot's amount and the search are over, nothing is paid yet."""
        n = range(self.count)
        self.middle = {"loot": self.r(self.cpu.reg_read(self.bp) - 0x70), "gold": self.gold(),
                       "palaces": [self.r(CITIES + 92 * i + 54, "<B") >> PALACE & 1 for i in n],
                       "marks": [i for i in n if self.r(CITIES + 92 * i + 59, "<B") == 0xFF],
                       "owners": [self.r(CITIES + 92 * i + 10, "<B") for i in n],
                       "population": [self.r(POPULATION + CIV * c, "<h") for c in range(8)]}

    def finish(self):
        self.finished = True
        self.cpu.reg_write(self.ip, SENTINEL)
        self.cpu.emu_stop()


def random_case(rng):
    captor, victim = rng.sample(range(1, 8), 2)
    room = rng.random() < 0.5
    others = [c for c in range(1, 8) if c not in (captor, victim)]
    absent = set(rng.sample(others, rng.randint(1, 3))) if room else set()
    present = [c for c in others if c not in absent]
    held = rng.choice((5, 6, 7, 8, 9, 13, 14)) if rng.random() < 0.95 else rng.randint(1, 4)
    owners = [victim] * held + [c for c in present if rng.random() < 0.5] + [captor] * rng.randint(0, 2)
    rng.shuffle(owners)
    spots = [(x, y) for y in range(H) for x in range(y % 2, W, 2)]
    places = rng.sample(spots, len(owners) + 7)
    lands = rng.choice((1, 1, 2, 3))
    big = rng.random() < 0.6
    cities = [{"x": x, "y": y, "owner": o, "palace": 0, "land": 1 + min(x * lands // W, lands - 1),
               "size": rng.choice((8, 9, 10, 12, 14, 16, 21)) if big else rng.choice((1, 2, 3, 5, 8, 11))}
              for (x, y), o in zip(places, owners)]
    ours = [i for i, c in enumerate(cities) if c["owner"] == victim]
    target = rng.choice(ours)
    cities[target].update(palace=int(rng.random() < 0.96), size=rng.choice((1, 4, 8, 12, 14, 20)))
    units, stay = [], places[len(owners):]
    for civ in present + [captor]:                                 # no unit and no city means a free civ
        if civ not in owners or rng.random() < 0.3:
            units.append((*stay.pop(), civ, 255))
    for i in ours:                                                # at most one on a tile, some with another home
        if i != target and rng.random() < 0.4:
            units.append((cities[i]["x"], cities[i]["y"], victim, rng.choice((255, i, rng.choice(ours)))))
    ranks = [0, *rng.sample(range(1, 8), 7)]
    first = rng.randrange(1, 8)
    human = rng.random() < 0.6
    lower = captor if human else first
    if rng.random() < 0.95 and ranks[victim] < ranks[lower]:
        ranks[victim], ranks[lower] = ranks[lower], ranks[victim]
    people = [sum(c["size"] for c in cities if c["owner"] == civ) for civ in range(8)]
    if rng.random() < 0.2:
        people[victim] += rng.randrange(0, 40)                    # never too few: -1 after the war would divide by 0
    gold = [rng.choice((0, 60, 750, 2000, 9000)) for _ in range(8)]
    gold[victim] = rng.choice((0, 1, 7, 333, 999, 1000, 1500, 2001, 3999, 4000, 4001, 4700, 5555, 12000, 29999, 70001))
    return {"captor": captor, "victim": victim, "human": human, "difficulty": rng.choice((0, 1, 2, 3, 3, 4, 5, 5)), "first": first,
            "ranks": ranks, "population": people, "gold": gold, "cities": cities, "target": target, "units": units}


def run_case(o, case):
    assert o.parse("")                                            # a game without events
    n = len(case["cities"])
    for address, value, fmt in ((0x60765B, case["human"] << case["captor"], "<B"), (0x607658, case["difficulty"], "<B"),
                                (0x607771, case["first"], "<B"), (0x67A6E0, 0, "<i"), (0x6031B8, 0, "<h"),
                                (0x6762F8, 0, "<i"), (0x6705A0, W, "<h"), (0x6705A2, H, "<h"), (0x6705A4, W // 2 * H, "<h"),
                                (0x607638, 0, "<H"), (0x607648, 60, "<h"), (0x5DE648, 0, "<i"),
                                (ACTIVE, TILES, "<I"), (TABLE, TILES, "<I"),
                                (CITY_COUNT, n, "<h"), (UNIT_COUNT, len(case["units"]), "<h")):
        o.w(address, value, fmt)
    held = [sum(c["owner"] == civ for c in case["cities"]) for civ in range(8)]
    armies = [sum(u[2] == civ for u in case["units"]) for civ in range(8)]
    alive = sum(1 << c for c in range(1, 8) if held[c] or armies[c])
    o.w(events.ALIVE, alive, "<B")
    for civ in range(8):
        o.w(RANK + civ, case["ranks"][civ], "<B")
        o.w(UNIT_WORD + CIV * civ, armies[civ], "<h")
        o.w(CITY_WORD + CIV * civ, held[civ], "<h")
        o.w(POPULATION + CIV * civ, case["population"][civ], "<h")
        o.w(events.GOLD + CIV * civ, case["gold"][civ])
        o.cpu.mem_write(TREATY + CIV * civ, bytes(32))
    tiles = bytearray(b"\1\0\0\1\0\xf0" * (W // 2 * H))
    at = lambda x, y: 6 * (W // 2 * y + x // 2)
    for i, c in enumerate(case["cities"]):
        record = bytearray(92)
        struct.pack_into("<hhh", record, 0, c["x"], c["y"], 0)
        record[10], record[11], record[12], record[54] = c["owner"], c["size"], c["owner"], c["palace"] << PALACE
        struct.pack_into("<I", record, 86, i + 1)
        o.cpu.mem_write(CITIES + 92 * i, bytes(record))
        t = at(c["x"], c["y"])
        tiles[t + 1], tiles[t + 3], tiles[t + 5] = 2, c["land"], c["owner"] << 4
    for i, (x, y, owner, home) in enumerate(case["units"]):
        record = bytearray(40)
        struct.pack_into("<hhh", record, 0, x, y, 0)
        record[8], record[9], record[0x12] = 2, owner, home
        struct.pack_into("<hhI", record, 0x1A, -1, -1, i + 1)
        o.cpu.mem_write(UNITS + 40 * i, bytes(record))
        t = at(x, y)
        tiles[t + 1] |= 1
        tiles[t + 5] = owner << 4
    o.cpu.mem_write(TILES, bytes(tiles))
    o.steps, o.log, o.finished, o.count, o.seed = [], [], False, n, case["target"]
    o.cpu.mem_write(STACK, struct.pack("<Iiii", SENTINEL, case["target"], case["captor"], 0))
    o.cpu.reg_write(o.sp, STACK)
    o.cpu.emu_start(ROUTINE, SENTINEL, count=20_000_000)
    assert o.finished, f"the routine did not come to 0x53d8c5: {o.cpu.reg_read(o.ip):#x} {o.steps}"
    return {"steps": o.steps, **o.middle, "paid": o.gold()}


def encode(case, out):
    join = lambda v: ",".join(map(str, v)) or "-"
    groups = lambda v: "+".join(join(g) for g in v) or "-"
    cities = groups((c["x"], c["y"], c["owner"], c["size"], c["palace"], c["land"]) for c in case["cities"])
    given = (case["captor"], case["victim"], int(case["human"]), case["difficulty"], case["first"], join(case["ranks"]),
             join(case["population"]), join(case["gold"]), cities, case["target"], groups(case["units"]))
    got = (join(out["steps"]), out["loot"], join(out["gold"]), join(out["palaces"]), join(out["marks"]), join(out["owners"]),
           join(out["population"]), join(out["paid"]))
    return " ".join(map(str, given)) + "\t" + " ".join(map(str, got))


HEADER = ("# captor victim captor_human difficulty first_human ranks populations gold cities(x,y,owner,size,palace,landmass) target "
          "units(x,y,owner,home) <tab> steps | at 0x53d2ee: loot gold palaces marked_cities owners populations | gold at 0x53d8c5\n")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=2600)
    p.add_argument("--seed", type=int, default=1212)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines = Original(binary), random.Random(a.seed), []
    names = ("war not asked", "a war", "war: split by landmass", "war: loot differs from the undivided civ's",
             "war: the captured city keeps its Palace bit", "war: a further Palace bought", "war: bought in a city that had it",
             "war: the loot is cut to the gold the Palace leaves", "no free civ", "no free civ: central city marked", "no free civ: a Palace bought")
    tally = dict.fromkeys(names, 0)

    def add(name, yes=True):
        tally[name] += bool(yes)

    for _ in range(a.count):
        case = random_case(rng)
        out = run_case(o, case)
        first = [s.split(":")[0] for s in out["steps"]]
        assert first.count("loot") == 1
        assert "war" not in first or first.index("war") < first.index("loot")
        v, t = case["victim"], case["target"]
        if "war" not in first:
            add("war not asked")
        elif "new" in first:
            assert first.index("new") < first.index("loot")
            add("a war")
            size, before = case["cities"][t]["size"], case["gold"][v]
            whole = size * before // (case["population"][v] + 1) if 32000 // size > before \
                else before // (case["population"][v] + 1) * size
            add("war: loot differs from the undivided civ's", whole != out["loot"])
            add("war: the captured city keeps its Palace bit", out["palaces"][t])
            add("war: a further Palace bought", "palace" in first)
            kept = [i for i, c in enumerate(out["owners"]) if c == v and out["palaces"][i]]
            add("war: bought in a city that had it", "palace" in first and len(kept) == 2)
            add("war: the loot is cut to the gold the Palace leaves", out["loot"] > out["gold"][v])
            stays = {c["land"] for c, w in zip(case["cities"], out["owners"]) if c["owner"] == v == w}
            gone = {c["land"] for c, w in zip(case["cities"], out["owners"]) if c["owner"] == v != w}
            add("war: split by landmass", gone and not gone & stays)
        else:
            assert out["owners"] == [c["owner"] for c in case["cities"]]
            add("no free civ")
            add("no free civ: central city marked", out["marks"])
            add("no free civ: a Palace bought", "palace" in first)
        lines.append(encode(case, out))
    text = HEADER + "\n".join(lines) + "\n"
    report = {"probe": "tools/civil_war_capture_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "routine": "0x53c765 up to 0x53d8c5, with the civil war 0x53b99f run inside it", "contexts": len(lines), "seed": a.seed,
              "tally": tally, "declaration": " ".join(__doc__.split()),
              "not_tested": ["a human victim", "network games", "a barbarian captor", "wonders", "two units on a tile",
                             "a civ creation that fails", "the capture after the loot is paid", "a running game"],
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps(tally, indent=0))


if __name__ == "__main__":
    main()
