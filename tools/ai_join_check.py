#!/usr/bin/env python3
"""The unit AI's join-city block: `0x50ee31` from `0x51890d` to `0x518a71` (#114).

Entered at `0x51890d` (after the role-1 block, `tools/ai_role1_check.py`) from a sentinel frame with the locals the block
reads; stops at `0x518a71` (the walk set-up, where every closed gate lands), at `0x51b0da` (the return) or at `0x51b0d5` (the
finishing block). The unit remover `0x56c652`, the city refresh `0x4ee094` and the message `0x467c89` are recorded
(`rm:unit:mode`, `refresh:city`, the popups the harness records (the message `0x467c89`)); the go-to `0x505b1f` is recorded by the harness (`goto:unit:mode:x:y`).

What it does: with `-0x150` set, when the civ's city count on the unit's landmass `-0xfc` (the byte `0x5f6e70 + 3348 * civ + -0xfc`) is above the
landmass record's word `0x61bcaa + 40 * -0xfc` (its size) shifted right by 3 and the unit has a home city (`+0x12` not -1): a unit with `-0x38` clear whose city `-0x3c` is
smaller than 10 adds itself to the city (size + 1, the unit removed, the city refreshed, a message) and returns; else
a valid `-0x3c` on the unit's landmass (`-0x54` equal to `-0xfc`) and smaller than 10 sends the unit on go-to
orders (`0x42`) to the city and finishes.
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

ENTRY = 0x51890D
STOPS = {0x518A71: "518a71", 0x51B0DA: "51b0da", 0x51B0D5: "51b0d5"}
REMOVE, REFRESH, MESSAGE = 0x56C652, 0x4EE094, 0x467C89


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._remove, begin=REMOVE, end=REMOVE)
        self.cpu.hook_add(UC_HOOK_CODE, self._refresh, begin=REFRESH, end=REFRESH)

    def _remove(self, cpu, _address, _size, _):
        self.log.append(f"rm:{self._arg(cpu, 1)}:{self._arg(cpu, 2)}")
        self._return(cpu, 0)

    def _refresh(self, cpu, _address, _size, _):
        # A `thiscall` with one argument the callee pops.
        self.log.append(f"refresh:{self._arg(cpu, 1)}")
        self._return(cpu, 0, 4)

    def run_part(self, locals_):
        self.popups = []
        stop = super().run_part(locals_)
        self.log += [p for p in self.popups]
        return stop


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.2, slot0_rate=0.5)
    mover = case["units"][0]
    me = mover["owner"]
    n = len(case["cities"])
    for c in case["cities"]:
        c["size"] = rng.choice((1, 8, 9, 9, 10, 11, 12, 200))
    case["f150"] = 0 if rng.random() < 0.1 else rng.choice((1, 1, 5))
    case["fc"] = rng.randrange(0, 40)
    counter = rng.choice((0, 3, 10, 30, 200, 255))
    case["counter"] = counter
    case["limit"] = rng.choice((counter * 8, counter * 8 + 7, counter * 8 - 1, counter * 8 + 8, rng.randrange(0, 2040), -8 * counter - 3))
    if rng.random() < 0.6:
        case["limit"] = counter * 8 - rng.choice((1, 5, 9, 17, 40, 8 * counter + 3))
    case["limit"] = max(-32768, min(32767, case["limit"]))
    case["f38"] = 0 if rng.random() < 0.6 else rng.choice((1, 2, 5))
    case["f3c"] = rng.choice((-1, 0, *range(1, n + 1), *range(1, n + 1), n + 1))
    case["f54"] = case["fc"] if rng.random() < 0.6 else rng.randrange(0, 40)
    if case["f38"] == 0 and case["f3c"] < 0:
        # The original would read and bump the byte before the city table.
        case["f3c"] = rng.choice((0, *range(1, n + 1)))
    mover["home"] = rng.choice((0xFF, 0, 2, n, n, 1))
    case["work"] = 0xFF
    case["orders"] = mover["orders"] = 0xFF
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    o.w(0x5F6E70 + 3348 * me + case["fc"], case["counter"], "<B")
    o.w(0x61BCAA + 40 * case["fc"], case["limit"], "<h")
    locals_ = {0x150: case["f150"], 0xFC: case["fc"], 0x54: case["f54"], 0x38: case["f38"], 0x3C: case["f3c"],
               0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0], 0xE4: mover["at"][1]}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    after = [o.r(sea.CITIES + 92 * (1 + i) + 0x0B, "<B") for i in range(len(case["cities"]))]
    head = (f"{case['f150']},{case['fc']},{case['f54']},{case['f38']},{case['f3c']},{case['counter']},{case['limit']},"
            f"{case['humans']}")
    line = " ".join(map(str, [
        head, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), "->", stop, rc.enc_frame(o),
        "/".join(map(str, after)) or "-", "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5973)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-join.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-join-vectors.txt"))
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
        "probe": "tools/ai_join_check.py",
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
