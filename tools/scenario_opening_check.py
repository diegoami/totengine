#!/usr/bin/env python3
"""The round's events of the turn a scenario begins on (row 23), executed from the unpatched civ2.bak under Unicorn.

Each context writes an event file, which the original's own parser 0x4d3e44 reads, and then comes to the round in one of two ways:

  begun    the end of the scenario's own start 4189d4..4189e9, which sets the restart word 0x5d4fa0
  resumed  the loader's fragment 461d10..461d7b alone, as for a save of a game
  later    a round after the first: the resume civ 0x5d1570 is cleared

From there the original's code runs in one piece from 0x4744ed to the first civ of the round 0x4745de: the guard, the lapse of @AND
0x575d9a, the DELAY queue 0x575e21, the evaluators of TURN 0x4d2df7, TURNINTERVAL 0x4d2efa, RANDOMTURN 0x4d2fa6, RECEIVEDTECHNOLOGY
0x4d306f and CHECKFLAG 0x574c3e with the dispatcher and ChangeMoney behind them, and the search for the first civ. Then the fragment
474b62.. says whether that civ's turn-start step 0x4725c8 follows. Recorded: the routines entered, in order, the events that ran, the
treasuries, the CRT seed and the first civ. Run unchanged but for what tools/event_words_check.py replaces for the parser. The
vectors hold texts written by this file and numbers only.

  CIVTOT_HOME=... python3 tools/scenario_opening_check.py --report docs/evidence/scenario-opening.json \\
      --vectors docs/evidence/scenario-opening-vectors.txt
"""
import argparse
import collections
import hashlib
import json
import os
import random
from pathlib import Path

import event_words_check as words
from event_words_check import events
from scenario_resume_check import EVENTS_ON, FRAME, HUMANS, MODE, PLAYER, RESTART, RESUME, TURN as STEP

TURN, SEED, RUNNING, CIV_STEP = 0x607648, 0x5E2590, 0x5D156C, 0x4725C8
ROUTINES = {0x575D9A: "lapse of @AND", 0x575E21: "DELAY", 0x4D2DF7: "TURN", 0x4D2EFA: "TURNINTERVAL", 0x4D2FA6: "RANDOMTURN",
            0x4D306F: "RECEIVEDTECHNOLOGY", 0x574C3E: "CHECKFLAG"}
ORDER = list(ROUTINES.values())


