#!/usr/bin/env python3
"""What the original makes of words in an event file that it does not know, and of a block without its @ENDIF.

The original's own parser 0x4d3e44 (unpatched civ2.bak under Unicorn) reads small files written here: an event with one known
action, and a foreign word before or after it, or in the trigger's place; and two events with something else where the first
one's @ENDIF should be. MOVEUNIT is run over a few units with its rectangle written in other ways. The words are those the scenarios of https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/scenarios-by-age.md hold, and the actions the original
knows, for comparison. Out comes, for each word, whether the file is taken and which bytes of the event's record differ from
those of the event without the word.

  CIVTOT_HOME=... python3 tools/event_misspelt_check.py [--check]
"""
import argparse
import hashlib
import json
import os
import sys
from pathlib import Path

import event_words_check as words
import move_unit_check as moves
import no_schism_check as events

REPORT = Path(__file__).resolve().parent.parent / "docs/evidence/event-misspelt.json"
SIZE = 0x120
POINTERS = (0x0C, 0x14, 0x18, 0x7C, 0x114, 0x118, 0x11C)  # where the parser put names, and the links: addresses, left out
CIVS = events.CIVS
MONEY = ["CHANGEMONEY", f"receiver={CIVS[1]}", "amount=5"]
# As the scenarios have them, with the lines that follow them there.
FOREIGN = {
    "MAKEAGRESSION": [f"who={CIVS[1]}", f"whom={CIVS[2]}"], "GIVETECHOLOGY": [f"receiver={CIVS[3]}", "technology=5"],
    "CREATEUINT": ["unit=Unit 5", f"owner={CIVS[2]}"], "CUSTONCE": [], "HASTRIGGERED": [], "NO BROADCAST": [], "ENDTEXT": [],
    "RANDOMTURN": ["denominator=5"], "CITYTAKEN": [], "UNITKILLED": [], "RECEIVEDTECHNOLOGY": ["technology=5"], "CITYPRODUCTION": [],
    "RANDOM": [], "^": [], "FLAG=1": [], "TURN": ["turn=5"], "UNIT=ANYUNIT": [], "receiver=TRIGGERDEFENDER": [],
}
KNOWN = {
    "JUSTONCE": [], "MAKEAGGRESSION": [f"who={CIVS[1]}", f"whom={CIVS[2]}"], "GIVETECHNOLOGY": [f"receiver={CIVS[3]}", "technology=5"],
    "DESTROYACIVILIZATION": [f"whom={CIVS[2]}"], "ENDGAMEOVERRIDE": [], "ENDGAME": ["endscreens=yes"],
}
TRIGGERS = {
    "NEGOCIATION": [f"talker={CIVS[1]}", "talkertype=HumanOrComputer", f"listener={CIVS[2]}", "listenertype=HumanOrComputer"],
    "TURNTURN=11": [], "TURN=20": [], "FLAG": [f"who={CIVS[1]}", "flag=3", "state=on"], "HASTRIGGERED": [],
}
RECTANGLES = {
    "one line": ["8,8,20,8,20,20,8,20"], "with blanks": ["8, 8, 20, 8, 20, 20, 8, 20"], "a corner a line": ["8,8", "20,8", "20,20", "8,20"],
    "two lines": ["8,8,20,8", "20,20,8,20"], "an empty line before it": ["", "8,8,20,8,20,20,8,20"],
}
ENDS = ("", "@ENDI", "@ENDIFY", "ENDIF", "@END")


class Parser(moves.Original):
    def records_of(self, text):
        """The records without their links, or None where the file is refused."""
        if not self.parse(text):
            return None
        out = []
        for record in self.records:
            raw = bytearray(self.cpu.mem_read(record, SIZE))
            for at in POINTERS:
                raw[at:at + 4] = bytes(4)
            out.append(bytes(raw))
        return out


def sent(o, killed, rectangle):
    """How many of three units in the rectangle, and three outside it, go."""
    units = [(x, y, 3, 2, 0xFF, 0, 1) for x, y in ((10, 10), (16, 10), (10, 16), (24, 10), (24, 24), (2, 2))]
    lines = ["MOVEUNIT", "unit=ANYUNIT", f"owner={CIVS[2]}", "maprect", *rectangle, "moveto", "30,20", "numbertomove=All"]
    case = {"text": events.event([killed], lines), "attacker": 1, "defender": 3, "alive": 255, "humans": 0, "units": units}
    return [slot for slot, *_ in o.run(case, False)]


def differs(plain, record):
    return [f"+{i:#x}" for i in range(SIZE) if plain[i] != record[i]]


def build(binary):
    o = Parser(binary)
    killed = events.killed("ANYBODY")
    plain, = o.records_of(events.event([killed], MONEY))
    whole = events.event([killed], MONEY)
    pair = o.records_of(whole + whole)
    actions, triggers, ends = {}, {}, {}
    for kind, table in (("foreign", FOREIGN), ("known", KNOWN)):
        for word, rest in table.items():
            places = {}
            for place, lines in (("before", [word, *rest, *MONEY]), ("after", [*MONEY, word, *rest])):
                got = o.records_of(events.event([killed], lines))
                places[place] = "refused" if got is None else differs(plain, got[0])
            actions[word] = {"kind": kind, **places}
    for word, rest in TRIGGERS.items():
        got = o.records_of(events.event([[word, *rest]], MONEY) + events.event([killed], MONEY))
        triggers[word] = "refused" if got is None else {
            "events": len(got), "trigger word": int.from_bytes(got[0][:4], "little"), "the next event is whole": got[1] == pair[1]}
    assert whole.count("@ENDIF\n") == 1
    for end in ENDS:
        got = o.records_of(whole.replace("@ENDIF\n", end and end + "\n") + whole)
        ends[end or "nothing"] = "refused" if got is None else {"events": len(got), "both whole": got == pair}
    for word, seen in actions.items():
        if seen["kind"] == "foreign":
            assert seen["before"] == seen["after"] == [], (word, seen)
        else:
            assert seen["before"] and seen["after"], (word, seen)
    assert all(t["trigger word"] == 0 and t["the next event is whole"] for t in triggers.values()), triggers
    assert all(e["events"] == 2 and e["both whole"] for e in ends.values()), ends
    rectangles = {name: len(sent(o, killed, lines)) for name, lines in RECTANGLES.items()}
    assert list(rectangles.values()) == [3, 3, 0, 0, 0], rectangles
    return {"source": "native probe", "binary_sha256": hashlib.sha256(binary).hexdigest(), "declaration": " ".join(__doc__.split()),
            "bytes changed by a word among the actions": actions, "a word in the trigger's place": triggers,
            "in the place of @ENDIF, another event after it": ends,
            "units MOVEUNIT sends, by how its rectangle is written": rectangles}


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true", help="fail unless the committed report regenerates")
    a = p.parse_args()
    report = json.dumps(build((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()), indent=1) + "\n"
    if not a.check:
        REPORT.write_text(report)
    elif REPORT.read_text() != report:
        sys.exit(f"{REPORT.name}: does not regenerate")
    print(f"{len(FOREIGN)} foreign words change nothing, {len(TRIGGERS)} foreign triggers never happen, {len(ENDS)} open blocks end")


if __name__ == "__main__":
    main()
