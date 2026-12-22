#!/usr/bin/env python3
"""The unit AI's rest block, the foreign-claim rest exception: `0x50ee31` from `0x511e58`
to the fall-through `0x511f4c` (#114).

The probe class of part B again: the unit AI is entered at `0x511e58` from a sentinel frame
with the locals this block reads (the fortress mark `-0xb8`, the tile `-0xd0`/`-0xe4`, the
owner `-0x180`, the own nearest city's distance `-0x38`), stopping at the rest block's leave
`0x512067` or the fall-through to the gates `0x511f4c`. Nothing is stubbed (the claim
accessor `0x57024c` runs native).

What it does: while the fortress mark stands, read the tile's claim (`0x57024c`, byte +2 >> 5)
into `-0xc8`; an unclaimed tile or the unit's own claim leaves the rest block. A foreign claim
with the treaty word's `0x4` bit set toward the claimant is a reason to stop resting only when
the claimant's reputation byte `0x5f68c6 + 3348*claim` minus the signed pair-counter byte
`0x5f68f0 + 3348*me + 4*claim` (not world state in the engine — a kernel input) is at most 6,
and even then an alliance (`0x8`) or being 3+ tiles from the own nearest city (`-0x38`) keeps
the unit resting. Everything else falls through to the gates.

The harness seeds the reputations (civs 1..7), the pair counter byte, and the treaty word of
the `me -> claim` pair; the claim itself goes into the tile's byte +2 top bits.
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
import airlift_paradrop_check as ap  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402

ENTRY = 0x511E58
LEAVE = 0x512067
GATES = 0x511F4C
TREATY = 0x5F68C8
REPUTATION = 0x5F68C6
COUNTER = 0x5F68F0


class Original(ub.Original):
    ENTRY = ENTRY
    STUB_GOTO = False
    STOPS = {
        LEAVE: "512067",
        GATES: "511f4c",
    }


def random_case(rng, slots):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    case["slot0"] = 0
    case["fort"] = rng.choice((1, 1, 1, 0))
    case["own_dist"] = rng.choice((0, 1, 2, 3, 3, 4, 7))
    case["claim"] = rng.choice((0, 0, 1, 2, 3, 4, 5, 6, 7))
    case["counter"] = rng.choice((-4, -1, 0, 0, 2, 5, 6, 7, 9, 12))
    case["reps"] = [rng.choice((0, 3, 6, 7, 9, 14, 30)) for _ in range(7)]
    case["word"] = rng.choice((0, 1, 4, 4, 0xC, 0x8, 0x14, 0x2004, 0x200C))
    low.low_unit(slots, case, [mover], 0.25)
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    claim = case["claim"]
    base = au.UNITS + 40 * mover["slot"]
    tbase = sea.TILE_BASE + sea.stored(*mover["at"]) * 6
    o.w(tbase + 2, (o.r(tbase + 2, "<B") & 0x1F) | (claim << 5), "<B")
    for civ in range(1, 8):
        o.w(REPUTATION + 3348 * civ, case["reps"][civ - 1], "<B")
    o.w(COUNTER + 3348 * me + claim, case["counter"] & 0xFF, "<B")
    o.w(TREATY + 3348 * me + 4 * claim, case["word"], "<I")
    locals_ = {0xB8: case["fort"], 0x180: me, 0x38: case["own_dist"],
               0xD0: mover["at"][0], 0xE4: mover["at"][1], 0x168: mover["slot"]}
    stop = o.run_part(locals_)
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') & 15:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}" for t in sea.tiles_on_map())
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    line = " ".join(map(str, [
        f"{case['fort']},{me},{case['own_dist']},{claim},{case['counter']},"
        f"{case['word']:#x}",
        "+".join(str(r) for r in case["reps"]),
        f"{mover['slot']},{mover['type']},{me},{mover['at'][0]},{mover['at'][1]}",
        tiles, "->", stop, frame]))
    return line, (stop, claim)


def main():
    here = Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser()
    ap.add_argument("--count", type=int, default=2000)
    ap.add_argument("--seed", type=int, default=5825)
    ap.add_argument("--out", default=str(here / "docs/evidence/ai-rest-claim.json"))
    ap.add_argument("--vectors", default=str(here / "docs/evidence/ai-rest-claim-vectors.txt"))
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
        line, (stop, _claim) = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_rest_claim_check.py",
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
