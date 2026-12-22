#!/usr/bin/env python3
"""The unit AI's whole ferry ring search: `0x50ee31` from `0x5135f7` to `0x514344` (#114).

The composition check of the five blocks (`ai_ring_gate_check.py`, `ai_ring_scan_check.py`,
`ai_ring_flag_check.py`, `ai_ring_act_check.py`, `ai_ring_tail_check.py`): the original routine is entered
at `0x5135f7` and left at `0x514344` (the ring exhausted and the tail done) or at a tail
`0x51b1cf`/`0x51b1ca`/`0x51b1c5` (the unit's turn is over), with several ring tiles scanned in turn, so
the locals that persist across tiles (`-0x16c`, the mark byte `0x5f7170`, the unit's orders and byte `+0xf`)
are checked together. The per-civ tables are given per landmass (0..7). Every callee runs natively.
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
import ai_ring_flag_check as fl  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x5135F7
STOPS = {0x514344: "514344", 0x51B1CF: "51b1cf", 0x51B1CA: "51b1ca", 0x51B1C5: "51b1c5"}
MOVES_RETURN_A, MOVES_RETURN_B = 0x514042, 0x514293
HEIGHT, MOVE_BYTE, TURN = 0x6705A2, 0x5F5EB8, 0x607648


class Original(fl.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address in (MOVES_RETURN_A, MOVES_RETURN_B):
            self.cpu.hook_add(UC_HOOK_CODE, self._moves_back, begin=address, end=address)

    def _moves_back(self, cpu, _address, _size, _):
        from unicorn.x86_const import UC_X86_REG_EAX
        self.log.append(f"moves={cpu.reg_read(UC_X86_REG_EAX) & 0xFFFFFFFF:x}")

    def run_part(self, locals_):
        self.popups = []
        stop = super().run_part(locals_)
        self.log += [p for p in self.popups if p.startswith("NOTE")]
        return stop


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.2, 0.4, 0.6)), edge=0.3, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    tids = sorted(au.UNIT_TYPES)
    for _ in range(rng.choice((0, 1, 2, 3))):
        slot = rc.add_unit(case, rng.choice(tids), me, mover["at"], home=rng.choice((0xFF, 1, 2, 3)))
        if slot is not None:
            case["units"][-1]["orders"] = rng.choice((0xFF, 3, 3))
    ring = [t for t in rc.neighbours(mover["at"]) if t in case["terrain"]]
    for _ in range(rng.choice((0, 1, 2, 3))):
        if ring:
            rc.add_unit(case, rng.choice(tids), rng.choice((me, me, rng.randrange(8))), rng.choice(ring))
    # City tiles on the ring.
    for t in ring:
        if rng.random() < 0.15 and len(case["cities"]) < 6 and t not in {c["at"] for c in case["cities"]}:
            case["cities"].append({"at": t, "owner": rng.choice((me, 0, 1, 2, 3, 4, 5, 6, 7)),
                                   "airport": False, "lifted": False, "flags": 0, "size": 3, "routes": []})
            case["terrain"][t] = 2
    live = len(case["cities"])
    case["mask"] = rng.choice((0x80, 0x80, 0x81, 0x83, 0x01, 0x02, 0x03, 0x20, 0x21, 0x04, 0, 0x83, 0xFF))
    case["nearest"] = rng.choice([-1, 0] + list(range(1, live + 1)) * 3)
    case["own_slot"] = rng.choice([-1, 0] + list(range(1, live + 1)) * 2)
    case["own_dist"] = rng.choice((0, 5, 10, 11, 12, 20))
    case["near_dist"] = rng.choice((0, 3, 4, 5))
    case["near_lm"] = rng.choice((0, 1, 2, 3, 4, 5, 6, 7)) if case["nearest"] >= 0 else -1
    case["a4"] = rng.choice((0, 0, 1))
    case["health"] = rng.choice((0, 0, 1, 2, 3))
    case["f16c"] = rng.choice((0, 0, 1))
    case["f4"] = rng.choice((0, 1, 1, 2))
    case["turn"] = rng.randrange(300)
    mover["orders"] = case["orders"] = rng.choice((0xFF, 0xFF, 0x0C, 0x0C, 3))
    mover["spent"] = rng.choice((0, 0, 0, 1, 3, 9, 30))
    case["mission"] = rng.choice((0, 0x33, 0x41))
    case["work"] = rng.choice((0, 5, 0xFF))
    tiles = list(sea.tiles_on_map())
    case["goto"] = rng.choice(((-1, -1), rng.choice(tiles), mover["at"], rng.choice(tiles)))
    case["move_byte"] = rng.choice((1, 2, 3, 3, 3, 4, 6))
    case["landing"] = {t: (0xFE if t == au.OCEAN else 0) for t in range(16)}
    case["attitude"] = [[rng.choice((0, 10, 49, 50, 51, 99)) for _ in range(8)] for _ in range(8)]
    # Per-landmass tables, near the thresholds.
    case["tables"] = []
    for _ in range(8):
        cities = rng.choice((0, 0, 1, 2, 5, 6, 10))
        weight = {0: 0, 1: 3, 2: 6, 5: 15, 6: 17, 10: 25}[cities]
        word = rng.choice((0, 0, 1, 3, 7, 8, 9, 30, 100, max(0, weight + rng.choice((-1, 0, 1)))))
        case["tables"].append({"w": word, "c": cities, "k": rng.choice((0, 0, 1, 2, 4, 4, 5, 16, 32)),
                               "m": rng.choice((0, 0, 0, 1, 4, 0x80)), "s": rng.choice((0, 10, 49, 50, 51, 200)),
                               "n": rng.choice((0, 4, 5, 6))})
    for c in case["cities"]:
        if rng.random() < 0.5:
            c["routes"] = []
    if rng.random() < 0.4:
        one_landmass(rng, case)
    if rng.random() < 0.25:
        focus_b(rng, case)
    if rng.random() < 0.05:
        focus_c(rng, case)
    elif rng.random() < 0.05:
        focus_d(rng, case)
    low.low_unit(rng, case, case["units"][1:], 0.25)
    return case


def one_landmass(rng, case):
    """Every tile on one landmass whose tables mark it: later ring tiles meet the mark of the first."""
    lm = rng.choice((1, 2, 3))
    for t in case["landmass_map"]:
        case["landmass_map"][t] = lm
    case["tables"][lm].update(w=0, c=rng.choice((0, 1)), m=0, s=rng.choice((50, 51, 200)), n=rng.choice((0, 4, 6)))
    case["mask"] = rng.choice((0x01, 0x02, 0x04, 0x08))
    case["near_lm"] = lm if case["nearest"] >= 0 else -1
    if rng.random() < 0.5:
        # The mover on row 1: the first ring tiles are outside the landing rows, the third is inside,
        # so the mark the first tiles leave (and `-0xbc`) is met again by the landing.
        mover = case["units"][0]
        x = rng.choice([x for x in range(0, 20) if (x + 1) % 2 == 0])
        for u in case["units"]:
            if u["at"] == mover["at"]:
                u["at"] = (x, 1)
        mover["at"] = case["target"] = (x, 1)
        for t in [(x, 1)] + rc.neighbours((x, 1)):
            if t in case["terrain"]:
                case["terrain"][t] = 2
        case["cities"] = [c for c in case["cities"] if c["at"] not in case["terrain"] or
                          c["at"] != mover["at"]]
        for _ in range(3):
            rc.add_unit(case, rng.choice(sorted(au.UNIT_TYPES)), mover["owner"], mover["at"])
        for u in case["units"][1:]:
            if u["at"] == mover["at"]:
                u["orders"] = 3
                case["roles"][u["type"]] = 0
        case["roles"][mover["type"]] = 0
        mover["orders"] = case["orders"] = 0xFF
        case["mask"] = 0x01
        case["tables"][lm].update(w=0, c=0, k=0, m=0, s=200, n=6)


def focus_b(rng, case):
    """The unit's civ next to a hostile foreign city with a sentried stack of role-1 mates: the second
    action block's `mask | 2` shows in which mates it clears."""
    mover = case["units"][0]
    me = mover["owner"]
    foreign = [i for i, c in enumerate(case["cities"]) if c["owner"] != me]
    if not foreign:
        return
    case["nearest"] = 1 + foreign[0]
    case["words"][(me, case["cities"][foreign[0]]["owner"])] = rng.choice((0x4, 0x6, 0x2004))
    case["near_dist"] = rng.choice((1, 2, 3))
    case["mask"] = 0x80
    case["mission"] = rng.choice((0, 0x41))
    case["orders"] = mover["orders"] = 3
    case["own_dist"] = 0
    for c in case["cities"]:
        c["routes"] = []
    lm = 1
    for t in case["landmass_map"]:
        case["landmass_map"][t] = lm
    case["near_lm"] = lm
    for tab in case["tables"]:
        tab.update(w=100, c=1, k=rng.choice((1, 2, 3)), s=0, n=rng.choice((0, 4)))
    for u in case["units"][1:]:
        if u["at"] == mover["at"]:
            u["orders"] = 3
            case["roles"][u["type"]] = rng.choice((1, 1, 2))
    case["roles"][mover["type"]] = rng.choice((1, 3))


