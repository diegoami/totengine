#!/usr/bin/env python3
"""Which part of the spaceship a civ builds next, by the original's 0x55281f(civ, group), executed from the unpatched civ2.bak
under Unicorn: 0 structural, 1 component, 2 module, -1 launched, -2 none. The production chooser asks with group 0, the finished part with
its own.

Every callee runs unchanged. What the frame of the ship carries of each kind (0x5515d0, `spaceship::carried`) and the year in
which it would come (0x65b64c, from the figures 0x5519b3) are asked of the original beforehand and stand in the vectors. The
vectors hold synthetic numbers only.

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
NEXT, FIGURES, CARRIED = 0x55281F, 0x5519B3, 0x5515D0
CIV, STRIDE = 0x5F68A0, 3348
TECHS, FLAGS, ARRIVES, PARTS = 0x60, 0xAFE, 0xB00, 0xB06
YEAR, TURN, HUMANS, ARRIVAL = 0x60764A, 0x607648, 0x60765B, 0x65B64C
COSTS, LIMITS = 0x5F67A4, 0x5DD41C


def run(o, rng):
    o.reset()
    at = lambda civ, field: CIV + STRIDE * civ + field
    humans = rng.choice((0, 2, 2, 6, 0x24))
    civ = rng.choice([c for c in range(1, 8) if rng.random() < 0.1 or not humans >> c & 1] or [7])
    o.w(HUMANS, humans, "<B")
    o.w(TURN, rng.choice((5800, 5900, 5950)), "<h")         # the original's calendar without a scenario begins at -4000
    for row in range(3):
        o.w(COSTS + 8 * row + 2, 0x4C + row, "<b")
    frame, most = rng.choice((0, 6, 14, 20, 30, 37)), rng.choice((0, 2, 5, 8))
    n = lambda top: rng.randrange(top + 1)
    parts = [min(39, frame + n(4)), n(most), n(most), *(n(min(most, 4)) for _ in range(3))]
    if rng.random() < 0.15:
        parts[0] = 39
    if rng.random() < 0.15:
        parts[1:3] = [8, 8]
    if rng.random() < 0.3:
        parts[3:] = [1, 1, 1]                               # all that a computer's ship carries
    own = rng.choice((1, 1, 1, 1, 1, 0, 0, 0, 1, 3))
    o.w(at(civ, FLAGS), own, "<B")
    for k, count in enumerate(parts):
        o.w(at(civ, PARTS + 2 * k), count, "<h")
    knows = [int(rng.random() < 0.85) for _ in range(3)]
    bits = bytearray(13)
    for k, has in enumerate(knows):
        bits[(0x4C + k) // 8] |= has << (0x4C + k) % 8
    o.cpu.mem_write(at(civ, TECHS), bytes(bits))
    o.call(FIGURES, civ, 0)
    arrival = o.r(ARRIVAL)
    assert own & 2 or arrival > 1000, arrival
    year = (arrival or 1950) - rng.choice((3, 14, 15, 16, 30))
    o.w(YEAR, year, "<h")
    for c in range(1, 8):
        if c != civ:
            launched = rng.random() < 0.3
            o.w(at(c, FLAGS), 3 if launched else rng.choice((0, 1)), "<B")
            o.w(at(c, ARRIVES), arrival + rng.choice((-3, 0, 0, 1, 9)) if launched or rng.random() < 0.3 else 0, "<h")
    carried = [o.call(CARRIED, civ, k) for k in range(6)]
    asked = rng.choice((0, 0, 1, 2))
    answer = o.call(NEXT, civ, asked)
    ships = [(o.r(at(c, FLAGS), "<B"), o.r(at(c, ARRIVES), "<h")) for c in range(8)]
    join = lambda numbers: ":".join(map(str, numbers))
    return answer, " ".join((join((civ, humans, year, arrival, asked)), join(parts), join(carried), join(knows),
                             ",".join(map(join, ships)), str(answer)))


def build(binary, count=4500):
    o, rng, lines, seen = mt.Machine(binary), random.Random("ai space"), [], Counter()
    limits = [o.r(LIMITS + 12 * k) for k in range(6)]
    for _ in range(count):
        answer, line = run(o, rng)
        seen[f"next {answer}"] += 1
        lines.append(line)
    body = (f"# limits {limits}\n# civ:humans:year:arrival:group parts x6 carried x6 knows-the-advances x3 ships of civs 0..7(flags:arrives) "
            "next\n" + "\n".join(lines) + "\n")
    report = {"source": "native probe", "binary_sha256": hashlib.sha256(binary).hexdigest(), "declaration": " ".join(__doc__.split()),
              "contexts": count, "seen": dict(sorted(seen.items())), "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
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
