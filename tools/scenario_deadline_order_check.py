#!/usr/bin/env python3
"""A scenario's deadline against the events of the same turn (#890), executed from the unpatched civ2.bak under Unicorn.

The original's main loop runs in one piece from its head 0x4743b8 to the first civ of the round 0x4745de, with an event file that its
own parser 0x4d3e44 has read:

  0x4702fc  the round close, which counts the turn up at its end    replaced: the counter alone
  0x473e70  the date test                                           whole; its names and boxes replaced, the box recorded
  0x4740f9  score, rating and Hall of Fame                          replaced; what the board is at this moment is recorded
  0x474516  the seven routines of the round's events                whole, with the dispatcher, ChangeMoney and EndGame 0x575570

Each context has a turn limit on, before or after the turn that comes, or none, and events that pay on that turn, by TURN or
RANDOMTURN, some with ENDGAME. The vectors hold texts written by this file and numbers only.

  CIVTOT_HOME=... python3 tools/scenario_deadline_order_check.py --report docs/evidence/scenario-deadline-order.json \\
      --vectors docs/evidence/scenario-deadline-order-vectors.txt
"""
import argparse
import collections
import hashlib
import json
import os
import random
from pathlib import Path

import scenario_opening_check as opening
from scenario_deadline_check import BOXES, FLAGS, LAUNCH, LIMIT, REASON, YEAR
from scenario_opening_check import EVENTS_ON, FRAME, HUMANS, MODE, PLAYER, RESTART, RESUME, RUNNING, SEED, TURN, events

CLOSE, DATE_TEST, SCORE = 0x4702FC, 0x473E70, 0x4740F9


class Original(opening.Original):
    def __init__(self, binary):
        super().__init__(binary)
        self.order, self.board = [], None
        self.hook(CLOSE, lambda *_: self.close())
        self.hook(DATE_TEST, lambda *_: self.order.append("date test"))
        self.hook(SCORE, lambda *_: self.score())
        self.hook(0x40CF90, lambda *_: self.boxed())
        for address in (0x479F98, 0x479F00, 0x40CEF0):
            self.hook(address, lambda *_: self.back(0))
        self.cpu.ctl_flush_tb()

    def gold(self):
        return [self.r(events.GOLD + events.CIV * c) for c in range(1, 8)]

    def close(self):
        self.order.append("counter")
        self.w(TURN, self.r(TURN, "<h") + 1, "<h")
        self.back(0)

    def boxed(self):
        self.order.append("box " + BOXES[self.args(1)[0]])
        self.back(0)

    def score(self):
        self.order.append("score")
        assert self.board is None
        self.board = {"turn": self.r(TURN, "<h"), "gold": self.gold(), "reason": self.r(REASON), "seed": self.r(SEED, "<I")}
        self.back(0)                                                   # nobody leaves the game here: the loop goes on

    def dispatched(self):
        if "events" not in self.order:
            self.order.append("events")
        super().dispatched()

    def round(self, case):
        assert self.parse(case["text"]), case["text"]
        self.order, self.board, self.log, self.knowing = [], None, [], 0
        self.cpu.mem_write(FRAME - 0x4000, bytes(0x4100))
        for address, value, fmt in ((MODE, 0, "<B"), (PLAYER, 1, "<i"), (HUMANS, 2, "<B"), (RESUME, 0, "<B"), (RESTART, 0, "<i"), (EVENTS_ON, 1, "<i"),
                                    (FLAGS, 0x80, "<H"), (LIMIT, case["limit"], "<h"), (LAUNCH, -1, "<h"), (YEAR, 500, "<h"), (REASON, 0, "<i"),
                                    (TURN, case["turn"], "<h"), (SEED, case["seed"], "<I"), (RUNNING, 1, "<B"), (events.ALIVE, 0xFE, "<B")):
            self.w(address, value, fmt)
        at = self.fragment(0x4743B8, 0x4745DE, 0x474DE9)
        assert at == 0x4745DE, hex(at)
        return {"order": self.order, "board": self.board, "gold": self.gold(), "seed": self.r(SEED, "<I"), "reason": self.r(REASON)}


