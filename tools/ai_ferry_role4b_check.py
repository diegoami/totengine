#!/usr/bin/env python3
"""The unit AI's role-4 ferry continuation: `0x50ee31` from `0x512dba` to the
port-search result handling and notes, stopping at `0x513464` or `0x51b1d4`
(#114).

The probe class of part B: the unit AI is entered at `0x512dba` from a
sentinel frame with the locals the role-4 port search left (best score
`-0x34`, selected city `-0x160` and its counter `-0x28`, the allow flag
`-0x140`, the candidate flag `-0xd8`), the sea stack pass's mask `-8` and
cleared count `-0x30`, the nearest city distance `-0x178`, the unit `-0x168`,
own city `-0x3c`, own-city distance `-0x38`, landmass `-0xfc`, civ counter
`-0xf4` and owner `-0x180`. The AI note `0x4796d0` and the uniform draw
`0x554aa0(0,3)` are stubbed and recorded; `0x5691ed`, `0x56b92f` and
`0x50cd73` run natively over the vector's units and per-civ/landmass tables.

What it does (read from the disassembly): at nearest-city distance 0 the
mask/cleared/hold parity test may raise the best score to 1000. The score
multiplier `-0x6c` is 4 when the selected city's counter `-0x28` is 4, else
2; when `3 * mult` exceeds the best score the unit's byte `+0xf` becomes
`-1 - (selected city & 0x3f)`, the selected city's flags gain `0x600`, and
(when the allow flag `-0x140` is clear) notes fire by the counter/role-5
checks at the unit's destination words; the block then leaves at `0x513464`.
Otherwise, at own distance 0, a stack with fewer than two role-4 units and
the random draw (`!= 0` or best == 1000) allowing, the boost table's `0x10`
bit clear and the want/counter/allow tests passing, the own city's flags
gain `0x600`, notes fire for its tile and the unit's destination words, and
`-0xc4 = 8` leaves at `0x51b1d4`.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_ring_gate_check as low  # noqa: E402
import air_units_check as au  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402

ENTRY = 0x512DBA
RAND = 0x554AA0
STRIDE = 3348
LANDMASSES = 6
W6A70, B7070, B7170, B6E70 = 0x5F6A70, 0x5F7070, 0x5F7170, 0x5F6E70
TURN = 0x607648
STOPS = {
    0x513464: "513464",
    0x51B1D4: "51b1d4",
}


class Original(ub.Original):
    ENTRY = ENTRY
    STUB_GOTO = False
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        self.notes = []
        self.rand_calls = []
        self.draw = 0
        self.cpu.hook_add(UC_HOOK_CODE, self._rand_draw, begin=RAND, end=RAND)

    def _note_ai(self, cpu, _address, _size, _):
        values = [self._arg(cpu, n) for n in range(1, 7)]
        self.notes.append(":".join(map(str, values)))
        self._return(cpu, 0)

    def _rand_draw(self, cpu, _address, _size, _):
        lo, hi = self._arg(cpu, 1), self._arg(cpu, 2)
        self.rand_calls.append((lo, hi))
        self._return(cpu, max(lo, min(hi, self.draw)))

    def run_part(self, locals_):
        self.notes = []
        self.rand_calls = []
        return super().run_part(locals_)


def add_unit(case, typ, owner, at, rng):
    if len(case["units"]) >= 14:
        return None
    slot = next(s for s in range(2, au.SLOTS) if s not in {u["slot"] for u in case["units"]})
    unit = {"type": typ, "owner": owner, "at": at, "orders": 0xFF,
            "spent": 0, "counter": 0, "damage": 0, "veteran": 0, "slot": slot}
    case["units"].append(unit)
    case["placement"].append(slot)
    return unit


def random_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    me = mover["owner"]
    case["slot0"] = 0
    origin = mover["at"]
    tiles = list(sea.tiles_on_map())
    # A few contexts have enough cities for a selected slot with bit 5 set
    # (the passenger tag masks the city slot with 0x3f, not 0x1f).
    high = rng.random() < 0.04
    n = rng.choice((33, 34, 35, 36)) if high else rng.choice((1, 1, 2, 2, 3, 4))
    spots = rng.sample(tiles, n)
    case["cities"] = [
        {"at": t, "owner": rng.randrange(1, 8), "airport": False, "lifted": False,
         "flags": rng.choice((0, 0, 0x100, 0x200, 0x80, 0x600, 0x7FF))}
        for t in spots
    ]
    case["units"] = [mover]
    case["placement"] = [mover["slot"]]
    tids = sorted(au.UNIT_TYPES)
    if rng.random() < 0.1:
        dest = (-1, -1)
    elif rng.random() < 0.4:
        dest = rng.choice(spots)
    elif rng.random() < 0.2:
        dest = origin
    else:
        dest = rng.choice(tiles)
    for _ in range(rng.choice((0, 1, 1, 2, 3))):
        add_unit(case, rng.choice(tids), me, origin, rng)
    role5_type = None
    if dest != (-1, -1) and dest != origin and rng.random() < 0.7:
        role5_type = rng.choice(tids)
        add_unit(case, role5_type, rng.randrange(0, 8), dest, rng)
    for u in case["units"]:
        u["type"] = rng.choice(tids)
    case["types"] = {}
    for typ in tids:
        case["types"][typ] = (rng.choice((0, 0, 0, 2)),
                              rng.choice((0, 0, 1, 2, 3, 3, 4, 8)),
                              rng.choice((0, 1, 1, 2, 4, 4, 5, 5, 9)))
    for u in case["units"][1:]:
        if u["at"] == origin and rng.random() < 0.6:
            dom, hold, _ = case["types"][u["type"]]
            case["types"][u["type"]] = (dom, hold, 4)
    if role5_type is not None:
        dom, hold, _ = case["types"][role5_type]
        case["types"][role5_type] = (dom, hold, 5)
    for u in case["units"]:
        u["work"] = rng.choice((0, 0, 1, 3, 7, 0x80, 0xFE, 0xFF))
        u["orders"] = rng.choice((0xC, 0xFF, 3, 0, 1, 2))
    # Frame locals.
    case["nearest_dist"] = rng.choice((0, 0, 0, 0, 1, 2, 5))
    case["mask"] = rng.choice((0, 0x20, 0x20, 0x20, 0xA0, 0x21, 0x80, 0x120))
    case["cleared"] = rng.choice((0, 0, 1, 2, 3, 4, 5))
    case["best"] = 0 if high else rng.choice((0, 1, 2, 4, 5, 6, 8, 12, 20, 999, 1000))
    case["counter28"] = rng.choice((0, 1, 2, 3, 4, 4, 5, 5, 7))
    live = list(range(1, n + 1))
    case["selected"] = rng.choice((33, 34, 35, 36)) if high else rng.choice(live)
    case["flag140"] = rng.choice((0, 0, 0, 1))
    case["own_distance"] = rng.choice((0, 0, 0, 1, 2, 5))
    case["landmass"] = rng.choice((1, 2, 3, 4, 5))
    case["f4"] = rng.choice((0, 0, 1, 2, 4, 4, 5, 5, 7))
    case["own_slot"] = rng.choice(live)
    case["d8"] = rng.choice((0, 0, 1))
    case["draw"] = rng.randrange(4)
    case["turn"] = rng.choice((1, 7, 8, 16, 31, 37, 40))
    case["dest"] = dest
    case["tables"] = {
        "want": [rng.choice((0, 1, 2, 3, 5, 8, 12)) for _ in range(8 * LANDMASSES)],
        "allow": [rng.choice((0, 0, 0, 1, 2)) for _ in range(8 * LANDMASSES)],
        "boost": [rng.choice((0, 0, 0, 0x10, 0x11, 0x01)) for _ in range(8 * LANDMASSES)],
        "cities": [rng.choice((0, 1, 2, 3, 5, 8, 12)) for _ in range(8 * LANDMASSES)],
    }
    low.low_unit(rng, case, case["units"], 0.35)
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    dest_x, dest_y = case["dest"]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 0x14, dest_x, "<h")
    o.w(base + 0x16, dest_y, "<h")
    for typ, (dom, hold, role) in case["types"].items():
        tb = au.TYPES + 40 * typ
        o.w(tb + 9, dom, "<B")
        o.w(tb + 0x11, hold, "<b")
        o.w(tb + 0x12, role, "<b")
    for u in case["units"]:
        ub_ = au.UNITS + 40 * u["slot"]
        o.w(ub_ + 0x0F, u["work"], "<B")
        o.w(ub_ + 0x11, u["orders"], "<B")
    for i, c in enumerate(case["cities"]):
        o.w(sea.CITIES + 92 * (1 + i) + 6, c["flags"], "<I")
    for civ in range(8):
        for lm in range(LANDMASSES):
            k = civ * LANDMASSES + lm
            o.w(W6A70 + civ * STRIDE + 2 * lm, case["tables"]["want"][k], "<H")
            o.w(B7070 + civ * STRIDE + lm, case["tables"]["allow"][k], "<B")
            o.w(B7170 + civ * STRIDE + lm, case["tables"]["boost"][k], "<B")
            o.w(B6E70 + civ * STRIDE + lm, case["tables"]["cities"][k], "<B")
    o.draw = case["draw"]
    o.w(TURN, case["turn"], "<h")
    locals_ = {
        0x178: case["nearest_dist"], 0x168: mover["slot"], 0x8: case["mask"],
        0x30: case["cleared"], 0x34: case["best"], 0x28: case["counter28"],
        0x160: case["selected"], 0x140: case["flag140"], 0x38: case["own_distance"],
        0xFC: case["landmass"], 0xF4: case["f4"], 0x180: me,
        0x3C: case["own_slot"], 0xD8: case["d8"],
    }
    stop = o.run_part(locals_)
    positions = {}
    for u in case["units"]:
        cur = u["slot"]
        seen = set()
        while cur >= 0 and cur not in seen and len(seen) <= au.SLOTS:
            seen.add(cur)
            p = o.r(au.UNITS + 40 * cur + 0x1A, "<h")
            if p < 0 or p == cur:
                break
            cur = p
        pos = 0
        cur = cur
        seen = set()
        while cur >= 0 and cur not in seen and pos <= au.SLOTS:
            seen.add(cur)
            if cur == u["slot"]:
                break
            cur = o.r(au.UNITS + 40 * cur + 0x1C, "<h")
            pos += 1
        positions[u["slot"]] = min(pos, au.SLOTS)
    types = ua.j(f"{typ},{dom},{hold},{role}"
                 for typ, (dom, hold, role) in sorted(case["types"].items()))
    cities = ua.j(f"{c['at'][0]},{c['at'][1]},{c['owner']},0x{c['flags']:x}"
                  for c in case["cities"])
    units = ua.j(
        f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]},"
        f"{positions[u['slot']]},0x{u['work']:x},0x{u['orders']:x}" for u in case["units"])
    tables = "/".join(",".join(str(v) for v in case["tables"][k])
                      for k in ("want", "allow", "boost", "cities"))
    flags_after = ua.j(
        f"0x{o.r(sea.CITIES + 92 * (1 + i) + 6, '<I'):x}"
        for i in range(len(case["cities"])))
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    notes = "+".join(o.notes) if o.notes else "-"
    line = " ".join(map(str, [
        f"{case['nearest_dist']},{case['mask']},{case['cleared']},{case['best']},"
        f"{case['counter28']},{case['selected']},{case['flag140']},"
        f"{case['own_distance']},{case['landmass']},{case['f4']},"
        f"{case['own_slot']},{case['d8']},{case['draw']},{dest_x},{dest_y},"
        f"{case['turn']}",
        cities if cities != "-" else "-",
        types, units, tables, "->", stop, frame,
        f"0x{o.r(base + 0x0F, '<B'):x}", flags_after, notes]))
    return line, (stop, o.notes)


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5865)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ferry-role4b.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ferry-role4b-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    slot0: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        low.tally(slot0, case)
        line, (stop, _notes) = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_ferry_role4b_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
        "count": args.count,
        "seed": args.seed,
        "slot0": dict(sorted(slot0.items())),
        "vectors_sha256": hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest(),
    }
    Path(args.out).write_text(json.dumps(report, indent=2) + "\n")
    Path(args.vectors).write_text("\n".join(lines) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "vectors_sha256"}))
    print("sha256", report["vectors_sha256"][:16], "…")


if __name__ == "__main__":
    main()
