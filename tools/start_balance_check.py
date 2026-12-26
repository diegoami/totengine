#!/usr/bin/env python3
"""What a civ starts a game with, besides its first unit (row 22 of docs/codex-goal.md): the unpatched
civ2.bak's 0x487ea9, which the new game calls once (0x48c663) when every civ has been placed.

* `start` 0x487ea9: each civ's start is scored, and a worse one gets advances and perhaps a second unit;
          also the scores as the routine holds them at 0x488300;
* `gold`  0x48c668..0x48c7da: the people's rates and gold at the end of the new game.

Run unchanged: the routine with its unit search 0x56ce0c, landmass and tile readers, the discovery
0x4a145e, the choice 0x4a0ab4 with 0x49f98b and its valuation 0x49c95d, the grant 0x49dedf at turn 0, the
unit creation 0x56a1c0 with its placement, rand(). Replaced, and declared in the report: text buffers,
notices, windows and redraws.
The whole case of `start` derives from its seed by the LCG of tools/unit_create_check.py, which
engine::start_balance replays draw for draw. The rules are docs/evidence/civ-pass-rules.txt.

  CIVTOT_HOME=... python3 tools/start_balance_check.py --report docs/evidence/start-balance.json \\
      --vectors docs/evidence/start-balance-vectors.txt
"""
import argparse
import collections
import hashlib
import json
import multiprocessing
import os
import random
import struct
from pathlib import Path

import civ_pass_check as civ_pass
from civ_pass_check import CIV, FRAME, RULES, STRIDE, UNIT, turn
from palace_waste_check import TILES
from totctl import parse_rules_text
from unit_create_check import Lcg

BALANCE, SCORED, CLOSE, CLOSED = 0x487EA9, 0x488300, 0x48C668, 0x48C7DA
LANDS, FIRST_KIND, REFRESH = 0x61BCA8, 0x606F81, 0x41F704
COUNTS = (("start", 1200), ("gold", 200))
GRASSLAND, OCEAN = 2, 10
SEED0 = 220000


