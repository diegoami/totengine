#!/usr/bin/env python3
"""Shared pieces of the ferry ring-search probes (#114): `0x50ee31` from `0x5135f7` to `0x514344`.

The ring search is the eight-neighbour scan of the unit AI's transport section. Each ring probe enters
the original routine at a mid-routine address from a sentinel-filled frame (as part B's probe does) and
stops at the next block's entry or at a shared tail. This module holds what the probes share: the
harness subclass with a configurable entry, the 20x20 world generator (a mover, cities with sizes,
foreign and own units in stacks, terrain and landmass per tile, the landing table and per-type
flags, treaty words), the world's compact text encoding and the frame-write encoding.

Every callee runs natively; the AI note `0x4796d0` is the harness's recorded stub (`popups`), and the
spend-all-movement `0x56cddc`, the order issuer `0x505a80`, the coast-follow pick `0x5057b1` and the
go-to `0x505b1f` are logged as they run. The vectors hold synthetic maps and numbers only.

Low unit slots (`slot0_rate`). Units are allocated from slot 2 upwards, but the native allocator can hand
out slots 0 and 1. `base_case(rng, ..., slot0_rate=0.25)` puts one unit there with that probability: slot 0
or 1, and either the mover (moved at once, inside `base_case`) or the first unit that `add_unit` places on
a tile no other unit holds (it gets the low slot when it is created, so the slot `add_unit` returns and any
table a probe keys by slot stay right). Units added later may join that unit's tile. A case whose probe
never adds a unit on an empty tile keeps no low slot when the pick was "lone unit", so a probe that only
has the mover sees about half the rate. `case["slot0_low"]` holds the pending or used slot (`None`:
none). The default 0.0 draws no random number and leaves every case as it was. A probe that needs another
unit there (a stack mate), or builds its cases without `base_case`, calls `move_to_low_slot` itself, after
its last unit is added and before it keys anything by slot. (`case["slot0"]` is unrelated: city slot 0.)
"""

import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402

# The base harness's setup puts a destination marker one step along direction 0 (+1, -1) of the
# mover; a mover on the map's edge would put it off the map. These probes do not use that marker.
sea.DX[0] = sea.DY[0] = 0

ROLES = (0, 1, 2, 3, 4, 5, 5, 6, 7, 7, 8, 9, 0x15)
CITY_COUNT = 0x607668
HUMANS = ua.HUMANS
TREATY = ap.TREATY
STRIDE = 3348
LANDING = 0x66F8C6
ADV_FLAGS = 0x24  # type byte +0x24: @UNITS_ADVANCED field G (bit 0x10 stands anywhere)
ACTIVE_MAP = 0x6762F8
SPEND, ORDERS, COAST, GOTO = 0x56CDDC, 0x505A80, 0x5057B1, 0x505B1F
RAND_RANGE = 0x554AA0


class Original(ub.Original):
    """The part-B harness with a free entry; the turn-ending callees run natively and are logged."""

    ENTRY = 0x513629
    STOPS = {}
    STUB_GOTO = False

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.log = []
        for address in (SPEND, ORDERS, COAST, GOTO):
            self.cpu.hook_add(UC_HOOK_CODE, self._logged, begin=address, end=address)
        self.cpu.hook_add(UC_HOOK_CODE, self._rand_range, begin=RAND_RANGE, end=RAND_RANGE)
        self.rand_i = 0

    def _logged(self, cpu, address, _size, _):
        count = {SPEND: 1, ORDERS: 3, COAST: 1, GOTO: 4}[address]
        name = {SPEND: "spend", ORDERS: "orders", COAST: "coast", GOTO: "goto"}[address]
        self.log.append(name + ":" + ":".join(str(self._arg(cpu, n)) for n in range(1, count + 1)))

    def _rand_range(self, cpu, _address, _size, _):
        """The AI's `rand(lo, hi)` `0x554aa0`: the case's draws in turn, clamped to the range, logged."""
        lo, hi = self._arg(cpu, 1), self._arg(cpu, 2)
        seq = getattr(self, "rand_seq", None) or [0]
        value = seq[self.rand_i % len(seq)]
        self.rand_i += 1
        self.log.append(f"rand:{lo}:{hi}")
        self._return(cpu, max(lo, min(hi, value)))

    def run_part(self, locals_):
        self.log = []
        self.rand_i = 0
        return super().run_part(locals_)


def move_to_low_slot(case, unit, low):
    """Give `unit` the free unit slot `low` (0 or 1), keeping its place in the placement order."""
    assert low in (0, 1) and all(u["slot"] != low for u in case["units"])
    case["placement"][case["placement"].index(unit["slot"])] = low
    unit["slot"] = low