def focus_c(rng, case):
    """A caravan in unit slot 0 in the unit's stack whose home city has a route to the nearest city, with
    no own city: walking past slot 0 alone clears `-0x140`."""
    mover = case["units"][0]
    me = mover["owner"]
    if not case["cities"] or any(u["slot"] == 0 for u in case["units"]):
        return
    for c in case["cities"]:
        if c["owner"] == me:
            c["owner"] = 1 + me % 7
        c["routes"] = []
    k = rng.randrange(len(case["cities"]))
    case["nearest"] = 1 + rng.randrange(len(case["cities"]))
    case["cities"][k]["routes"] = [case["nearest"]]
    typ = rng.choice([t for t in sorted(au.UNIT_TYPES) if t != mover["type"]])
    slot = rc.add_unit(case, typ, me, mover["at"], home=1 + k)
    if slot is None:
        return
    if case["units"][-1]["slot"] != 0:
        rc.move_to_low_slot(case, case["units"][-1], 0)
    case["roles"][typ] = 7
    for t in case["landmass_map"]:
        case["landmass_map"][t] = 1
    case["landmass_map"][(0, 0)] = 2
    case["near_lm"] = 1
    case["mask"] = 0x80
    case["mission"] = rng.choice((0, 0x41))


def focus_d(rng, case):
    """A two-unit own stack on a ring tile headed by unit slot 0: the gate refuses the tile, so its
    own landmass (7) stays unmarked."""
    mover = case["units"][0]
    me = mover["owner"]
    taken = {u["at"] for u in case["units"]} | {c["at"] for c in case["cities"]}
    ring = [t for t in rc.neighbours(mover["at"]) if t in case["terrain"] and t not in taken]
    if not ring or len(case["units"]) > 12 or any(u["slot"] == 0 for u in case["units"]):
        return
    spot = rng.choice(ring)
    case["slot0_low"] = None
    for _ in range(2):
        rc.add_unit(case, rng.choice(sorted(au.UNIT_TYPES)), me, spot)
    rc.move_to_low_slot(case, case["units"][-1], 0)  # placed last: the stack's head
    case["terrain"][spot] = 2
    case["landmass_map"][spot] = 7
    case["mask"] = 0x01
    case["near_dist"] = 5
    for tab in case["tables"]:
        tab["n"] = 0
    case["tables"][7].update(w=0, c=0, m=0, s=200)


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for t in sea.tiles_on_map():
        base = sea.TILE_BASE + sea.stored(*t) * 6
        o.w(base + 2, o.r(base + 2, "<B") & 0x1F, "<B")
        o.w(base + 5, o.r(base + 5, "<B") & 0xF0, "<B")
    for u in case["units"]:
        o.w(au.UNITS + 40 * u["slot"] + 0x0A, u["spent"], "<B")
        o.w(au.UNITS + 40 * u["slot"] + 0x11, u["orders"], "<B")
    for lm, tab in enumerate(case["tables"]):
        o.w(fl.W6A70 + rc.STRIDE * me + 2 * lm, tab["w"], "<H")
        o.w(fl.B6E70 + rc.STRIDE * me + lm, tab["c"], "<B")
        o.w(fl.B7270 + rc.STRIDE * me + lm, tab["k"], "<B")
        o.w(fl.B7170 + rc.STRIDE * me + lm, tab["m"], "<B")
        o.w(fl.LM_RECORD + 40 * lm, tab["s"], "<h")
        o.w(fl.LM_RECORD + 40 * lm + 2, tab["n"], "<h")
    o.w(fl.TURN, case["turn"], "<h")
    o.w(MOVE_BYTE, case["move_byte"], "<B")
    for a in range(8):
        for b in range(8):
            o.w(fl.ATTITUDE + a * rc.STRIDE + b, case["attitude"][a][b], "<B")
    locals_ = {
        0x8: case["mask"], 0x84: case["nearest"], 0x100: case["near_lm"], 0x178: case["near_dist"],
        0x38: case["own_dist"], 0x3C: case["own_slot"], 0x168: mover["slot"], 0x180: me,
        0xD0: mover["at"][0], 0xE4: mover["at"][1], 0xA4: case["a4"], 0xD4: case["health"],
        0xF4: case["f4"], 0x16C: case["f16c"],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    after_unit = (f"0x{o.r(au.UNITS + 40 * mover['slot'] + 0x0F, '<B'):x},"
                  f"0x{o.r(au.UNITS + 40 * mover['slot'] + 0x0E, '<B'):x}")
    marks = ",".join(f"{o.r(fl.B7170 + rc.STRIDE * me + lm, '<B'):x}" for lm in range(8))
    tables = "+".join(f"{t['w']},{t['c']},{t['k']},{t['m']},{t['s']},{t['n']}" for t in case["tables"])
    attitudes = ",".join(str(case["attitude"][a][b]) for a in range(8) for b in range(8))
    calls = "+".join(entry for entry in o.log if entry.startswith(("moves", "NOTE", "spend", "hostile"))) or "-"
    line = " ".join(map(str, [
        f"0x{case['mask']:x},{case['nearest']},{case['near_dist']},{case['near_lm']},{case['own_dist']},"
        f"{case['own_slot']},{case['a4']},{case['health']},{case['f4']},{case['f16c']},{case['turn']},"
        f"0x{case['mission']:x},{case['move_byte']},{case['humans']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), attitudes, tables,
        f"{case['work']:x},{case['goto'][0]},{case['goto'][1]}",
        "->", stop, after_unit, marks, rc.enc_orders_after(o, case), calls]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5926)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ring.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ring-vectors.txt"))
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
        "probe": "tools/ai_ring_check.py",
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
