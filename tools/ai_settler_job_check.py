#!/usr/bin/env python3
"""The unit AI's settler section, role-5 go-to and ferry-request block: `0x50ee31` from `0x517000` to `0x517352` (#114).

Entered at `0x517000` (after the job-search gate, `tools/ai_settler_maps2_check.py`) from a sentinel frame with the
locals the block reads: the role `-0xe0`, `-0x154`, `-0x128`, `-0xb0`, the unit `-0x168`, its civ `-0x180` and its
tile `-0xd0`/`-0xe4`; stops at `0x517352` (the next block), at `0x517c24` (the role-0x15 block, where every closed
gate lands) or at the exits `0x51b15c` (a polluted tile ahead) and `0x51b157` (a human civ's go-to onto a polluted
tile). The AI note `0x4796d0` and the plan-slot consumer `0x4792e5` are recorded (`note:`/`req:`); every other
callee runs natively.

What it does: a role-5 unit with go-to orders (`0x0c`) whose destination holds a city sets `-0xb0`. A unit with
`-0x154` set, `-0x128` and `-0xb0` clear, on a tile that is neither ocean nor a city, asks whether its own stack
counts above 1 (`0x56b64b(unit, 2)`); if not it looks round the eight ring tiles for one that is on the map, landable
for its type (`0x57073a`) and held by a unit (`0x57054f`), and without one it notes the AI
(`0x4796d0(me, x, y, 1, 2, map)`). It then asks the plan-slot consumer `0x4792e5(me, 0x15, x, y, 0)`; a polluted
tile (`0x570f15 & 0x82 == 0x80`) gives orders 9 and the mission byte `0x70`.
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

ENTRY = 0x517000
STOPS = {0x517352: "517352", 0x517C24: "517c24", 0x51B15C: "51b15c", 0x51B157: "51b157"}
REQUEST = 0x4792E5


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._request, begin=REQUEST, end=REQUEST)

    def _request(self, cpu, _address, _size, _):
        self.log.append("req:" + ":".join(str(self._arg(cpu, n)) for n in range(1, 6)))
        self._return(cpu, 0)

    def run_part(self, locals_):
        self.popups = []
        stop = super().run_part(locals_)
        self.log += [p for p in self.popups if p.startswith("NOTE")]
        return stop


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3, 0.5)), edge=0.3, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    # The ring tiles that wrap through the seam (the column taken modulo the width).
    ring += [(t[0] % 20, t[1]) for t in rc.neighbours(here) if 0 <= t[1] < 20 and (t[0] % 20, t[1]) in case["terrain"]
             and t not in case["terrain"]]
    tids = sorted(au.UNIT_TYPES)
    open_gates = rng.random() < 0.7
    if open_gates:
        case["cities"] = [c for c in case["cities"] if c["at"] != here]
        case["terrain"][here] = rng.choice((0, 2, 2, 4))
        if rng.random() < 0.08:
            # A city of civ 0 on the unit's own tile (owner 0 is a real owner, not "none").
            case["cities"].append({"at": here, "owner": 0, "airport": False, "lifted": False, "flags": 0,
                                   "size": 3, "routes": []})
    for _ in range(rng.choice((0, 1, 1, 2, 3))):
        if ring:
            spot = rng.choice(ring)
            for _ in range(rng.choice((1, 1, 2))):
                rc.add_unit(case, rng.choice(tids), rng.choice((me, me, rng.randrange(8))), spot)
    for _ in range(rng.choice((0, 0, 1, 2))):
        rc.add_unit(case, rng.choice(tids), me, here)
    if open_gates:
        for t in ring:
            if rng.random() < 0.5:
                case["terrain"][t] = rng.choice((0, 2, 2, 4))
    tiles = list(sea.tiles_on_map())
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 0x0C, 0x0C, 3)) if open_gates else rng.choice((0xFF, 0x0C, 3))
    case["goto"] = rng.choice((tuple(rng.choice(tiles)), tuple(rng.choice(tiles)), (-1, -1), (0, 0), (25, 3), here))
    case["flags"] = {t: rng.choice((0, 0, 0x80, 0x82, 0x02, 0x40, 0xC0))
                     for t in (here, *ring, case["goto"]) if rng.random() < 0.3 and t in case["terrain"]}
    if rng.random() < 0.3:
        case["cities"].append({"at": case["goto"], "owner": rng.randrange(8), "airport": False, "lifted": False,
                               "flags": 0, "size": 3, "routes": []}) if (
            0 <= case["goto"][0] < 20 and 0 <= case["goto"][1] < 20 and case["goto"] in case["terrain"]
            and case["goto"] not in {c["at"] for c in case["cities"]}) else None
    case["role"] = rng.choice((5, 5, 5, 1, 0x15))
    case["f154"] = 1 if open_gates and rng.random() < 0.9 else rng.choice((1, 1, 1, 0))
    case["f128"] = 0 if open_gates and rng.random() < 0.9 else rng.choice((0, 0, 0, 1))
    case["b0"] = 0 if open_gates and rng.random() < 0.9 else rng.choice((0, 0, 0, 1))
    if open_gates and rng.random() < 0.2:
        # A human civ's go-to onto a polluted tile (the exit `0x51b157`), after a clean tile ahead.
        case["orders"] = mover["orders"] = 0x0C
        case["humans"] |= 1 << me
        case["goto"] = rng.choice(tiles)
        case["flags"][case["goto"]] = rng.choice((0x80, 0x80, 0x82, 0xC0))
        case["flags"][here] = 0
        case["role"] = 5
    case["work"] = 0xFF
    case["mission"] = rng.choice((0, 0, 0x33))
    sd.stack_mate_to_slot0(rng, case)
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for c in case["cities"]:
        # The city lookup `0x57042e` needs an owner nibble on the city tile.
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
    for t, bits in case["flags"].items():
        if t in case["terrain"]:
            off = sea.TILE_BASE + sea.stored(*t) * 6 + 1
            o.w(off, o.r(off, "<B") | bits, "<B")
    locals_ = {
        0xE0: case["role"], 0x154: case["f154"], 0x128: case["f128"], 0xB0: case["b0"],
        0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0], 0xE4: mover["at"][1],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    base = au.UNITS + 40 * mover["slot"]
    after = f"0x{o.r(base + 0x11, '<B'):x},0x{o.r(base + 0x0E, '<B'):x}"
    line = " ".join(map(str, [
        f"{case['role']},{case['f154']},{case['f128']},{case['b0']},{case['humans']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), f"{case['goto'][0]},{case['goto'][1]},0x{case['mission']:x}", f"0x{case['orders']:x}", "->", stop,
        rc.enc_frame(o), after, "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5940)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-settler-job.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-settler-job-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    lines = []
    slot0 = {"live": 0, "mover": 0, "stack_mate": 0}
    for _ in range(args.count):
        case = random_case(rng)
        sd.count_slot0(slot0, case)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_settler_job_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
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
