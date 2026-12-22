#!/usr/bin/env python3
"""The unit AI's ferry ring-search tile flag: `0x50ee31` from `0x513b77` to `0x513fef` (#114).

Entered at `0x513b77` (after the stack scan, `tools/ai_ring_scan_check.py`) from a sentinel frame
with the locals the block reads; stops at `0x513fef` (the action blocks). It decides `-0xd8`, whether
this ring tile is worth landing on, from the per-civ, per-landmass tables (`0x5f6a70` word, `0x5f6e70`
byte, `0x5f7270` counter, `0x5f7170` mark byte and the landmass records `0x61bca8`), sets `-0xbc` and
the mark bit `0x80`, and writes the unit's byte `+0xf` (the turn counter's low bits) in two cases.
The tables, the unit's mission byte `+0xe`, the hostile test `0x45485b(me, holder)` and the
frame locals `-0xa4`, `-0xd4`, `-0x13c`, `-0x16c` are inputs; the hostile test is hooked so its
answer is in the vector (a holder of -1 reads the bytes before the treaty row).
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

ENTRY = 0x513B77
STOPS = {0x513FEF: "513fef"}
HOSTILE, HOSTILE_RETURN = 0x45485B, 0x513F58
W6A70, B6E70, B7270, B7170 = 0x5F6A70, 0x5F6E70, 0x5F7270, 0x5F7170
LM_RECORD = 0x61BCA8
TURN = 0x607648
ATTITUDE = 0x5F68E8


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._hostile, begin=HOSTILE, end=HOSTILE)
        self.cpu.hook_add(UC_HOOK_CODE, self._hostile_back, begin=HOSTILE_RETURN, end=HOSTILE_RETURN)
        self.pending = None

    def _hostile(self, cpu, _address, _size, _):
        self.pending = (self._arg(cpu, 1), self._arg(cpu, 2))

    def _hostile_back(self, cpu, _address, _size, _):
        from unicorn.x86_const import UC_X86_REG_EAX
        a, b = self.pending
        self.log.append(f"hostile:{a}:{b}={cpu.reg_read(UC_X86_REG_EAX) & 0xFF:x}")


def steps_pick(rng, values):
    return rng.choice(values)


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.1, slot0_rate=0.5)
    mover = case["units"][0]
    me = mover["owner"]
    ring = [t for t in rc.neighbours(mover["at"]) if t in case["terrain"]]
    case["tile"] = rng.choice(ring) if ring else mover["at"]
    # A city on the ring tile half of the time (the 0x57042e test).
    if rng.random() < 0.5 and case["tile"] != mover["at"]:
        taken = {c["at"] for c in case["cities"]}
        if case["tile"] not in taken and len(case["cities"]) < 6:
            case["cities"].append({"at": case["tile"], "owner": rng.choice((me, 0, 1, 2, 3, 4, 5, 6, 7)),
                                   "airport": False, "lifted": False, "flags": 0, "size": 3,
                                   "routes": []})
            case["terrain"][case["tile"]] = 2
    lm = case["landmass_map"][case["tile"]]
    live = len(case["cities"])
    case["mask"] = rng.choice((0x80, 0x01, 0x02, 0x03, 0x20, 0x21, 0x04, 0, 0x81, 0x83, 0x08))
    case["nearest"] = rng.choice([-1, 0] + list(range(1, live + 1)) * 3)
    case["own_slot"] = rng.choice([-1, 0] + list(range(1, live + 1)) * 2)
    case["own_dist"] = rng.choice((0, 5, 10, 11, 12, 20))
    case["near_dist"] = rng.choice((0, 3, 4, 5))
    case["near_lm"] = lm if rng.random() < 0.7 else rng.choice((0, 1, 2, 3, 4, 5))
    if case["nearest"] < 0:
        case["near_lm"] = -1
    case["lm"] = lm
    case["w6a70"] = rng.choice((0, 0, 1, 3, 7, 8, 9, 15, 30, 100, 0xFFFF))
    case["c6e70"] = rng.choice((0, 0, 1, 2, 5, 6, 10, 11, 15, 16, 20))
    weight = {0: 0, 1: 3, 2: 6, 5: 15, 6: 17, 10: 25, 11: 26, 15: 30, 16: 30, 20: 30}[case["c6e70"]]
    if rng.random() < 0.5:
        case["w6a70"] = max(0, weight + rng.choice((-1, 0, 1)))
    case["c7270"] = rng.choice((0, 1, 2, 3, 4, 4, 5, 9, 16, 17, 31, 32, 33))
    case["b7170"] = rng.choice((0, 0, 0, 1, 4, 5, 0x80, 0x81))
    case["lm_size"] = rng.choice((0, 10, 49, 50, 51, -1, 200))
    case["lm_cities"] = rng.choice((0, 4, 5, 6, -3))
    case["a4"] = rng.choice((0, 0, 1, 2))
    case["health"] = rng.choice((0, 0, 1, 2, 3))
    case["f13c"] = rng.choice((0, 0, 1))
    case["f16c"] = rng.choice((0, 0, 1))
    case["f140"] = rng.choice((0, 1))
    case["holder"] = rng.choice((-1, -1, me, rng.choice([c for c in range(8) if c != me])))
    case["turn"] = rng.randrange(300)
    case["orders"] = rng.choice((0xFF, 0xFF, 0x0C, 0x0C, 3))
    mover["orders"] = case["orders"]
    case["mission"] = rng.choice((0, 0x33, 0x41))
    case["work"] = rng.choice((0, 5, 0xFF))
    case["goto"] = rng.choice(((-1, -1), rng.choice(list(sea.tiles_on_map())), mover["at"], case["tile"]))
    case["attitude"] = [[rng.choice((0, 10, 49, 50, 51, 99)) for _ in range(8)] for _ in range(8)]
    for (a, b) in list(case["words"]):
        if rng.random() < 0.2:
            case["words"][(a, b)] = rng.choice((1, 1, 5, 0x2001, 0x2000, 8, 0))
    if rng.random() < 0.3:
        focus_d(rng, case)
    elif rng.random() < 0.3:
        focus_e(rng, case)
    elif rng.random() < 0.3:
        focus_f(rng, case)
    return case


def quiet(case):
    """Everything that could raise or clear `-0xd8` besides the block under test, switched off."""
    case.update(a4=0, health=0, f13c=0, f16c=0, orders=0xFF, own_dist=0, near_dist=5)
    case["units"][0]["orders"] = 0xFF
    case["mask"] &= ~0x1


def focus_e(rng, case):
    """No cities and a small word, or a counter bit meeting the mask: the first three raises."""
    quiet(case)
    case["mask"] = rng.choice((0x04, 0x20, 0x24, 0x80, 0x0C, 0x02, 0x02, 0x02)) | 0x20
    case["c6e70"] = 0
    case["w6a70"] = rng.choice((6, 7, 8, 9))
    case["c7270"] = rng.choice((1, 1, 2, 2, 3, 4, 5, 18, 34))
    case["b7170"] = rng.choice((0, 0x80))


def focus_f(rng, case):
    """A city tile with owner 0 (barbarians) under a foreign unit that the unit's civ is at war with."""
    quiet(case)
    me = case["units"][0]["owner"]
    other = rng.choice([c for c in range(1, 8) if c != me])
    tile = case["tile"]
    if tile == case["units"][0]["at"]:
        return
    for c in case["cities"]:
        if c["at"] == tile:
            c["owner"] = 0
    if not any(c["at"] == tile for c in case["cities"]):
        case["cities"].append({"at": tile, "owner": 0, "airport": False, "lifted": False,
                               "flags": 0, "size": 3, "routes": []})
    case["terrain"][tile] = 2
    case["holder"] = other
    case["words"][(me, other)] = rng.choice((0x2000, 0x2000, 0x2001, 0x8, 0x1))
    case["mask"] |= 0x20
    case["c6e70"] = 1
    case["w6a70"] = 100
    case["c7270"] = 4


