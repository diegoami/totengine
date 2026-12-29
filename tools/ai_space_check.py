#!/usr/bin/env python3
"""What the original's AI decides about the spaceship, executed from the unpatched civ2.bak under Unicorn:

R  0x5537c9(civ): a person may be first in space (0x55376f with it);
N  0x55281f(civ, 0): the kind of part to build next, 0 structural, 1 component, 2 module, -1 launched, -2 none;
L  the end of 0x552c3e(civ, kind), which adds a finished part, from 0x5530eb: a computer launches now (0x551eb9) or not.

Every callee runs unchanged. For N the answers of the ship's own rules are asked of the original beforehand and stand in the
vectors as inputs: parts there (0x5518cd) and wanted (0x55172e) by kind, whether the civ may build the kind (0x553a60),
whether components are complete (0x553a10), the wants for more thrust and fuel (0x5515d0), and the year of arrival
(0x65b64c, from 0x5519b3). The launch itself is recorded, not run. The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/ai_space_check.py [--check]
"""
import argparse
import hashlib
import json
import os
import random
import sys
from collections import Counter
from pathlib import Path

import map_transit_check as mt

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
REPORT, VECTORS = EVIDENCE / "ai-space.json", EVIDENCE / "ai-space-vectors.txt"
RACE, NEXT, LAUNCH, TAIL, END = 0x5537C9, 0x55281F, 0x551EB9, 0x5530EB, 0x553464
CIV, STRIDE, FRAME, SP = 0x5F68A0, 3348, 0x10E000, 0x10C000
GOLD, TECHS, FLAGS, ARRIVES, PARTS = 0xA, 0x60, 0xAFE, 0xB00, 0xB06
YEAR, DIFFICULTY, HUMANS, RANKS, RULES, OPTIONS = 0x60764A, 0x607658, 0x60765B, 0x607772, 0x607640, 0x607638
APOLLO_CITY, KNOWN_TO, CHANCE, ARRIVAL = 0x607768, 0x60771E, 0x65B658, 0x65B64C
COSTS, LIMITS = 0x5F67A4, 0x5DD41C
PLASTICS_ROW = 0x5F67AE


