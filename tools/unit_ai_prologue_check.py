#!/usr/bin/env python3
"""The original unit AI's prologue, part A (#560, #561): `0x50ee31` from its first instruction to `0x50f377`.

Executes the unpatched civ2.bak routine `0x50ee31` (the unit AI that the human's
unit loop `0x473127` and the computer's `0x51b414` reach through the dispatcher
`0x51b2bf`) under Unicorn, on the harness and 20x20 wrapping map of
tools/pillage_check.py, **from its first instruction**, with the active unit
(word `0x60764e`) as its input. The frame is filled with a sentinel first, so
that the probe can list every local the prefix writes. It stops at `0x50f377`
(the start of part B, the "next to a foreign city" test) or at the first
instruction of any exit the prefix can take: `0x509a51` for a barbarian unit, and
the shared tails `0x51b2xx`, `0x51add9`, `0x512067`, `0x5125a8` and the like.

What part A computes (see docs/remote-handoff.md, "The unit AI's prologue"):
the unit's slot, owner, position, map and type; the answer direction 8; the
zone-of-control test `0x56b307` (which also sets the global `0x6673f4` to the
adjacent enemy civ); the nearest city of any civ and of the unit's own civ with
their distances (`0x42fffc`, the global `0x5e6f70`) and their `0x5701fc`; the
tile's terrain, landmass and fortress mark; the unit's effective role `0x505756`
(a Settlers-role unit with word bit `0x200` is 0x15); the type's flags and domain;
the civ's counter `0x5f7270[civ][landmass]`; the clearing of the unit's flag
`0x200` for a computer civ far from its own cities; and the attitude/treaty
block: an enemy beside a unit next to its own city under a peace word raises the
attitude (`0x447160`) and may set treaty bit `0x20`.

Original callees run unchanged except `0x554aa0` (the original's uniform draw,
answered from the case and logged), `0x509a51` (the barbarian AI, an exit) and
`0x5692f7` (an off-map unit's removal, an exit). The vectors hold synthetic maps and
numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import re
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY, PART_STOP = 0x50EE31, 0x50F377
FRAME_TOP = 0x10EFFC  # ebp after `push ebp; mov ebp, esp` for a call made at 0x10F000
FRAME = 0x1A0
SENTINEL_WORD = 0xA5A5A5A5
ACTIVE, TREATY, ATTITUDE = 0x60764E, 0x5F68C8, 0x5F68E8
RANK, DIFFICULTY, HUMANS = 0x607772, 0x607658, 0x60765B
ENEMY, NEAREST_DISTANCE = 0x6673F4, 0x5E6F70
COUNTERS = 0x5F7270
RAND_ROUTINE, REMOVE_UNIT, BARBARIAN = 0x554AA0, 0x5692F7, 0x509A51
CIV_STRIDE = 3348


def exit_targets(asm):
    """Jump targets leaving [ENTRY, PART_STOP) from the prefix, from the disassembly."""
    lines = asm.read_text().split("\n")
    out, inside = set(), False
    for line in lines:
        m = re.match(r"^\s+([0-9a-f]+):\s+[0-9a-f ]+\s+(j\w+)\s+0x([0-9a-f]+)", line)
        if not m:
            continue
        addr, target = int(m.group(1), 16), int(m.group(3), 16)
        if ENTRY <= addr < PART_STOP and not ENTRY <= target < PART_STOP:
            out.add(target)
    return out


class Original(pc.Original):
    def __init__(self, binary, exits):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.exits = set(exits) | {BARBARIAN}
        self.stop_at = None
        self.calls = []
        self.draw = 0
        for address in self.exits | {PART_STOP}:
            self.cpu.hook_add(UC_HOOK_CODE, self._stop, begin=address, end=address)
        self.cpu.hook_add(UC_HOOK_CODE, self._rand_stub, begin=RAND_ROUTINE, end=RAND_ROUTINE)
        self.cpu.hook_add(UC_HOOK_CODE, self._remove_stub, begin=REMOVE_UNIT, end=REMOVE_UNIT)

    def _stop(self, cpu, address, _size, _):
        self.stop_at = address
        cpu.emu_stop()

    def _rand_stub(self, cpu, _address, _size, _):
        lo, hi = self._arg(cpu, 1), self._arg(cpu, 2)
        self.calls.append(f"rand:{lo}:{hi}")
        self._return(cpu, max(lo, min(hi, self.draw)))

    def _remove_stub(self, cpu, _address, _size, _):
        self.calls.append(f"remove:{self._arg(cpu, 1)}")
        self._return(cpu, 0)

    def run_prologue(self):
        self.stop_at, self.calls = None, []
        self.cpu.mem_write(0x10E000, bytes(0x1000))
        self.cpu.mem_write(FRAME_TOP - FRAME, struct.pack("<I", SENTINEL_WORD) * (FRAME // 4))
        frame = struct.pack("<I", sea.SENTINEL)
        self.cpu.mem_write(0x10F000, frame)
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.emu_start(ENTRY, sea.SENTINEL, count=2_000_000)
        returned = self.cpu.reg_read(self.ip) == sea.SENTINEL and self.stop_at is None
        return "return" if returned else f"{self.stop_at:#x}"

    def frame_writes(self):
        out = {}
        for off in range(4, FRAME + 1, 4):
            value = self.r(FRAME_TOP - off, "<I")
            if value != SENTINEL_WORD:
                out[off] = value
        return out


def add_unit(case, typ, owner, at, rng):
    if any(u["at"] == at for u in case["units"]) or len(case["units"]) >= 12:
        return
    slot = next(s for s in range(2, au.SLOTS) if s not in {u["slot"] for u in case["units"]})
    case["units"].append({"type": typ, "owner": owner, "at": at, "orders": 0xFF, "spent": 0,
                          "counter": 0, "damage": 0, "veteran": 0, "slot": slot})
    case["placement"].append(slot)


def random_case(rng):
    case = pc.random_case(rng, "work")
    mover = case["units"][0]
    mover["owner"] = rng.choice((0, 1, 1, 2, 2, 3, 4, 5, 6, 7))
    mover["type"] = rng.choice(au.LAND * 3 + [pc.PARTISANS, pc.ATTACKLESS] + au.SHIPS[:1] + au.AIR[:1])
    mover["damage"] = rng.choice((0, 0, 0, 1, 3, 6))
    origin = mover["at"]
    # More cities of any civ near the unit, and some units around it (zones of control).
    spots = [t for t in ap.near(rng, origin, 6) if t != origin]
    rng.shuffle(spots)
    for _ in range(rng.choice((0, 1, 2, 3, 4))):
        if spots:
            case["cities"].append({"at": spots.pop(), "owner": rng.randrange(1, 8),
                                   "airport": False, "lifted": False})
    for _ in range(rng.choice((0, 1, 2, 3))):
        around = [t for t in ap.near(rng, origin, 1) if t not in {u["at"] for u in case["units"]}]
        if around:
            add_unit(case, rng.choice(au.LAND), rng.randrange(0, 8), rng.choice(around), rng)
    case["humans"] = rng.randrange(256)
    case["difficulty"] = rng.randrange(6)
    case["orders"] = rng.choice((0xFF,) * 14 + (0x0C, 0x02, 0x01, 0x00, 0x03, 0x04, 0x05, 0x09, 0x0A, 0x0B))
    case["flags"] = rng.choice((0, 0x200, 0x2200, 0x2000, rng.randrange(0x10000)))
    case["enemy"] = rng.choice((-1, 0, 1, 2, 3, 4, 5, 6, 7))
    case["draw"] = rng.randrange(0, 4)
    case["rank"] = [rng.randrange(0, 7) for _ in range(8)]
    case["attitude"] = [[rng.choice((0, 30, 59, 60, 61, 75, 100, rng.randrange(101))) for _ in range(8)]
                        for _ in range(8)]
    case["words"] = {}
    for a in range(8):
        for b in range(8):
            if rng.random() < 0.7:
                case["words"][(a, b)] = rng.choice((0, 0, 2, 4, 4, 8, 0x0C, 0x0E, 0x20, 0x80, 0x2000,
                                                    0x2004, 0x24, 0x44, 0x1004, 0x2001, 1))
    case["counters"] = [[rng.choice((0, 0, 1, 5, 9)) for _ in range(4)] for _ in range(8)]
    if mover["owner"] and rng.random() < 0.3:
        deliberate_attitude_case(case, rng)
    # Some far cities (own distance 8 and up), and some ocean among the land.
    tiles = list(sea.tiles_on_map())
    if rng.random() < 0.15:
        spot = rng.choice(tiles)
        if spot not in {u["at"] for u in case["units"]}:
            case["cities"].append({"at": spot, "owner": rng.randrange(1, 8), "airport": False,
                                   "lifted": False})
    # A foreign ship on an ocean tile beside the unit: a zone of control only for a ship.
    if rng.random() < 0.3:
        around = [t for t in ap.near(rng, origin, 1) if t not in {u["at"] for u in case["units"]}
                  and t not in {c["at"] for c in case["cities"]}]
        if around:
            spot = rng.choice(around)
            case["terrain"][spot] = au.OCEAN
            add_unit(case, rng.choice(au.SHIPS), rng.choice([c for c in range(1, 8) if c != mover["owner"]]),
                     spot, rng)
    share = rng.choice((0, 0, 0.15, 0.4))
    busy = {u["at"] for u in case["units"]} | {c["at"] for c in case["cities"]}
    for t in tiles:
        if t not in busy and rng.random() < share:
            case["terrain"][t] = au.OCEAN
    return case


def deliberate_attitude_case(case, rng):
    """An enemy unit beside the mover, whose own city is the nearest, under a peace word:
    the path that raises the attitude and may set treaty bit 0x20."""
    mover = case["units"][0]
    civ, origin = mover["owner"], mover["at"]
    enemy = rng.choice([c for c in range(1, 8) if c != civ])
    case["cities"] = [{"at": rng.choice(ap.near(rng, origin, 2)), "owner": civ,
                       "airport": False, "lifted": False}]
    around = [t for t in ap.near(rng, origin, 1) if t != case["cities"][0]["at"]
              and t not in {u["at"] for u in case["units"]}]
    add_unit(case, rng.choice(au.LAND), enemy, rng.choice(around), rng)
    case["humans"] |= 1 << enemy
    case["difficulty"] = rng.choice((2, 3, 4, 5))
    case["orders"] = 0xFF
    case["attitude"][civ][enemy] = rng.choice((59, 60, 61, 80, 100))
    case["rank"][civ], case["rank"][enemy] = rng.choice(((1, 3), (3, 3), (4, 2), (0, 6)))
    case["words"][(civ, enemy)] = rng.choice((4, 4, 0x0C, 0x14, 0, 8))
    case["words"][(civ, case["units"][-1]["owner"])] = case["words"][(civ, enemy)]
    case["draw"] = rng.choice((0, 0, 1, 3))


rng_roles = random.Random(7)


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    case["types"] = {}
    for typ in sorted(au.UNIT_TYPES):
        role = rng_roles.choice((0, 1, 2, 3, 4, 5, 5, 6, 7, 8, 9, 0x15))
        flags = rng_roles.choice((0, 0x2, 0x20, 0x220, rng_roles.randrange(0x8000)))
        o.w(au.TYPES + 40 * typ + 0x12, role, "<B")
        o.w(au.TYPES + 40 * typ + 4, flags, "<I")
        case["types"][typ] = (role, flags, au.UNIT_TYPES[typ][0])
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 9, mover["owner"], "<B")
    o.w(base + 0x11, case["orders"], "<B")
    o.w(base + 6, case["flags"], "<H")
    o.w(ACTIVE, mover["slot"], "<h")
    o.w(HUMANS, case["humans"], "<B")
    o.w(DIFFICULTY, case["difficulty"], "<B")
    o.w(ENEMY, case["enemy"], "<i")
    o.w(NEAREST_DISTANCE, 0x55, "<i")
    o.draw = case["draw"]
    for civ in range(8):
        o.w(RANK + civ, case["rank"][civ], "<B")
        for other in range(8):
            o.w(ATTITUDE + civ * CIV_STRIDE + other, case["attitude"][civ][other], "<B")
            word = case["words"].get((civ, other))
            if word is not None:
                o.w(TREATY + civ * CIV_STRIDE + 4 * other, word, "<I")
        for lm in range(4):
            o.w(COUNTERS + civ * CIV_STRIDE + lm, case["counters"][civ][lm], "<B")
    words_before = {(a, b): o.r(TREATY + a * CIV_STRIDE + 4 * b, "<I") for a in range(8) for b in range(8)}
    case["all_words"] = dict(words_before)
    att_before = {(a, b): o.r(ATTITUDE + a * CIV_STRIDE + b, "<B") for a in range(8) for b in range(8)}
    stop = o.run_prologue()
    writes = o.frame_writes()
    unit = (o.r(base + 6, "<H"), o.r(base + 0x11, "<B"), o.r(base, "<h"), o.r(base + 2, "<h"))
    words = {k: o.r(TREATY + k[0] * CIV_STRIDE + 4 * k[1], "<I") for k in words_before}
    atts = {k: o.r(ATTITUDE + k[0] * CIV_STRIDE + k[1], "<B") for k in att_before}
    changed_words = [f"{a}>{b}:{words[(a, b)]:#x}" for (a, b) in sorted(words) if words[(a, b)] != words_before[(a, b)]]
    changed_att = [f"{a}>{b}:{atts[(a, b)]}" for (a, b) in sorted(atts) if atts[(a, b)] != att_before[(a, b)]]
    return encode(case, stop, writes, unit, changed_words, changed_att, o), (stop, writes)


def j(values):
    return "+".join(map(str, values)) or "-"


def encode(case, stop, writes, unit, changed_words, changed_att, o):
    mover = case["units"][0]
    units = j(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]}" for u in case["units"])
    cities = j(f"{c['at'][0]},{c['at'][1]},{c['owner']}" for c in case["cities"])
    tiles = ",".join(f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
                     f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}"
                     for t in sea.tiles_on_map())
    types = j(f"{t},{role},{flags},{dom}" for t, (role, flags, dom) in sorted(case["types"].items()))
    words = ",".join(f"{w:x}" for _k, w in sorted(case["all_words"].items()))
    att = ",".join(str(v) for row in case["attitude"] for v in row)
    counters = ",".join(str(v) for row in case["counters"] for v in row)
    frame = j(f"{off:x}={v:x}" for off, v in sorted(writes.items()))
    return " ".join(map(str, [
        mover["slot"], units, cities, case["humans"], case["difficulty"], case["orders"], f"{case['flags']:#x}",
        case["enemy"], case["draw"], ",".join(map(str, case["rank"])), att, words, counters, tiles,
        mover["damage"], case["slot0"], "->", stop, frame,
        f"{unit[0]:#x},{unit[1]:#x},{unit[2]},{unit[3]}", j(changed_words), j(changed_att),
        j(o.calls), f"{o.r(ENEMY, '<i')},{o.r(NEAREST_DISTANCE, '<i')}", types]))


HEADER = (
    "# unit AI prologue part A, 0x50ee31 -> 0x50f377: slot units(slot,type,owner,x,y) cities(x,y,owner) humans "
    "difficulty orders flags(+6) enemy_global draw rank[8] attitude[8x8] treaty_words(64 hex, row-major [a][b]) counters[8x4] "
    "tiles(flags byte, owner nibble, terrain nibble, in sea.tiles_on_map order) damage slot0 -> stop frame_writes(offset_below_ebp_hex=dword_hex) "
    "unit_after(flags,orders,x,y) changed_treaty_words changed_attitudes calls(rand:lo:hi|remove:slot) "
    "enemy_global,nearest_distance_global types(type,role,flags_dword,domain)\n")


def run(binary, asm, count, seed=5660):
    o = Original(binary, exit_targets(asm))
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=2000)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    asm = Path(home).parent / "t14" / "bak.asm"
    results = run(binary, asm, args.cases)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    stops = {}
    for _, (stop, _w) in results:
        stops[stop] = stops.get(stop, 0) + 1
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x50ee31 (unit AI) from its first instruction to 0x50f377; callees run unchanged "
                    "except 0x554aa0, 0x509a51, 0x5692f7",
        "cases": len(results),
        "stops": dict(sorted(stops.items())),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