class Original(words.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn.x86_const import UC_X86_REG_EBP
        self.bp = UC_X86_REG_EBP
        self.cpu.mem_map(0x110000, 0x10000)
        self.entered, self.stops = [], ()
        for address, name in ROUTINES.items():
            self.hook(address, lambda *_, name=name: self.entered.append(name))
        for address in {0x4745DE, 0x474DE9, *STEP}:
            self.hook(address, lambda _, at, *__: at in self.stops and self.cpu.emu_stop())
        self.cpu.ctl_flush_tb()

    def fragment(self, start, *stops):
        self.cpu.reg_write(self.sp, FRAME - 0x4000)
        self.cpu.reg_write(self.bp, FRAME)
        self.stops = stops if len(stops) > 1 else ()
        self.cpu.emu_start(start, stops[0] if len(stops) == 1 else 0x100000, count=2_000_000)
        at = self.cpu.reg_read(self.ip)
        assert at in stops, (hex(start), hex(at))
        return at

    def round(self, case):
        assert self.parse(case["text"]), case["text"]
        self.knowing, self.log = case["knowing"], []
        self.cpu.mem_write(FRAME - 0x4000, bytes(0x4100))
        self.w(MODE, 0, "<B")
        self.w(PLAYER, case["player"])
        self.w(HUMANS, 1 << case["player"], "<B")
        self.fragment(0x461D10, 0x461D7B)
        if case["way"] == "begun":
            self.fragment(0x4189D4, 0x4189E9)
        elif case["way"] == "later":
            self.w(RESUME, 0, "<B")
        assert self.r(RESTART) == int(case["way"] == "begun")
        self.w(EVENTS_ON, 1)
        self.w(TURN, case["turn"], "<h")
        self.w(SEED, case["seed"], "<I")
        self.w(RUNNING, 1, "<B")
        self.w(events.ALIVE, 0xFE, "<B")
        self.entered = []
        assert self.fragment(0x4744ED, 0x4745DE, 0x474DE9) == 0x4745DE
        first = self.r(FRAME - 0x6AC)
        step = STEP[self.fragment(0x474B62, *STEP)]
        return {"asked": self.entered, "ran": [i for i, *_ in self.log], "gold": [self.r(events.GOLD + events.CIV * c) for c in range(1, 8)],
                "seed": self.r(SEED, "<I"), "first": first, "step": step}


def random_case(rng):
    turn = rng.choice((0, 1, 1, 1, 2, 7, 21, 22, 42))
    blocks = []
    for number in range(rng.randint(1, 6)):
        near = lambda: rng.choice((turn, turn, turn + 1, max(1, turn - 1), "Every"))
        trigger = rng.choice((["TURN", f"turn={near()}"], ["TURN", f"turn={near()}"], ["TURNINTERVAL", f"interval={rng.choice((1, 2, 3, 7))}"],
                              ["RANDOMTURN", f"denominator={rng.choice((1, 2, 2, 3, 10))}"], ["RANDOMTURN", f"denominator={rng.choice((2, 3))}"],
                              ["RECEIVEDTECHNOLOGY", f"receiver={rng.choice(('ANYBODY', *events.CIVS[1:4]))}", "technology=5"]))
        actions = events.money(1 << number, rng.choice(events.CIVS[1:4]))
        if rng.random() < 0.5:
            actions = ["JUSTONCE", *actions]
        blocks.append(events.event([trigger], actions))
    return {"text": "\n".join(blocks), "turn": turn, "seed": rng.randrange(1 << 32), "knowing": rng.choice((0, 2, 0xE)), "player": rng.randrange(1, 8),
            "way": rng.choice(("begun", "begun", "begun", "resumed", "later"))}


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=1200)
    p.add_argument("--seed", type=int, default=2302)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines = Original(binary), random.Random(a.seed), []
    ways = collections.defaultdict(collections.Counter)
    for _ in range(a.count):
        case = random_case(rng)
        out = o.round(case)
        way = ways[case["way"]]
        way["contexts"] += 1
        way["contexts in which an event ran"] += bool(out["ran"])
        way["contexts that drew random numbers"] += out["seed"] != case["seed"]
        # The whole answer: which routines, in which order, and who comes first with or without a turn-start step.
        assert out["asked"] == ([] if case["way"] == "resumed" else ORDER), (case, out)
        assert out["first"] == (0 if case["way"] == "later" else case["player"]) or case["way"] == "later" and out["first"] == 1, (case, out)
        assert out["step"] == ("orders" if case["way"] == "resumed" else "turn start"), (case, out)
        if case["way"] == "resumed":
            assert not out["ran"] and out["seed"] == case["seed"] and out["gold"] == [1000] * 7
        lines.append("\t".join((case["way"], str(case["turn"]), str(case["seed"]), str(case["knowing"]), json.dumps(case["text"]),
                                ",".join(map(str, out["ran"])) or "-", ",".join(map(str, out["gold"])), str(out["seed"]))))
    body = ("# way\tturn\tCRT seed\tcivs that know advance 5 (bits)\tevent text (JSON)\tevents handed to the dispatcher, by number\ttreasuries of "
            "civs 1..7 after (1000 before)\tseed after\n" + "\n".join(lines) + "\n")
    report = {"probe": "tools/scenario_opening_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "contexts": len(lines), "seed": a.seed,
              "asked when a scenario begins, in this order": ORDER, "asked when a save is resumed": [],
              "then": {"begun": "the player's turn, with its turn-start step 0x4725c8", "resumed": "the player's turn, straight to its orders"},
              "ways": {k: dict(v) for k, v in sorted(ways.items())},
              "static": ["the turn number is not counted up between the load and this round: 0x4702fc, which does it, is called at a round's close",
                         "0x463fb9 asks SCENARIOLOADED inside the loader, before this round"],
              "not_tested": ["a running game", "what stands between the first civ's choice 0x4745de and its turn-start step"],
              "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(body)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps(report["ways"], indent=1))


if __name__ == "__main__":
    main()