def add_unit(case, typ, owner, at, cap=14, home=0xFF):
    if len(case["units"]) >= cap:
        return None
    used = {u["slot"] for u in case["units"]}
    low = case.get("slot0_low")
    if low is not None and low not in used and all(u["at"] != at for u in case["units"]):
        slot = low
    else:
        slot = next(s for s in range(2, au.SLOTS) if s not in used)
    case["units"].append({"type": typ, "owner": owner, "at": at, "orders": 0xFF,
                          "spent": 0, "counter": 0, "damage": 0, "veteran": 0, "slot": slot,
                          "home": home})
    case["placement"].append(slot)
    return slot


def base_case(rng, ocean_share=0.3, edge=0.35, slot0_rate=0.0):
    """A mover on a 20x20 map with cities, units and tiles; every probe tweaks this.

    `slot0_rate`: the share of cases with one unit in slot 0 or 1 (see the module's docstring)."""
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    me = mover["owner"]
    case["slot0"] = 0
    tiles = list(sea.tiles_on_map())
    if rng.random() < edge:
        # Near the map's edge: the ring leaves the map or wraps through the seam.
        spot = rng.choice([t for t in tiles if t[0] < 2 or t[0] > 17 or t[1] < 2 or t[1] > 17])
        mover["at"] = spot
        case["target"] = spot
    n = rng.choice((1, 2, 3, 4, 5))
    spots = rng.sample(tiles, n)
    others = [c for c in range(1, 8) if c != me]
    case["cities"] = [
        {"at": t, "owner": rng.choice(others + [me]), "airport": False, "lifted": False,
         "flags": rng.choice((0, 0, 0, 0x08000000)), "size": rng.choice((1, 3, 5, 7, 8, 9, 12)),
         "routes": []}
        for t in spots
    ]
    for i, c in enumerate(case["cities"]):
        # Trade routes: partner slots (1-based like the table), up to three.
        c["routes"] = [rng.randrange(1, 1 + n) for _ in range(rng.choice((0, 0, 1, 2, 3)))]
    case["units"] = [mover]
    case["placement"] = [mover["slot"]]
    tids = sorted(au.UNIT_TYPES)
    mover["type"] = rng.choice(tids)
    mover["home"] = rng.choice((0xFF, 0xFF, 0, 1, 2, 3, n))
    case["terrain"] = {}
    case["landmass_map"] = {}
    for t in tiles:
        case["terrain"][t] = au.OCEAN if rng.random() < ocean_share else rng.choice((0, 2, 2, 2, 4))
        case["landmass_map"][t] = rng.choice((1, 2, 2, 3, 4, 5))
    for c in case["cities"]:
        case["terrain"][c["at"]] = rng.choice((0, 2, 2, 4))
    case["terrain"][mover["at"]] = rng.choice((0, 2, 2, 4, au.OCEAN))
    case["humans"] = rng.choice((0, 0xFE, 0xAA, 0x54, 0x80, 0x02, rng.randrange(256)))
    words = {}
    for a in range(8):
        for b in range(8):
            words[(a, b)] = rng.choice((0, 0x2000, 0x2000, 0x8, 0x2008, 0x0C, 0x200C, 0x20,
                                        0x10, 0x2001, 0x4, 0x4, 0x2004))
    case["words"] = words
    case["landing"] = {t: rng.choice((0, 0, 0xFE)) for t in range(16)}  # 0xfe = -2
    case["advanced"] = {t: rng.choice((0, 0x10, 0x20, 0x30)) for t in tids}
    case["roles"] = {t: rng.choice(ROLES) for t in tids}
    case["orders"] = 0xFF
    case["mission"] = 0
    case["work"] = 0xFF
    case["goto"] = (-1, -1)
    case["slot0_low"] = None
    if slot0_rate > 0 and rng.random() < slot0_rate:
        case["slot0_low"] = rng.choice((0, 1))
        if rng.random() < 0.5:
            move_to_low_slot(case, mover, case["slot0_low"])
    return case


RING_OFFSETS = ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2))


def neighbours(at):
    return [(at[0] + dx, at[1] + dy) for dx, dy in
            ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2))]