class Original(mt.Machine):
    def __init__(self, binary):
        from unicorn.x86_const import UC_X86_REG_EBP
        super().__init__(binary)
        self.bp, self.launched = UC_X86_REG_EBP, False
        self.hook(LAUNCH, lambda *_: self.stop(True))
        self.hook(END, lambda *_: self.stop(False))

    def stop(self, launched):
        self.launched = launched
        self.cpu.emu_stop()

    def world(self, rng):
        self.reset()
        at = lambda civ, field: CIV + STRIDE * civ + field
        humans = rng.choice((0, 2, 2, 6, 0x24))
        civ = rng.choice([c for c in range(1, 8) if not humans >> c & 1])
        if rng.random() < 0.05 and humans:
            civ = next(c for c in range(1, 8) if humans >> c & 1)
        year = rng.choice((1900, 1980, 2010))
        base = {"civ": civ, "humans": humans, "year": year, "difficulty": rng.choice((0, 1, 2, 3, 4, 4, 5)),
                "rules": rng.choice((0, 0, 0, 0, 2, 1)), "options": rng.choice((0, 0, 0, 0, 0x80)),
                "apollo": rng.choice((-1, 3, 3)), "known": rng.choice((0, 2, 4, 0x20))}
        self.w(HUMANS, humans, "<B")
        self.w(YEAR, year, "<h")
        self.w(0x607648, rng.choice((440, 500, 540)), "<h")
        self.w(DIFFICULTY, base["difficulty"], "<B")
        self.w(RULES, base["rules"], "<H")
        self.w(OPTIONS, base["options"], "<H")
        self.w(APOLLO_CITY, base["apollo"], "<h")
        self.w(KNOWN_TO, base["known"], "<b")
        for row, cost in enumerate((8, 16, 32)):
            self.w(COSTS + 8 * row, cost, "<B")
            self.w(COSTS + 8 * row + 2, 0x4C + row, "<b")
        civs = []
        stage = rng.choice((0, 6, 20, 37, 39))
        for c in range(8):
            flags = rng.choice((0, 0, 1, 1, 3)) if c else 0
            if c == civ:
                flags = rng.choice((0, 1, 1, 1, 3)) if rng.random() < 0.3 else 1
            n = lambda most: rng.randrange(most + 1)
            most = rng.choice((0, 2, 8))
            parts = [min(39, stage + n(4)), n(most), n(most), *(n(rng.choice((0, 4))) for _ in range(3))]
            arrives = year + rng.choice((3, 9, 15, 20)) if flags & 2 else rng.choice((0, 0, 0, year + 9))
            row = {"flags": flags, "arrives": arrives, "parts": parts, "gold": rng.choice((0, 999, 1000, 5000)),
                   "rank": rng.randrange(8), "advances": [int(rng.random() < 0.9) for _ in range(3)]}
            civs.append(row)
            self.w(at(c, FLAGS), flags, "<B")
            self.w(at(c, ARRIVES), arrives, "<h")
            self.w(at(c, GOLD), row["gold"], "<i")
            self.w(RANKS + c, row["rank"], "<B")
            for k, count in enumerate(parts):
                self.w(at(c, PARTS + 2 * k), count, "<h")
            bits = bytearray(13)
            for k, has in enumerate(row["advances"]):
                bits[(0x4C + k) // 8] |= has << (0x4C + k) % 8
            self.cpu.mem_write(at(c, TECHS), bytes(bits))
        return base, civs

    def tail(self, civ, chance):
        self.w(CHANCE, chance)
        self.w(FRAME + 8, civ)
        self.cpu.reg_write(self.bp, FRAME)
        self.cpu.reg_write(self.sp, SP)
        self.launched = None
        self.cpu.emu_start(TAIL, 0, count=1_000_000)
        assert self.launched is not None
        return int(self.launched)


def rows(civs, fields):
    return ",".join(":".join(str(v) for f in fields for v in (c[f] if isinstance(c[f], list) else [c[f]])) for c in civs)


def build(binary, count=1500):
    o, rng, lines, seen = Original(binary), random.Random("ai space"), [], Counter()
    limits = [o.r(LIMITS + 12 * k) for k in range(3)]
    for _ in range(count):
        base, civs = o.world(rng)
        civ = base["civ"]
        costs = [o.r(COSTS + 8 * k, "<B") for k in range(3)]
        race = o.call(RACE, civ)
        head = ":".join(str(base[k]) for k in ("civ", "humans", "difficulty", "rules", "options", "apollo", "known"))
        lines.append(f"R {head} {':'.join(map(str, costs))} {rows(civs, ('flags', 'parts', 'advances'))} {race}")
        seen["race"] += race
        o.call(0x5519B3, civ, 0)
        arrival = o.r(ARRIVAL)
        civs[civ]["arrives"] = o.r(CIV + STRIDE * civ + ARRIVES, "<h")      # written for a ship not launched too
        for c, row in enumerate(civs):                      # around the year this ship would come
            if row["flags"] & 2 and rng.random() < 0.7:
                row["arrives"] = arrival + rng.choice((-3, 0, 3))
                o.w(CIV + STRIDE * c + ARRIVES, row["arrives"], "<h")
        kinds = [[o.call(0x5518CD, civ, k), o.call(0x55172E, civ, k), o.call(0x553A60, civ, k)] for k in range(3)]
        more = [o.call(0x553A10, civ, 1), o.call(0x49C820, civ, o.r(PLASTICS_ROW, "<b")), civs[civ]["parts"][1],
                o.call(0x5515D0, civ, 1), civs[civ]["parts"][2], o.call(0x5515D0, civ, 2)]
        answer = o.call(NEXT, civ, 0)
        lines.append(f"N {civ}:{base['humans']}:{base['year']}:{arrival} {rows(civs, ('flags', 'arrives'))} "
                     f"{','.join(':'.join(map(str, k)) for k in kinds)} {':'.join(map(str, more))} {answer}")
        seen[f"next {answer}"] += 1
        chance = rng.choice((0, 39, 40, 60, 75, 76, 100))
        if rng.random() < 0.5:
            for k in range(3):                              # a whole ship of the three first fields
                civs[civ]["parts"][k] = limits[k]
                o.w(CIV + STRIDE * civ + PARTS + 2 * k, limits[k], "<h")
        went = o.tail(civ, chance)
        lines.append(f"L {civ}:{base['humans']}:{base['difficulty']}:{chance} {':'.join(map(str, limits))} "
                     f"{rows(civs, ('flags', 'arrives', 'parts', 'gold', 'rank'))} {went}")
        seen["launches"] += went
    body = ("# R civ:humans:difficulty:rules-word:options-word:Apollo's-city:Apollo-known-to costs-of-kinds "
            "civs(flags:parts x6:advances of the kinds x3) race\n"
            "# N civ:humans:year:arrival civs(flags:arrives) kinds(there:wanted:may) more(complete:knows:thrust:wanted:fuel:wanted) kind\n"
            "# L civ:humans:difficulty:chance limits civs(flags:arrives:parts x6:gold:rank) launches\n" + "\n".join(lines) + "\n")
    report = {"source": "native probe", "binary_sha256": hashlib.sha256(binary).hexdigest(), "declaration": " ".join(__doc__.split()),
              "contexts": 3 * count, "seen": dict(sorted(seen.items())), "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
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
