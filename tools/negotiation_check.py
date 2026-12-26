#!/usr/bin/env python3
"""NEGOTIATION (#870): what the trigger decides, executed from the unpatched civ2.bak under Unicorn.

The evaluator 0x4d3450(talker, listener) answers 1 when the two may talk and 0 when an event forbids it. Four places ask it
and nothing else in the program does (static): the list of civs a person may talk to (0x4274c0), the choice from that list
(0x4279fc), the window of a talk (0x45049b) and the meeting of two civs (0x526b15).

* `gate`   event files written here, read by the original's own parser 0x4d3e44; then the evaluator for a few pairs in a row:
           the answer, the event handed to the dispatcher 0x4d3ae8, the treasuries. Replaced: what no_schism_check.py replaces.
* `places` each of the four places, from the question to where its two ways part, for a pair with and a pair without a clause.
* `meet`   the whole meeting 0x526aca(a, b) in the harness of civ_talks_check.py, three times on one state: without events, with
           a clause for another pair, with a clause for this pair. The second must do what the first does; the third nothing.
* `plea`   0x44b355(ally, foe), whole: an ally of the person attacks or is attacked and asks for help. It runs with clauses that
           forbid the person and the ally to talk, both ways. Replaced: the audience 0x449032 (granted), the boxes (named, and
           answered "no"), names, notices and the treaty calls after the boxes.

The vectors hold texts written by this file and numbers only.

  CIVTOT_HOME=... python3 tools/negotiation_check.py --report docs/evidence/negotiation.json \\
      --vectors docs/evidence/negotiation-vectors.txt
"""
import argparse
import copy
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import event_money_check                                                # names civ 0 as the engine does
import no_schism_check as events
import civ_talks_check as talks
from map_transit_check import STACK

GATE, CIV, HUMANS, LEADER, ON = 0x4D3450, 3348, 0x60765B, 0x5F68AE, 0x5D0A0C
RECORDS, KEEP = 0x8F0000, 0x118                                         # clauses in the talks harness, in a page of their own
NAMES = events.CIVS
FRAME = 0x10C000
# place: (from, where the talk goes on, where it does not)
PLACES = {"the list of civs to talk to": (0x4274A6, 0x4274D2, 0x4273CA), "a civ chosen from the list": (0x4279E2, 0x427A1B, 0x427E96),
          "the window of a talk": (0x450421, 0x4504B7, 0x454386), "a meeting": (0x526ACA, 0x526B27, 0x52877C)}
BOXES = {0x5CF7D8: "PEACENOBETRAY", 0x5D0300: "DEMANDHELP", 0x5D030C: "HELPBONUS", 0x5D0318: "DIDNTHELP"}


def clause(talker, listener, kinds=("HumanOrComputer", "HumanOrComputer")):
    return ["NEGOTIATION", f"talker={talker}", f"talkertype={kinds[0]}", f"listener={listener}", f"listenertype={kinds[1]}"]


def masked(talkers, listeners):
    return ["NEGOTIATION", f"talkermask=0b{talkers:032b}", f"listenermask=0b{listeners:032b}"]


def name_case(rng, pairs, leaders):
    blocks = []
    for number in range(rng.randint(1, 5)):
        a, b = rng.choice(pairs) if rng.random() < 0.7 else rng.sample(range(8), 2)
        other = lambda civ: rng.choice((NAMES[civ],) * 5 + ("ANYBODY", "Anybody", NAMES[rng.randrange(1, 8)], "ANYONE", "Nobody Here"))
        kind = lambda: rng.choice(("HumanOrComputer", "HumanOrComputer", "humanorcomputer", "Human", "Computer"))
        if rng.random() < 0.3:
            mask = lambda civ: rng.choice((1 << leaders[civ], rng.randrange(1 << 21), rng.randrange(1 << 21) | 1 << leaders[civ]))
            trigger = masked(mask(a), mask(b))
        else:
            trigger = clause(other(a), other(b), (kind(), kind()))
        if rng.random() < 0.1:
            trigger = rng.choice((events.TURN, events.killed("ANYBODY")))
        triggers = [trigger]
        if rng.random() < 0.08:
            triggers.insert(rng.randrange(2), rng.choice((events.TURN, clause(NAMES[a], NAMES[b]))))
        actions = rng.choice(([], [], events.money(1 << number, rng.choice(("Reds", "Blues", "TriggerAttacker", "TriggerDefender")))))
        if actions and rng.random() < 0.4:
            actions = ["JUSTONCE", *actions]
        blocks.append(events.event(triggers, actions))
    return "\n".join(blocks)


