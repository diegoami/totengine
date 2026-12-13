#!/usr/bin/env python3
"""Original Poison Water Supply mission (#566): the handler 0x4a7053 of the Diplomat mission
routine 0x4a53ab(unit, city), with the Spy escape 0x4a46c6 it ends in, executed from the
unpatched civ2.bak under Unicorn.

As tools/sabotage_check.py (whose worlds, stubs and case generator it reuses) the whole routine
runs from its first instruction: a human's menu pick of mission 4 and a computer's choice
(0x4a59d8) both reach the handler. The handler does the following, all run natively here:

* 0x4a4c7f(thief, victim): the INCIDENT question of a human civ under a treaty bit 0xe;
* the city's size byte (+0x0b) is decremented when above 1, otherwise the food box word
  (+0x1c) is cleared - there is no other test, no human gate and no defender roll;
* 0x42fa90(city, thief): the thief civ's knowledge of the city is refreshed (bit of the thief
  in the mask +0x0e, the size copied to the per-civ byte +0x0f + civ);
* the tile, window and notice routines (0x467d19, 0x4ee094, 0x4f0910) and the messages are
  recorded;
* the escape 0x4a46c6(unit, mode, victim) with the mode `abs(rand()) & 1`: one more draw than
  the escape's own, and a mode 1 changes the escape's chance.

Replaced callees: as in sabotage_check. Run unchanged: 0x42fa90, 0x4a4c7f, 0x4a46c6, the
nearest city, the menu and dispatch, the first missions. The vectors hold synthetic numbers
only.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sabotage_check as sb  # noqa: E402
import steal_tech_check as sc  # noqa: E402

CITIES, CITY_SLOT = sc.CITIES, sc.CITY_SLOT
SIZE_AT, KNOWN_AT, SIZES_AT, FOOD_AT = 0x0B, 0x0E, 0x0F, 0x1C


class Original(sb.Original):
    """The sabotage probe's CPU: Poison Water Supply runs, Plant Nuclear Device stops."""

    FIRST_STOP = 5


def random_case(rng, worlds):
    case = sb.random_case(rng, worlds)
    case["pick"] = rng.choice((4, 4, 4, 4, 4, 4, 0, 1, 2, 3))
    case["size"] = rng.choice((1, 1, 1, 2, 3, rng.randint(1, 30), rng.randint(0, 255)))
    if case["pick"] == 4 and rng.random() < 0.75:  # the menu offers it to a Spy only
        case["type"] = sc.SPY
        # The computer's choice (0x4a59d8) is Poison Water under treaty bit 0x10 when the
        # first draw is a multiple of 3 and no bit 0x04/0x08 overrides it.
        if rng.random() < 0.6:
            case["treaty"] = (case["treaty"] | 0x10) & ~0x0C
            case["draws"][0] -= case["draws"][0] % 3
    case["food"] = rng.choice((0, rng.randint(0, 65535)))
    case["known"] = rng.randint(0, 255)
    case["sizes"] = bytes(rng.randint(0, 40) for _ in range(8))
    return case


def run_case(o, case, worlds):
    import struct
    sc.setup(o, case, worlds)
    base = CITIES + 92 * CITY_SLOT
    o.cpu.mem_write(base + SIZE_AT, bytes([case["size"]]))
    o.w(base + FOOD_AT, case["food"], "<H")
    o.cpu.mem_write(base + KNOWN_AT, bytes([case["known"]]) + case["sizes"])
    o.cpu.mem_write(base + sb.IMPROVEMENTS_AT, case["buildings"])
    o.w(base + sb.SHIELD_BOX_AT, case["shield_box"], "<H")
    o.case = case
    o.call(sc.dc.MISSION, sc.THIEF_SLOT, CITY_SLOT)
    civ, owner = case["civ"], case["owner"]
    unit = sc.UNITS + 40 * sc.THIEF_SLOT
    return {
        "items": list(o.items), "dispatched": list(o.dispatched), "stopped": o.stopped,
        "calls": list(o.calls), "draws": o.draws_used,
        "treaty": o.r(sc.TREATY + civ * sc.CIV_STRIDE + 4 * owner, "<I"),
        "back": o.r(sc.TREATY + owner * sc.CIV_STRIDE + 4 * civ, "<I"),
        "spent": o.r(unit + 0x0A, "<B"), "x": o.r(unit, "<h"), "y": o.r(unit + 2, "<h"),
        "word": o.r(unit + 6, "<H"),
        "flags": o.r(base + 6, "<I"),
        "size": o.r(base + SIZE_AT, "<B"), "food": o.r(base + FOOD_AT, "<H"),
        "known": bytes(o.cpu.mem_read(base + KNOWN_AT, 9)),
        "buildings": bytes(o.cpu.mem_read(base + sb.IMPROVEMENTS_AT, 5)),
        "shield_box": o.r(base + sb.SHIELD_BOX_AT, "<H"),
    }


