#!/usr/bin/env python3
"""The settler section's terrain-work value `0x56cf7a(civ, x, y, map)` (#114).

Executes the unpatched civ2.bak routine under Unicorn on the harness and 20x20 wrapping map of `ai_ring_common`
(every callee native: the city test `0x57042e`, the flag byte `0x570f15`, the terrain `0x5700ff`, the water-source
test `0x547f75`, the advance test `0x49c820`). The routine answers 0 (no work worth doing), 1 (irrigation work) or
2 (mining work): never a city tile, never a tile whose flag byte has bit `0x08`, bit `0x04` only for a civ that
knows advance `0x46`; irrigation (the first pass) needs a water source next to the tile, mining (the second)
needs the flag byte without bit `0x04`; a pass counts when the terrain row's result byte (`0x5d11f6 + pass`) is
not -1 and its turns byte (`0x5d11fc + pass`) is nonzero and at most the civ's byte `0x5f68bd`.

The terrain table `0x5d11f0` (24 bytes a row), the civ's byte, the advance bits, the flag bytes, the river bit
(`0x80` of the terrain byte) and the tile owners are random; the queried tiles include off-map ones.
The vectors hold synthetic maps and numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_ring_common as rc  # noqa: E402
import ai_settler_dest_check as sd  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

WORK = 0x56CF7A
TABLE = 0x5D11F0
CIV_BYTE = 0x5F68BD
TECHS = 0x5F6900
BYTES = (3, 6, 7, 0xA, 0xC, 0xD)


class Original(rc.Original):
    pass


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3, 0.5)), edge=0.2, slot0_rate=0.5)
    tiles = list(sea.tiles_on_map())
    case["rivers"] = [t for t in tiles if rng.random() < 0.15]
    case["flags"] = {t: rng.choice((0, 0, 0x04, 0x08, 0x0C, 0x80, 0x82, 0x04, 0x40))
                     for t in tiles if rng.random() < 0.5}
    case["table"] = [[rng.choice((-1, -1, -2, 0, 1, 2, 5, 10, 127, -128)) for _ in BYTES] for _ in range(11)]
    case["civ_bytes"] = [rng.choice((0, 1, 2, 5, 10, 255, 4, 3)) for _ in range(8)]
    case["techs"] = [rng.choice((0, 0x40, 0xFF, 0x3F)) for _ in range(8)]
    for c in case["cities"]:
        if rng.random() < 0.3:
            c["owner"] = 0  # owner 0 is a real owner, not "none"
    case["queries"] = [(rng.randrange(8), rng.choice(tiles)) for _ in range(10)]
    case["queries"] += [(rng.randrange(8), (rng.randrange(-2, 22), rng.randrange(-2, 22))) for _ in range(2)]
    case["queries"] += [(rng.randrange(8), c["at"]) for c in case["cities"]]
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    for c in case["cities"]:
        # The city lookup `0x57042e` needs an owner nibble on the city tile.
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
    for t in case["rivers"]:
        off = sea.TILE_BASE + sea.stored(*t) * 6
        o.w(off, o.r(off, "<B") | 0x80, "<B")
    for t, bits in case["flags"].items():
        off = sea.TILE_BASE + sea.stored(*t) * 6 + 1
        o.w(off, o.r(off, "<B") | bits, "<B")
    for terr, row in enumerate(case["table"]):
        for off, v in zip(BYTES, row):
            o.w(TABLE + 24 * terr + off, v, "<b")
    for civ in range(8):
        o.w(CIV_BYTE + rc.STRIDE * civ, case["civ_bytes"][civ], "<B")
        o.w(TECHS + rc.STRIDE * civ + 8, case["techs"][civ], "<B")
    answers = [(civ, x, y, o.call(WORK, civ, x, y, 0)) for civ, (x, y) in case["queries"]]
    positions = rc.stack_positions(o, case)
    tiles = rc.enc_tiles(o)
    rivers = ",".join(f"{t[0]}:{t[1]}" for t in case["rivers"]) or "-"
    table = "/".join(",".join(f"{v & 0xFF:x}" for v in row) for row in case["table"])
    civs = ",".join(f"{b:x}:{t:x}" for b, t in zip(case["civ_bytes"], case["techs"]))
    line = " ".join([rc.enc_cities(case), rc.enc_units(case, positions), tiles, rivers, table, civs, "->",
                     "+".join(f"{c}:{x}:{y}:{r}" for c, x, y, r in answers)])
    return line, "ok"


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5941)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-settler-work.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-settler-work-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    answers = {0: 0, 1: 0, 2: 0}
    lines = []
    slot0 = {"live": 0, "mover": 0, "stack_mate": 0}
    for _ in range(args.count):
        case = random_case(rng)
        sd.count_slot0(slot0, case)
        line, _stop = run_case(o, case)
        for part in line.rsplit(" ", 1)[1].split("+"):
            answers[int(part.rsplit(":", 1)[1])] = answers.get(int(part.rsplit(":", 1)[1]), 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_settler_work_check.py",
        "routine": hex(WORK),
        "answers": answers,
        "slot0": slot0,
        "count": args.count,
        "seed": args.seed,
        "vectors_sha256": hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest(),
    }
    Path(args.out).write_text(json.dumps(report, indent=2) + "\n")
    Path(args.vectors).write_text("\n".join(lines) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "vectors_sha256"}))
    print("sha256", report["vectors_sha256"][:16], "…")


if __name__ == "__main__":
    main()
