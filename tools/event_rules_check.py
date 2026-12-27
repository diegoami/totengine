#!/usr/bin/env python3
"""CHECKFLAG with technology= and DELAY with Randomize, executed from the unpatched civ2.bak under Unicorn.

Each context of kind F is an Events.txt body written here: some CHECKFLAG events with a civ or a wildcard, a flag or a mask, a
threshold or a count, a state, and mostly a technology. The original's own parser 0x4d3e44 reads it, the flag words of the
civs are laid down, and its evaluator 0x574c3e runs; every event that acts gives its number in gold to the civ the trigger
hands on. Who knows which advance comes from a table (0x49c820 is replaced by it). Out come the events that act, with that civ.

Kind D is an event with DELAY: the parser draws `rand() % delay` once where `randomize` stands before the delay= line, and
keeps the whole delay where it stands behind it. Out comes the delay in the record, for a state of the C runtime's generator.

The report adds a NEGOTIATION whose action is MAKEAGGRESSION on ANYBODY: the talk is forbidden and no war begun.

  CIVTOT_HOME=... python3 tools/event_rules_check.py [--check]
"""
import argparse
import hashlib
import json
import os
import random
import sys
from collections import Counter
from pathlib import Path

import event_words_check as words
import no_schism_check as events

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
REPORT, VECTORS = EVIDENCE / "event-rules.json", EVIDENCE / "event-rules-vectors.txt"
CHECK, ASK, CRT, DELAY = 0x574C3E, 0x4D3450, 0x5E2590, 0xF6
ADVANCES = (0, 7, 44, 95, 99)


class Original(words.Original):
    known = {}

    @property
    def knowing(self):
        """Who knows the advance the replaced 0x49c820 is asked for: words.Original answers from this mask."""
        return self.known.get(self.args(2)[1], 0)

    @knowing.setter
    def knowing(self, _):
        pass


def flags_case(rng):
    blocks = []
    for number in range(rng.randint(1, 4)):
        civ = rng.choice((events.CIVS[rng.randrange(8)], events.CIVS[rng.randrange(1, 8)], events.CIVS[rng.randrange(1, 8)], "Everybody", "Somebody"))
        lines = ["CHECKFLAG", f"who={civ}"]
        if rng.random() < 0.8:
            lines.append(f"technology={rng.choice(ADVANCES)}")
        if rng.random() < 0.5:
            lines.append(f"flag={rng.randrange(4)}")
        else:
            lines.append(f"mask=0b{rng.randrange(1, 16):032b}")
            if rng.random() < 0.6:
                lines.append(f"{rng.choice(('threshold', 'count'))}={rng.randint(1, 4)}")
        lines.append(f"state={rng.choice(('on', 'off', 'set', 'clear'))}")
        blocks.append(events.event([lines], events.money(number + 1, "TriggerAttacker")))
    flags = [rng.randrange(16) for _ in range(8)]
    known = {a: rng.choice((0, 255, rng.randrange(256))) for a in ADVANCES}
    return "@INITFLAG\n" + "\n".join(blocks), flags, known


def run_flags(o, text, flags, known):
    assert o.parse(text), text
    o.log, o.known = [], known
    at = o.flags()
    for civ, word in enumerate(flags):
        o.w(at + 4 * civ, word)
    o.w(events.ALIVE, 0xFF, "<B")
    o.call(CHECK, this=events.EVENTS)
    first = len(o.records) - text.count("CHECKFLAG")          # @INITFLAG has a record of its own
    return [(record - first, attacker) for record, attacker, _ in o.log]


def run_delay(o, delay, before, state):
    lines = ["DELAY", *(["randomize"] if before else []), f"delay={delay}", *([] if before else ["randomize"]), *events.money(1, events.CIVS[1])]
    # The generator is set where the parser begins, for loading draws from it too.
    o.data = o.data[:CRT - o.window[0]] + state.to_bytes(4, "little") + o.data[CRT - o.window[0] + 4:]
    assert o.parse(events.event([events.killed("ANYBODY")], lines))
    return o.r(o.records[-1] + DELAY, "<h")


def build(binary):
    o, rng, lines, seen = Original(binary), random.Random("event rules"), [], Counter()
    for _ in range(1500):
        text, flags, known = flags_case(rng)
        acts = run_flags(o, text, flags, known)
        seen["CHECKFLAG contexts"] += 1
        seen["events that act"] += len(acts)
        o.known = dict.fromkeys(ADVANCES, 255)
        seen["contexts another way if everybody knew everything"] += run_flags(o, text, flags, o.known) != acts
        lines.append("\t".join(("F", ",".join(map(str, flags)), ",".join(f"{a}:{m}" for a, m in known.items()), text.replace("\n", "|"),
                                " ".join(f"{e}:{c}" for e, c in acts) or "-")))
    for _ in range(400):
        delay, before, state = rng.choice((0, 1, 2, 3, 5, 10, 40, rng.randrange(200))), rng.random() < 0.8, rng.randrange(1 << 32)
        got = run_delay(o, delay, before, state)
        roll = ((state * 214013 + 2531011) >> 16) & 0x7FFF
        assert got == ((roll % delay if delay > 1 else 0) if before else delay), (delay, before, state, got)
        seen["DELAY contexts"] += 1
        lines.append(f"D\t{delay}\t{int(before)}\t{state}\t{got}")
    talker, listener = events.CIVS[1], "ANYBODY"
    clause = ["NEGOTIATION", f"talker={talker}", "talkertype=HumanOrComputer", f"listener={listener}", "listenertype=HumanOrComputer"]
    wars = {}
    for whom in ("ANYBODY", events.CIVS[4]):
        assert o.parse(events.event([clause], ["MAKEAGGRESSION", f"who={talker}", f"whom={whom}"]))
        o.w(events.ALIVE, 0xFF, "<B")
        o.reached = []
        wars[whom] = {"may talk": o.call(ASK, 1, 2, this=events.EVENTS), "wars": len(o.reached)}
    assert list(wars.values()) == [{"may talk": 0, "wars": 0}, {"may talk": 0, "wars": 1}], wars
    body = ("# F flags-of-civs-0..7 advance:mask-of-civs-that-know text -> event:civ of every event that acts, in order\n"
            "# D delay= whether-randomize-stands-before-it state-of-rand -> the delay kept. In a text | ends a line.\n" + "\n".join(lines) + "\n")
    report = {"source": "native probe", "binary_sha256": hashlib.sha256(binary).hexdigest(), "declaration": " ".join(__doc__.split()),
              "seen": dict(seen), "NEGOTIATION with MAKEAGGRESSION, by whom": wars, "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    return json.dumps(report, indent=1) + "\n", body


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true", help="fail unless the committed files regenerate")
    a = p.parse_args()
    report, body = build((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes())
    for path, content in ((REPORT, report), (VECTORS, body)):
        if not a.check:
            path.write_text(content)
        elif path.read_text() != content:
            sys.exit(f"{path.name}: does not regenerate")
    print(json.loads(report)["seen"])


if __name__ == "__main__":
    main()