def gate_case(rng):
    leaders = [0, *rng.sample(range(21), 7)]
    pairs = [tuple(rng.sample(range(1, 8), 2)) for _ in range(2)]
    pairs += [(b, a) for a, b in pairs]
    asked = [rng.choice(pairs) for _ in range(3)]
    return {"text": name_case(rng, pairs, leaders), "leaders": leaders, "humans": rng.choice((0, 2, 2, 1 << rng.randrange(1, 8), 6)), "asked": asked}


def set_table(o, case):
    o.w(HUMANS, case["humans"], "<B")
    for civ, leader in enumerate(case["leaders"]):
        o.w(LEADER + CIV * civ, leader, "<h")


def ask(o, case):
    """After each question: the answer, the record handed on and whether it was refused, the treasuries."""
    assert o.parse(case["text"]), case["text"]
    set_table(o, case)
    out = []
    for a, b in case["asked"]:
        o.log = []
        answer = o.call(GATE, a, b, this=events.EVENTS)
        out.append((answer, list(o.log), [o.r(events.GOLD + CIV * c) for c in range(1, 8)]))
        assert (answer == 0) == bool(o.log) and len(o.log) <= 1, (case, out)        # a match and nothing else forbids
    return out


def named():
    """The cases the issue asks for, as Fall of Rome writes them, and a few that tell the rules apart."""
    base = {"leaders": [0, 3, 5, 7, 9, 11, 13, 15], "humans": 2}
    one = events.event([clause("Reds", "Blues")], [])
    return {
        "a matching clause without actions": {**base, "text": one, "asked": [(1, 2)]},
        "the same pair the other way round": {**base, "text": one, "asked": [(2, 1)]},
        "another pair": {**base, "text": one, "asked": [(1, 3)]},
        "no events": {**base, "text": "", "asked": [(1, 2)]},
        "a matching clause with an action": {**base, "text": events.event([clause("Reds", "Blues")], events.money(50, "Greens")), "asked": [(1, 2)] * 2},
        "a one-time clause, asked again when spent":
            {**base, "text": events.event([clause("Reds", "Blues")], ["JUSTONCE", *events.money(50, "Greens")]), "asked": [(1, 2)] * 3},
        "two matching clauses": {**base, "text": one + "\n" + events.event([clause("ANYBODY", "Blues")], events.money(50, "Greens")), "asked": [(1, 2)]},
        "Constantine's clause: anybody with anybody":
            {**base, "text": events.event([clause("ANYBODY", "ANYBODY")], []), "asked": [(1, 2), (3, 4)]},
        "masks: leader 3 with leader 5": {**base, "text": events.event([masked(1 << 3, 1 << 5)], []), "asked": [(1, 2), (2, 1), (1, 3)]},
    }


def places(o):
    """Where each place goes with and without a clause for the pair, and what it shows."""
    from unicorn.x86_const import UC_X86_REG_EBP
    o.boxes = []
    # The harness has answered the box already; its key now stands on top of the stack.
    o.hook(0x41B190, lambda *_: o.boxes.append(BOXES[o.r(o.cpu.reg_read(o.sp))]))
    here, out = [], {}
    for start, on, off in PLACES.values():
        for stop in (on, off):
            o.hook(stop, lambda *_, stop=stop: (here.append(stop), o.cpu.emu_stop()))
    o.cpu.ctl_flush_tb()
    for name, (start, on, off) in PLACES.items():
        for pair, text in (("a matching pair", events.event([clause("Reds", "Blues")], [])), ("another pair", events.event([clause("Reds", "Greens")], []))):
            for running in (1, 0):
                assert o.parse(text)
                set_table(o, {"humans": 2, "leaders": range(8)})
                o.w(ON, running)
                o.w(0x607648, 9, "<h")
                here.clear()
                o.boxes.clear()
                if start in (0x450421, 0x526ACA):                       # whole routines, with the pair as arguments
                    o.cpu.mem_write(STACK, struct.pack("<7i", 0x100000, 1, 2, 0, 0, 0, 0))
                    o.cpu.reg_write(o.sp, STACK)
                else:                                                   # fragments: the person at +8, the other at -0x14
                    o.cpu.reg_write(UC_X86_REG_EBP, FRAME)
                    o.cpu.reg_write(o.sp, FRAME - 0x800)
                    o.w(FRAME + 8, 1)
                    o.w(FRAME - 0x14, 2)
                o.cpu.emu_start(start, 0x100000, count=1_000_000)
                assert here and here[0] in (on, off), (name, here)
                forbidden = here[0] == off
                assert forbidden == (pair == "a matching pair" and running == 1), (name, pair, running)
                if running:
                    out[f"{name}, {pair}"] = "forbidden" + "".join(f", box {b}" for b in o.boxes) if forbidden else "goes on"
    return out


