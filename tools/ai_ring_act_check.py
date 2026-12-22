#!/usr/bin/env python3
"""The unit AI's ferry ring-search actions: `0x50ee31` from `0x513fef` to `0x514287` (#114).

Entered at `0x513fef` (after the tile flag, `tools/ai_ring_flag_check.py`) from a sentinel frame with
the locals the block reads; stops at the shared tails `0x51b1cf`, `0x51b1ca` or `0x51b1c5` (the unit's
turn is over) or at `0x513629` (the next ring tile). A wanted tile (`-0xd8`) on a landmass whose record
word `0x61bcaa` is at least 5 and a row inside the map (`1 < y < height - 2`, the word `0x6705a2`)
lets a unit with its full movement (`0x568f99 >= 0x5f5eb8`; not at distance 0 with `-0xf4 == 1`) take
the coast direction `0x5057b1` (a direction other than none/8 sets the mission byte `+0xe = 0x62` and
leaves at `0x51b1cf`), else it lands: the AI note `0x4796d0(me, x, y, 2, 5, map)` when the civ has no
counter `0x5f7270`, mission `0x55`, spend all movement `0x56cddc`, orders `0xff`, the mask loses bit
`0x80` when `-0x140` is clear, and `0x505a80(unit, mask, -0xbc)` clears the sentried stack mates whose
role bit is in the mask (`0x51b1ca`). A wanted `-0x140` on such a row without `-0xd8` does the same with
mission `0x75`, the mask `0x80` (`| 2` when `-0x130` is clear) and tail `0x51b1c5`. Otherwise a turn
with the low two bits clear drops the unit's orders to `0xff` and the scan goes on.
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
import ai_ring_gate_check as low  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x513FEF
STOPS = {0x51B1CF: "51b1cf", 0x51B1CA: "51b1ca", 0x51B1C5: "51b1c5", 0x513629: "513629"}
MOVES, MOVES_RETURN = 0x568F99, 0x514042
MOVE_BYTE, HEIGHT = 0x5F5EB8, 0x6705A2
B7270, LM_RECORD, TURN = 0x5F7270, 0x61BCA8, 0x607648
ATTITUDE = 0x5F68E8


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._moves_back, begin=MOVES_RETURN, end=MOVES_RETURN)

    def _moves_back(self, cpu, _address, _size, _):
        from unicorn.x86_const import UC_X86_REG_EAX
        self.log.append(f"moves={cpu.reg_read(UC_X86_REG_EAX) & 0xFFFFFFFF:x}")

    def run_part(self, locals_):
        self.popups = []
        stop = super().run_part(locals_)
        self.log += [p for p in self.popups if p.startswith("NOTE")]
        return stop


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.3, 0.5, 0.7)), edge=0.5, slot0_rate=0.5)
    mover = case["units"][0]
    me = mover["owner"]
    tids = sorted(au.UNIT_TYPES)
    for _ in range(rng.choice((0, 1, 2, 3))):
        slot = rc.add_unit(case, rng.choice(tids), me, mover["at"])
        if slot is not None:
            case["units"][-1]["orders"] = rng.choice((0xFF, 3, 3, 1))
    mover["orders"] = rng.choice((0xFF, 3, 0x0C))
    mover["spent"] = rng.choice((0, 0, 0, 1, 3, 9, 30))
    ring = [t for t in rc.neighbours(mover["at"]) if t in case["terrain"]]
    case["tile"] = rng.choice(ring) if ring else mover["at"]
    lm = case["landmass_map"][case["tile"]]
    case["lm"] = lm
    case["want"] = rng.choice((0, 1, 1))
    case["lm_cities"] = rng.choice((0, 4, 5, 6, -3))
    case["height"] = 20  # the map height word 0x6705a2 is the world's, which `0x4030f0` reads too
    case["near_dist"] = rng.choice((0, 0, 1, 3))
    case["f4"] = rng.choice((0, 1, 1, 2))
    case["move_byte"] = rng.choice((1, 2, 3, 3, 3, 4, 6))
    case["c7270"] = rng.choice((0, 0, 1, 4))
    case["f140"] = rng.choice((0, 1, 1))
    case["f130"] = rng.choice((0, 1))
    case["bc"] = rng.choice((0, 1))
    case["mask"] = rng.choice((0x80, 0x81, 0x83, 0x01, 0x02, 0xFF, 0x180, 0x55, 0))
    case["turn"] = rng.randrange(300)
    case["mission"] = rng.choice((0, 0x33, 0x41))
    case["orders"] = mover["orders"]
    case["work"] = 0xFF
    # The coast direction `0x5057b1` is ported under the engine's landing policy (-2 for ocean only).
    case["landing"] = {t: (0xFE if t == au.OCEAN else 0) for t in range(16)}
    case["attitude"] = [[rng.choice((0, 10, 49, 50, 51, 99)) for _ in range(8)] for _ in range(8)]
    if rng.random() < 0.25 and 2 <= case["tile"][1] <= 17:
        focus_clear(rng, case)
    low.low_unit(rng, case, low.stack_mates(case), 0.25)
    return case


def focus_clear(rng, case):
    """The stack clear `0x505a80` beside the mover's own orders: a sentried mover and mates, the
    flag `-0xbc` set (only the first match is cleared), the second block's path."""
    mover = case["units"][0]
    mover["orders"] = case["orders"] = 3
    for u in case["units"][1:]:
        u["orders"] = rng.choice((3, 3, 0xFF))
    case["mask"] = rng.choice((0xFF, 0xFF, 0x80, 0x7F))
    case["bc"] = rng.choice((0, 1, 1, 1))
    case["want"] = rng.choice((0, 0, 1))
    case["f140"] = 1
    case["lm_cities"] = rng.choice((0, 4, 6))
    if rng.random() < 0.5:
        case["placement"].reverse()  # the mover joins the stack last (or first): its place in the walk


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me, lm = mover["owner"], case["lm"]
    for t in sea.tiles_on_map():
        # No claim bits or fertility (the engine's tiles have none; `tools/explore_dir_check.py` varies them).
        base = sea.TILE_BASE + sea.stored(*t) * 6
        o.w(base + 2, o.r(base + 2, "<B") & 0x1F, "<B")
        o.w(base + 5, o.r(base + 5, "<B") & 0xF0, "<B")
    for u in case["units"]:
        o.w(au.UNITS + 40 * u["slot"] + 0x0A, u["spent"], "<B")
        o.w(au.UNITS + 40 * u["slot"] + 0x11, u["orders"], "<B")
    o.w(B7270 + rc.STRIDE * me + lm, case["c7270"], "<B")
    o.w(LM_RECORD + 40 * lm + 2, case["lm_cities"], "<h")
    o.w(MOVE_BYTE, case["move_byte"], "<B")
    assert o.r(HEIGHT, "<h") == case["height"]
    o.w(TURN, case["turn"], "<h")
    for a in range(8):
        for b in range(8):
            o.w(ATTITUDE + a * rc.STRIDE + b, case["attitude"][a][b], "<B")
    locals_ = {
        0xD8: case["want"], 0x174: lm, 0x70: case["tile"][1], 0x17C: case["tile"][0],
        0x168: mover["slot"], 0x180: me, 0x178: case["near_dist"], 0xF4: case["f4"],
        0x140: case["f140"], 0x130: case["f130"], 0xBC: case["bc"], 0x8: case["mask"],
        0xD0: mover["at"][0], 0xE4: mover["at"][1],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    mission = o.r(au.UNITS + 40 * mover["slot"] + 0x0E, "<B")
    calls = "+".join(o.log) or "-"
    line = " ".join(map(str, [
        f"{case['want']},{lm},{case['lm_cities']},{case['tile'][0]},{case['tile'][1]},{case['height']},"
        f"{case['near_dist']},{case['f4']},{case['move_byte']},{case['c7270']},{case['f140']},"
        f"{case['f130']},{case['bc']},0x{case['mask']:x},{case['turn']},0x{case['mission']:x},{case['humans']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), ",".join(str(case["attitude"][a][b]) for a in range(8) for b in range(8)),
        "->", stop, rc.enc_frame(o),
        f"0x{mission:x}", rc.enc_orders_after(o, case), calls]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5924)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ring-act.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ring-act-vectors.txt"))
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
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_ring_act_check.py",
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
