#!/usr/bin/env python3
"""The scenario actions BestowImprovement and EnableTechnology (row 23), executed from the unpatched civ2.bak under Unicorn.

Each context is an event file written here, read by the original's own parser 0x4d3e44 and run by its dispatcher 0x4d3ae8:

  bestow  0x575159: rates the cities of a civ, takes the best, or under Randomize one of ten places by the CRT, and gives it the
          building or the wonder. Out come the buildings of all cities, the wonders' cities, the seed, and the call to what follows a
          completed improvement 0x4c8bae (recorded, not run; as the spaceship part 0x552c3e)
  enable  0x567ba2: writes the state of an advance's group for a civ's leader. Out comes the whole table 0x606f78, 60 bytes a leader

Run unchanged: parser, dispatcher, both handlers, the building bits 0x43002e and 0x4300af, the CRT 0x5b11d0. Replaced: what
tools/event_words_check.py replaces for the parser. The vectors hold texts written by this file and numbers only.

  CIVTOT_HOME=... python3 tools/event_gifts_check.py --report docs/evidence/event-gifts.json --vectors docs/evidence/event-gifts-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import event_words_check as words
from event_words_check import NAMES, events

CITIES, CITY_COUNT, WONDERS, SEED, LEADER = 0x5FD150, 0x607668, 0x607736, 0x5E2590, 0x5F68AE
GROUPS, TABLE, ROW = 0x5D0A1C, 0x606F78, 60
CIVS = NAMES["civ"]


class Original(words.Original):
    def __init__(self, binary):
        super().__init__(binary)
        self.after = []
        self.hook(0x4C8BAE, lambda *_: (self.after.append(self.args(3)), self.back(0)))
        self.hook(0x552C3E, lambda *_: self.back(0))
        self.cpu.ctl_flush_tb()


def head():
    return ["CITYTAKEN", "city=ANYCITY", "attacker=ANYBODY", "defender=ANYBODY"]


def bestow_case(rng):
    a, d = rng.sample(range(1, 8), 2)
    item = rng.choice((1, 2, 5, 22, 35, 40, 41, 52, 65, 65, 67, rng.randrange(1, 36), rng.randrange(40, 68)))
    count = rng.choice((1, 3, 6, 11, 14))
    cities = []
    for _ in range(count):
        built = {1} if rng.random() < 0.2 else set()
        if item < 36 and rng.random() < 0.4:
            built.add(item)
        cities.append((rng.choice((a, a, a, d, rng.randrange(1, 8))), rng.randrange(1, 13), sorted(built), int(rng.random() < 0.9)))
    if item < 36 and rng.random() < 0.15:
        # The building stands in all of the first ten cities, or in all but one, and the best is any of up to fourteen.
        count, best = 14, rng.randrange(14)
        # Ten steps from a city beyond the tenth end at `best % 10`.
        spare = rng.choice((None, best % 10, rng.randrange(10)))
        cities = [(a, 40 if i == best else 1, [] if i == spare else [item], 1) for i in range(count)]
    wonders = [rng.choice((-1, -1, -2, rng.randrange(count))) for _ in range(28)]
    if item >= 40 and rng.random() < 0.75:
        wonders[item - 40] = -1
    yes = lambda: rng.choice(("yes", "True", "on", "no", "False", "off"))
    lines = [f"race={rng.choice((CIVS[a], CIVS[a], 'TriggerAttacker', 'TriggerDefender', 'ANYBODY', CIVS[d]))}", f"improvement={item}",
             f"capital={yes()}", f"wonders={yes()}"]
    rng.shuffle(lines)
    if rng.random() < 0.35:
        lines.insert(rng.randrange(len(lines)), "randomize")
    return {"text": events.event([head()], ["BestowImprovement", *lines]), "parties": (a, d), "cities": cities, "wonders": wonders,
            "alive": rng.choice((0xFF, 0xFF, 0xFF, 0xFF & ~(1 << a))), "seed": rng.randrange(1 << 32)}


def enable_case(rng):
    a, d = rng.sample(range(1, 8), 2)
    who = rng.choice((CIVS[a], CIVS[a], "TriggerAttacker", "TriggerReceiver", "Everybody", "EVERYBODY", "ANYBODY"))
    lines = [f"whom={who}", f"technology={rng.randrange(20)}", f"value={rng.randrange(3)}"]
    rng.shuffle(lines)
    return {"text": events.event([head()], ["EnableTechnology", *lines]), "parties": (a, d), "leaders": [0, *rng.sample(range(21), 7)],
            "groups": [rng.randrange(8) for _ in range(20)], "table": [[rng.randrange(3) for _ in range(8)] for _ in range(21)],
            "alive": rng.choice((0xFF, 0xFF, rng.randrange(256)))}


def run(o, kind, case):
    assert o.parse(case["text"]), case["text"]
    o.w(events.ALIVE, case["alive"], "<B")
    o.after = []
    record, = o.records
    o.w(record + 0x1C, case["parties"][0])
    o.w(record + 0x20, case["parties"][1])
    if kind == "enable":
        for c, leader in enumerate(case["leaders"]):
            o.w(LEADER + events.CIV * c, leader, "<h")
        for t, group in enumerate(case["groups"]):
            o.w(GROUPS + 20 * t, group)
        for leader, row in enumerate(case["table"]):
            o.cpu.mem_write(TABLE + ROW * leader, bytes(row))
        o.call(events.DISPATCH, record, this=events.EVENTS)
        return ["".join(map(str, o.cpu.mem_read(TABLE + ROW * leader, 8))) for leader in range(21)]
    o.w(CITY_COUNT, len(case["cities"]), "<h")
    for i, (owner, size, built, alive) in enumerate(case["cities"]):
        raw = bytearray(92)
        raw[10], raw[11] = owner, size
        for b in built:
            raw[54 + b // 8] |= 1 << b % 8
        struct.pack_into("<I", raw, 86, 500 + i if alive else 0)
        o.cpu.mem_write(CITIES + 92 * i, bytes(raw))
    o.cpu.mem_write(WONDERS, struct.pack("<28h", *case["wonders"]))
    o.w(SEED, case["seed"], "<I")
    o.call(events.DISPATCH, record, this=events.EVENTS)
    got = [o.cpu.mem_read(CITIES + 92 * i + 54, 5).hex() for i in range(len(case["cities"]))]
    return got, struct.unpack("<28h", o.cpu.mem_read(WONDERS, 56)), o.after, o.r(SEED, "<I")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=1000, help="contexts of each action")
    p.add_argument("--seed", type=int, default=2304)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines = Original(binary), random.Random(a.seed), []
    o.cpu.ctl_flush_tb()
    tally = dict.fromkeys(("gifts", "gifts of a wonder", "nothing given", "groups changed", "enabling that changed nothing"), 0)
    text = lambda row: ",".join(map(str, row))
    for _ in range(a.count):
        case = bestow_case(rng)
        built, wonders, after, seed = run(o, "bestow", case)
        tally["gifts"] += bool(after)
        tally["gifts of a wonder"] += wonders != tuple(case["wonders"])
        tally["nothing given"] += not after
        cities = "+".join(f"{owner}:{size}:{alive}:{'/'.join(map(str, b)) or '-'}" for owner, size, b, alive in case["cities"])
        lines.append("\t".join(("bestow", json.dumps(case["text"]), str(case["alive"]), text(case["parties"]), cities, text(case["wonders"]), str(case["seed"]),
                                text(built), text(wonders), "+".join(map(text, after)) or "-", str(seed))))
    for _ in range(a.count):
        case = enable_case(rng)
        before = ["".join(map(str, row)) for row in case["table"]]
        table = run(o, "enable", case)
        tally["groups changed" if table != before else "enabling that changed nothing"] += 1
        lines.append("\t".join(("enable", json.dumps(case["text"]), str(case["alive"]), text(case["parties"]), text(case["leaders"]), text(case["groups"]),
                                text(before), text(table))))
    body = ("# bestow: event text (JSON), living civs, attacker,defender, cities owner:size:alive:buildings, wonders' cities, CRT seed -> building bytes "
            "of each city, wonders' cities, owner,improvement,city handed on, seed\n# enable: event text, living civs, attacker,defender, leader numbers, "
            "groups of the advances 0..19, table by leader -> table\n" + "\n".join(lines) + "\n")
    report = {"probe": "tools/event_gifts_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "contexts": len(lines), "seed": a.seed, "tally": tally,
              "not_tested": ["a running game", "what follows a completed improvement (0x4c8bae)", "the spaceship parts 36..38"],
              "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(body)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps(tally))


if __name__ == "__main__":
    main()
