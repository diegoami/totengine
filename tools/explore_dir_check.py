#!/usr/bin/env python3
"""The original AI's ship coast-following direction `0x5057b1` and its treaty test `0x45485b` (#560, #561).

Executes the unpatched civ2.bak routine `0x5057b1(unit)` under Unicorn on the harness and 20x20 wrapping
map of tools/pillage_check.py: for each of the nine candidate tiles (the unit's eight neighbours and its own tile,
tables `0x5d1600`/`0x5d1610`) that is on the map, ocean-free, and (but for the own tile) holds no unit, it
counts the eight tiles around it that are land, not landing-table "-2" ground, hold no unit and are not claimed by a
human civ the unit's civ has a peace or alliance word with (`0x5703be` < 8, the human mask `0x60765b`, treaty bits
`0x6`), adding 1 each and 12 more for a city of another civ the own civ is hostile to (`0x45485b`) when the
candidate is the own tile; the best score wins, a later direction winning a tie, and the answer is the direction or
-1. Tiles get random claim bits (byte `+2 >> 5`), fertility (byte `+5` low nibble), terrain and owner nibbles; the treaty
words, attitudes and human mask are random; the landing table holds -2 for ocean. Every callee runs unchanged. The vectors
hold synthetic maps and numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402

ROUTINE = 0x5057B1
LANDING, TREATY, ATTITUDE, STRIDE = 0x66F8C6, 0x5F68C8, 0x5F68E8, 3348


def random_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    if not mover["owner"]:
        mover["owner"] = rng.randrange(1, 8)
    # Near an edge of the map (the x edges wrap, the y edges do not) in 35% of the contexts.
    if rng.random() < 0.35:
        edge = [t for t in sea.tiles_on_map() if (t[0] in (2, 3, 16, 17) or t[1] in (2, 3, 16, 17)) and 2 <= t[0] <= 17 and 2 <= t[1] <= 17]
        mover["at"] = rng.choice(edge)
        case["target"] = mover["at"]
        case["cities"] = [c for c in case["cities"] if c["at"] != mover["at"]]
        case["units"] = [u for u in case["units"][1:] if u["at"] != mover["at"]]
        case["units"].insert(0, mover)
        case["placement"] = [u["slot"] for u in case["units"]]
    for civ in range(8):
        for other in range(8):
            if rng.random() < 0.3:
                case["attitude"][civ][other] = rng.choice((49, 50, 51, 0, 100))
    # A ship's view: the unit's tile and half of the tiles around it are ocean, the rest land.
    if rng.random() < 0.8:
        case["terrain"][mover["at"]] = au.OCEAN
        for t in ap.near(rng, mover["at"], 3):
            if t != mover["at"] and t not in {c["at"] for c in case["cities"]}:
                case["terrain"][t] = au.OCEAN if rng.random() < 0.45 else 2
    # A city of another civ beside the unit's tile, hostile or not by the attitude at its threshold.
    if rng.random() < 0.3:
        civ = mover["owner"]
        spots = [(mover["at"][0] + dx, mover["at"][1] + dy)
                 for dx, dy in ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2))]
        spots = [t for t in spots if t in case["terrain"] and t not in {u["at"] for u in case["units"]}]
        if spots:
            spot = rng.choice(spots)
            owner = rng.choice([c for c in range(1, 8) if c != civ])
            case["terrain"][spot] = 2
            case["cities"] = [c for c in case["cities"] if c["at"] != spot]
            case["cities"].append({"at": spot, "owner": owner, "airport": False, "lifted": False})
            case["words"][(civ, owner)] = rng.choice((1, 1, 1, 0x2001, 9, 5))
            case["attitude"][civ][owner] = rng.choice((49, 50, 51))
    case["claims"] = {t: rng.choice((0, 0, 0, 1, 2, 3, 4, 5, 6, 7)) for t in sea.tiles_on_map()}
    case["fert"] = {t: rng.choice((0, 0, 1, 5, 8, 9, 15)) for t in sea.tiles_on_map()}
    for civ in range(8):
        for other in range(8):
            if rng.random() < 0.7:
                case["words"][(civ, other)] = rng.choice((0, 0, 2, 4, 8, 0x0C, 0x0E, 0x20, 0x2000, 0x1, 0x5,
                                                          0x2001, 0x6, 0x4, 0x1004))
    case["humans"] = rng.choice((0, 0xFF, rng.randrange(256), rng.randrange(256)))
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    for t in sea.tiles_on_map():
        base = sea.TILE_BASE + sea.stored(*t) * 6
        o.w(base + 2, (o.r(base + 2, "<B") & 0x1F) | (case["claims"][t] << 5), "<B")
        o.w(base + 5, (o.r(base + 5, "<B") & 0xF0) | case["fert"][t], "<B")
    for terrain in range(16):
        o.w(LANDING + 24 * terrain, -2 if terrain == 10 else 0, "<b")
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 9, mover["owner"], "<B")
    o.w(ua.HUMANS, case["humans"], "<B")
    for civ in range(8):
        for other in range(8):
            word = case["words"].get((civ, other))
            if word is not None:
                o.w(TREATY + civ * STRIDE + 4 * other, word, "<I")
            o.w(ATTITUDE + civ * STRIDE + other, case["attitude"][civ][other], "<B")
    case["all_words"] = {(a, b): o.r(TREATY + a * STRIDE + 4 * b, "<I") for a in range(8) for b in range(8)}
    answer = o.call(ROUTINE, mover["slot"])
    return encode(case, answer, o), answer


def encode(case, answer, o):
    mover = case["units"][0]
    j = ua.j
    units = j(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]}" for u in case["units"])
    cities = j(f"{c['at'][0]},{c['at'][1]},{c['owner']}" for c in case["cities"])
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}{case['claims'][t]:x}"
        f"{case['fert'][t]:x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}" for t in sea.tiles_on_map())
    words = ",".join(f"{w:x}" for _k, w in sorted(case["all_words"].items()))
    att = ",".join(str(v) for row in case["attitude"] for v in row)
    return " ".join(map(str, [mover["slot"], units, cities, case["humans"], words, att, tiles,
                              case["slot0"], "->", answer]))


HEADER = (
    "# explore direction 0x5057b1: slot units(slot,type,owner,x,y) cities(x,y,owner) humans treaty_words(64 hex) attitude[8x8] "
    "tiles(flags byte, owner nibble, claim, fertility, terrain, in sea.tiles_on_map order) slot0 -> direction\n")


def run(binary, count, seed=5057):
    o = pc.Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=2000)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    results = run(binary, args.cases)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    answers = {}
    for _, a in results:
        answers[a] = answers.get(a, 0) + 1
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x5057b1 with everything it calls (0x45485b, the map helpers)",
              "cases": len(results), "answers": {str(k): v for k, v in sorted(answers.items())},
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
