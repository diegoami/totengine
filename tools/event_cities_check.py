#!/usr/bin/env python3
"""CITYPRODUCTION, CITYDESTROYED, ModifyReputation and a FLAG that stands where a trigger should (row 23), executed from the unpatched
civ2.bak under Unicorn.

Each context is an event file written here and read by the original's own parser 0x4d3e44. Then one of these runs, whole:

  built       0x5747e0(item, builder), which a city calls when it has completed a unit (its type) or an improvement (minus its number)
  destroyed   0x575bfe, which looks up the cities the events name, as after a load; then 0x5749f5(city slot), which the removal of a city calls
  reputation  the dispatcher 0x4d3ae8 with the handler 0x5755fc: both tables, the betrayals (civ +0x1e) and the attitudes (+0x48)
  flag        the seven routines of a round's start over a file with FLAG as a trigger

Out come the events handed to the dispatcher and the tables. Replaced: what tools/event_words_check.py replaces for the parser. The
vectors hold texts written by this file and numbers only.

  CIVTOT_HOME=... python3 tools/event_cities_check.py --report docs/evidence/event-cities.json \\
      --vectors docs/evidence/event-cities-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import event_words_check as words
from event_words_check import NAMES, UNITS, events

BUILT, FIND, DESTROYED, HUMANS = 0x5747E0, 0x575BFE, 0x5749F5, 0x60765B
CIV, STRIDE, CITIES, CITY_COUNT = 0x5F68A8, 3348, 0x5FD150, 0x607668
CIVS = NAMES["civ"]
TOWNS = ("Alpha", "Beta", "Gamma", "Beta", "Delta")
ROUND = ((0x575D9A, 0), (0x575E21, 0), (0x4D2DF7, 1), (0x4D2EFA, 1), (0x4D2FA6, 1), (0x4D306F, 0), (0x574C3E, 0))


class Original(words.Original):
    def dispatched(self):
        """The dispatcher refuses a one-time event that is spent; such a call is no run."""
        word = self.r(self.args(1)[0] + 4, "<I")
        if not (word & 0x40 and word & events.SPENT):
            super().dispatched()


def built_case(rng):
    a, item = rng.randrange(1, 8), rng.choice((rng.randrange(1, 12), -rng.randrange(1, 68)))
    blocks = []
    for number in range(rng.randint(1, 4)):
        it = rng.choice((item, item, rng.randrange(1, 12), -rng.randrange(1, 68)))
        what = f"unit={UNITS[it]}" if it > 0 else f"improvement={-it}"
        who = rng.choice((CIVS[a], "ANYBODY", "Anybody", CIVS[rng.randrange(1, 8)]))
        lines = rng.sample([f"builder={who}", what], 2)
        actions = events.money(1 << number, rng.choice(("Reds", "TriggerDefender", "TriggerReceiver")))
        blocks.append(events.event([["CITYPRODUCTION", *lines]], (["JUSTONCE"] if rng.random() < 0.4 else []) + actions))
    return {"text": "\n".join(blocks), "steps": [(rng.choice((item, item, rng.randrange(1, 12))), rng.choice((a, a, rng.randrange(1, 8)))) for _ in range(3)],
            "alive": rng.choice((0xFE, 0xFE, 0xFE & ~(1 << a)))}


def destroyed_case(rng):
    owners = [rng.randrange(8) for _ in TOWNS]
    blocks = []
    for number in range(rng.randint(1, 4)):
        slot = rng.randrange(len(TOWNS))
        name = rng.choice((TOWNS[slot], TOWNS[slot], TOWNS[slot].lower(), "Nowhere"))
        who = rng.choice((CIVS[owners[slot]], "ANYBODY", CIVS[rng.randrange(8)]))
        actions = events.money(1 << number, rng.choice(("Reds", "TriggerDefender")))
        blocks.append(events.event([["CITYDESTROYED", *rng.sample([f"city={name}", f"owner={who}"], 2)]], actions))
    order = list(range(len(TOWNS)))
    rng.shuffle(order)
    return {"text": "\n".join(blocks), "owners": owners, "steps": [(s,) for s in (*order, *order[:3])], "alive": rng.choice((0xFF, 0xFF, 0xFE, rng.randrange(256)))}


def reputation_case(rng):
    a, d = rng.sample(range(1, 8), 2)
    who, whom = (rng.choice((CIVS[a], CIVS[d], CIVS[rng.randrange(1, 8)], "TriggerAttacker", "TriggerDefender")) for _ in "ab")
    number = rng.choice((0, 0, 1, 7, 8, 50, 100, 127, 200, 255, 300))
    lines = [f"who={who}", f"betray={number}"] if rng.random() < 0.5 else [f"who={who}", f"whom={whom}", f"modifier={number}"]
    text = events.event([["CITYTAKEN", "city=ANYCITY", "attacker=ANYBODY", "defender=ANYBODY"]], ["ModifyReputation", *lines])
    return {"text": text, "steps": [(a, d)], "alive": rng.choice((0xFF, 0xFF, rng.randrange(256))),
            "betrayals": [rng.choice((0, 1, 5, 250)) for _ in range(8)], "attitudes": [[rng.choice((0, 50, 100, 250)) for _ in range(8)] for _ in range(8)]}


def play(o, kind, case):
    assert o.parse(case["text"]), case["text"]
    o.w(events.ALIVE, case["alive"], "<B")
    o.w(HUMANS, 2, "<B")
    out = []
    if kind == "destroyed":
        o.w(CITY_COUNT, len(TOWNS), "<h")
        for i, (name, owner) in enumerate(zip(TOWNS, case["owners"])):
            raw = bytearray(92)
            raw[10] = owner
            raw[34:34 + len(name)] = name.encode()
            struct.pack_into("<I", raw, 86, 500 + i)
            o.cpu.mem_write(CITIES + 92 * i, bytes(raw))
        o.call(FIND, this=events.EVENTS)
    if kind == "reputation":
        for c in range(8):
            o.w(CIV + STRIDE * c + 0x1E, case["betrayals"][c], "<B")
            o.cpu.mem_write(CIV + STRIDE * c + 0x48, bytes(case["attitudes"][c]))
    for step in case["steps"]:
        o.log = []
        if kind == "built":
            o.call(BUILT, *step, this=events.EVENTS)
        elif kind == "destroyed":
            o.call(DESTROYED, *step, this=events.EVENTS)
        else:
            record, = o.records
            o.w(record + 0x1C, step[0])
            o.w(record + 0x20, step[1])
            o.call(events.DISPATCH, record, this=events.EVENTS)
        spent = [bool(o.r(p + 4, "<I") & 0x40) for p in o.records]
        out.append(([i for i, *_ in o.log], [o.r(events.GOLD + events.CIV * c) for c in range(1, 8)], spent))
    tables = None
    if kind == "reputation":
        tables = ([o.r(CIV + STRIDE * c + 0x1E, "<B") for c in range(8)], [list(o.cpu.mem_read(CIV + STRIDE * c + 0x48, 8)) for c in range(8)])
    return out, tables


def flag(o):
    """FLAG where a trigger should stand, as Midgard writes it twice: what the parser keeps, and what runs in the rounds 1..40."""
    text = "\n".join(["@INITFLAG", events.event([["TURN", "turn=1"]], [*("FLAG", "flag=22", "state=on"), *events.money(1, "Reds")]),
                      events.event([["FLAG", "flag=22", "state=on"]], events.money(2, "Reds")), events.event([["TURN", "turn=2"]], events.money(4, "Reds"))])
    assert o.parse(text)
    o.w(events.ALIVE, 0xFF, "<B")
    kinds, ran = [o.r(p) for p in o.records], []
    for turn in range(1, 41):
        o.log = []
        for routine, takes in ROUND:
            o.call(routine, *([turn] if takes else []), this=events.EVENTS)
        ran += [(turn, i) for i, *_ in o.log]
    return {"trigger words of the records": kinds, "events that ran, (turn, record)": ran}


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=600, help="contexts of each kind")
    p.add_argument("--seed", type=int, default=2303)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, tally = Original(binary), random.Random(a.seed), [], {}
    flat = lambda rows: "/".join(",".join(map(str, r)) for r in rows)
    for kind, make in (("built", built_case), ("destroyed", destroyed_case), ("reputation", reputation_case)):
        acted = 0
        for _ in range(a.count):
            case = make(rng)
            out, tables = play(o, kind, case)
            acted += any(r for r, *_ in out)
            if kind == "destroyed":
                assert all(all(s) for *_, s in out)                      # the parser marks each as a one-time event
            extra = "-"
            if kind == "destroyed":
                extra = ",".join(map(str, case["owners"]))
            if kind == "reputation":
                extra = "|".join((flat([case["betrayals"]]), flat(case["attitudes"]), flat([tables[0]]), flat(tables[1])))
            lines.append("\t".join((kind, json.dumps(case["text"]), str(case["alive"]), extra, " ".join(
                f"{','.join(map(str, s))}:{','.join(map(str, r)) or '-'}:{','.join(map(str, g))}" for s, (r, g, _) in zip(case["steps"], out)))))
        tally[kind] = {"contexts": a.count, "contexts in which an event ran": acted}
    flags = flag(Original(binary))
    body = ("# kind\tevent text (JSON)\tliving civs (bits)\tcity owners, or betrayals|attitudes before|betrayals|attitudes after\tsteps: item,builder "
            "or city slot or attacker,defender:events that ran:treasuries of civs 1..7 after\n" + "\n".join(lines) + "\n")
    report = {"probe": "tools/event_cities_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "contexts": len(lines), "seed": a.seed, "tally": tally,
              "FLAG as a trigger": flags,
              "static": ["0x4c663b and 0x4c815e call `built` inside a city's production, at the completion; 0x4ecb06 from a menu",
                         "0x4348f8 calls `destroyed` in the removal of a city, whatever removes it, after its slot is dead"],
              "not_tested": ["a running game"], "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(body)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({"tally": tally, "flag": flags}))


if __name__ == "__main__":
    main()
