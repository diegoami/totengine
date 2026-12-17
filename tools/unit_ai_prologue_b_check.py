#!/usr/bin/env python3
"""The original unit AI's prologue, part B (#560, #561): `0x50ee31` from `0x50f377` to `0x50f716`.

Executes the unpatched civ2.bak routine `0x50ee31` under Unicorn, on the harness
and 20x20 wrapping map of tools/pillage_check.py, **entered at `0x50f377`** from a
frame this probe builds (a sentinel-filled frame with the nine locals part B reads
set: the nearest city `-0x84` and its distance `-0x178`, the own nearest city
`-0x3c`, the domain `-0x144`, the unit `-0x168`, its civ `-0x180`, its type
`-0x104`, its tile `-0xd0`/`-0xe4` and the busy flag `-0x128`). It stops at the
shared tails `0x51b2ab`, `0x51b2a6`, `0x51b2a1` or at `0x50f716` (part C). A write
hook on the frame lists every local the part writes (value included), so a write of
an unchanged value is seen too.

What part B computes: next to a foreign city (distance 1, a nearest city that is not
the own one, domain 0, a type whose role byte is at most 5, the city's tile empty
(`0x57054f < 0`) and no treaty bits `0xe` with the city's civ) the unit's orders are
cleared (`0xff`), `-0x158 = 1`, the global `0x6673f4` takes the city's civ and the unit
is busy; the health class `-0xd4` (1 damaged, 2 below a quarter of the type's hit
points, 3 below a half); the exit `-0x1c = 1` for a type with a hold byte and no
moves left (`0x568f99`); the "owner of the tile" test (`0x57024c`: a peace-word civ
(bit 4, not bit 8) whose reputation less the pair counter is below 6) setting
`-0xec`; the exit of a damaged unit in a city (distance 0: `-0x8c = -0x44 = 1`); and,
at distance 1 in the own nearest city, the call `0x505b1f(unit, 100, x, y)`.

Original callees run unchanged except `0x505b1f` (the unit's move toward a tile, an
exit of this part: logged and answered 0). The moves left (`0x568f99`) are read at
`0x50f567` for the replay. The vectors hold synthetic maps and numbers only.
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
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402
from unicorn.x86_const import UC_X86_REG_EBP  # noqa: E402

ENTRY = 0x50F377
STOPS = {0x51B2AB: "51b2ab", 0x51B2A6: "51b2a6", 0x51B2A1: "51b2a1", 0x50F716: "50f716"}
GOTO, MOVES_RETURN = 0x505B1F, 0x50F567
EBP = 0x10EFFC
FRAME = 0x1A0
SENTINEL = 0xA5A5A5A5
REPUTATION, COUNTER, TREATY = 0x5F68C6, 0x5F68F0, 0x5F68C8
ENEMY = 0x6673F4
STRIDE = 3348
ROLES = (0, 1, 2, 3, 4, 5, 5, 5, 6, 7, 8, 9, 0x15)


class Original(pc.Original):
    ENTRY = ENTRY
    STOPS = STOPS
    STUB_GOTO = True

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE
        self.stop_at = None
        self.calls = []
        self.moves = None
        self.writes = {}
        for address in self.STOPS:
            self.cpu.hook_add(UC_HOOK_CODE, self._stop, begin=address, end=address)
        if self.STUB_GOTO:
            self.cpu.hook_add(UC_HOOK_CODE, self._goto, begin=GOTO, end=GOTO)
        self.cpu.hook_add(UC_HOOK_CODE, self._moves, begin=MOVES_RETURN, end=MOVES_RETURN)
        self.cpu.hook_add(UC_HOOK_MEM_WRITE, self._write, begin=EBP - FRAME, end=EBP)

    def _stop(self, cpu, address, _size, _):
        self.stop_at = self.STOPS[address]
        cpu.emu_stop()

    def _goto(self, cpu, _address, _size, _):
        self.calls.append("goto:" + ":".join(str(self._arg(cpu, k)) for k in (1, 2, 3, 4)))
        self._return(cpu, 0)
        cpu.emu_stop()
        self.stop_at = "goto"

    def _moves(self, cpu, _address, _size, _):
        from unicorn.x86_const import UC_X86_REG_EAX
        self.moves = cpu.reg_read(UC_X86_REG_EAX)

    def _write(self, _cpu, _access, address, size, value, _):
        # Dword-aligned writes only, as the compiler writes the locals.
        if size == 4 and address % 4 == 0:
            self.writes[EBP - address] = value & 0xFFFFFFFF

    def run_part(self, locals_):
        self.stop_at, self.calls, self.moves, self.writes = None, [], None, {}
        self.cpu.mem_write(0x10E000, bytes(0x1000))
        self.cpu.mem_write(EBP - FRAME, struct.pack("<I", SENTINEL) * (FRAME // 4))
        for offset, value in locals_.items():
            self.w(EBP - offset, value, "<i")
        self.cpu.reg_write(UC_X86_REG_EBP, EBP)
        self.cpu.reg_write(self.sp, EBP - FRAME - 0x100)
        self.cpu.emu_start(self.ENTRY, 0, count=2_000_000)
        assert self.stop_at, "part B left through an unknown exit"
        return self.stop_at


def random_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    if not mover["owner"]:
        mover["owner"] = rng.randrange(1, 8)
    if not case["cities"]:
        spots = [t for t in ap.near(rng, mover["at"], 3) if t != mover["at"]]
        case["cities"].append({"at": rng.choice(spots), "owner": rng.randrange(1, 8),
                               "airport": False, "lifted": False})
    base = 0 if case["slot0"] else 1
    live = [base + i for i in range(len(case["cities"]))]
    near = rng.choice(live)
    case["city"] = near
    case["own"] = near if rng.random() < 0.3 else rng.choice(live + [-1])
    case["distance"] = rng.choice((0, 1, 1, 1, 2, 5))
    case["domain"] = rng.choice((0, 0, 0, 1, 2))
    case["busy"] = rng.choice((0, 0, 1))
    case["damage"] = rng.choice((0, 0, 1, 2, 4, 5, 6, 7, 9, 10, 11, 15, 16, 22, 23, 30, 31, 45, 46, 60, 61))
    mover["damage"] = case["damage"]
    mover["spent"] = rng.choice((0, 0, 1, 2, 3, 5, 9, 15, 30, 40))
    # Open the gates: an empty city tile, a treaty word of the city's civ, and some neighbours'.
    target = case["cities"][near - base]
    civ = mover["owner"]
    word = rng.choice((0, 0, 0, 4, 4, 8, 0x0C, 0x0E, 0x20, 0x80, 0x2000, 0x2004, 1))
    case["words"][(civ, target["owner"] & 7)] = word
    # Half of the cases open every gate of the "next to a foreign city" block: distance 1, land,
    # a foreign nearest city on an empty tile under no treaty, a role of 5 or less.
    if rng.random() < 0.5:
        others = [i for i, c in enumerate(case["cities"]) if c["owner"] != civ
                  and c["at"] not in {u["at"] for u in case["units"]}]
        if others:
            pick = rng.choice(others)
            case["city"] = base + pick
            if case["own"] == case["city"]:
                case["own"] = -1
            case["distance"], case["domain"] = 1, 0
            case["words"][(civ, case["cities"][pick]["owner"] & 7)] = rng.choice(
                (0, 0, 0x10, 0x2000, 0x20, 0x02, 0x0E, 0x0C, 0x08, 0x04, 0x80))
            case["gate_role"] = True
    for other in range(8):
        if rng.random() < 0.5:
            case["words"][(civ, other)] = rng.choice((0, 4, 4, 4, 8, 0x0C, 0x14, 0x2004))
    case["reputation"] = [rng.choice((0, 1, 3, 5, 6, 9, 12, 100, 130, 250)) for _ in range(8)]
    case["pair_counters"] = [[rng.choice((0, 0, 1, 2, 4, 7, 20, 200)) for _ in range(8)] for _ in range(8)]
    # Tile claims (byte +2 high bits) of the unit's tile: the civ that `0x57024c` answers.
    case["claim"] = rng.choice((0, 0, 1, 2, 3, 4, 5, 6, 7))
    case["role_picks"] = [rng.choice(ROLES) for _ in au.UNIT_TYPES]
    if case.get("gate_role") and rng.random() < 0.9:
        k = sorted(au.UNIT_TYPES).index(mover["type"])
        case["role_picks"][k] = rng.choice((0, 1, 2, 3, 4, 5, 6))
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    at = mover["at"]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 9, mover["owner"], "<B")
    o.w(base + 0x11, case["orders"], "<B")
    # The unit's tile claim.
    tile = sea.TILE_BASE + sea.stored(*at) * 6
    o.w(tile + 2, (o.r(tile + 2, "<B") & 0x1F) | (case["claim"] << 5), "<B")
    case["types"] = {}
    rng_types = random.Random(sum(case["role_picks"]) + mover["slot"] + case["distance"])
    for k, typ in enumerate(sorted(au.UNIT_TYPES)):
        role = case["role_picks"][k]
        hp = rng_types.choice((1, 2, 3, 6, 9, 12))
        hold = rng_types.choice((0, 0, 1, 3))
        o.w(au.TYPES + 40 * typ + 0x12, role, "<B")
        o.w(au.TYPES + 40 * typ + 0x0E, 10 * hp, "<B")
        o.w(au.TYPES + 40 * typ + 0x11, hold, "<B")
        case["types"][typ] = (au.UNIT_TYPES[typ][0], role, hp, hold)
    o.w(base + 0x0C, case["damage"], "<B")
    o.w(ua.ACTIVE, mover["slot"], "<h")
    o.w(ua.HUMANS, case["humans"], "<B")
    o.w(ENEMY, -1, "<i")
    for civ in range(8):
        for other in range(8):
            word = case["words"].get((civ, other))
            if word is not None:
                o.w(TREATY + civ * STRIDE + 4 * other, word, "<I")
            o.w(COUNTER + civ * STRIDE + other, case["pair_counters"][civ][other], "<B")
        o.w(REPUTATION + civ * STRIDE, case["reputation"][civ], "<B")
    case["all_words"] = {(a, b): o.r(TREATY + a * STRIDE + 4 * b, "<I") for a in range(8) for b in range(8)}
    locals_ = {0x178: case["distance"], 0x84: case["city"], 0x3C: case["own"], 0x144: case["domain"],
               0x168: mover["slot"], 0x180: mover["owner"], 0x104: mover["type"], 0xD0: at[0],
               0xE4: at[1], 0x128: case["busy"]}
    stop = o.run_part(locals_)
    unit_orders = o.r(base + 0x11, "<B")
    return encode(case, stop, o, unit_orders), stop


def j(values):
    return "+".join(map(str, values)) or "-"


def encode(case, stop, o, unit_orders):
    mover = case["units"][0]
    units = j(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]}" for u in case["units"])
    cities = j(f"{c['at'][0]},{c['at'][1]},{c['owner']}" for c in case["cities"])
    tiles = ",".join(f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
                     f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 2, '<B') >> 5:x}"
                     for t in sea.tiles_on_map())
    types = j(f"{t},{d},{role},{hp},{hold}" for t, (d, role, hp, hold) in sorted(case["types"].items()))
    words = ",".join(f"{w:x}" for _k, w in sorted(case["all_words"].items()))
    counters = ",".join(str(v) for row in case["pair_counters"] for v in row)
    rep = ",".join(map(str, case["reputation"]))
    frame = j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    return " ".join(map(str, [
        mover["slot"], units, cities, case["humans"], case["orders"], words, rep, counters, tiles,
        f"{case['distance']},{case['city']},{case['own']},{case['domain']},{case['busy']}",
        mover["damage"], case["slot0"], o.moves, types, "->", stop, frame, unit_orders, o.r(ENEMY, "<i"),
        j(o.calls)]))


HEADER = (
    "# unit AI prologue part B, 0x50f377 -> 0x50f716: slot units(slot,type,owner,x,y) cities(x,y,owner) humans orders "
    "treaty_words(64 hex, row-major [a][b]) reputation[8] pair_counters[8x8] tiles(flags byte, owner nibble, claim "
    "nibble (byte +2 >> 5), in sea.tiles_on_map order) inputs(distance -0x178, city -0x84, own -0x3c, domain -0x144, busy -0x128) "
    "damage slot0 moves(0x568f99) types(type,domain,role,hp,hold) -> stop frame_writes(offset_below_ebp_hex=dword_hex) "
    "unit_orders_after enemy_global calls(goto:unit:100:x:y)\n")


def run(binary, count, seed=5661):
    o = Original(binary)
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
    results = run(binary, args.cases)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    stops = {}
    for _, stop in results:
        stops[stop] = stops.get(stop, 0) + 1
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x50ee31 (unit AI) from 0x50f377 to 0x50f716; callees run unchanged except 0x505b1f",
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
