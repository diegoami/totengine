#!/usr/bin/env python3
"""The unit AI's healing/defence block: `0x50ee31` from `0x512067` to the exits
`0x51b1de`/`0x51b1e3`/`0x51b1d9`/`0x5125a8` (#114).

The probe class of part B again: the unit AI is entered at `0x512067` from a sentinel frame
with the locals this block reads (the own-nearest-city distance `-0x38`, the effective role
`-0xe0`, the unit `-0x168`, the owner `-0x180`, the own nearest city `-0x3c`, the landmass
counter `-0xf4`, the type-role-5 flag `-0x154`, the leftover flags `-0x44`/`-0x8c`/`-0x12c`,
the unit's tile `-0xd0`/`-0xe4`), and stops at the shared tails `0x51b1de`, `0x51b1e3` and
`0x51b1d9` or at the next block's entry `0x5125a8`. The AI note `0x4796d0` is stubbed and
recorded; every other callee runs natively (`0x56b92f`, `0x56b64b`, `0x56b1d3`, `0x43002e`,
`0x53fa30` with its `0x53f67a`/`0x568d3e`/`0x568d14`/`0x444a61` helpers, the stack walkers).

What it does: a unit away from its own nearest city (`-0x38 != 0`) skips straight to the
action block at `0x512478`; a unit standing in its own nearest city counts the role-1 units
of its stack (`-0xac`). Settler-role-1 (`-0xe0 == 1`) with more than one such unit, and the
role-4 unit (`-0xe0 == 4`), call `0x56b1d3` (adjacent foreign unit on the same terrain kind,
not allied) to pick a garrison divisor 3 or 4, dock it for a Palace in the own nearest city
(improvement 1) and raise it for `-0xf4 == 5`; the requested garrison `-0x11c` is the signed
city size byte over the divisor plus 1, and a Palace city raises it to at least 1/2/3/4 by
size 4, city count 8 and city count 12. A role-1 unit whose stack has one role-1 unit flags
`-0x44`; with more, the defender choice `0x53fa30(unit, -1)` and the requested count decide
whether the unit flags `-0x44`, notes the AI (`0x4796d0`) or temporarily fortifies (orders 2)
to re-run the choice and clear its orders (`0xff` when the old orders are 1/2/3 and
`(turn + slot) & 7 == 0`). Every other role notes the AI when lone and flags `-0x44` unless
the type-role-5 flag stands with no adjacent foreign unit. The action block (`-0x44 != 0`)
takes the type's defence byte doubled by City Walls (improvement 8) or raised by 3/2 when
unit word `+6` bit `0x100` is set: attack below defence writes the mission byte `0x46`, sets
the unit's home byte to the own city slot, clears `-0x12c` and sets `-0xc4 = 8` (tail
`0x51b1de`); attack at or above defence sets `-0x8c = 1` (tail `0x51b1e3`). With `-0x44`
clear, `-0x12c != 0` sets `-0x8c = 1` and a nonzero `-0x8c` leaves at `0x51b1d9`, else the
block continues at `0x5125a8`.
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
import unit_loss_check as ul  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402

ENTRY = 0x512067
NOTE = 0x4796D0
ENEMY = 0x6673F4
CITY_COUNTS = 0x5F6910
CIV_STRIDE = 3348
TURN = 0x607648
TILES = sea.TILE_BASE
WONDER_CITY = 0x607736
STOPS = {
    0x51B1DE: "51b1de",
    0x51B1E3: "51b1e3",
    0x51B1D9: "51b1d9",
    0x5125A8: "5125a8",
}


class Original(ub.Original):
    ENTRY = ENTRY
    STUB_GOTO = False
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        self.notes = []

    def _note_ai(self, cpu, _address, _size, _):
        values = [self._arg(cpu, n) for n in range(1, 7)]
        self.notes.append(":".join(map(str, values)))
        self._return(cpu, 0)

    def run_part(self, locals_):
        self.notes = []
        return super().run_part(locals_)


def add_unit(case, typ, owner, at, rng):
    if len(case["units"]) >= 14:
        return
    slot = next(s for s in range(2, au.SLOTS) if s not in {u["slot"] for u in case["units"]})
    case["units"].append({"type": typ, "owner": owner, "at": at, "orders": 0xFF,
                          "spent": 0, "counter": 0, "damage": 0, "veteran": 0, "slot": slot})
    case["placement"].append(slot)


def targeted_stack(case, rng, mover_def, comp_def, turn=None):
    """Two same-owner role-1 units on the mover's tile, in a city-less tile:
    the companion (head, defence `comp_def`) against the mover (tail, defence
    `mover_def`); the mover owns slot 0 (a dead record, size 0) so the garrison
    request is 1 and the stack count is 2."""
    mover = case["units"][0]
    origin = mover["at"]
    case["units"] = [mover]
    case["placement"] = [mover["slot"]]
    case["cities"] = [c for c in case["cities"] if c["at"] != origin]
    case["terrain"][origin] = 2
    case["origin_flags"] = 0
    case["owner_tile"] = mover["owner"]
    sea_t, land_t = rng.sample(sorted(au.UNIT_TYPES), 2)
    mover["type"] = land_t
    add_unit(case, sea_t, mover["owner"], origin, rng)
    comp = case["units"][1]
    mover.update({"orders": 3, "damage": 0, "word6": 0, "veteran": 0,
                  "home": 0xFF, "mission": 0})
    comp.update({"orders": 3, "damage": 0, "word6": 0, "veteran": 0,
                 "home": 0xFF, "mission": 0})
    case["role"] = 1
    case["own_dist"] = 0
    case["own_slot"] = 0
    case["f4"] = 0
    case["type_role5"] = 0
    case["flag44"] = 0
    case["flag8c"] = rng.choice((0, 1))
    case["flag12c"] = rng.choice((0, 1))
    case["wonder6"] = -1
    case["enemy_in"] = -1
    case["civ_city_count"] = 0
    if turn is not None:
        case["turn"] = turn
    case["types"][land_t] = (0, 0, mover_def, 2, 0, 1)
    case["types"][sea_t] = (0, 0, comp_def, 2, 0, 1)
    return mover


def random_case(rng, slots):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    me = mover["owner"]
    case["slot0"] = 0
    origin = mover["at"]
    if not case["cities"]:
        spot = rng.choice([t for t in ap.near(rng, origin, 3) if t != origin])
        case["cities"].append({"at": spot, "owner": rng.randrange(1, 8),
                               "airport": False, "lifted": False})
    # Same-owner companions on the unit's tile (the original placement links them
    # into one stack) and foreign units on the neighbours (the 0x56b1d3 test).
    for _ in range(rng.choice((0, 1, 1, 2, 3))):
        add_unit(case, rng.choice(list(au.UNIT_TYPES)), me, origin, rng)
    neighbours = [t for t in ap.near(rng, origin, 1) if t != origin]
    rng.shuffle(neighbours)
    for _ in range(rng.choice((0, 1, 2, 3))):
        if not neighbours:
            break
        spot = neighbours.pop()
        owner = rng.randrange(0, 8)
        add_unit(case, rng.choice(list(au.UNIT_TYPES)), owner, spot, rng)
        if rng.random() < 0.5:
            case["terrain"][spot] = case["terrain"][origin]
        else:
            case["terrain"][spot] = rng.choice((0, 1, 2, 3, 6, 10))
    case["terrain"][origin] = rng.choice((0, 1, 2, 3, 4, 6, 10))
    # Treaty words of the mover's row: the ally bit 8 is what 0x56b1d3 tests.
    case["treaties"] = {}
    for other in range(8):
        if other != me:
            case["treaties"][(me, other)] = rng.choice((0, 0, 8, 8, 4, 0x2000, 0x200C))
    case["humans"] = rng.randrange(256)
    # A city's size and improvements (Palace 1, City Walls 8, noise).
    for c in case["cities"]:
        c["size"] = rng.choice((0, 1, 2, 3, 4, 4, 7, 8, 11, 12, 15))
        mask = rng.randrange(0x10000)
        if rng.random() < 0.4:
            mask |= 1 << 1
        if rng.random() < 0.4:
            mask |= 1 << 8
        c["buildings"] = mask
    case["wonder6"] = rng.choice((-1, -1) + tuple(range(1, len(case["cities"]) + 1)))
    # Frame locals and world numbers.
    case["own_dist"] = rng.choice((0, 0, 0, 0, 1, 2, 5, 9))
    case["role"] = rng.choice((1, 1, 1, 1, 4, 4, 0, 2, 5, 0x15))
    last_slot = 1 + len(case["cities"])
    case["own_slot"] = rng.choice((-1, 0, 0) + tuple(range(1, last_slot + 1)))
    case["f4"] = rng.choice((0, 0, 4, 5, 5, 7))
    case["type_role5"] = rng.choice((0, 0, 0, 1))
    case["flag44"] = rng.choice((0, 0, 0, 1))
    case["flag8c"] = rng.choice((0, 0, 0, 1))
    case["flag12c"] = rng.choice((0, 0, 1))
    case["civ_city_count"] = rng.choice((-1, 0, 1, 3, 7, 8, 11, 12, 13, 20))
    case["turn"] = rng.choice((1, 7, 8, 16, 31, 37, 40))
    case["enemy_in"] = rng.choice((-1, -1, 0, 1, 2, 3, 4, 5, 6, 7))
    case["river_seed"] = rng.randrange(1 << 31)
    # Type records: id -> (domain, attack, defense, hp, flags, role).
    case["types"] = {}
    for typ in sorted(au.UNIT_TYPES):
        dom = rng.choice((0, 0, 0, 1, 2))
        atk = rng.choice((0, 1, 2, 3, 5, 8, 12))
        dfn = rng.choice((0, 1, 2, 3, 4, 6, 9, 12))
        hp = rng.choice((1, 1, 2, 2, 3, 5))
        flags = rng.choice((0, 0x400, 0x2000, 0x2400, 0x410, 0x40, rng.randrange(0x8000)))
        role = rng.choice((0, 1, 1, 1, 2, 5, 9))
        if rng.random() < 0.35:
            role = 1
        case["types"][typ] = (dom, atk, dfn, hp, flags, role)
    # Per-unit fields (the stack's original records).
    for u in case["units"]:
        u["word6"] = rng.choice((0, 0, 0x100, 0x2000, 0x2100, rng.randrange(0x10000)))
        u["orders"] = rng.choice((0xFF, 0xFF, 0, 1, 2, 3, 0xC, 0x46))
        u["damage"] = rng.choice((0, 0, 0, 1, 2, 5, 9, 12, 20))
        u["home"] = rng.choice((0xFF, 0, 1, 2, 5))
        u["mission"] = rng.choice((0, 1, 0x22, 0x32, 0x44, 0x55))
    # A targeted context for the sea-unit-in-a-city halving of `0x53fa30`:
    # an own-city role-1 land defender (fortified, defence 4) against a sea
    # stack mate (defence 8) on a city tile. Without the halving the sea unit
    # is chosen; with it the land unit is.
    if rng.random() < 0.25:
        mover = case["units"][0]
        case["units"] = [mover]
        case["placement"] = [mover["slot"]]
        if not any(c["at"] == origin for c in case["cities"]):
            case["cities"].append({"at": origin, "owner": rng.randrange(1, 8),
                                   "airport": False, "lifted": False,
                                   "size": rng.choice((4, 8, 12)),
                                   "buildings": rng.choice((0, 0, 2, 0x10))})
        for c in case["cities"]:
            if c["at"] == origin:
                c["buildings"] &= ~(1 << 8)
        case["terrain"][origin] = rng.choice((0, 1, 2, 3, 6))
        case["origin_flags"] = 0  # the tile's city flag (`& 0xc2 == 2`)
        case["owner_tile"] = mover["owner"]  # the city lookup needs an owner nibble
        sea_t, land_t = rng.sample(sorted(au.UNIT_TYPES), 2)
        mover["type"] = land_t
        add_unit(case, sea_t, mover["owner"], origin, rng)
        comp = case["units"][1]
        mover.update({"orders": 2, "damage": 0, "word6": 0, "veteran": 0,
                      "home": 0xFF, "mission": rng.choice((0, 0x22))})
        comp.update({"orders": 3, "damage": 0, "word6": 0, "veteran": 0,
                     "home": 0xFF, "mission": rng.choice((0, 0x22))})
        case["role"] = 1
        case["own_dist"] = 0
        case["flag44"] = rng.choice((0, 1))
        case["flag8c"] = rng.choice((0, 1))
        case["flag12c"] = rng.choice((0, 1))
        case["wonder6"] = -1
        case["types"][sea_t] = (2, rng.choice((0, 1, 2)), 8, 2, 0, 1)
        case["types"][land_t] = (0, rng.choice((0, 1, 2)), 4, 2, 0, 1)
    # A fortified-rematch context: first the companion (9) beats the mover (8);
    # after the mover's temporary orders 2 the mover (12) wins the second
    # choice and the mode-4 non-head count (1) equals the request (1).
    if rng.random() < 0.15:
        targeted_stack(case, rng, 8, 9)
    # The periodic orders clear: both choices pick the companion, the old
    # orders are 3 and `(turn + slot) & 7 == 0`, so the restored 3 becomes 0xff.
    if rng.random() < 0.15:
        mover = case["units"][0]
        turn = ((-mover["slot"]) & 7) + 8
        mover = targeted_stack(case, rng, 1, 9, turn=turn)
        mover["orders"] = 3
        case["periodic"] = True
    # Slot 0: a stack mate, a unit on a neighbour, or the mover.
    low.low_unit(slots, case, low.stack_mates(case), 0.3)
    others = [u for u in case["units"][1:] if u["at"] != case["units"][0]["at"]]
    low.low_unit(slots, case, others, 0.15)
    low.low_unit(slots, case, case["units"][:1], 0.2)
    if case.get("periodic"):
        case["turn"] = ((-case["units"][0]["slot"]) & 7) + 8
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    base = au.UNITS + 40 * mover["slot"]
    # Cities: sizes, improvements (bytes +0x36..+0x3a), and wonder 6.
    for i, c in enumerate(case["cities"]):
        rec = sea.CITIES + 92 * (au.CITY_SLOT + i)
        o.w(rec + 0x0B, c["size"], "<B")
        for k in range(5):
            o.w(rec + 0x36 + k, (c["buildings"] >> (8 * k)) & 0xFF, "<B")
    o.w(WONDER_CITY + 2 * 6, case["wonder6"], "<h")
    o.w(CITY_COUNTS + CIV_STRIDE * me, case["civ_city_count"], "<h")
    o.w(TURN, case["turn"], "<h")
    o.w(ENEMY, case["enemy_in"], "<i")
    # Type records.
    for typ, (dom, atk, dfn, hp, flags, role) in case["types"].items():
        tb = au.TYPES + 40 * typ
        o.w(tb + 4, flags, "<I")
        o.w(tb + 9, dom, "<B")
        o.w(tb + 0x0C, atk, "<B")
        o.w(tb + 0x0D, dfn, "<B")
        o.w(tb + 0x0E, 10 * hp, "<B")
        o.w(tb + 0x12, role, "<B")
    # Unit records.
    for u in case["units"]:
        ub_ = au.UNITS + 40 * u["slot"]
        o.w(ub_ + 6, u["word6"], "<H")
        o.w(ub_ + 0x0C, u["damage"], "<B")
        o.w(ub_ + 0x0E, u["mission"], "<B")
        o.w(ub_ + 0x11, u["orders"], "<B")
        o.w(ub_ + 0x12, u["home"], "<B")
    # Rivers: set bit 0x80 of the tile byte +0 on some land tiles (the harness
    # terrain byte keeps its low nibble).
    river_rng = random.Random(case["river_seed"])
    for t in sea.tiles_on_map():
        off = TILES + sea.stored(*t) * 6
        if case["terrain"][t] != 10 and river_rng.random() < 0.25:
            o.w(off, o.r(off, "<B") | 0x80, "<B")
    locals_ = {
        0x38: case["own_dist"], 0xE0: case["role"], 0x168: mover["slot"],
        0x180: me, 0x3C: case["own_slot"], 0xF4: case["f4"],
        0x154: case["type_role5"], 0x44: case["flag44"], 0x8C: case["flag8c"],
        0x12C: case["flag12c"], 0xD0: mover["at"][0], 0xE4: mover["at"][1],
    }
    stop = o.run_part(locals_)
    # Stack positions from the original placement links: walk the previous link
    # (`+0x1a`) to the head, then the next link (`+0x1c`) to the unit.
    positions = {}
    for u in case["units"]:
        cur = u["slot"]
        seen = set()
        while cur >= 0 and cur not in seen and len(seen) <= au.SLOTS:
            seen.add(cur)
            p = o.r(au.UNITS + 40 * cur + 0x1A, "<h")
            if p < 0 or p == cur:
                break
            cur = p
        head = cur
        pos = 0
        cur = head
        seen = set()
        while cur >= 0 and cur not in seen and pos <= au.SLOTS:
            seen.add(cur)
            if cur == u["slot"]:
                break
            cur = o.r(au.UNITS + 40 * cur + 0x1C, "<h")
            pos += 1
        positions[u["slot"]] = min(pos, au.SLOTS)
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(TILES + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(TILES + sea.stored(*t) * 6, '<B') & 15:x}"
        f"{(o.r(TILES + sea.stored(*t) * 6, '<B') >> 7) & 1:x}" for t in sea.tiles_on_map())
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    words = ",".join(
        f"{o.r(ap.TREATY + CIV_STRIDE * me + 4 * k, '<I'):x}" for k in range(8))
    cities = ua.j(f"{c['at'][0]},{c['at'][1]},{c['owner']},{c['size']},0x{c['buildings']:x}"
                  for c in case["cities"])
    types = ua.j(
        f"{typ},{dom},{atk},{dfn},{hp},0x{flags:x},{role}"
        for typ, (dom, atk, dfn, hp, flags, role) in sorted(case["types"].items()))
    units = ua.j(
        f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]},"
        f"{positions[u['slot']]},0x{u['word6']:x},0x{u['orders']:x},{u['damage']},"
        f"0x{u['home']:x},0x{u['mission']:x}" for u in case["units"])
    after = (o.r(base + 0x11, "<B"), o.r(base + 0x12, "<B"), o.r(base + 0x0E, "<B"))
    line = " ".join(map(str, [
        f"{case['own_dist']},{case['role']},{case['own_slot']},{case['f4']},"
        f"{case['type_role5']},{case['flag44']},{case['flag8c']},{case['flag12c']},"
        f"{case['civ_city_count']},{case['turn']},"
        f"{case['enemy_in']},{case['wonder6']},{me}",
        cities if cities != "-" else "-",
        types,
        units,
        tiles,
        words, "->", stop, frame,
        f"0x{after[0]:x},0x{after[1]:x},0x{after[2]:x}",
        f"{o.r(ENEMY, '<i')}",
        "+".join(o.notes) if o.notes else "-"]))
    return line, (stop, o.writes)


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5835)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-rest-heal.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-rest-heal-vectors.txt"))
    args = ap_.parse_args()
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
        line, (stop, _writes) = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_rest_heal_check.py",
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
