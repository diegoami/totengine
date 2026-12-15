#!/usr/bin/env python3
"""Original war cascade 0x44ab7d(victim, aggressor) (#566): when `aggressor` declares war on
`victim`, every civ allied with `victim` that has contact with `aggressor` and is neither at war
with nor allied to it joins the war. Called by the treaty-break consequences 0x44af04
(`44ab7d:whom:who`), executed from the unpatched civ2.bak under Unicorn.

Run unchanged: the whole routine, the attitude changer 0x447160 (with 0x4546ae/0x4546dc/0x566a30)
and the treaty setter 0x4545d2. Replaced callees (the probe's stubs, recorded as calls): the
civ name 0x47a074 and the text parameter setter 0x40cef0, the message box 0x40cf90 (`box:`) and
the network notice 0x4f0910 (`net:`). The vectors hold synthetic numbers only.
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
import steal_tech_check as sc  # noqa: E402

ROUTINE, ATTITUDE, STAMP, TURN = 0x44AB7D, 0x5F68E8, 0x5F7380, 0x607648
WORDS = (0, 0x1, 0x3, 0x5, 0x9, 0x8, 0x2001, 0x2008, 0x2009, 0x1001, 0x8, 0x9, 0x1, 0x1, 0x20009,
         0x80800, 0x4001)


class Original(sc.Original):
    FIRST_STOP = 3


def random_case(rng):
    victim, aggressor = rng.sample(range(1, 8), 2)
    row = [rng.choice(WORDS) for _ in range(8)]  # victim -> i
    column = [rng.choice(WORDS) for _ in range(8)]  # i -> aggressor
    # Make the joining case common: contact with the aggressor and an alliance of the victim.
    for i in range(8):
        if rng.random() < 0.55:
            row[i] |= 8
        if rng.random() < 0.7:
            column[i] |= 1
            column[i] &= ~0x2008 if rng.random() < 0.7 else ~0
    # The cell victim -> aggressor is in both lists: the first test of the routine reads its
    # contact bit.
    word = (row[aggressor] & ~1) | rng.choice((1, 1, 1, 0))
    row[aggressor] = column[victim] = word
    return {"victim": victim, "aggressor": aggressor, "row": row, "column": column,
            "attitude": [rng.choice((0, 10, 50, 99, 100, 155, 200, 255)) for _ in range(8)],
            "human": rng.choice((0, 0xFF, 1 << aggressor, 1 << victim, 1 << aggressor,
                                 rng.randrange(256))),
            "active": rng.randrange(8), "net": rng.choice((0, 1, 2, 3, 4)),
            "language": rng.choice((0, 1)), "turn": rng.randrange(1, 500)}


def run_case(o, case):
    o.reset()
    v, g = case["victim"], case["aggressor"]
    o.case = case
    o.w(sc.HUMAN_MASK, case["human"], "<B")
    o.w(sc.ACTIVE_CIV, case["active"], "<i")
    o.w(sc.NET_MODE, case["net"], "<B")
    o.w(0x6076E1, case["language"], "<b")
    o.w(TURN, case["turn"], "<h")
    for a in range(8):
        for b in range(8):
            o.w(sc.TREATY + a * sc.CIV_STRIDE + 4 * b, 0, "<I")
            o.w(ATTITUDE + a * sc.CIV_STRIDE + b, 0, "<B")
            o.w(STAMP + a * sc.CIV_STRIDE + 2 * b, 0, "<H")
    for i in range(8):
        o.w(sc.TREATY + v * sc.CIV_STRIDE + 4 * i, case["row"][i], "<I")
        o.w(sc.TREATY + i * sc.CIV_STRIDE + 4 * g, case["column"][i], "<I")
        o.w(ATTITUDE + i * sc.CIV_STRIDE + g, case["attitude"][i], "<B")
    o.call(ROUTINE, v, g)
    return {
        "calls": list(o.calls),
        "words": {f"{a}.{b}": o.r(sc.TREATY + a * sc.CIV_STRIDE + 4 * b, "<I")
                  for a in range(8) for b in range(8)},
        "attitudes": {f"{a}.{b}": o.r(ATTITUDE + a * sc.CIV_STRIDE + b, "<B")
                      for a in range(8) for b in range(8)},
        "stamps": {f"{a}.{b}": o.r(STAMP + a * sc.CIV_STRIDE + 2 * b, "<H")
                   for a in range(8) for b in range(8)},
    }


def encode(case, r):
    def changed(table, inputs):
        return ",".join(f"{k}={v:x}" for k, v in table.items() if v != inputs.get(k, 0)) or "-"

    v, g = case["victim"], case["aggressor"]
    words_in = {f"{v}.{i}": case["row"][i] for i in range(8)}
    for i in range(8):
        words_in[f"{i}.{g}"] = case["column"][i]
    att_in = {f"{i}.{g}": case["attitude"][i] for i in range(8)}
    calls = "+".join(r["calls"]) or "-"
    row = ",".join(f"{w:x}" for w in case["row"])
    column = ",".join(f"{w:x}" for w in case["column"])
    attitude = ",".join(str(a) for a in case["attitude"])
    return (f"{v} {g} {row} {column} {attitude} {case['human']:x} {case['active']} {case['net']} "
            f"{case['language']} {case['turn']} -> {changed(r['words'], words_in)} "
            f"{changed(r['attitudes'], att_in)} {changed(r['stamps'], {})} {calls}")


HEADER = ("# victim aggressor row(victim->i,hex) column(i->aggressor,hex) attitude(i towards "
          "aggressor) human(hex) active net language turn -> changed treaty words (a.b=hex) "
          "changed attitudes changed stamps calls(box/net, in order)\n")


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(0x44AB7D)
    lines, joined = [], 0
    for _ in range(a.count):
        case = random_case(rng)
        result = run_case(o, case)
        joined += any(w != 0 for k, w in result["stamps"].items()) or bool(result["calls"])
        lines.append(encode(case, result))
    text = HEADER + "\n".join(lines) + "\n"
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x44ab7d (the war cascade: allies join)", "cases": a.count,
              "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