def run_setup(o, case):
    """Build the world in the emulator: the harness world, then this probe's tiles, cities, flags."""
    pc.setup(o, case)
    mover = case["units"][0]
    for t in sea.tiles_on_map():
        off = sea.TILE_BASE + sea.stored(*t) * 6
        o.w(off, case["terrain"][t], "<B")
        o.w(off + 3, case["landmass_map"][t], "<B")
    for i, c in enumerate(case["cities"]):
        base = sea.CITIES + 92 * (1 + i)
        o.w(base + 6, c["flags"], "<I")
        o.w(base + 0x0B, c["size"], "<B")
        o.w(base + 0x3C, len(c["routes"]), "<b")
        for k, partner in enumerate(c["routes"]):
            o.w(base + 0x46 + 2 * k, partner, "<h")
    o.w(CITY_COUNT, 1 + len(case["cities"]) if "city_count" not in case else case["city_count"], "<h")
    o.w(HUMANS, case["humans"], "<B")
    for (a, b), word in case["words"].items():
        o.w(TREATY + a * STRIDE + 4 * b, word, "<I")
    for t, v in case["landing"].items():
        o.w(LANDING + 24 * t, v, "<B")
    for typ, flag in case["advanced"].items():
        o.w(au.TYPES + 40 * typ + ADV_FLAGS, flag, "<B")
        o.w(au.TYPES + 40 * typ + 0x12, case["roles"][typ], "<B")
    for u in case["units"]:
        o.w(au.UNITS + 40 * u["slot"] + 0x12, u.get("home", 0xFF), "<B")
    o.w(ACTIVE_MAP, 0, "<i")
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 0x0F, case["work"], "<B")
    o.w(base + 0x11, case["orders"], "<B")
    o.w(base + 0x0E, case["mission"], "<B")
    o.w(base + 0x14, case["goto"][0], "<h")
    o.w(base + 0x16, case["goto"][1], "<h")


def j(values):
    return "+".join(map(str, values)) or "-"


def enc_cities(case):
    return j(f"{c['at'][0]},{c['at'][1]},{c['owner']},0x{c['flags']:x},{c['size']},"
             f"{'/'.join(map(str, c['routes'])) or '-'}" for c in case["cities"])


def stack_positions(o, case):
    """Each unit's place in its stack, head 0, from the original's links (`+0x1a` head-ward, `+0x1c` tail-ward)."""
    positions = {}
    for u in case["units"]:
        cur, seen = u["slot"], set()
        while cur >= 0 and cur not in seen and len(seen) <= au.SLOTS:
            seen.add(cur)
            p = o.r(au.UNITS + 40 * cur + 0x1A, "<h")
            if p < 0 or p == cur:
                break
            cur = p
        pos, seen = 0, set()
        while cur >= 0 and cur not in seen and pos <= au.SLOTS:
            seen.add(cur)
            if cur == u["slot"]:
                break
            cur = o.r(au.UNITS + 40 * cur + 0x1C, "<h")
            pos += 1
        positions[u["slot"]] = min(pos, au.SLOTS)
    return positions


def enc_units(case, positions):
    """`slot,type,owner,x,y,stackpos,orders,home` for every unit (the mover first)."""
    return j(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]},{positions[u['slot']]},"
             f"0x{u['orders']:x},{u.get('home', 0xFF)}" for u in case["units"])


def enc_orders_after(o, case):
    return j(f"{u['slot']}:{o.r(au.UNITS + 40 * u['slot'] + 0x11, '<B'):x}"
             for u in sorted(case["units"], key=lambda x: x["slot"]))


def enc_unit_record(o, case):
    mover = case["units"][0]
    base = au.UNITS + 40 * mover["slot"]
    return (f"{mover['slot']},{mover['type']},{mover['owner']},{mover['at'][0]},{mover['at'][1]},"
            f"0x{o.r(base + 0x0F, '<B'):x},0x{o.r(base + 0x11, '<B'):x},0x{o.r(base + 0x0E, '<B'):x},"
            f"{o.r(base + 0x14, '<h')},{o.r(base + 0x16, '<h')}")


def enc_unit_before(case):
    mover = case["units"][0]
    return (f"{mover['slot']},{mover['type']},{mover['owner']},{mover['at'][0]},{mover['at'][1]},"
            f"0x{case['work']:x},0x{case['orders']:x},0x{case['mission']:x},"
            f"{case['goto'][0]},{case['goto'][1]}")


def enc_tiles(o):
    return ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 3, '<B'):x}"
        for t in sea.tiles_on_map())


def enc_words(case):
    return ",".join(f"{case['words'].get((a, b), 0):x}" for a in range(8) for b in range(8))


def enc_types(case):
    """`type:advflag:role+...;landing`: the advanced byte and role of every unit type in the case, then the landing row."""
    types = j(f"{t}:{case['advanced'][t]:x}:{case['roles'][t]:x}"
              for t in sorted({u["type"] for u in case["units"]}))
    landing = ",".join(f"{case['landing'][t]:x}" for t in range(16))
    return f"{types};{landing}"


def enc_frame(o):
    return j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
