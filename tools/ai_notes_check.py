#!/usr/bin/env python3
"""The original AI's note tables (#114): `0x4792e5`, `0x479afc` and `0x4796d0`, with `0x479483`, `0x4793d9` and `0x56ca80`.

Executes the unpatched civ2.bak routines under Unicorn on the harness and 20x20 wrapping map of `ai_ring_common`, called natively
with a random civ and random tables, and records the civ's tables and the units' go-to orders after the call:

* `0x4792e5(civ, kind, x, y, radius)` clears the plan notes (the 16-entry table at `0x5f7532`, 8 bytes each: x, y, map, kind, value,
  `0x5f73b2 + 0x180`) of the kind within `radius` (`0x566dad`) of the tile: kind `0xff`, value 0;
* `0x479afc(civ, x, y, map, kind, value)` writes a plan note unless the same x, y, map and kind is held with a value at least as
  large; the table is kept in descending value order: the first entry with a smaller value or kind `0xff` is where it goes, the
  entries below it moved down one (`0x479483`; the last falls off);
* `0x4796d0(civ, x, y, kind, value, map)` does the same on the 48-entry AI table (`0x5f73b2`, `0x4793d9` the move), and before it, for the
  active civ (the byte `0x607655`) when it is not human and the kind is 2 or 3, sends every live unit of the civ on the map, with moves left
  (`0x56ca80`: on the map, orders not 3, moves left), of the type whose role byte (`+0x12`) is the kind, on the landmass of the tile (`0x5701d1`),
  with moves left at least twice the distance (`0x566dad`), there: orders `0x0c` and go-to x, y.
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
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

PLAN_CLEAR, PLAN_NOTE, AI_NOTE = 0x4792E5, 0x479AFC, 0x4796D0
AI_TABLE, PLAN_TABLE, ACTIVE = 0x5F73B2, 0x5F7532, 0x607655


class Original(rc.Original):
    def _note_ai(self, cpu, _address, _size, _):
        """The base harness stubs the note writer `0x4796d0`; this probe runs it natively, so the stub does nothing."""


def random_slots(rng, n, spots, kinds):
    slots = []
    for _ in range(n):
        if rng.random() < 0.3:
            slots.append((7, 7, 5, -1, rng.choice((0, 3, -2))))
        else:
            slots.append((rng.choice(spots)[0], rng.choice(spots)[1], rng.choice((0, 0, 1)), rng.choice(kinds),
                          rng.choice((-3, 0, 1, 2, 5, 9, 20, 127, -128))))
    return slots


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.2, slot0_rate=0.25)
    mover = case["units"][0]
    tids = sorted(au.UNIT_TYPES)
    tiles = list(sea.tiles_on_map())
    for _ in range(rng.choice((2, 4, 6, 8))):
        rc.add_unit(case, rng.choice(tids), rng.randrange(8), rng.choice(tiles), cap=au.SLOTS - 2)
    for u in case["units"]:
        u["orders"] = rng.choice((0xFF, 0xFF, 3, 0x0C, 5))
    civ = rng.choice([u["owner"] for u in case["units"]])
    case["civ"] = civ
    # Slot 0 as one of the civ's units (the go-to loop walks the table from it), before anything is keyed by slot.
    if all(u["slot"] != 0 for u in case["units"]) and rng.random() < 0.3:
        rc.move_to_low_slot(case, rng.choice([u for u in case["units"] if u["owner"] == civ]), 0)
    case["routine"] = rng.choice(("plan_clear", "plan_note", "ai_note", "ai_note", "ai_note"))
    spots = [mover["at"]] + tiles[:6] + [rng.choice(tiles) for _ in range(6)]
    kinds = (-1, 1, 2, 3, 4, 0x15, 0x12)
    case["ai"] = random_slots(rng, 48, spots, kinds)
    case["plan"] = random_slots(rng, 16, spots, kinds)
    if rng.random() < 0.4:  # keep the tables in descending order, as the routines leave them
        case["ai"].sort(key=lambda s: -s[4])
        case["plan"].sort(key=lambda s: -s[4])
    at = rng.choice(spots)
    case["args"] = {"x": at[0], "y": at[1], "kind": rng.choice((1, 2, 2, 3, 3, 4, 0x15)), "value": rng.choice((-3, 0, 1, 2, 5, 9, 20)),
                    "map": rng.choice((0, 0, 0, 1)), "radius": rng.choice((0, 1, 2, 5, 20))}
    # An existing note the call repeats, with a smaller or larger value, in a share of the cases.
    if rng.random() < 0.3:
        i = rng.randrange(48)
        case["ai"][i] = (at[0], at[1], case["args"]["map"], case["args"]["kind"], rng.choice((1, 5, 9, 20)))
        j = rng.randrange(16)
        case["plan"][j] = (at[0], at[1], case["args"]["map"], case["args"]["kind"], rng.choice((1, 5, 9, 20)))
    case["active"] = civ if rng.random() < 0.8 else rng.randrange(8)
    case["humans"] = rng.choice((0, 0, 0, 0xFE, 1 << civ, rng.randrange(256)))
    case["roles"] = {t: rng.choice((0, 1, 2, 3, 4, 5, 5)) for t in tids}
    case["spent"] = {u["slot"]: rng.choice((0, 0, 1, 3, 9, 30)) for u in case["units"]}
    for u in case["units"]:
        u["spent"] = case["spent"][u["slot"]]
    if case["routine"] == "ai_note" and rng.random() < 0.7:
        # The go-to part: the active, non-human civ notes a kind-2 or kind-3 task; its units of that role, near, with moves left, go.
        case["active"] = civ if rng.random() < 0.75 else (civ + 1) % 8  # the other civ's note sends nobody
        if rng.random() < 0.85:  # a human civ's note sends nobody
            case["humans"] &= ~(1 << civ) & 0xFF
        else:
            case["humans"] |= 1 << civ
        case["args"]["kind"] = rng.choice((2, 3, 2, 3, 1, 4))  # kinds 1 and 4 send nobody either
        case["args"]["map"] = 0
        # Near across the seam too: the distance wraps in x only.
        near = [t for t in tiles if min(abs(t[0] - at[0]), 20 - abs(t[0] - at[0])) <= 3 and abs(t[1] - at[1]) <= 3] or tiles
        for u in case["units"]:
            if u["owner"] == civ:
                u["at"] = rng.choice(near)
                u["spent"] = case["spent"][u["slot"]] = rng.choice((0, 0, 1, 2, 3, 4, 5, 6, 30))  # 30: no moves left
                u["orders"] = rng.choice((0xFF, 0xFF, 5, 3))
                if rng.random() < 0.6:  # on the note's landmass, so the distance test is reached
                    case["landmass_map"][u["at"]] = case["landmass_map"][at]
                if rng.random() < 0.6:
                    case["roles"][u["type"]] = case["args"]["kind"]
        case["ai"] = [(7, 7, 5, -1, 0)] * 48 if rng.random() < 0.5 else case["ai"]
    if case["routine"] == "ai_note" and rng.random() < 0.25:
        # The table's far end: full and descending, the note belongs near the last entries (the run shift stops at 47), or the
        # note is held in the last entry.
        case["ai"] = [(rng.choice(spots)[0], rng.choice(spots)[1], 0, rng.choice((1, 2, 3, 4)), 100 - i) for i in range(48)]
        if rng.random() < 0.5:
            case["args"]["value"] = rng.choice((56, 55, 54, 53))
        else:
            case["ai"][47] = (at[0], at[1], case["args"]["map"], case["args"]["kind"], 53)
            case["args"]["value"] = rng.choice((50, 53))
    case["orders"] = mover["orders"]
    case["mission"] = 0
    case["goto"] = (-1, -1)
    return case


def write_slots(o, base, slots):
    for i, (x, y, m, kind, value) in enumerate(slots):
        at = base + 8 * i
        o.w(at, x, "<h")
        o.w(at + 2, y, "<h")
        o.w(at + 4, m, "<h")
        o.w(at + 6, kind, "<b")
        o.w(at + 7, value, "<b")


def read_slots(o, base, n):
    return [(o.r(base + 8 * i, "<h"), o.r(base + 8 * i + 2, "<h"), o.r(base + 8 * i + 4, "<h"), o.r(base + 8 * i + 6, "<b"),
             o.r(base + 8 * i + 7, "<b")) for i in range(n)]


def enc(slots):
    return "+".join("".join(f"{v & 0xFFFF:04x}" for v in s) for s in slots)


def run_case(o, case):
    rc.run_setup(o, case)
    civ = case["civ"]
    for c in range(8):
        write_slots(o, AI_TABLE + rc.STRIDE * c, [(7, 7, 5, -1, 0)] * 48)
        write_slots(o, PLAN_TABLE + rc.STRIDE * c, [(7, 7, 5, -1, 0)] * 16)
    write_slots(o, AI_TABLE + rc.STRIDE * civ, case["ai"])
    write_slots(o, PLAN_TABLE + rc.STRIDE * civ, case["plan"])
    o.w(ACTIVE, case["active"], "<b")
    o.w(rc.HUMANS, case["humans"], "<B")
    for t, r in case["roles"].items():
        o.w(au.TYPES + 40 * t + 0x12, r, "<B")
    moves = {u["slot"]: o.call(0x568F99, u["slot"]) for u in case["units"]}
    a = case["args"]
    before = {u["slot"]: (o.r(au.UNITS + 40 * u["slot"] + 0x11, "<B"), o.r(au.UNITS + 40 * u["slot"] + 0x14, "<h"),
                          o.r(au.UNITS + 40 * u["slot"] + 0x16, "<h")) for u in case["units"]}
    if case["routine"] == "plan_clear":
        o.call(PLAN_CLEAR, civ, a["kind"], a["x"], a["y"], a["radius"])
    elif case["routine"] == "plan_note":
        o.call(PLAN_NOTE, civ, a["x"], a["y"], a["map"], a["kind"], a["value"])
    else:
        o.call(AI_NOTE, civ, a["x"], a["y"], a["kind"], a["value"], a["map"])
    ai_after = read_slots(o, AI_TABLE + rc.STRIDE * civ, 48)
    plan_after = read_slots(o, PLAN_TABLE + rc.STRIDE * civ, 16)
    other = read_slots(o, AI_TABLE + rc.STRIDE * ((civ + 1) % 8), 2)
    sent = []
    for u in case["units"]:
        now = (o.r(au.UNITS + 40 * u["slot"] + 0x11, "<B"), o.r(au.UNITS + 40 * u["slot"] + 0x14, "<h"),
               o.r(au.UNITS + 40 * u["slot"] + 0x16, "<h"))
        if now != before[u["slot"]]:
            sent.append(f"{u['slot']}:{now[0]:x}:{now[1]}:{now[2]}")
    positions = rc.stack_positions(o, case)
    roles = ",".join(f"{t}:{r}" for t, r in sorted(case["roles"].items()))
    line = " ".join(map(str, [
        f"{case['routine']},{civ},{a['x']},{a['y']},{a['kind']},{a['value']},{a['map']},{a['radius']},{case['active']},{case['humans']}",
        rc.enc_units(case, positions), rc.enc_tiles(o), roles,
        ",".join(f"{s}:{m}" for s, m in sorted(moves.items())), enc(case["ai"]), enc(case["plan"]), "->",
        enc(ai_after), enc(plan_after), enc(other), "+".join(sent) or "-"]))
    return line, case["routine"]


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5970)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-notes.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-notes-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    routines: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        line, name = run_case(o, case)
        routines[name] = routines.get(name, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_notes_check.py",
        "routines": routines,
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
