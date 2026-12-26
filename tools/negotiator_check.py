#!/usr/bin/env python3
"""The scenario action Negotiator (row 23, after #870), executed from the unpatched civ2.bak under Unicorn.

Each context is an event file written here: NEGOTIATION clauses, with masks or names, and CITYTAKEN events that act with Negotiator.
The original's own parser 0x4d3e44 reads it. Then follow a few steps: an event is handed to the dispatcher 0x4d3ae8 with the two
parties its trigger would set, which runs the handler 0x5759da; or the evaluator 0x4d3450 is asked about a pair. After every step
the two words of each clause are read (+0x1c talkers, +0x20 listeners). Run unchanged: parser, dispatcher, handler, evaluator.
Replaced: what tools/no_schism_check.py replaces for the parser. The vectors hold texts written by this file and numbers only.

  CIVTOT_HOME=... python3 tools/negotiator_check.py --report docs/evidence/negotiator.json \\
      --vectors docs/evidence/negotiator-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
from pathlib import Path

import negotiation_check as talks
from negotiation_check import NAMES, clause, events, masked

NEGOTIATION, TALKERS, LISTENERS = 0x10, 0x1C, 0x20


def taken(number, *actions):
    return events.event([["CITYTAKEN", f"city=City {number}", "attacker=ANYBODY", "defender=ANYBODY"]], [x for a in actions for x in a])


def negotiator(who, kind, state):
    return ["Negotiator", f"who={who}", f"type={kind}", f"state={state}"]


def random_case(rng):
    leaders = [0, *rng.sample(range(21), 7)]
    a, b = rng.sample(range(1, 8), 2)
    names = rng.random() < 0.3
    blocks = []
    for _ in range(rng.randint(1, 3)):
        x, y = rng.choice(((a, b), (b, a), tuple(rng.sample(range(1, 8), 2))))
        if names and rng.random() < 0.7:
            word = lambda civ: rng.choice((NAMES[civ],) * 4 + ("ANYBODY", "Nobody Here"))
            blocks.append(events.event([clause(word(x), word(y), [rng.choice(("HumanOrComputer",) * 3 + ("Human", "Computer")) for _ in "ab"])], []))
        else:
            mask = lambda civ: rng.choice((1 << leaders[civ], rng.randrange(1, 1 << 21)))
            blocks.append(events.event([masked(mask(x), mask(y))], []))
    acts = rng.randint(1, 4)
    for number in range(acts):
        one = lambda: negotiator(rng.choice((NAMES[a], NAMES[a], NAMES[b], NAMES[b].lower(), NAMES[rng.randrange(1, 8)], "TriggerAttacker", "TriggerDefender",
                                             "TriggerReceiver")),
                                 rng.choice(("Talker", "Listener", "talker", "listener")), rng.choice(("Set", "Clear", "On", "Off", "set", "clear")))
        actions = [one()]
        if rng.random() < 0.15:
            actions.append(one())                                       # a record has room for one: the last counts
        if rng.random() < 0.25:
            actions.insert(0, ["JUSTONCE"])
        blocks.append(taken(number, *actions))
    order = list(range(len(blocks)))
    rng.shuffle(order)
    steps = []
    for _ in range(rng.randint(3, 7)):
        if rng.random() < 0.5:
            steps.append(("act", rng.randrange(acts), *rng.sample(range(1, 8), 2)))
        steps.append(("ask", *rng.choice(((a, b), (b, a), tuple(rng.sample(range(1, 8), 2))))))
    return {"text": "\n".join(blocks[i] for i in order), "leaders": leaders, "humans": rng.choice((0, 2, 1 << a, 6)), "steps": steps}


def named():
    """As the Roman Civil Wars writes it (made-up names; leader numbers 9 for the Reds, 0, 1, 5 and 13 for the others)."""
    masks = "\n".join((events.event([masked(1 << 9, 0x2023)], []), events.event([masked(0x2023, 1 << 9)], [])))
    base = {"leaders": [0, 9, 0, 1, 5, 13, 3, 4], "humans": 4}
    lift = "\n".join((masks, taken(0, negotiator("Reds", "Talker", "Clear")), taken(1, negotiator("Reds", "Listener", "Clear")),
                      taken(2, negotiator("Reds", "Talker", "Set")), taken(3, negotiator("Reds", "Listener", "Set"))))
    both = [("ask", 1, 2), ("ask", 2, 1)]
    return {
        "the ban, lifted for talkers, then for listeners": {**base, "text": lift, "steps": [*both, ("act", 0, 6, 7), *both, ("act", 1, 6, 7), *both]},
        "lifted and set again": {**base, "text": lift, "steps": [("act", 0, 6, 7), ("act", 1, 6, 7), ("act", 2, 6, 7), *both, ("act", 3, 6, 7), *both, ("ask", 1, 6)]},
        "a clause with names": {**base, "text": "\n".join((events.event([clause("Reds", "Blues")], []), taken(0, negotiator("Reds", "Talker", "Clear")))),
                                "steps": [("ask", 1, 2), ("act", 0, 6, 7), ("ask", 1, 2)]},
    }


def turns(o):
    """A TURN trigger with a line that is no part of it, as the Roman Civil Wars writes the events that lift its ban: the turns 0..25
    on which the evaluator 0x4d2df7(turn) hands it on, asked in order in one game."""
    out = {}
    for name, extra in (("turn=1", []), ("turn=1 and city=Rome", ["city=Rome"])):
        for first in (0, 2):
            assert o.parse(events.event([["Turn", "turn=1", *extra]], ["JUSTONCE", *negotiator("Reds", "Talker", "Clear")]))
            talks.set_table(o, {"humans": 2, "leaders": range(8)})
            ran = []
            for turn in range(first, 26):
                o.log = []
                o.call(0x4D2DF7, turn, this=events.EVENTS)
                ran += [turn for _, what in o.log if what == "run"]
            out[f"{name}, asked from turn {first}"] = ran
    return out


def play(o, case):
    assert o.parse(case["text"]), case["text"]
    talks.set_table(o, case)
    clauses = [p for p in o.records if o.r(p) == NEGOTIATION]
    acts = {}
    for record in o.records:
        if o.r(record) == 2:                                            # CITYTAKEN; its number is in its city's name
            name = bytes(o.cpu.mem_read(o.r(record + 0x10, "<I"), 8)).split(b"\0")[0].decode()
            acts[int(name.split()[1])] = record
    out = []
    for kind, *rest in case["steps"]:
        o.log = []
        if kind == "act":
            number, attacker, defender = rest
            o.w(acts[number] + TALKERS, attacker)
            o.w(acts[number] + LISTENERS, defender)
            o.call(events.DISPATCH, acts[number], this=events.EVENTS)
            answer = o.log[0][1]
        else:
            answer = str(o.call(talks.GATE, *rest, this=events.EVENTS))
        out.append((answer, [(o.r(p + TALKERS), o.r(p + LISTENERS)) for p in clauses]))
    return out


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=800)
    p.add_argument("--seed", type=int, default=2300)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, answers = events.Original(binary), random.Random(a.seed), [], {}
    o.cpu.ctl_flush_tb()
    tally = dict.fromkeys(("questions", "forbidden", "acts", "acts refused as spent", "acts that changed a clause", "answers the acts turned round"), 0)
    for name, case in [*named().items(), *((None, random_case(rng)) for _ in range(a.count))]:
        out = play(o, case)
        still = play(o, {**case, "steps": [s if s[0] == "ask" else ("ask", 0, 0) for s in case["steps"]]})
        if name:
            answers[name] = [f"{s[1]} to {s[2]}: " + ("forbidden" if r[0] == "0" else "allowed") if s[0] == "ask" else f"event {s[1]}" for s, r in zip(case["steps"], out)]
        before = still[0][1]
        for step, (answer, words), (plain, _) in zip(case["steps"], out, still):
            if step[0] == "ask":
                tally["questions"] += 1
                tally["forbidden"] += answer == "0"
                tally["answers the acts turned round"] += answer != plain
            else:
                tally["acts"] += 1
                tally["acts refused as spent"] += answer == "refused"
                tally["acts that changed a clause"] += words != before
            before = words
        steps = " ".join(":".join((step[0], ",".join(map(str, step[1:])), answer, "+".join(f"{x},{y}" for x, y in words)))
                         for step, (answer, words) in zip(case["steps"], out))
        lines.append("\t".join((json.dumps(case["text"]), ",".join(map(str, case["leaders"])), str(case["humans"]), steps)))
    stray = turns(o)
    assert stray == {"turn=1, asked from turn 0": [1], "turn=1, asked from turn 2": [22], "turn=1 and city=Rome, asked from turn 0": [1],
                     "turn=1 and city=Rome, asked from turn 2": [22]}, stray
    body = ("# event text (JSON)\tleader numbers of civs 0..7\thumans (bits)\tsteps: act:event,attacker,defender:run or refused:clauses, or "
            "ask:talker,listener:0 forbidden:clauses; clauses are talker word,listener word in file order\n" + "\n".join(lines) + "\n")
    report = {"probe": "tools/negotiator_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "contexts": len(lines), "seed": a.seed, "named_cases": answers,
              "tally": tally, "turns on which a one-time TURN event runs": stray, "static": ["the parser refuses a file with a mask of 0", "0x5759da: talker works on word +0x1c, listener on +0x20, of every record of trigger 0x10",
                                         "set ors 1 << leader number of `who`, clear ands its complement; clauses with names hold civ numbers there and are changed too"],
              "not_tested": ["a running game", "network games", "who=ANYBODY, whose leader number is read outside the civ table"],
              "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(body)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({"named": answers, "tally": tally}, indent=1))


if __name__ == "__main__":
    main()