def random_case(rng):
    turn = rng.choice((1, 4, 30, 110))
    comes = turn + 1
    blocks = []
    for number in range(rng.randint(1, 4)):
        trigger = rng.choice((["TURN", f"turn={comes}"], ["TURN", f"turn={comes}"], ["RANDOMTURN", f"denominator={rng.choice((1, 1, 2, 3))}"],
                              ["TURN", f"turn={comes + 1}"]))
        actions = events.money(1 << number, rng.choice(events.CIVS[1:4]))
        if rng.random() < 0.25:
            actions += ["ENDGAME", f"endscreens={rng.choice(('yes', 'no'))}"]
        blocks.append(events.event([trigger], actions))
    return {"text": "\n".join(blocks), "turn": turn, "limit": rng.choice((comes, comes, comes, turn, comes + 1, 0)), "seed": rng.randrange(1 << 32)}


def named():
    pay = lambda trigger, *more: events.event([trigger], [*events.money(100, "Reds"), *more])
    base = {"turn": 1, "limit": 2, "seed": 1}
    return {"TURN on the turn of the deadline": {**base, "text": pay(["TURN", "turn=2"])},
            "RANDOMTURN on the turn of the deadline": {**base, "text": pay(["RANDOMTURN", "denominator=1"])},
            "ENDGAME on the turn of the deadline": {**base, "text": pay(["TURN", "turn=2"], "ENDGAME", "endscreens=yes")},
            "the same without a limit": {**base, "limit": 0, "text": pay(["TURN", "turn=2"], "ENDGAME", "endscreens=yes")}}


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=1000)
    p.add_argument("--seed", type=int, default=890)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, tally, answers = Original(binary), random.Random(a.seed), [], collections.Counter(), {}
    for name, case in [*named().items(), *((None, random_case(rng)) for _ in range(a.count))]:
        out = o.round(case)
        due = case["limit"] == case["turn"] + 1
        assert out["order"][:2] == ["counter", "date test"], out
        assert ("score" in out["order"]) == due, (case, out)
        if due:
            # The deadline is scored on the new turn number and on the board no event of that turn has touched.
            assert out["order"][2:4] == ["box end", "score"] and out["board"] == {
                "turn": case["limit"], "gold": [1000] * 7, "reason": 5, "seed": case["seed"]}, (case, out)
        assert "events" not in out["order"] or out["order"][-1] == "events", out
        key = "deadline" if due else "no deadline"
        tally[key] += 1
        tally[f"{key}, then events of the same turn"] += "events" in out["order"]
        tally[f"{key}, then ENDGAME of the same turn"] += out["reason"] == 6
        if name:
            answers[name] = {"order": out["order"], "gold of the Reds when scored": out["board"] and out["board"]["gold"][0],
                             "and after the events": out["gold"][0], "reason when scored": out["board"] and out["board"]["reason"], "and after": out["reason"]}
        lines.append("\t".join((str(case["turn"]), str(case["limit"]), str(case["seed"]), json.dumps(case["text"]), str(int(due)),
                                ",".join(map(str, out["gold"])), str(out["seed"]), str(int(out["reason"] == 6)))))
    body = ("# turn before\tturn limit\tCRT seed\tevent text (JSON)\tscored at the new turn, before its events\ttreasuries of civs 1..7 after the "
            "events (1000 when scored)\tseed after\tan ENDGAME ran\n" + "\n".join(lines) + "\n")
    report = {"probe": "tools/scenario_deadline_order_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "contexts": len(lines), "seed": a.seed, "named_cases": answers,
              "tally": dict(sorted(tally.items())), "reasons": {"5": "a deadline", "6": "ENDGAME"},
              "static": ["the counter is the last step of the round close 0x4702fc, which this probe replaces by it",
                         "the score 0x4740f9 is asked again for the reason an ENDGAME leaves behind, later in the round (0x474d41, 0x474e21)"],
              "not_tested": ["a running game", "the score itself", "network games"], "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(body)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({"named": answers, "tally": report["tally"]}, indent=1))


if __name__ == "__main__":
    main()
