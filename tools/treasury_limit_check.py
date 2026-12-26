#!/usr/bin/env python3
"""The limits of a treasury at a civ's turn start 0x4725c8 (#865), executed from the unpatched civ2.bak under Unicorn.

Each context gives the eight treasuries, the persons' civs and the civ whose turn starts, and runs the routine from
its first instruction to its return. Out come the treasuries and every callee in order, with the gold each finds: the
place of the limits among the steps of the turn.

Run unchanged: the whole of 0x4725c8, the test 0x487cfd of one bit of the civ included. Replaced and recorded: its callees (the turn's
notices, unit upkeep, city pass, strategy pass, the closing reports), which bring their own rules and their own probes.
The vectors hold numbers only.

  CIVTOT_HOME=... python3 tools/treasury_limit_check.py --report docs/evidence/treasury-limit.json \\
      --vectors docs/evidence/treasury-limit-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
from pathlib import Path

from map_transit_check import Machine

TURN, GOLD, CIV, HUMANS, REPORT = 0x4725C8, 0x5F68AA, 3348, 0x60765B, 0x5F739E
# callee: (what it is, bytes it pops itself)
STEPS = {0x4AC70E: "0x4ac70e", 0x420E98: "0x420e98", 0x471CDF: "unit upkeep", 0x4709D1: "city pass",
         0x5292D6: "0x5292d6", 0x505DF1: "strategy pass", 0x472311: "treasury report", 0x4AC898: "0x4ac898", 0x5521E1: "0x5521e1",
         0x471905: "0x471905", 0x5B3DC0: "debug text"}
EDGES = (0, 1, -1, 29999, 30000, 30001, 32767, 32768, 65535, 65536, -16383, -16384, -16385, 2**31 - 1, -2**31)


class Original(Machine):
    def __init__(self, binary):
        super().__init__(binary)
        self.civ, self.seen = 0, []
        for address, name in STEPS.items():
            self.hook(address, lambda *_, name=name: self.step(name))
        self.cpu.ctl_flush_tb()

    def step(self, name):
        self.seen.append((name, self.r(GOLD + CIV * self.civ)))
        self.back(0)

    def turn(self, case):
        self.reset()
        self.civ, self.seen = case["civ"], []
        self.w(HUMANS, case["humans"], "<B")
        self.w(REPORT + CIV * self.civ, case["report"], "<B")
        for civ, gold in enumerate(case["gold"]):
            self.w(GOLD + CIV * civ, gold)
        self.call(TURN, case["civ"])
        return [self.r(GOLD + CIV * c) for c in range(8)]


def gold(rng):
    roll = rng.random()
    if roll < 0.45:
        return rng.choice(EDGES)
    if roll < 0.7:
        return rng.randrange(-20000, 40000)
    return rng.choice((rng.randrange(30000), rng.randrange(30001, 10**6), -rng.randrange(1, 16385), -rng.randrange(16385, 10**6)))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=3000)
    p.add_argument("--seed", type=int, default=865)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, orders = Original(binary), random.Random(a.seed), [], {}
    names = ("above 30000: 30000", "below -16384: 30000", "another debt: 0", "kept")
    tally = {f"civ {who}": dict.fromkeys(names, 0) for who in ("0", "1..7")}
    for _ in range(a.count):
        case = {"civ": rng.randrange(8), "humans": rng.randrange(256), "report": rng.randrange(2), "gold": [gold(rng) for _ in range(8)]}
        after = o.turn(case)
        civ, before = case["civ"], case["gold"][case["civ"]]
        assert all(after[c] == case["gold"][c] for c in range(8) if c != civ), case
        name = names[0] if before > 30000 else names[1] if before < -16384 else names[2] if before < 0 else names[3]
        assert after[civ] == (30000 if name in names[:2] else 0 if name == names[2] else before), (case, after)
        tally["civ 0" if civ == 0 else "civ 1..7"][name] += 1
        steps = [n for n, _ in o.seen]
        first = steps.index("unit upkeep")
        assert all(g == before for _, g in o.seen[:first]) and all(g == after[civ] for _, g in o.seen[first:]), o.seen
        order = " > ".join([*steps[:first], "THE LIMITS", *steps[first:]])
        orders[order] = orders.get(order, 0) + 1
        join = lambda v: ",".join(map(str, v))
        lines.append(f"{civ} {case['humans']} {join(case['gold'])} -> {join(after)}")
    assert all(n for row in tally.values() for n in row.values()), tally
    text = "# civ humans gold of civs 0..7 -> gold after its turn start\n" + "\n".join(lines) + "\n"
    report = {"probe": "tools/treasury_limit_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe", "routine": hex(TURN),
              "limits": "0x472663..0x472714", "contexts": len(lines), "seed": a.seed, "tally": tally, "steps": orders,
              "steps_replaced": {hex(k): v for k, v in STEPS.items()}, "declaration": " ".join(__doc__.split()),
              "static": "0x474bc0 calls the routine for every living civ 0..7 once a round (editions/case-F04-turn-order.json), except "
                        "the one whose turn a loaded game resumes",
              "not_tested": ["the callees' own changes of the treasury", "a running game"],
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({"tally": tally, "steps": orders}, indent=1))


if __name__ == "__main__":
    main()
