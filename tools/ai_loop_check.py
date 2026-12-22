#!/usr/bin/env python3
"""The computer civ's unit loop: the routine `0x51b414`, which runs the unit AI's dispatcher for every unit of the current civ (#114).

The routine runs whole (`Original.call`). The dispatcher `0x51b2bf` is replaced by the case's script (one effect per call: none, movement spent, new orders, a changed
unit count), the role-2 site test `0x56af1f` answers from the case, and the view calls `0x5b0a5c`, `0x468ade` and the map selection `0x56e2c3`
are recorded (`dispatch:slot`, `site:x:y:civ`, `net2`, `net3`, `map:n`; the idle call `0x40d510` and the sound `0x490851` are the harness's no-op stubs); the unit test `0x56ca80`, the moves left, the stack counter and the ocean test run natively
and the spend-all-movement `0x56cddc` is the harness's recorded call (`spend:unit`).

What it does: for two passes over the unit slots from the highest down, a live unit of the civ (on the active map: else the map is selected) is run until the test `0x56ca80` (on the
map, not on orders 3, with moves left) fails, the dispatcher changes the unit count, or the run count passes twenty (the unit's movement is spent); in the scenario case the first
pass skips the units that are not air units; in the first pass only, a transport at sea with a stack of two or more and no moves left is run once more when its cargo
flags meet the civs present or the site test `0x56af1f` accepts its tile. A network game (`0x607652` at least 3) ends the loop when `0x65bbf8` or `0x65bbe5` is set.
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

ENTRY = 0x51B414
DISPATCH, IDLE, NET1, NET2, NET3, SELECT, SITE = 0x51B2BF, 0x40D510, 0x490851, 0x5B0A5C, 0x468ADE, 0x56E2C3, 0x56AF1F


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = {}

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address, hook in ((DISPATCH, self._dispatch), (NET2, self._net2),
                              (NET3, self._net3), (SELECT, self._select), (SITE, self._site)):
            self.cpu.hook_add(UC_HOOK_CODE, hook, begin=address, end=address)

    def _dispatch(self, cpu, _address, _size, _):
        slot = self.r(0x60764E, "<h")
        self.log.append(f"dispatch:{slot}")
        effect = self.script[self.script_i % len(self.script)] if self.script else ("none",)
        self.script_i += 1
        base = au.UNITS + 40 * slot
        if effect[0] == "spend":
            self.w(base + 0x0A, 255, "<B")
        elif effect[0] == "orders":
            self.w(base + 0x11, effect[1], "<B")
        elif effect[0] == "count":
            self.w(0x607666, self.r(0x607666, "<h") + effect[1], "<h")
        self._return(cpu, 0)

    def _net2(self, cpu, _address, _size, _):
        self.log.append("net2")
        self._return(cpu, 0)

    def _net3(self, cpu, _address, _size, _):
        # A `thiscall` with two arguments the callee pops.
        self.log.append("net3")
        self._return(cpu, 0, 8)

    def _select(self, cpu, _address, _size, _):
        self.log.append(f"map:{self._arg(cpu, 1)}")
        self._return(cpu, 0)

    def _site(self, cpu, _address, _size, _):
        self.log.append(f"site:{self._arg(cpu, 1)}:{self._arg(cpu, 2)}:{self._arg(cpu, 3)}")
        self._return(cpu, self.site_answers[self.site_i % len(self.site_answers)])
        self.site_i += 1


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.3, 0.6)), edge=0.2)
    mover = case["units"][0]
    if rng.random() < 0.1:
        mover["owner"] = 0
    me = mover["owner"]
    tids = sorted(au.UNIT_TYPES)
    tiles = list(sea.tiles_on_map())
    owners_at = {mover["at"]: me}
    for _ in range(rng.choice((2, 4, 8))):
        spot = rng.choice(tiles) if rng.random() < 0.7 else mover["at"]
        # Units of different civs never share a tile (the setup links a stack of one civ only).
        rc.add_unit(case, rng.choice(tids), owners_at.setdefault(spot, rng.choice((me, me, rng.randrange(8)))), spot)
    force_top = rng.random() < 0.12
    if force_top:
        # Fill the table up to slot 15 with lone units of this civ (the loop starts there and a first run that lowers the count
        # leaves the top slot beyond it for the second pass).
        used_tiles = {mover["at"]} | {u["at"] for u in case["units"]}
        while not any(u["slot"] == 15 for u in case["units"]):
            spot = rng.choice([t for t in tiles if t not in used_tiles])
            used_tiles.add(spot)
            owners_at[spot] = me
            rc.add_unit(case, rng.choice(tids), me, spot, cap=16)
    if rng.random() < 0.3:
        # A live unit in slot 0 (the native allocator can hand it out): move a lone unit of this civ there.
        lone = [u for u in case["units"][1:] if sum(1 for v in case["units"] if v["at"] == u["at"]) == 1 and u["owner"] == me]
        if lone:
            u = lone[0]
            case["placement"][case["placement"].index(u["slot"])] = 0
            u["slot"] = 0
    case["civ"] = me
    case["b652"] = rng.choice((0, 0, 0, 1, 2, 3))
    case["b65bbf8"] = rng.choice((0, 0, 1))
    case["b65bbe5"] = rng.choice((0, 0, 1))
    case["special"] = rng.random() < 0.25
    case["mask"] = rng.choice((0xFF, 0, rng.randrange(256)))
    case["script"] = [rng.choice((("none",), ("none",), ("spend",), ("spend",), ("orders", 3), ("orders", 0x0C),
                                  ("orders", 0xFF), ("count", 1), ("count", -1))) for _ in range(60)]
    if rng.random() < 0.12:
        # A dispatcher that changes nothing: a unit with moves left is run until the run count passes twenty and spends them.
        case["script"] = [("none",)] * 60
    case["sites"] = [rng.choice((0, 1, 5)) for _ in range(10)]
    case["spent"] = {u["slot"]: rng.choice((0, 0, 1, 3, 9, 30)) for u in case["units"]}
    case["holds"] = {t: rng.choice((0, 0, 3, 8)) for t in tids}
    case["flags_b"] = {u["slot"]: rng.choice((0, 1, 2, 0xFF)) for u in case["units"]}
    case["unit_orders"] = {u["slot"]: rng.choice((0xFF, 0xFF, 0x0C, 0x0C, 3, 2)) for u in case["units"]}
    # A unit on another map is unlinked from its stack by the stack walkers (`0x568860`): only lone units get one.
    alone = {u["slot"] for u in case["units"] if sum(1 for v in case["units"] if v["at"] == u["at"]) == 1}
    case["maps"] = {u["slot"]: rng.choice((0, 0, 0, 0, 1)) if u["slot"] in alone else 0 for u in case["units"]}
    if force_top:
        case["maps"][15] = 1
        case["script"][0] = ("count", -1)
    case["work"] = 0xFF
    case["orders"] = mover["orders"] = 0xFF
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    me = case["civ"]
    for u in case["units"]:
        base = au.UNITS + 40 * u["slot"]
        o.w(base + 0x0A, case["spent"][u["slot"]], "<B")
        o.w(base + 0x0B, case["flags_b"][u["slot"]], "<B")
        o.w(base + 0x11, case["unit_orders"][u["slot"]], "<B")
        o.w(base + 0x04, case["maps"][u["slot"]], "<H")
    for t, hold in case["holds"].items():
        o.w(au.TYPES + 40 * t + 0x11, hold, "<B")
    o.w(0x607655, me, "<B")
    o.w(0x607652, case["b652"], "<B")
    o.w(0x65BBF8, case["b65bbf8"], "<B")
    o.w(0x65BBE5, case["b65bbe5"], "<B")
    o.w(0x60765B, case["mask"], "<B")
    if case["special"]:
        o.w(0x607640, o.r(0x607640, "<H") | 0x80, "<H")
        o.w(0x5F5E50, o.r(0x5F5E50, "<H") | 0x8000, "<H")
        o.w(0x607648, 1, "<h")
        o.w(0x5F5EAA, me, "<h")
    else:
        o.w(0x607640, o.r(0x607640, "<H") & ~0x80, "<H")
    o.script, o.script_i = case["script"], 0
    o.site_answers, o.site_i = case["sites"], 0
    count = o.r(0x607666, "<h")
    # The whole movement allowance of every slot (the rest of the table is dead).
    allow = [(o.call(0x568DA2, s) & 0xFF) if o.r(au.UNITS + 40 * s + 0x1E, "<I") else 0 for s in range(count)]
    positions = rc.stack_positions(o, case)
    o.log = []
    o.call(ENTRY)
    after = [f"{o.r(au.UNITS + 40 * s + 0x0A, '<B')}:0x{o.r(au.UNITS + 40 * s + 0x11, '<B'):x}" for s in range(count)]
    head = (f"{me},{count},{case['b652']},{case['b65bbf8']},{case['b65bbe5']},0x{case['mask']:x},{int(case['special'])},{case['humans']}")
    script = "/".join(e[0] + (":" + str(e[1]) if len(e) > 1 else "") for e in case["script"])
    stats = "+".join(f"{t}:{o.r(au.TYPES + 40 * t + 0x09, '<b')}:{case['holds'][t]}" for t in sorted({u["type"] for u in case["units"]}))
    spent = "/".join(f"{s}:{case['spent'][s]}:{case['flags_b'][s]}:{case['unit_orders'][s]}:{case['maps'][s]}"
                     for s in sorted(case["spent"]))
    line = " ".join(map(str, [
        head, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_types(case), stats, spent,
        "/".join(map(str, allow)), script, "/".join(map(str, case["sites"])), "->", "/".join(after), "+".join(o.log) or "-"]))
    return line, "done"


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5988)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-loop.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-loop-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_loop_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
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
