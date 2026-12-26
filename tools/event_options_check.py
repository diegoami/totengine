#!/usr/bin/env python3
"""The options of UNITKILLED and CITYTAKEN (row 23): Defender Only, Map= and UnitType=Spy, executed from the unpatched civ2.bak under
Unicorn.

Each context is an event file written here and read by the original's own parser 0x4d3e44. Then its evaluators are asked a few times:
0x4d32f7(type, killer, victim) with a civ on the move (0x607655) and a map (0x6762f8), or 0x4d399d(city, captor, victim, revolt).
Out come the events handed to the dispatcher 0x4d3ae8, in order. Run unchanged: parser, evaluators, the @AND gate and the dispatcher;
replaced: what tools/event_words_check.py replaces. The vectors hold texts written by this file and numbers only.

  CIVTOT_HOME=... python3 tools/event_options_check.py --report docs/evidence/event-options.json \\
      --vectors docs/evidence/event-options-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
from pathlib import Path

import event_words_check as words
from event_words_check import CITIES, CITY_NAME, NAMES, UNITS, events

KILLED, TAKEN, MOVER, MAP, LAST_MAP = 0x4D32F7, 0x4D399D, 0x607655, 0x6762F8, 0x6705AE
CIVS = NAMES["civ"]


def kill(unit, attacker, defender, *options):
    return ["UNITKILLED", *options, f"unit={unit}", f"attacker={attacker}", f"defender={defender}"]


def take(city, attacker, defender, *options):
    return ["CITYTAKEN", f"city={city}", *options, f"attacker={attacker}", f"defender={defender}"]


def file(triggers):
    return "\n".join(events.event([t], events.money(i + 1, "Greens")) for i, t in enumerate(triggers))


def random_case(rng):
    a, d = rng.sample(range(8), 2)
    unit, city = rng.randrange(1, 9), rng.randrange(len(CITIES))
    civ = lambda c: rng.choice((CIVS[c], CIVS[c], "ANYBODY", "ANYBODY", CIVS[rng.randrange(8)]))
    triggers = []
    for _ in range(rng.randint(1, 5)):
        if rng.random() < 0.5:
            options = [o for o, p in ((rng.choice(("Defender Only", "defender only")), 0.5), (f"map={rng.randrange(4)}", 0.3)) if rng.random() < p]
            triggers.append(kill(rng.choice((UNITS[unit], "ANYUNIT")), civ(a), civ(d), *options))
        else:
            options = [rng.choice(("unittype=Spy", "UnitType=spy"))] if rng.random() < 0.4 else []
            triggers.append(take(rng.choice((CITIES[city], "ANYCITY")), civ(a), civ(d), *options))
    asked, last = [], rng.choice((0, 0, 1, 3))
    for _ in range(rng.randint(2, 4)):
        if rng.random() < 0.5:
            asked.append(("kill", unit, a, d, rng.choice((a, d, d, rng.randrange(8))), min(last, rng.choice((0, 0, 0, 1, 3)))))
        else:
            asked.append(("take", city, a, d, rng.choice((0, 0, 1)), 0))
    return {"text": file(triggers), "last map": last, "asked": asked}


def named():
    one = lambda *options: file([kill(UNITS[3], "Reds", "Blues", *options)])
    town = lambda *options: take(CITIES[0], "ANYBODY", "ANYBODY", *options)
    storm, revolt = ("take", 0, 1, 2, 0, 0), ("take", 0, 1, 2, 1, 0)
    late = file([[*kill(UNITS[3], "Reds", "Blues"), "Defender Only"]])
    cases = {
        "Defender Only, the unit dies in its killer's turn": (one("Defender Only"), [("kill", 3, 1, 2, 1, 0)]),
        "Defender Only, it dies in its own turn": (one("Defender Only"), [("kill", 3, 1, 2, 2, 0)]),
        "Defender Only after the last of the three names, its own turn": (late, [("kill", 3, 1, 2, 2, 0)]),
        "without the option, its own turn": (one(), [("kill", 3, 1, 2, 2, 0)]),
        "map=2, on maps 0 and 2": (one("map=2"), [("kill", 3, 1, 2, 1, 0), ("kill", 3, 1, 2, 1, 2)]),
        "plain, Spy, plain: stormed, bribed": (file([town(), town("unittype=Spy"), town()]), [storm, revolt]),
        "Spy first in the file, plain: stormed, bribed": (file([town("unittype=Spy"), town()]), [storm, revolt]),
        "Spy last in the first event, as Midgard writes it, plain: stormed": (file([[*town(), "unittype=Spy"], town()]), [storm]),
    }
    out = {name: {"text": text, "last map": 3, "asked": asked} for name, (text, asked) in cases.items()}
    out["map=2 in a game of one map, on map 0"] = {"text": one("map=2"), "last map": 0, "asked": [("kill", 3, 1, 2, 1, 0)]}
    return out


def ask(o, case):
    image = bytearray(o.data)                                            # the parser asks how many maps there are
    image[LAST_MAP - o.window[0]] = case["last map"]
    o.data = bytes(image)
    assert o.parse(case["text"]), case["text"]
    out = []
    for kind, what, a, d, extra, where in case["asked"]:
        o.log = []
        if kind == "kill":
            o.w(MOVER, extra, "<b")
            o.w(MAP, where)
            o.call(KILLED, what, a, d, this=events.EVENTS)
        else:
            o.cpu.mem_write(CITY_NAME, CITIES[what].encode() + b"\0")
            o.call(TAKEN, CITY_NAME, a, d, extra, this=events.EVENTS)
        out.append([i for i, *_ in o.log])
    return out


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=1500)
    p.add_argument("--seed", type=int, default=2301)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, answers = words.Original(binary), random.Random(a.seed), [], {}
    tally = {"kills": 0, "captures": 0, "events run": 0}
    for name, case in [*named().items(), *((None, random_case(rng)) for _ in range(a.count))]:
        out = ask(o, case)
        if name:
            answers[name] = out
        for (kind, *_), ran in zip(case["asked"], out):
            tally["kills" if kind == "kill" else "captures"] += 1
            tally["events run"] += len(ran)
        lines.append("\t".join((json.dumps(case["text"]), str(case["last map"]), " ".join(
            f"{kind}:{','.join(map(str, rest))}:{','.join(map(str, ran)) or '-'}" for (kind, *rest), ran in zip(case["asked"], out)))))
    body = ("# event text (JSON)\tthe last map\tquestions: kill:unit type,killer,victim,civ on the move,map or take:city,captor,victim,revolt,0; "
            "then the events that ran, by number\n" + "\n".join(lines) + "\n")
    report = {"probe": "tools/event_options_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "contexts": len(lines), "seed": a.seed, "named_cases": answers,
              "tally": tally, "static": ["0x53fed3 is the only caller for a killed unit, 0x4b9afb and 0x53ddb6 for a captured city; the first of these two never says revolt",
                                         "0x4d39d0 tests UnitType=Spy on the first event of the file alone, whatever that event is, and then ends the search of a capture that is no revolt; "
                                         "the loop goes on at 0x4d39eb, behind the test",
                                         "the parser takes a trigger's lines until it has its three names (0x4d4468, 0x4d692e): an option after the third is passed over"],
              "not_tested": ["a running game"], "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(body)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({"named": answers, "tally": tally}, indent=1))


if __name__ == "__main__":
    main()