def a_case(seed):
    g = Lcg(seed)
    case = {"seed": seed, "stored": (12, 20, 40, 50)[g.below(4)], "height": (16, 30, 50)[g.below(3)],
            "flat": g.below(3) == 0, "difficulty": g.below(6), "mode": (0, 0, 0, 1, 2)[g.below(5)]}
    case["humans"] = (0, 0, 1 << g.below(8), 1 << g.below(8), g.below(256))[g.below(5)]
    case["leaders"] = [g.below(21) for _ in range(8)]
    bands = 1 + g.below(5)
    case["sizes"] = [(g.below(50), 50 + g.below(50), 100 + g.below(60), 140 + g.below(400))[g.below(4)] for _ in range(8)]
    grass, rivers, sea = g.below(40), (0, 5, 12, 25)[g.below(4)], (0, 4, 15)[g.below(3)]
    tiles = []
    for i in range(case["stored"] * case["height"]):
        roll = g.below(100)
        ground = OCEAN if roll < sea else GRASSLAND if roll < sea + grass else (0, 1, 3, 4, 5, 6)[roll % 6]
        # The sea has a landmass number too, and it may be the neighbouring land's.
        tiles.append((ground, g.below(100) < rivers, 1 + (i % case["stored"]) * bands // case["stored"]))
    case["tiles"] = tiles
    units, near = [], None
    crowd = g.below(3) == 0
    for civ in range(8):
        count = (0, 1, 1, 1, 1, 2, 3)[g.below(7)]
        for _ in range(count):
            y = g.below(case["height"])
            x = 2 * g.below(case["stored"]) + y % 2
            if near and crowd:                          # close to the last one
                y = max(0, min(case["height"] - 1, near[1] + g.below(25) - 12))
                x = max(0, min(2 * case["stored"] - 2, near[0] + g.below(25) - 12)) // 2 * 2 + y % 2
            near = (x, y)
            units.append((civ, x, y, g.below(12) != 0))
    case["units"], case["rand"] = units, g.next() << 15 | g.next() & 0x7FFF
    return case


class Original(civ_pass.Original):
    def __init__(self, binary, rules):
        from unicorn import UC_HOOK_CODE
        super().__init__(binary, rules)
        for i in range(21):                             # the first unit of a leader's civ
            self.write(FIRST_KIND + 60 * i, i % 3, "<B")
        self.data = bytes(self.cpu.mem_read(0x5CC000, 0xC0000))
        self.scores = None
        self.cpu.hook_add(UC_HOOK_CODE, self._scored, begin=SCORED, end=SCORED)
        self.cpu.hook_add(UC_HOOK_CODE, lambda *_: self.loud and self.back(0), begin=REFRESH, end=REFRESH)
        self.cpu.ctl_flush_tb()                         # blocks translated before the hooks

    def _scored(self, cpu, *_):
        from unicorn.x86_const import UC_X86_REG_EBP
        frame = cpu.reg_read(UC_X86_REG_EBP)
        found = struct.unpack("<8i", cpu.mem_read(frame - 0x78, 32))
        score = struct.unpack("<8i", cpu.mem_read(frame - 0x24, 32))
        self.scores = [score[c] if c and found[c] >= 0 else -1 for c in range(8)]


def put_case(o, case):
    turn.setup(o, {"cities": [], "terrain": [0] * 160, "improvements": [0] * 160, "visible": [0] * 160, "flat": case["flat"],
                   "difficulty": case["difficulty"], "humans": case["humans"], "turn": 0, "seed": case["rand"],
                   "live": [0, 0, 0, 0], "row": [0, 0, 0, 0]})
    o.cpu.mem_write(TILES, b"".join(bytes([ground | river << 7, 0, 0, land, 0, 0xFF]) for ground, river, land in case["tiles"]))
    for address, value, fmt in ((0x6705A0, 2 * case["stored"], "<h"), (0x6705A2, case["height"], "<h"),
                                (0x6705A4, len(case["tiles"]), "<h"), (0x607652, case["mode"], "<B"),
                                (0x60766A, 90, "<h"), (0x607666, len(case["units"]), "<h"), (0x67A6E0, 0, "<i")):
        o.write(address, value, fmt)
    for land, size in enumerate(case["sizes"]):
        o.write(LANDS + 40 * land, size, "<h")
    for civ in range(8):
        base = CIV + STRIDE * civ
        o.cpu.mem_write(base, bytes(0x80))
        o.write(base + 0x0E, case["leaders"][civ], "<h")
        o.write(base + 0x12, -1, "<h")
        o.write(base + 0x18, 1, "<B")
        o.write(base + 0x1D, 1, "<B")
    o.cpu.mem_write(0x6076D2, bytes(100))
    for i, (civ, x, y, live) in enumerate(case["units"]):
        base = UNIT + 40 * i
        o.cpu.mem_write(base, bytes(40))
        o.cpu.mem_write(base, struct.pack("<hh", x, y))
        o.cpu.mem_write(base + 8, bytes([case["leaders"][civ] % 3, civ]))
        o.write(base + 26, -1, "<i")
        o.write(base + 30, (i + 1) * live, "<I")


def run_start(o, index):
    case = a_case(SEED0 + 7 * index)
    put_case(o, case)
    o.scores = None
    o.loud, o.granted = True, []                        # let the choice and the grant run
    o.run(BALANCE)
    o.loud = False
    count = o.read(0x607666, "<h")
    fresh, old = [], {i for i, u in enumerate(case["units"]) if u[3]}
    for i in range(count):
        base = UNIT + 40 * i
        if i not in old and o.read(base + 30, "<I"):
            x, y = o.read(base, "<h"), o.read(base + 2, "<h")
            fresh.append((o.read(base + 9, "<B"), o.read(base + 8, "<B"), x, y))
    fresh.sort()
    known = [int.from_bytes(o.cpu.mem_read(CIV + STRIDE * c + 96, 13), "little") for c in range(8)]
    counted = {o.read(CIV + STRIDE * c + 0x18, "<B") for c in range(8)}
    targets = {o.read(CIV + STRIDE * c + 0x12, "<h") for c in range(8)}
    assert counted == {1} and targets == {-1}
    out = {"scores": o.scores, "units": fresh, "known": known, "rand": o.read(turn.RAND, "<I"), "case": case}
    units = "+".join(turn.text(u) for u in fresh) or "-"
    return f"{case['seed']} {turn.text(o.scores)} {units} {','.join(f'{k:x}' for k in known)} {out['rand']}", out


def run_gold(o, index):
    rng = random.Random(f"row 22 gold {index}")
    difficulty = rng.choice((0, 0, 1, 2, 3, 4, 5))
    humans = rng.choice((0, 2, 2, 4, 128, 1 << rng.randrange(1, 8), rng.randrange(256)))
    viewer = next((c for c in range(1, 8) if humans >> c & 1), 0)
    o.reset()
    for address, value, fmt in ((0x607658, difficulty, "<B"), (0x60765B, humans, "<B"), (0x607653, viewer, "<B"),
                                (0x5F5E0A, 6, "<h"), (0x5F5E0C, 4, "<h")):
        o.write(address, value, fmt)
    for civ in range(8):
        o.cpu.mem_write(CIV + STRIDE * civ, bytes(0x80))
    civ_pass.enter(o, CLOSE, CLOSED)
    rows = [(o.read(CIV + STRIDE * c + 0x0A, "<i"), o.read(CIV + STRIDE * c + 0x1B, "<B"), o.read(CIV + STRIDE * c + 0x1C, "<B"))
            for c in range(8)]
    return f"gold {difficulty} {humans} {'+'.join(turn.text(r) for r in rows)}", {"gold": rows}


RUN = {"start": run_start, "gold": run_gold}


def work(job):
    kind, first, last = job
    o = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(), parse_rules_text(RULES.read_text()))
    return kind, [RUN[kind](o, index) for index in range(first, last)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    args = parser.parse_args()
    jobs = [(kind, at, min(at + 50, count)) for kind, count in COUNTS for at in range(0, count, 50)]
    with multiprocessing.Pool() as pool:
        parts = pool.map(work, jobs, chunksize=1)
    rows = {kind: [row for k, part in parts if k == kind for row in part] for kind, _ in COUNTS}
    seen = collections.Counter()
    for _, out in rows["start"]:
        case, scores = out["case"], out["scores"]
        best = max([0, *scores])
        for civ in range(1, 8):
            if scores[civ] < 0:
                continue
            seen["starts"] += 1
            behind, person = best - scores[civ], bool(case["humans"] >> civ & 1)
            second = any(u[0] == civ for u in out["units"])
            learnt = out["known"][civ].bit_count()
            hard = case["difficulty"] == 5
            # The rule in words, checked here against what the original did.
            assert second == (behind > 3 or hard and (person or case["mode"] > 0))
            left = max(0, behind - (0 if not second else 1 if hard and person else 3))
            assert learnt <= left
            seen["second units"] += second
            seen["second units within three points, highest difficulty"] += second and behind <= 3
            seen["a person's second unit there, worth one"] += second and hard and person
            seen["starts with advances"] += learnt > 0
            seen["a person's starts with advances"] += learnt > 0 and person
            seen["advances"] += learnt
            seen["advances that could not be found"] += left - learnt
        seen["contexts with a tie for the best"] += scores.count(best) > 1
    text = ("# start: seed, the scores of civs 0..7 at 0x488300 (-1 without a unit), the new units (civ,type,x,y), what each "
            "civ knows (bits, hex), rand() state. The seed draws the whole case (Lcg, replayed by engine::start_balance).\n"
            "# gold: difficulty, human mask, per civ gold,science,tax\n"
            + "\n".join(line for kind, _ in COUNTS for line, _ in rows[kind]) + "\n")
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched",
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "rules_sha256": hashlib.sha256(RULES.read_bytes()).hexdigest(),
        "routines": ["0x487ea9", "0x48c668..0x48c7da"],
        "command": "python3 tools/start_balance_check.py --report docs/evidence/start-balance.json "
                   "--vectors docs/evidence/start-balance-vectors.txt",
        "replacement_callees": sorted(f"{a:#x}" for a in {**civ_pass.QUIET, **turn.SILENT, REFRESH: 0} if a != 0x4A1436),
        "contexts": {kind: len(rows[kind]) for kind, _ in COUNTS},
        "scores_seen": sorted({s for _, out in rows["start"] for s in out["scores"] if s >= 0}),
        "seen": dict(sorted(seen.items())),
        "not_reached": ["network games (mode 3 and above)", "a full unit table",
                        "the accelerated start 0x48a428, which the engine does not offer"],
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("contexts", "scores_seen", "seen", "vectors_sha256")}, indent=1))


if __name__ == "__main__":
    main()