def meet(count, seed, binary):
    """The meeting on `count` states, three ways each."""
    from totctl import parse_rules_text
    o = talks.Original(binary, parse_rules_text(talks.RULES.read_text()))
    from unicorn import UC_HOOK_CODE
    o.cpu.mem_map(RECORDS, 0x1000)
    asked, rng = [], random.Random(seed)
    o.cpu.hook_add(UC_HOOK_CODE, lambda *_: asked.append((o.arg(0), o.arg(1))), begin=GATE, end=GATE)
    o.cpu.hook_add(UC_HOOK_CODE, lambda *_: o.back(0, 4), begin=events.DISPATCH, end=events.DISPATCH)
    o.cpu.ctl_flush_tb()
    seen = {"states": 0, "something happened without events": 0, "a call for help to the person": 0, "a person's window": 0}
    while seen["states"] < count:
        c = talks.relations(rng)
        a, b = talks.two(rng, c)
        talks.calm(rng, c, a, b)
        c["turn"] = max(1, c["turn"]) // 4 * 4 + (-a - b) % 4 or 4
        third = next(k for k in range(1, 8) if k not in (a, b))
        state, results = rng.getstate(), []
        for pairs in ((), ((a, third), (b, a), (third, b)), ((a, third), (a, b))):
            rng.setstate(state)
            asked.clear()

            def go():
                for i, (x, y) in enumerate(pairs):
                    raw = bytearray(KEEP)
                    struct.pack_into("<3I", raw, 0, 0x10, 0, 0x20000)
                    struct.pack_into("<ii", raw, 0x1C, x, y)
                    raw[0x2E], raw[0x2F] = 4, 4
                    struct.pack_into("<I", raw, events.NEXT, RECORDS + KEEP * (i + 1) if i + 1 < len(pairs) else 0)
                    o.cpu.mem_write(RECORDS + KEEP * i, bytes(raw))
                o.write(events.HEAD, RECORDS if pairs else 0, "<I")
                o.write(ON, 1 if pairs else 0, "<I")
                talks.called(o, talks.TALK, a, b, 0, 0, 0)
                o.write(events.HEAD, 0, "<I")
                o.write(ON, 0, "<I")
                return 0
            _, out = talks.run("talk", o, rng, copy.deepcopy(c), go)
            results.append(out)
            assert asked == ([(a, b)] if pairs else []), asked
        start = {k: v for k, v in results[2].items() if k not in ("answer", "rand")}
        assert results[0] == results[1], (results[0], results[1])
        assert not start and results[2]["rand"] == c["seed"] & 0xFFFFFFFF, results[2]
        seen["states"] += 1
        seen["something happened without events"] += len(results[0]) > 2
        border = results[0].get("border", "")
        seen["a call for help to the person"] += "plea" in border
        seen["a person's window"] += "window" in border
    return seen