def encode(case, result, worlds):
    left, right = sc.encode(case, result, worlds).split(" -> ")
    left += f" {case['size']} {case['food']} {bytes([case['known']]).hex()}{case['sizes'].hex()}"
    items, dispatched, stopped, draws, treaty, back, spent, x, y, word, flags, calls = \
        right.split(" ")
    right = " ".join((items, dispatched, stopped, draws, treaty, back, spent, x, y, word,
                      flags, calls, str(result["size"]), str(result["food"]),
                      result["known"].hex()))
    return f"{left} -> {right}"


HEADER = sc.HEADER.replace("barb_option ->", "barb_option size food known_and_sizes(hex) ->"
                           ).replace("city_flags(hex) calls",
                                     "city_flags(hex) calls size_after food_after known_after(hex)")


def run(binary, count, seed=5664):
    o = Original(binary)
    rng = random.Random(seed)
    worlds = [sc.make_world(rng) for _ in range(sc.WORLDS)]
    lines = [HEADER] + [sc.world_line(i, w) for i, w in enumerate(worlds)]
    summary = {"cases": count, "human": 0, "computer": 0, "reached": 0, "shrunk": 0,
               "food_cleared": 0, "asked": 0, "escaped": 0, "lost": 0}
    for _ in range(count):
        case = random_case(rng, worlds)
        result = run_case(o, case, worlds)
        calls, d = result["calls"], result["dispatched"]
        summary["human" if result["items"] else "computer"] += 1
        if d and d[-1] == 4:
            summary["reached"] += 1
            if result["size"] != case["size"]:
                summary["shrunk"] += 1
            elif result["food"] != case["food"]:
                summary["food_cleared"] += 1
        if any(c.startswith("ask:") for c in calls):
            summary["asked"] += 1
        if any(c.startswith("place:") for c in calls):
            summary["escaped"] += 1
        if any(c.startswith("incident:") for c in calls):
            summary["lost"] += 1
        lines.append(encode(case, result, worlds))
    return lines, summary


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
    lines, summary = run(binary, a.count)
    text = "\n".join(lines) + "\n"
    report = {
        "source": "civ2.bak",
        "source_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x4a7053 (Poison Water Supply) inside 0x4a53ab, with 0x4a46c6",
        "executed_unchanged": ["0x42fa90", "0x4a4c7f", "0x4a4bda", "0x4a46c6",
                               "0x42fffc/0x435dd0/0x566dad", "0x4545d2", "0x4a5f29",
                               "0x4a67b2", "0x4a5bc7", "0x4a5d7c"],
        "replaced": {
            "0x41b190/0x411c20/0x41f290": "the questions, answered from the case",
            "0x49dedf/0x4a411a": "the technology grant and the incident routine (recorded)",
            "0x569afe/0x56cddc": "unit placement and movement exhaustion",
            "0x56a8c2/0x56c652": "unit deletion (recorded)",
            "0x467d19/0x4ee094/0x4f0910/0x45a4b0/0x40cef0/0x40cfc0/0x40cf90":
                "the tile, window, notices and messages",
            "0x5b11d0": "CRT rand() answered from the case's draws",
        },
        "summary": summary,
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(summary))


if __name__ == "__main__":
    main()
