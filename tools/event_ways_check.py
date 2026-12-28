#!/usr/bin/env python3
"""The event actions TRANSPORT and DELAYPERFLAG, executed from the unpatched civ2.bak under Unicorn.

Each context is an Events.txt body written here; the original's own parser 0x4d3e44 reads it.

Kind T: one TRANSPORT with a unit, a mode (use, build, native), a state and one link, in any order; then its effect
0x567874 runs on the record. Out come the three words of the type, build +0x1e, use +0x20 and native +0x22, from random
ones, or `refused` where the parser does not take the file.

Kind P: a DELAYPERFLAG behind @INITFLAG, with random flags of the eight civs; then 0x5760d6 runs, twice where the
event happens again. Out come the delay in the record after each, and how often rand (0x5b11d0) was asked: its answer is an input.

Replaced: what tools/event_words_check.py replaces for the parser, and rand. The vectors hold texts written by this file
and numbers only.

  CIVTOT_HOME=... python3 tools/event_ways_check.py [--check]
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
REPORT, VECTORS = EVIDENCE / "event-ways.json", EVIDENCE / "event-ways-vectors.txt"
CHANGE_WAYS, PER_FLAG, RAND, DELAY, PENDING = 0x567874, 0x5760D6, 0x5B11D0, 0xF6, 0x100000
WORDS = (0x1E, 0x20, 0x22)


class Original(words.Original):
    answer = drawn = 0

    def __init__(self, binary):
        super().__init__(binary)
        self.hook(RAND, lambda *_: self.draw())
        self.cpu.ctl_flush_tb()

    def draw(self):
        self.drawn += 1
        self.back(self.answer)


def ways_case(rng):
    lines = [f"unit={rng.choice((words.UNITS[rng.choice((3, 7, 12, 40, 79))], words.UNITS[5], 'Nobody Here'))}",
             f"mode={rng.choice(('use', 'build', 'native', 'native', 'USE', 'walk'))}",
             f"state={rng.choice(('on', 'off', 'set', 'clear', 'Off', 'maybe'))}",
             f"type={rng.choice((0, 1, 2, 5, 15, 16, 40))}"]
    if rng.random() < 0.6:
        lines = [f"unit={words.UNITS[rng.randrange(80)]}", f"mode={rng.choice(('use', 'build', 'native'))}",
                 f"state={rng.choice(('on', 'off'))}", f"type={rng.randrange(16)}"]
    rng.shuffle(lines)
    if rng.random() < 0.05:
        lines.pop()
    return lines, [rng.choice((0, 0xFFFF, rng.randrange(1 << 16))) for _ in WORDS]


def run_ways(o, lines, before):
    if not o.parse(events.event([events.killed("ANYBODY")], ["TRANSPORT", *lines, *events.money(1, events.CIVS[1])])):
        return "refused"
    record = o.records[-1]
    named = o.r(record + 0x110, "<b")
    for unit in range(80):
        for at, word in zip(WORDS, before):
            o.w(words.TYPES + 40 * unit + at, word, "<H")
    o.call(CHANGE_WAYS, record, this=events.EVENTS)
    changed = [u for u in range(80) if [o.r(words.TYPES + 40 * u + at, "<H") for at in WORDS] != before]
    assert changed in ([], [named])
    return f"{named} " + ":".join(str(o.r(words.TYPES + 40 * named + at, "<H")) for at in WORDS)


def flag_case(rng):
    lines = [f"basedelay={rng.choice((0, 1, 5, 50, rng.randrange(200)))}", f"perflagdelay={rng.choice((0, 1, 2, 20, rng.randrange(60)))}",
             f"mask={rng.choice(('0x000003FF', '0b' + format(rng.randrange(1, 64), '032b'), hex(rng.randrange(1, 1 << 32))))}"]
    if rng.random() < 0.6:
        lines.insert(0, "randomize")
    flags = [rng.choice((0, 0, 1 << rng.randrange(10), rng.randrange(1 << 10), rng.randrange(1 << 32))) for _ in range(8)]
    return lines, flags, rng.randrange(1 << 15)


def run_flags(o, lines, flags, answer):
    text = "@INITFLAG\n" + events.event([events.killed("ANYBODY")], ["DELAYPERFLAG", *lines, *events.money(1, events.CIVS[1])])
    assert o.parse(text), text
    record = o.records[-1]
    at = o.flags()
    for civ, word in enumerate(flags):
        o.w(at + 4 * civ, word, "<I")
    o.answer, o.drawn, delays = answer, 0, []
    for _ in range(2):
        if o.r(record + 8, "<I") & PENDING:
            o.call(PER_FLAG, record, this=events.EVENTS)
        delays.append(o.r(record + DELAY, "<h"))
        for civ in range(8):                                # the flags of the second time are others
            o.w(at + 4 * civ, 0xFFFFFFFF, "<I")
    return f"{delays[0]}:{delays[1]} {o.drawn}"


def build(binary):
    o, rng, lines, seen = Original(binary), random.Random("event ways"), [], Counter()
    for _ in range(800):
        text, before = ways_case(rng)
        got = run_ways(o, text, before)
        seen["TRANSPORT contexts"] += 1
        seen["refused"] += got == "refused"
        lines.append("\t".join(("T", "|".join(text), ":".join(map(str, before)), got)))
    for _ in range(800):
        text, flags, answer = flag_case(rng)
        got = run_flags(o, text, flags, answer)
        seen["DELAYPERFLAG contexts"] += 1
        seen["with a draw"] += got.endswith("1")
        lines.append("\t".join(("P", "|".join(text), ":".join(map(str, flags)), str(answer), got)))
    body = ("# T lines-of-TRANSPORT build:use:native-before -> unit build:use:native-after, or refused\n"
            "# P lines-of-DELAYPERFLAG flags-of-civs-0..7 rand -> delay:delay-when-it-happens-again draws. In a text | ends a line.\n"
            + "\n".join(lines) + "\n")
    report = {"source": "native probe", "binary_sha256": hashlib.sha256(binary).hexdigest(), "declaration": " ".join(__doc__.split()),
              "seen": dict(seen), "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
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
