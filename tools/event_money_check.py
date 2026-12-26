#!/usr/bin/env python3
"""The scenario action ChangeMoney 0x4d1a81 (backlog row 12), executed from the unpatched civ2.bak under Unicorn.

Each context is an Events.txt body written here: one UNITKILLED event that pays somebody. The original's own
parser 0x4d3e44 reads it; the probe sets the two parties the trigger would (+0x1c, +0x20), the treasuries and
the byte of the living civs 0x60765a, then runs the dispatcher 0x4d3ae8 on the record. Out come the treasuries.

What it settles: both limits (0 and 30000) and which one a sum outside them takes, the width of the amount
(a signed word), and the receivers who get nothing. Run unchanged: the parser, the civ lookup 0x4d1240, the
number reader 0x52c190, the dispatcher and the action. Replaced: what tools/no_schism_check.py replaces for the
parser. The vectors hold texts written by this file and numbers only.

  CIVTOT_HOME=... python3 tools/event_money_check.py --report docs/evidence/event-money.json \\
      --vectors docs/evidence/event-money-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
from pathlib import Path

import no_schism_check as events

events.CIVS = ("Barbarians", *events.CIVS[1:])            # the engine's label of civ 0
ATTACKER, DEFENDER = 0x1C, 0x20
AMOUNTS = (0, 1, 50, 500, 5000, 10000, 29999, 30000, 30001, 32767, 32768, 40000, 65535, 65536, 70000)
GOLD = (0, 0, 1, 49, 50, 500, 9999, 20000, 25000, 29500, 29999, 30000, 30001, 31000, 45000, 90000, -1, -300, -20000)


def random_case(rng):
    amount = rng.choice(AMOUNTS) if rng.random() < 0.7 else rng.randrange(33000)
    amount *= rng.choice((1, 1, -1))
    receiver = rng.choice((*events.CIVS[1:], *events.CIVS[1:], "Barbarians", "Nobody Here",
                           "TriggerAttacker", "TriggerAttacker", "TriggerDefender", "TriggerDefender", "TriggerReceiver"))
    attacker, defender = rng.sample(range(8), 2)
    alive = 0xFE if rng.random() < 0.6 else rng.randrange(256) & 0xFE
    return {"amount": amount, "receiver": receiver, "attacker": attacker, "defender": defender, "alive": alive,
            "gold": [rng.choice(GOLD) for _ in range(8)]}


def text_of(case):
    return events.event([events.killed("ANYBODY")], events.money(case["amount"], case["receiver"]))


def run_case(o, case):
    assert o.parse(text_of(case))
    record, = o.records
    o.w(record + ATTACKER, case["attacker"])
    o.w(record + DEFENDER, case["defender"])
    o.w(events.ALIVE, case["alive"], "<B")
    for civ, gold in enumerate(case["gold"]):
        o.w(events.GOLD + events.CIV * civ, gold)
    o.call(events.DISPATCH, record, this=events.EVENTS)
    return [o.r(events.GOLD + events.CIV * c) for c in range(8)]


HEADER = "# amount receiver(_ for a space) attacker defender living_civs gold -> gold after\n"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=3000)
    p.add_argument("--seed", type=int, default=30000)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines = events.Original(binary), random.Random(a.seed), []
    o.cpu.ctl_flush_tb()
    names = ("paid in full", "stopped at 30000", "stopped at 0", "a payment on a debt that stays below 0 gives 30000",
             "a charge that leaves more than 30000 gives 0", "an amount beyond a signed word", "a dead civ gets nothing",
             "the barbarians get nothing", "nobody of that name")
    tally = dict.fromkeys(names, 0)
    for _ in range(a.count):
        case = random_case(rng)
        out = run_case(o, case)
        civ = {"TriggerAttacker": case["attacker"], "TriggerDefender": case["defender"], "TriggerReceiver": case["defender"],
               **{n: i for i, n in enumerate(events.CIVS)}}.get(case["receiver"])
        word = (case["amount"] + 0x8000 & 0xFFFF) - 0x8000
        others = [c for c in range(8) if c != civ]
        assert all(out[c] == case["gold"][c] for c in others)
        if civ is None or civ == 0 or not case["alive"] >> civ & 1:
            assert out == case["gold"], case
            tally["nobody of that name" if civ is None else "a dead civ gets nothing" if civ else "the barbarians get nothing"] += 1
        else:
            total = case["gold"][civ] + word
            tally["an amount beyond a signed word"] += word != case["amount"]
            if 0 <= total <= 30000:
                assert out[civ] == total
                tally["paid in full"] += 1
            else:
                assert out[civ] == (0 if word < 0 else 30000)
                tally["stopped at 30000" if total > 0 and word >= 0 else "stopped at 0" if total < 0 and word < 0
                      else names[3] if word >= 0 else names[4]] += 1
        join = lambda v: ",".join(map(str, v))
        lines.append(f"{case['amount']} {case['receiver'].replace(' ', '_')} {case['attacker']} {case['defender']} {case['alive']} "
                     f"{join(case['gold'])} -> {join(out)}")
    assert all(tally.values()), tally
    text = HEADER + "\n".join(lines) + "\n"
    report = {"probe": "tools/event_money_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "routines": {"parser": hex(events.PARSER), "dispatcher": hex(events.DISPATCH), "ChangeMoney": hex(events.MONEY)},
              "contexts": len(lines), "seed": a.seed, "tally": tally, "declaration": " ".join(__doc__.split()),
              "static": "0x4d1a81 is the only code of the event executor that writes a treasury (0x5f68aa), and 0x4d3d02 its only caller",
              "not_tested": ["an amount that is no number", "a running game"],
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps(tally, indent=0))


if __name__ == "__main__":
    main()
