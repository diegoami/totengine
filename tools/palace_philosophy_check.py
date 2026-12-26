#!/usr/bin/env python3
"""Two rules of the unpatched civ2.bak that the engine lacked (issues #862 and #863):

* `palace`     0x4c8bae(civ, 1, city): what the finished Palace does to the civ's other cities;
* `pass`       0x4709d1(civ): a civ's whole pass in which a city finishes a Palace, persons and
               computers, with the taxes, rates and likings that come of the new capital;
* `philosophy` 0x4a1ebf(civ, science) for a person: Philosophy or another advance learnt, the free
               advance, the one in hand or one chosen. With no viewer (0x6031b8) the original
               chooses for the person by its own recommendation 0x49f98b, which stands for the
               person's choice here. Computers: `research` of tools/civ_pass_check.py.

Run unchanged: every rule on the way. Replaced: what tools/civ_pass_check.py replaces, and
in `pass` the choice of the next project 0x434d81 and the purchase 0x4c821f..0x4c8b58;
no computer civ there is in the space race (0x5537c9), which doubles its science. The rules are
docs/evidence/civ-pass-rules.txt; nothing comes from the installation but the executable.

  CIVTOT_HOME=... python3 tools/palace_philosophy_check.py --report docs/evidence/palace-philosophy.json \\
      --vectors docs/evidence/palace-philosophy-vectors.txt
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
from civ_pass_check import CITY, CIV, PASS, PHILOSOPHY, RULES, SCIENCE, STRIDE, bits, turn
from totctl import parse_rules_text

FINISHED, CHOOSE_NEXT, PURCHASE, PURCHASED, SPACE_RACE = 0x4C8BAE, 0x434D81, 0x4C821F, 0x4C8B58, 0x5537C9
COUNTS = (("palace", 1000), ("pass", 1000), ("philosophy", 1000))


class Original(civ_pass.Original):
    """In `pass` a computer's city keeps the finished Palace as its project and pays for none: what it
    takes up next and buys are other rules. The original writes the item after the Palace (-2) just before
    it chooses; the hook looks for that and puts the Palace back."""

    def __init__(self, binary, rules):
        from unicorn import UC_HOOK_CODE
        super().__init__(binary, rules)
        self.settled = False
        self.cpu.hook_add(UC_HOOK_CODE, lambda *_: self.settled and self.keep(), begin=CHOOSE_NEXT, end=CHOOSE_NEXT)
        self.cpu.hook_add(UC_HOOK_CODE, lambda c, *_: self.settled and c.reg_write(self.ip, PURCHASED), begin=PURCHASE, end=PURCHASE)
        self.cpu.hook_add(UC_HOOK_CODE, lambda *_: self.settled and self.back(0), begin=SPACE_RACE, end=SPACE_RACE)
        self.cpu.ctl_flush_tb()                         # blocks translated before the hook

    def keep(self):
        project = CITY + 92 * self.arg(0) + 59
        if self.read(project, "<b") == -2:
            self.write(project, -1, "<b")
        self.back(0)


def run_palace(o, rng):
    count, civ = rng.randrange(1, 13), rng.randrange(1, 8)
    cities = [[rng.choice((civ, civ, civ, rng.randrange(8))), rng.choice((0, 0, 0, 1)), int(rng.random() < 0.85),
               rng.getrandbits(32) & 0xFFFFFFFD | (rng.random() < 0.6) << 1] for _ in range(count)]
    city = rng.randrange(count)
    active = rng.choice((0, 0, 0, 1))
    cities[city][:3] = civ, active, 1
    o.reset()
    for address, value, fmt in ((0x607668, count, "<h"), (0x6762F8, active, "<i"), (0x6031B8, 1, "<h"), (0x60765B, rng.choice((0, 1 << civ)), "<B")):
        o.write(address, value, fmt)
    for i, (owner, where, live, built) in enumerate(cities):
        base = CITY + 92 * i
        o.cpu.mem_write(base, bytes(92))
        o.cpu.mem_write(base, struct.pack("<hhh", 2 * i, 0, where))
        o.write(base + 10, owner, "<B")
        o.cpu.mem_write(base + 54, built.to_bytes(5, "little"))
        o.write(base + 86, (i + 1) * live, "<I")
    o.run(FINISHED, civ, 1, city)
    after = [int.from_bytes(o.cpu.mem_read(CITY + 92 * i + 54, 5), "little") for i in range(count)]
    lost = sum(b >> 1 & 1 > a >> 1 & 1 for (*_, b), a in zip(cities, after))
    return f"civ={civ} city={city} cities={'+'.join(turn.text(c) for c in cities)}", {"built": turn.text(after), "lost": lost}


def run_pass(o, rng):
    while True:
        case = civ_pass.case_world(rng)
        civ = rng.choice((1, 1, 2, 3))
        own = [i for i, c in enumerate(case["cities"]) if c["owner"] == civ]
        if len(own) > 1:
            break
    for city in case["cities"]:
        city["production"] = -39
        city["flags"] &= ~1
    for i in own:                                       # an old Palace in some of the others
        case["cities"][i]["built"] = case["cities"][i]["built"] & ~2 | (rng.random() < 0.6) << 1
    builder = rng.choice(own)
    case["cities"][builder].update(production=-1, built=case["cities"][builder]["built"] & ~2)
    if case["civs"]["humans"] >> civ & 1 and case["civs"]["governments"][civ] == 6:
        case["civs"]["governments"][civ] = 5            # not_reached: a person's Democracy falling
    civ_pass.put_world(o, case)
    o.write(0x6031B8, 1, "<h")                          # no person watches: no notices
    o.write(CITY + 92 * builder + 30, 2000, "<h")
    o.settled = True
    o.run(PASS, civ)
    o.settled = False
    base = CIV + STRIDE * civ
    count = len(case["cities"])
    after = [int.from_bytes(o.cpu.mem_read(CITY + 92 * i + 54, 5), "little") for i in range(count)]
    lost = sum((c["built"] & 2) > (a & 2) for c, a in zip(case["cities"], after))
    return f"civ={civ} city={builder} {civ_pass.world_text(case, civ)}", {
        "built": turn.text(after), "lost": lost, "liked": turn.text(o.words(civ)), "science": o.read(base + 27, "<B"),
        "tax": o.read(base + 28, "<B"), "gold": o.read(base + 10, "<i"), "progress": o.read(base + 16, "<h")}


def run_philosophy(o, rng):
    c = civ_pass.civs(rng)
    civ = rng.randrange(1, 8)
    c["humans"] |= 1 << civ
    c["game"] = 0
    c["flags"] = [f & ~0x20 for f in c["flags"]]
    kind = rng.choice(("first", "first", "first", "later", "other", "waiting"))
    target = PHILOSOPHY if kind in ("first", "later") else rng.choice([a for a in range(89) if a != PHILOSOPHY])
    c["techs"][civ] &= ~(1 << target)
    if kind == "first":
        c["techs"] = [t & ~(1 << PHILOSOPHY) for t in c["techs"]]
    elif kind == "later":
        c["techs"][rng.choice([k for k in range(1, 8) if k != civ])] |= 1 << PHILOSOPHY
    elif kind == "waiting":                             # Philosophy came by a scroll: the project in hand is free
        c["flags"][civ] |= 0x20
    o.reset()
    civ_pass.put_civs(o, c)
    wonders = civ_pass.owners(o, rng)
    cities = [[rng.randrange(1, 8), rng.randrange(1, 25)] for _ in range(8)]
    for k, (owner, size) in enumerate(cities):
        o.cpu.mem_write(CITY + 92 * k + 10, bytes([owner, size]))
    for k in range(8):
        o.write(CIV + STRIDE * k + 0x26, 0, "<B")
        o.write(CIV + STRIDE * k + 0x1A, 0, "<B")
    seed = rng.randrange(1 << 31)
    o.write(turn.RAND, seed, "<I")
    o.run(civ_pass.COST, civ)
    cost = o.cpu.reg_read(o.ax)
    progress = rng.randrange(cost)
    science = max(1, cost - progress + rng.choice((0, 0, -1, rng.randrange(60)))) if kind != "waiting" else rng.randrange(1, 60)
    base = CIV + STRIDE * civ
    o.write(base + 16, progress, "<h")
    o.write(base + 18, target, "<h")
    o.write(0x6031B8, 1, "<h")
    o.loud, o.granted = True, []
    o.run(SCIENCE, civ, science)
    o.loud = False
    learnt = [int.from_bytes(o.cpu.mem_read(base + 96, 13), "little") & ~c["techs"][civ]]
    line = (f"civ={civ} target={target} progress={progress} received={science} wonders={turn.text(wonders)} "
            f"cities={'+'.join(turn.text(v) for v in cities)} {civ_pass.civ_text(c, civ, 'lands')}")
    return line, {"kind": kind, "target": o.read(base + 18, "<h"), "progress": o.read(base + 16, "<h"),
                  "learnt": learnt, "flag": o.read(base, "<H") >> 5 & 1,
                  "acquired": turn.text(o.read(CIV + STRIDE * k + 0x18, "<B") for k in range(8)),
                  "techs": ",".join(f"{int.from_bytes(o.cpu.mem_read(CIV + STRIDE * k + 96, 13), 'little'):x}" for k in range(8))}


RUN = {"palace": run_palace, "pass": run_pass, "philosophy": run_philosophy}


def work(job):
    kind, first, last = job
    o = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(), parse_rules_text(RULES.read_text()))
    lines = []
    for index in range(first, last):
        line, out = RUN[kind](o, random.Random(f"rows 16 and 17 {kind} {index}"))
        lines.append((f"{kind} {line} -> " + " ".join(f"{k}={v}" for k, v in out.items() if k != "learnt"), out))
    return kind, lines


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    args = parser.parse_args()
    jobs = [(kind, at, min(at + 50, count)) for kind, count in COUNTS for at in range(0, count, 50)]
    with multiprocessing.Pool() as pool:
        parts = pool.map(work, jobs, chunksize=1)
    rows = {kind: [row for k, part in parts if k == kind for row in part] for kind, _ in COUNTS}
    twice = collections.Counter()
    for _, out in rows["philosophy"]:
        learnt = sum(a.bit_count() for a in out["learnt"])
        twice[f"{out['kind']}: {learnt} learnt"] += 1
        assert out["flag"] == 0                         # what waits is taken in the same call
    text = "\n".join(line for kind, _ in COUNTS for line, _ in rows[kind]) + "\n"
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched",
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "rules_sha256": hashlib.sha256(RULES.read_bytes()).hexdigest(),
        "routines": ["0x4c8bae", "0x4709d1", "0x4a1ebf"],
        "command": "python3 tools/palace_philosophy_check.py --report docs/evidence/palace-philosophy.json "
                   "--vectors docs/evidence/palace-philosophy-vectors.txt",
        "replacement_callees": sorted(f"{a:#x}" for a in {**civ_pass.QUIET, **turn.SILENT, CHOOSE_NEXT: 0, PURCHASE: 0, SPACE_RACE: 0}),
        "contexts": {kind: len(rows[kind]) for kind, _ in COUNTS},
        "palace: contexts in which cities lose one": sum(o["lost"] > 0 for _, o in rows["palace"]),
        "pass: contexts in which cities lose one": sum(o["lost"] > 0 for _, o in rows["pass"]),
        "philosophy: grants": dict(sorted(twice.items())),
        "not_reached": ["the boxes MOVECAPITAL and GOLDENAGE", "a person's own choice in the box"],
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if ":" in k or k in ("contexts", "vectors_sha256")}, indent=1))


if __name__ == "__main__":
    main()
