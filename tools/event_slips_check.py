#!/usr/bin/env python3
"""What the original makes of event files with slips of their authors. Its own parser 0x4d3e44, civ2.bak under Unicorn.

It goes through the file line by line and knows only whether it stands behind @IF, @THEN or @ENDIF. So
* @IF begins an event wherever it stands: after an event without its @ENDIF or its @THEN, after another @IF, after @AND;
* without @THEN the actions are passed over, and the event does nothing; a further trigger takes the place of the first;
* `locations` takes ten lines at most (0x4d7fc4..0x4d81b6), blank ones and remarks among them, and whatever words they hold.
  A line that begins with a number is a place, kept under the number of its line; `endlocations` ends the list. Afterwards as
  many places count as there were, from the first on: with a blank line between them the last is left out and one is 0,0;
* the halves of an @AND are joined at the line behind @ENDIF, a blank one mostly. Without an @ENDIF, or with the next @IF right
  behind it, they never are, and the event never happens (0x575cbe asks the first half for a mark that it does not get);
* the parameters of CREATEUNIT, its list among them, count until it has its unit, owner, veteran, home city and a place. What
  stands behind is passed over, `count=` too;
* a place such as 33.123 is 33 and 0; InCapital stands for a list, and one behind it is passed over;
* @THEN behind @ENDIF, where "IF" is written for "@IF", goes on with the event before (not tried behind an @AND,
  whose halves then differ);
* an event holds one action of a kind: a second CREATEUNIT is written over the first.

Each context is a file written here, of events with and without such slips. Out comes every record: its trigger, its actions
and its places. A file that the original refuses is noted as refused. Records without a trigger (an @IF alone) are left out.

  CIVTOT_HOME=... python3 tools/event_slips_check.py --report docs/evidence/event-slips.json --vectors docs/evidence/event-slips-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
from collections import Counter
from pathlib import Path

import event_words_check as words
import no_schism_check as events

TRIGGERS = {0x4: "TURN", 0x40: "RANDOMTURN", 0x20: "SCENARIOLOADED", 0x100: "RECEIVEDTECHNOLOGY", 0x8: "TURNINTERVAL"}
ACTIONS = {0x1: "TEXT", 0x4: "CREATEUNIT", 0x8: "CHANGEMONEY", 0x40: "JUSTONCE"}
PLACES, COUNT, UNITS = 0xB8, 0xFE, 0x100


def trigger(rng):
    kind = rng.choice(("TURN", "TURN", "RANDOMTURN", "SCENARIOLOADED", "RECEIVEDTECHNOLOGY", "TURNINTERVAL"))
    more = {"TURN": [f"turn={rng.randrange(1, 90)}"], "RANDOMTURN": [f"denominator={rng.randrange(1, 90)}"], "SCENARIOLOADED": [],
            "RECEIVEDTECHNOLOGY": ["receiver=" + events.CIVS[1], f"technology={rng.randrange(90)}"], "TURNINTERVAL": [f"interval={rng.randrange(1, 90)}"]}
    return [kind, *more[kind]]


def places(rng, seen):
    count = rng.choice((1, 2, 3, 5, 8, 10, 11, 14))
    lines = [f"{2 * rng.randrange(1, 40)}{rng.choice(',,,,,,,,.')}{2 * rng.randrange(1, 40)}" + rng.choice(("", "", " ;here")) for _ in range(count)]
    if rng.random() < 0.15:
        seen["InCapital, with a list behind it or without"] += 1
        return ["InCapital", *(["locations", *lines, "endlocations"] if rng.random() < 0.7 else [])]
    if rng.random() < 0.3:
        for _ in range(rng.randint(1, 3)):
            lines.insert(rng.randrange(len(lines) + 1), rng.choice(("", ";a remark", "  ")))
        seen["lists with blank lines or remarks"] += 1
    slip = rng.random()
    end = [] if slip < 0.2 else ["endlocation"] if slip < 0.3 else ["endlocations"]
    seen["lists without their end"] += end != ["endlocations"]
    seen["lists of more than ten"] += count > 10
    return ["locations", *lines, *end]


def action(rng, seen):
    kind = rng.choice(("money", "money", "unit", "unit", "text"))
    if kind == "money":
        return events.money(rng.randrange(1, 999), events.CIVS[1])
    if kind == "text":
        return ["TEXT", "A word", "ENDTEXT"]
    given = [f"unit={words.UNITS[rng.choice((3, 5, 9))]}", f"owner={events.CIVS[1]}", "veteran=no", "homecity=none"]
    before = rng.choice((4, 4, 4, 3, 2))
    more = [f"count={rng.randint(2, 9)}"] if rng.random() < 0.4 else []
    late = rng.random() < 0.5
    seen["count= behind the list"] += bool(more and late)
    seen["lists before other parameters"] += before < 4
    return ["CREATEUNIT", *given[:before], *([] if late else more), *places(rng, seen), *given[before:], *(more if late else [])]


def an_event(rng, seen):
    lines = ["@IF"]
    if rng.random() < 0.06:
        lines.append("@IF")
        seen["@IF twice"] += 1
    lines += trigger(rng)
    if rng.random() < 0.15:
        lines.append("@AND")
        if rng.random() < 0.2:
            lines.append("@IF")
            seen["@IF after @AND"] += 1
        lines += trigger(rng)
    slip = rng.random()
    if slip < 0.08:
        seen["no @THEN"] += 1
    else:
        lines.append("@THEN@THEN" if slip < 0.12 else "@THEN")
        seen["@THEN@THEN"] += slip < 0.12 and slip >= 0.08
    if rng.random() < 0.3:
        lines.append("JUSTONCE")
    for _ in range(rng.randint(1, 3)):
        lines += action(rng, seen)
    if rng.random() < 0.08:
        seen["no @ENDIF"] += 1
    else:
        lines.append("@ENDIF")
    if rng.random() < 0.05 and "@AND" not in lines:
        # "IF" for "@IF": the actions go to the event before.
        seen["IF without its mark"] += 1
        lines += ["", "IF", *trigger(rng), "@THEN", *action(rng, seen), "@ENDIF"]
    # The original joins the halves of an @AND at the line behind @ENDIF, if that is no @-word.
    blank = rng.choice((0, 1, 1, 1, 2))
    seen["no line behind the event"] += not blank
    return lines + [""] * blank


def records(o):
    out = []
    for record in o.records:
        what, does, bits = (o.r(record + k, "<I") for k in (0, 4, 8))
        if not what or what not in TRIGGERS:
            assert not what, hex(what)
            continue
        assert not does & ~sum(ACTIONS), hex(does)
        count = o.r(record + COUNT, "<B") if does & 4 else 0
        at = [tuple(o.r(record + PLACES + 6 * k + n, "<h") for n in (0, 2)) for k in range(count)]
        units = o.r(record + UNITS, "<b") if does & 4 else 0
        out.append((TRIGGERS[what], "1" * bool(bits & 0x10000000) + "2" * bool(bits & 0x40000000) or "-",
                    "+".join(name for bit, name in ACTIONS.items() if does & bit) or "-", ";".join(f"{x},{y}" for x, y in at) or "-", str(units)))
    return out


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=1500)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    args = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, seen = words.Original(binary), random.Random("event slips"), [], Counter()
    for _ in range(args.count):
        slips = Counter()
        text = "\n".join(line for _ in range(rng.randint(2, 5)) for line in an_event(rng, slips))
        taken = o.parse(text)
        seen["files"] += 1
        seen["refused"] += not taken
        if taken:
            seen.update(slips)
            seen["events"] += len(records(o))
        out = " ".join("/".join(r) for r in records(o)) if taken else "refused"
        lines.append(text.replace("\n", "|") + "\t" + (out or "-"))
    body = ("# text -> every event: trigger/half of an @AND (1, 2; 12 for the middle one of three) or -/actions/places/count= of CREATEUNIT (1 if none is named, 0 without the action). In a text | ends a line.\n" + "\n".join(lines) + "\n")
    report = {"source": "native probe", "binary_sha256": hashlib.sha256(binary).hexdigest(), "declaration": " ".join(__doc__.split()),
              "seen": dict(sorted(seen.items())), "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    if args.vectors:
        args.vectors.write_text(body)
    if args.report:
        args.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps(report["seen"], indent=1))


if __name__ == "__main__":
    main()
