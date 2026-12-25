#!/usr/bin/env python3
"""NOSCHISM at a capture (#799): the capture routine 0x53c765(city, captor, mode) of the unpatched civ2.bak
under Unicorn, from its first instruction to 0x53d2ee, with a scenario's events loaded.

The original's own parser 0x4d3e44 reads an Events.txt body written here; then one city is captured. What
the vectors settle is the order and the reach of the gate 0x4d38ef: which captures ask it (0x53cc00, through
the civil war 0x53b99f), that the events' actions run there, and that the loot 0x53adc6 and the purchase of
a new Palace come after them and see the treasuries they leave.

Run unchanged: the parser, the gate, the dispatcher 0x4d3ae8, ChangeMoney 0x4d1a81, the central city
0x53b6ba, the loot, the Palace search with its distances, and the treaty helpers. Replaced: what
tools/no_schism_check.py replaces for the parser; the civil war after its gate (0x53b9c8 on: recorded, it
answers 1); MAKEAGGRESSION 0x53ac50, the notices and the computer's rebuild 0x434d81 (recorded or silent);
the player flags 0x487ccf/0x487cfd (0), the wonder test (0), the landmass (1) and the stack counts (0).
The vectors hold texts written by these files and numbers only.

  CIVTOT_HOME=... python3 tools/no_schism_capture_check.py --report docs/evidence/no-schism-capture.json \\
      --vectors docs/evidence/no-schism-capture-vectors.txt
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

events.CIVS = ("Barbarians", *events.CIVS[1:])            # the engine's label of civ 0
ROUTINE, STOP, AFTER_GATE, WAR_RETURN, LOOT = 0x53C765, 0x53D2EE, 0x53B9C8, 0x53C760, 0x53ADC6
CITIES, CITY_COUNT, CIVS, CIV = 0x5FD150, 0x607668, 0x5F68A0, 3348
CITY_TOTAL, POPULATION, TREATY, RANK = CIVS + 0x70, CIVS + 0x74, CIVS + 0x28, 0x607772
PALACE, SILENT = 1, {0x5B1220: 0, 0x487CCF: 0, 0x487CFD: 0, 0x444A61: 0, 0x5691ED: 0, 0x56B64B: 0, 0x411C20: 0,
                      0x557B4B: 4}


class Original(events.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn.x86_const import UC_X86_REG_EBP
        self.bp = UC_X86_REG_EBP
        self.cpu.mem_map(0, 0x1000)                               # fs:[0], the exception chain
        for address, pop in SILENT.items():
            self.hook(address, lambda *_, pop=pop: self.back(0, pop))
        self.hook(0x5701D1, lambda *_: self.back(1))
        for address, name, n in ((0x53AC50, "aggression", 2), (0x434D81, "palace", 1), (0x487D82, "lost", 1)):
            self.hook(address, lambda *_, name=name, n=n: self.note(name, n))
        self.hook(AFTER_GATE, lambda *_: self.war())
        self.hook(LOOT, lambda *_: self.steps.append("loot"))
        self.hook(events.DISPATCH, lambda *_: self.steps.append("event"))
        self.hook(STOP, lambda *_: self.finish())

    def note(self, name, n):
        self.steps.append(":".join(map(str, (name, *self.args(n)))))
        self.back(0)

    def war(self):
        self.steps.append("war")
        self.cpu.reg_write(self.ax, 1)
        self.cpu.reg_write(self.ip, WAR_RETURN)

    def finish(self):
        self.loot = self.r(self.cpu.reg_read(self.bp) - 0x70)
        self.finished = True
        self.cpu.reg_write(self.ip, SENTINEL)
        self.cpu.emu_stop()


def random_case(rng, text):
    captor, victim = rng.sample(range(1, 5), 2)
    places = rng.sample([(x, y) for y in range(0, 30) for x in range(y % 2, 40, 2)], rng.randint(3, 8))
    cities = [{"x": x, "y": y, "owner": rng.choice((victim, victim, victim, victim, captor, 5)),
               "size": rng.choice((3, 6, 8, 9, 10, 12, 14, 16)), "palace": 0} for x, y in places]
    target = rng.randrange(len(cities))
    cities[target].update(owner=victim, palace=int(rng.random() < 0.85), size=rng.choice((1, 4, 8, 12, 14)))
    humans = rng.choice((1 << captor, 1 << captor, 1 << captor, 0, 1 << 6, 1 << captor | 1 << victim))
    ranks = [0, *rng.sample(range(1, 8), 7)]
    if rng.random() < 0.7 and ranks[victim] < ranks[captor]:
        ranks[victim], ranks[captor] = ranks[captor], ranks[victim]
    return {"text": text, "captor": captor, "victim": victim, "mode": rng.choice((0, 0, 1, 2)), "humans": humans,
            "difficulty": rng.randrange(6), "first": rng.randrange(1, 8), "ranks": ranks,
            "counts": [rng.choice((3, 4, 5, 6, 11, 12, 14)) for _ in range(8)],
            "population": [rng.choice((0, 3, 9, 20, 45)) for _ in range(8)],
            "gold": [rng.choice((0, 60, 940, 999, 1000, 1200, 1950, 2000, 2300, 5000)) for _ in range(8)],
            "cities": cities, "target": target}


def run_case(o, case):
    assert o.parse(case["text"]), case["text"]
    for address, value, fmt in ((0x60765B, case["humans"], "<B"), (0x607658, case["difficulty"], "<B"),
                                (0x607771, case["first"], "<B"), (0x67A6E0, case["captor"], "<i"), (0x6031B8, 0, "<h"),
                                (0x6762F8, 0, "<i"), (0x6705A0, 40, "<h"), (0x6705A2, 30, "<h"), (0x607638, 0, "<H"),
                                (CITY_COUNT, len(case["cities"]), "<h")):
        o.w(address, value, fmt)
    for civ in range(8):
        o.w(RANK + civ, case["ranks"][civ], "<B")
        o.w(CITY_TOTAL + CIV * civ, case["counts"][civ], "<h")
        o.w(POPULATION + CIV * civ, case["population"][civ], "<h")
        o.w(events.GOLD + CIV * civ, case["gold"][civ])
        o.cpu.mem_write(TREATY + CIV * civ, bytes(32))
    for i, c in enumerate(case["cities"]):
        record = bytearray(92)
        struct.pack_into("<hhh", record, 0, c["x"], c["y"], 0)
        record[10], record[11], record[12], record[54] = c["owner"], c["size"], c["owner"], c["palace"] << PALACE
        struct.pack_into("<I", record, 86, i + 1)
        o.cpu.mem_write(CITIES + 92 * i, bytes(record))
    o.steps, o.log, o.finished = [], [], False
    args = struct.pack("<Iiii", SENTINEL, case["target"], case["captor"], case["mode"])
    o.cpu.mem_write(STACK, args)
    o.cpu.reg_write(o.sp, STACK)
    o.cpu.emu_start(ROUTINE, SENTINEL, count=5_000_000)
    assert o.finished, "the routine did not come to 0x53d2ee"
    n = range(len(case["cities"]))
    return {"steps": o.steps, "ran": [i for i, word in o.log if word != "refused"], "loot": o.loot,
            "gold": [o.r(events.GOLD + CIV * c) for c in range(8)],
            "palaces": [o.r(CITIES + 92 * i + 54, "<B") >> PALACE & 1 for i in n],
            "marks": [i for i in n if o.r(CITIES + 92 * i + 59, "<B") == 0xFF],
            "owners": [o.r(CITIES + 92 * i + 10, "<B") for i in n]}


def encode(case, out):
    join = lambda v: ",".join(map(str, v)) or "-"
    cities = "+".join(join((c["x"], c["y"], c["owner"], c["size"], c["palace"])) for c in case["cities"])
    return "\t".join((case["text"].replace("\n", "|"), " ".join(map(str, (
        case["captor"], case["victim"], case["mode"], case["humans"], case["difficulty"], case["first"],
        join(case["ranks"]), join(case["counts"]), join(case["population"]), join(case["gold"]), cities, case["target"],
    ))), " ".join((join(out["steps"]), str(out["loot"]), join(out["gold"]), join(out["palaces"]), join(out["marks"])))))


HEADER = ("# event text (| ends a line) <tab> captor victim mode humans difficulty first_human ranks city_counts populations "
          "gold cities(x,y,owner,size,palace) target <tab> steps(event: a dispatched record) loot gold(after) palaces(after) "
          "cities marked to build a Palace\n")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=1500)
    p.add_argument("--seed", type=int, default=7990)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines = Original(binary), random.Random(a.seed), []
    texts = [t for _, t, _ in events.generated(rng, a.count)]
    # ChangeMoney stops at 30000 gold, which no payment here may reach: that is a rule of its own.
    texts = [t.replace("amount=20000", "amount=2000") for t in texts]
    texts[::6] = ["" for _ in texts[::6]]                          # a game without events
    tally = {k: 0 for k in ("gate asked", "war prevented", "war allowed", "prevented: an event ran", "prevented: gold changed",
                            "prevented: a new Palace bought", "prevented: a city marked to build a Palace", "gate not asked")}
    for text in texts:
        case = random_case(rng, text)
        out = run_case(o, case)
        steps = out["steps"]
        assert out["owners"] == [c["owner"] for c in case["cities"]]
        first = [s.split(":")[0] for s in steps]
        assert first.count("loot") == 1
        assert "event" not in first[first.index("loot"):] and "palace" not in first[:first.index("loot")]
        prevented, allowed = "event" in first, "war" in first
        assert not (prevented and allowed)
        tally["gate asked"] += prevented or allowed
        tally["gate not asked"] += not (prevented or allowed)
        tally["war prevented"] += prevented
        tally["war allowed"] += allowed
        if prevented:
            tally["prevented: an event ran"] += bool(out["ran"])
            tally["prevented: a new Palace bought"] += "palace" in first
            paid = 1000 * ("palace" in first)
            changed = [g + paid * (c == case["victim"]) for c, g in enumerate(out["gold"])] != case["gold"]
            tally["prevented: gold changed"] += changed
            tally["prevented: a city marked to build a Palace"] += bool(out["marks"])
        lines.append(encode(case, out))
    text = HEADER + "\n".join(lines) + "\n"
    report = {"probe": "tools/no_schism_capture_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "routine": "0x53c765 up to 0x53d2ee, with the gate 0x4d38ef asked at 0x53cc00", "contexts": len(lines), "seed": a.seed,
              "tally": tally, "declaration": " ".join(__doc__.split()),
              "not_tested": ["ChangeMoney's limit of 30000 (docs/evidence/no-schism-vectors.txt has it)", "actions other than ChangeMoney", "a human victim's Palace box", "network games",
                             "the civil war itself (tools/civil_war_check.py)", "a running game"],
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps(tally, indent=0))


if __name__ == "__main__":
    main()