def focus_d(rng, case):
    """Open the nearest-city war gate: mask bit 0, far own city, near nearest city on this landmass,
    owned by a human civ at war with the unit's civ."""
    me = case["units"][0]["owner"]
    case["mask"] |= 1
    case["mask"] &= ~0x20
    live = len(case["cities"])
    case["nearest"] = rng.choice([0] + list(range(1, live + 1)))
    case["own_slot"] = rng.choice([x for x in range(-1, live + 1) if x != case["nearest"]])
    case["own_dist"] = rng.choice((10, 11, 12))
    case["near_dist"] = rng.choice((3, 3, 4))
    case["near_lm"] = case["lm"]
    owner = case["cities"][case["nearest"] - 1]["owner"] if case["nearest"] >= 1 else 0
    case["humans"] |= 1 << owner
    case["words"][(me, owner)] = rng.choice((0x2000, 0x2000, 0x2008, 0x1000, 0))
    case["w6a70"] = rng.choice((30, 100))
    case["c7270"] = rng.choice((4, 5, 9, 16))


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me, lm = mover["owner"], case["lm"]
    o.w(W6A70 + rc.STRIDE * me + 2 * lm, case["w6a70"], "<H")
    o.w(B6E70 + rc.STRIDE * me + lm, case["c6e70"], "<B")
    o.w(B7270 + rc.STRIDE * me + lm, case["c7270"], "<B")
    o.w(B7170 + rc.STRIDE * me + lm, case["b7170"], "<B")
    o.w(LM_RECORD + 40 * lm, case["lm_size"], "<h")
    o.w(LM_RECORD + 40 * lm + 2, case["lm_cities"], "<h")
    o.w(TURN, case["turn"], "<h")
    for a in range(8):
        for b in range(8):
            o.w(ATTITUDE + a * rc.STRIDE + b, case["attitude"][a][b], "<B")
    locals_ = {
        0x174: lm, 0x180: me, 0x8: case["mask"], 0x84: case["nearest"], 0x3C: case["own_slot"],
        0x38: case["own_dist"], 0x178: case["near_dist"], 0x100: case["near_lm"], 0x168: mover["slot"],
        0xD8: 0, 0xBC: 0, 0x140: case["f140"], 0x16C: case["f16c"], 0x13C: case["f13c"],
        0xA4: case["a4"], 0xD4: case["health"], 0x74: case["holder"],
        0x17C: case["tile"][0], 0x70: case["tile"][1],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    after = (f"0x{o.r(au.UNITS + 40 * mover['slot'] + 0x0F, '<B'):x},"
             f"0x{o.r(B7170 + rc.STRIDE * me + lm, '<B'):x}")
    attitudes = ",".join(str(case["attitude"][a][b]) for a in range(8) for b in range(8))
    calls = "+".join(o.log) or "-"
    line = " ".join(map(str, [
        f"0x{case['mask']:x},{case['nearest']},{case['own_slot']},{case['own_dist']},{case['near_dist']},"
        f"{case['near_lm']},{lm},{case['w6a70']},{case['c6e70']},{case['c7270']},{case['b7170']},"
        f"{case['lm_size']},{case['lm_cities']},{case['a4']},{case['health']},{case['f13c']},"
        f"{case['f16c']},{case['f140']},{case['holder']},{case['turn']},0x{case['mission']:x},"
        f"{case['tile'][0]},{case['tile'][1]},{case['humans']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), attitudes,
        f"{case['work']:x},{case['goto'][0]},{case['goto'][1]}",
        "->", stop, rc.enc_frame(o), after, calls]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5923)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ring-flag.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ring-flag-vectors.txt"))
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
        "probe": "tools/ai_ring_flag_check.py",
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
