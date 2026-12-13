#!/usr/bin/env python3
"""The original AI's use of the pillage worker (#561, #564 eighteenth step).

The unpatched civ2.bak calls the worker 0x4a35da (tools/pillage_check.py) from
three places: the human command 0x548c61 and two in the AI. This probe runs the
first AI one, the block 0x50b3ca..0x50b4d5 of the neighbour-scoring routine
0x509a51 (the unit AI that steps a unit toward its best-scored neighbour), from
a manual frame on the harness and 20x20 wrapping map of
tools/pillage_check.py:

* standing on a city tile (0x57042e answers a city) with at most one move
  (0x56b64b(unit, 2) <= 1) and a best score below 99, the unit stays (the
  routine's direction becomes 8, exit 0x50b6ad); otherwise the block goes on to
  0x50b4d5, the rest of the routine;
* with no city under it, a best score below 99 and the unit's movement
  (0x568f99) not above the move unit [0x5f5eb8], when the nearest city of any
  civ (0x42fffc(x, y, -1, -1, -1)) belongs to a human civ and the tile holds
  irrigation, a mine or a fortress (tile byte 1 & 0x4c) or, for unit type 9
  (Partisans), a road (& 0x10), it pillages: the worker 0x4a35da(unit, 0) with
  the auto choice, then the unit's movement is spent (0x56cddc), exit 0x50b6a8.
  Anything else leaves through 0x50b4d5.

Original callees run unchanged, the worker with everything it calls; replaced
callees are those of tools/pillage_check.py (declared in its report). The block
is entered at its first instruction from a frame this probe builds, so what
precedes it in 0x509a51 (how the best score and direction came about) is not
covered. The vectors hold synthetic maps and numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import airlift_paradrop_check as ap  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402

BLOCK = 0x50B3CA
EXITS = {0x50B6AD: "stay", 0x50B6A8: "pillaged", 0x50B4D5: "pass"}
WORKER = pc.WORKER
EBP = 0x10F800
NEAREST_CITY = 0x42FFFC


class Original(pc.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_EBP
        self.bp = UC_X86_REG_EBP
        self.exit = None
        self.worked = None
        for address in EXITS:
            self.cpu.hook_add(UC_HOOK_CODE, self._leave, begin=address, end=address)
        self.cpu.hook_add(UC_HOOK_CODE, self._worker, begin=WORKER, end=WORKER)

    def _leave(self, cpu, address, _size, _):
        self.exit = EXITS[address]
        cpu.emu_stop()

    def _worker(self, cpu, _address, _size, _):
        self.worked = (self._arg(cpu, 1), self._arg(cpu, 2))

    def block(self, slot, at, kind, score):
        """Run the block from its first instruction for the unit."""
        # The nearest city of any civ, as the routine asks (0x42fffc(x, y, -1, -1, -1)).
        found = self.call(NEAREST_CITY, at[0], at[1], -1, -1, -1)
        self.popups, self.draws, self.exit, self.worked = [], 0, None, None
        locals_ = {0x6C: slot, 0x38: at[0], 0x40: at[1], 0x5C: found, 0x4C: kind,
                   0x0C: score, 0x3C: 8, 0x04: 0, 0x24: 0}
        for offset, value in locals_.items():
            self.w(EBP - offset, value, "<i")
        self.cpu.reg_write(self.bp, EBP)
        self.cpu.reg_write(self.sp, EBP - 0x400)
        self.cpu.emu_start(BLOCK, 0, count=5_000_000)
        assert self.exit, "the AI block left through an unknown exit"
        return self.exit


def au_slots():
    return ap.au.SLOTS


def random_case(rng):
    case = pc.random_case(rng, "work")
    # The unit stands where the pillage probe put it; the AI unit is civ 2's or 1's.
    # The unit AI runs for computer civs only: the unit's own civ is not a human's.
    case["humans"] = rng.choice((2, 2, 6, 14, 4, 0, 8, 12)) & ~(1 << case["units"][0]["owner"])
    case["score"] = rng.choice((0, 10, 50, 98, 98, 99, 99, 100, 120))
    case["choice"] = 0
    # Companions of the unit's own civ on its tile: the block counts its stack.
    mover = case["units"][0]
    case["companions"] = rng.choice((0, 0, 0, 1, 2))
    taken = {mover["slot"]}
    for _ in range(case["companions"]):
        slot = rng.choice([k for k in range(2, au_slots()) if k not in taken])
        taken.add(slot)
        case["units"].append(dict(mover, slot=slot, spent=0))
        case["placement"].append(slot)
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    at = mover["at"]
    index = sea.stored(*at)
    before_tile = ap.tile_word(o, at)
    exit_ = o.block(mover["slot"], at, mover["type"], case["score"])
    worked = o.worked
    words = {f"{a}>{b}": o.r(ap.TREATY + 3348 * a + 4 * b, "<I")
             for a in range(1, 4) for b in range(1, 4)}
    line = pc.encode(case, before_tile, {
        "popups": o.popups,
        "unit": ap.unit_state(o, mover["slot"]),
        "tile": ap.tile_word(o, at),
        "memory": [o.r(pc.KNOWN + 0x200 * civ + index, "<B") for civ in range(4)],
        "words": words})
    return (f"{line} {case['score']} {exit_} {'work:%d,%d' % worked if worked else 'none'} "
            f"{case['companions']}"), exit_


HEADER = (
    "# ai-pillage block 0x50b3ca: kind(work) x,y slot type owner spent tile_flags(before) "
    "owner_nibble human_mask verdict,pick,choice,slot0 treaties(civ>civ:word) cities(x,y,owner) "
    "remembered(civ 0..3, before) -> popups unit_after(alive,x,y,orders,spent,damage,counter,"
    "flags) tile_flags(after) remembered(after) treaty_words_after best_score exit "
    "worker_call(work:unit,choice | none) companions_on_the_tile\n"
    "# the unit AI's block: exit stay (0x50b6ad), pillaged (0x50b6a8), pass (0x50b4d5)\n")


def run(binary, count, seed=5649):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=1500)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    results = run(binary, args.cases)
    lines = [line for line, _ in results]
    text = HEADER + "\n".join(lines) + "\n"
    exits = {}
    for _, label in results:
        exits[label] = exits.get(label, 0) + 1
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x509a51 block 0x50b3ca..0x50b4d5 (the unit AI's pillage), 0x4a35da (worker), "
                    "0x42fffc (nearest city of any civ), 0x56cddc (movement spent)",
        "replacement_callees": {"as tools/pillage_check.py": "its harness's replacements",
                                "frame": "the block is entered at its first instruction with the "
                                         "unit, tile, nearest city, type and best score in the "
                                         "locals it reads; what precedes it in 0x509a51 is not run"},
        "cases": len(lines),
        "exits": dict(sorted(exits.items())),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"cases": report["cases"], "exits": report["exits"],
                      "vectors_sha256": report["vectors_sha256"]}))


if __name__ == "__main__":
    main()
