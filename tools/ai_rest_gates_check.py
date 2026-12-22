#!/usr/bin/env python3
"""The unit AI's rest block, the settle/gates tail: `0x50ee31` from `0x511f4c` to the exits
`0x51b1fc`/`0x51b1f7`/`0x512067` (#114).

The probe class of part B again: the unit AI is entered at `0x511f4c` from a sentinel frame
with the locals this stretch reads (the settle flag `-0xe0`, the busy-city flag `-0x158`, the
unit `-0x168`), stopping at the settle exit `0x51b1fc`, the wake exit `0x51b1f7`, or the rest
block's leave `0x512067` (the `jmp 0x518a71` pads are unreachable from here and guarded as
canaries). Nothing is stubbed: the stack walkers `0x56b92f` (role-1 units of the stack) and
`0x56b64b` (the stack size, mode 2) run native over the harness's placement-linked stacks.

What it does: with `-0xe0 == 1` the unit settles — when the stack holds more than one role-1
unit and the orders byte `+0x11` is `0xc` (a running go-to) the rest block just ends; otherwise
the record's mission byte `+0xe` becomes `0x46`, the flag `-0x8c` is set, and the unit AI ends
at `0x51b1fc`. With `-0xe0 != 0` (and not 1) the rest block ends unwritten. With `-0xe0 == 0`:
a busy unit sets `-0x8c`; a LONE unit (the stack size `0x56b64b(unit, 2)` == 1) whose type's
until-advance byte (`0x5f4708 + 40*type`, signed; `nil` = -1, `no` = -2) names a known advance —
the knowers mask `0x6076d2 + advance` nonzero — also sets `-0x8c`; finally `-0x8c != 0` ends the
unit AI at `0x51b1f7`, `-0x8c == 0` leaves the rest block at `0x512067`.

The harness writes the until byte and the knowers mask directly (its rules leave them zero) and
the stacked companions share the mover's tile and owner, so the walkers see real stacks.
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
import ai_missile_check as am  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import ai_rest_check as ar  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402

ENTRY = 0x511F4C
UNTIL = 0x5F4708
KNOWERS = 0x6076D2
ROLE = 0x5F4712

SETTLE_EXIT = "51b1fc"
WAKE_EXIT = "51b1f7"
LEAVE = "512067"


class Original(ub.Original):
    ENTRY = ENTRY
    STUB_GOTO = False
    STOPS = {
        0x51B1FC: SETTLE_EXIT,
        0x51B1F7: WAKE_EXIT,
        0x512067: LEAVE,
        0x518A71: "518a71",  # canary: the dead pad must not fire
        0x511FAD: "511fad",
    }


def random_case(rng, slots):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    case["slot0"] = 0
    case["settle"] = rng.choice((1, 1, 0, 0, 0, -1))
    case["busy_city"] = rng.choice((0, 0, 0, 1))
    case["orders"] = rng.choice((0xFF, 0xFF, 0xC, 0x46, 0))
    case["until"] = rng.choice((-1, -1, -2, 0, 1, 2))
    case["knowers"] = rng.choice((0, 0, 1, 8, 0xFF))
    case["role1"] = int(rng.random() < 0.5)
    mover["orders"] = case["orders"]
    n = rng.choice((0, 0, 1, 2))
    if n:
        am.stack_units(case, mover["at"], mover["owner"], n, rng)
    # Slot 0: a stack mate (the walkers must reach it), else now and then the mover.
    low.low_unit(slots, case, low.stack_mates(case), 0.4)
    low.low_unit(slots, case, [mover], 0.25)
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 0x0E, 0, "<B")
    o.w(base + 0x11, case["orders"], "<B")
    o.w(UNTIL + 40 * mover["type"], case["until"], "<b")
    if case["until"] >= 0:
        o.w(KNOWERS + case["until"], case["knowers"], "<B")
    # The role bytes of every case unit's type: 1 marks the role-1 units the
    # settle walker counts, 0 leaves the count empty.
    for typ in sorted({u["type"] for u in case["units"]}):
        o.w(ROLE + 40 * typ, case["role1"], "<B")
    # The flag is initialized to 0 by the unit AI's first instruction
    # (`0x50ee80`); seed it so the vectors encode the real initial value.
    locals_ = {0xE0: case["settle"], 0x158: case["busy_city"], 0x168: mover["slot"],
               0x8C: 0}
    stop = o.run_part(locals_)
    after = o.r(base + 0x0E, "<B")
    placed = "+".join(
        f"{u['slot']},{u['owner']},{u['at'][0]},{u['at'][1]},{u['type']}"
        for u in case["units"])
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') & 15:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}" for t in sea.tiles_on_map())
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    line = " ".join(map(str, [
        f"{case['settle']},{case['busy_city']},{case['orders']},{case['until']},"
        f"{case['knowers']},{me},{case['role1']}",
        placed if placed else "-",
        f"{mover['slot']},{mover['type']},{me},{mover['at'][0]},{mover['at'][1]}",
        tiles, "->", stop, frame, after]))
    return line, (stop, after)


def main():
    here = Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser()
    ap.add_argument("--count", type=int, default=2000)
    ap.add_argument("--seed", type=int, default=5825)
    ap.add_argument("--out", default=str(here / "docs/evidence/ai-rest-gates.json"))
    ap.add_argument("--vectors", default=str(here / "docs/evidence/ai-rest-gates-vectors.txt"))
    args = ap.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    slots = random.Random(f"slot0:{args.seed}")  # its own stream: the cases stay as they were
    slot0: dict[str, int] = {}
    stops: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng, slots)
        low.tally(slot0, case)
        line, (stop, _after) = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_rest_gates_check.py",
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