def plea(o):
    """The ally's call for help with a clause that forbids the person and the ally to talk."""
    asked, boxes, asks = [], [], []
    o.hook(GATE, lambda *_: asked.append(o.args(2)))
    o.hook(0x449032, lambda *_: (asks.append("an audience"), o.back(1)))
    o.hook(0x40CF90, lambda *_: (boxes.append(BOXES[o.args(1)[0]]), o.back(0)))
    for address in (0x40CEF0, 0x41B080, 0x447160, 0x454CC7, 0x4493D4):
        o.hook(address, lambda *_: o.back(0))
    o.cpu.ctl_flush_tb()
    text = "\n".join(events.event([clause(x, y)], []) for x, y in (("Reds", "Blacks"), ("Blacks", "Reds")))
    assert o.parse(text)
    set_table(o, {"humans": 2, "leaders": range(8)})
    answers = [o.call(GATE, *pair, this=events.EVENTS) for pair in ((1, 6), (6, 1), (6, 5))]
    asked.clear()
    o.w(ON, 1)
    o.w(0x67A6E0, 1)                                                     # the person: civ 1; the ally 6; the foe 5
    for x, y, bits in ((1, 6, 0xD), (6, 1, 0xD), (1, 5, 1), (5, 1, 1), (6, 5, 0x2001), (5, 6, 0x2001)):
        o.w(0x5F68C8 + CIV * x + 4 * y, bits, "<I")
    o.w(events.GOLD + CIV * 6, 5000)
    o.w(0x5F6910 + CIV * 6, 3, "<h")                                     # its cities, and the soldiers on landmass 1
    o.w(0x5F6E70 + CIV * 6 + 1, 5, "<B")
    o.w(0x5F6A70 + CIV * 6 + 2, 1, "<h")
    o.w(0x5F6C70 + CIV * 5 + 2, 9, "<h")
    o.call(0x44B355, 6, 5)
    assert not asked and boxes[:1] == ["DEMANDHELP"], (asked, boxes)
    return {"the evaluator's answers for (person, ally), (ally, person), (ally, foe)": answers, "questions to the evaluator during the call": len(asked),
            "shown": asks + boxes}


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=1000)
    p.add_argument("--meetings", type=int, default=400)
    p.add_argument("--seed", type=int, default=870)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, answers = events.Original(binary), random.Random(a.seed), [], {}
    o.cpu.ctl_flush_tb()
    tally = dict.fromkeys(("questions", "forbidden", "forbidden by a clause whose actions are spent", "forbidden without any action"), 0)
    cases = [*named().items(), *((None, gate_case(rng)) for _ in range(a.count))]
    for name, case in cases:
        out = ask(o, case)
        if name:
            answers[name] = ["forbidden" if not answer else "allowed" for answer, _, _ in out]
        blocks = case["text"].count("@IF")
        for answer, log, _ in out:
            tally["questions"] += 1
            tally["forbidden"] += answer == 0
            tally["forbidden by a clause whose actions are spent"] += bool(log and log[0][1] == "refused")
            tally["forbidden without any action"] += answer == 0 and "CHANGEMONEY" not in case["text"]
        lines.append("\t".join([json.dumps(case["text"]), ",".join(map(str, case["leaders"])), str(case["humans"]), str(blocks),
                                " ".join(f"{x},{y}:{answer}:{log[0][1] if log else '-'}:{','.join(map(str, gold))}"
                                         for (x, y), (answer, log, gold) in zip(case["asked"], out))]))
    where, fresh = places(events.Original(binary)), events.Original(binary)
    help_ = plea(fresh)
    met = meet(a.meetings, a.seed, binary)
    body = ("# event text (JSON)\tleader numbers of civs 0..7\thumans (bits)\tevents\tquestions talker,listener:answer(0 forbidden):"
            "actions(run, refused, - no match):treasuries of civs 1..7 after\n" + "\n".join(lines) + "\n")
    report = {"probe": "tools/negotiation_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "contexts": len(lines), "seed": a.seed,
              "named_cases": answers, "tally": tally, "places": where, "meetings": met, "an ally calls for help": help_,
              "static": ["the parser sets bit 0x20000 of record word +8 for every NEGOTIATION (0x4d5122); the evaluator answers 0 for a match that has it",
                         "0x4d3450 is called from 0x4274c0, 0x4279fc, 0x45049b and 0x526b15 alone, each time only while events are on (0x5d0a0c)",
                         "never asked: a computer civ's turn to speak 0x529fbd, its demands 0x52b2a4 and an ally's call for help 0x44b355",
                         "in a network game between persons the evaluator also tries the pair the other way round (0x4d3662)"],
              "not_tested": ["a running game", "network games", "the Negotiator action, which changes the masks"],
              "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(body)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({k: report[k] for k in ("named_cases", "tally", "places", "meetings", "an ally calls for help")}, indent=1))


if __name__ == "__main__":
    main()
