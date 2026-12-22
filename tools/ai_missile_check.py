#!/usr/bin/env python3
"""The AI's missile-launch decision block `0x50cdf5` (the unit AI's dispatch at `0x50fe1f`
calls it for a unit whose type's attack byte `0x5f470c` is 0x63 or more).

Executes the unpatched civ2.bak routine `0x50cdf5(unit)` under Unicorn on the harness and
20x20 wrapping map of tools/pillage_check.py, with everything it calls except the movement
allowance `0x568da2` (a per-case stub: the launch roll is distance <= allowance / byte
`0x5f5eb8`). For every live city on the active map whose owner is another civ, whose tile
has no SDI (`0x43002e`, improvement 0x11) and whose size is 5 or more: a target when
`2 * word[0x5f6916 + 3348*c] > 3 * word[..me]` or the holder is at peace with me
(treaty bit 0x10; otherwise also the undecoded civ byte `0x5f69ad` must be clear), and it
has an embassy without the alliance bit (treaty word `& 0x104 == 0x100`). The score is the
3x3 around the city: a tile holding my units -2, an embassy holder's stack size one per
unit (`0x5691ed`/`0x568fdf`), any other holder -99, plus the signed size `>> 1`. A
candidate scoring above the best must have, within `0x568da2(unit) / byte[0x5f5eb8]` of my
first live city (`0x566c40`, the wrapped Manhattan distance halved). Launched: the best
score must reach `10 - max(0, 5 - word[0x5f6910 + 3348*me])` and I must hold a second unit
of the type (`0x5f6980`); the first of the 3x3 tiles that is no city (`0x57042e < 0`) and
holds no units (`0x57054f < 0`) takes the missile (`0x569afe`, unlink `0x569547` plus
placement `0x569856`), its orders byte `+0xb` is cleared and, when the victim is a human
civ (byte `0x60765b`), the holder is marked: treaty `0x20000` set, peace `0x10` cleared,
`0x4545d2(me, c, 0x10000)`, or the stamp word `0x5f7380 + 3348*c + 2*me` dropped by 2 when
the `0x200` bit already stands. The answer is the direction `j ^ 4` of the launch tile, or
8. The vectors hold synthetic maps and numbers only.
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
import unit_ai_prologue_check as ua  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402

ROUTINE = 0x50CDF5
UNIT_WORDS = 0x5F6916  # per-civ word (stride 3348): the launch gate
CITY_WORD = 0x5F6910  # per-civ word: the threshold's city count
BYTE_69AD = 0x5F69AD  # per-civ byte: meaning undecoded
TYPE_COUNTS = 0x5F6980  # per-civ per-type unit count byte
STAMPS = 0x5F7380  # per-pair word `[c][me]`
MOVE_UNIT = 0x5F5EB8  # the allowance divisor byte
ACTIVE_MAP = 0x6762F8
ALLOWANCE = 0x568DA2  # stubbed per case


class Original(pc.Original):
    def __init__(self, binary):
        super().__init__(binary)
        self.allowance = 0
        self.cpu.hook_add(UC_HOOK_CODE, self._allowance, begin=ALLOWANCE, end=ALLOWANCE)

    def _allowance(self, cpu, _address, _size, _):
        self._return(cpu, self.allowance)


def stack_units(case, at, owner, n, rng):
    """n same-owner units on one tile: the placement links them into a stack."""
    for _ in range(n):
        if len(case["units"]) >= 14:
            return
        slot = next(s for s in range(2, au.SLOTS) if s not in {u["slot"] for u in case["units"]})
        case["units"].append({"type": rng.choice(au.LAND[:2]), "owner": owner, "at": at,
                              "orders": 0xFF, "spent": 0, "counter": 0, "damage": 0,
                              "veteran": 0, "slot": slot})
        case["placement"].append(slot)


def random_case(rng, slots):
    case = draw_case(rng)
    # Slot 0: a unit of a stack (the holder walks must reach it), else now and then the mover.
    low.low_unit(slots, case, case["units"][1:], 0.5)
    low.low_unit(slots, case, case["units"][:1], 0.25)
    return case


def draw_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    mover["damage"] = 0
    me = mover["owner"]
    case["slot0"] = int(bool(case["cities"]) and rng.random() < 0.15)
    # Treaty words first: every pair that touches me, both directions. The
    # embassy shape (0x100 without 0x4) is common, peace (0x10) less so.
    case["words"] = {}
    for c in range(8):
        if c == me:
            continue
        word = (0x100 if rng.random() < 0.6 else 0) | (0x4 if rng.random() < 0.3 else 0) \
            | (0x10 if rng.random() < 0.35 else 0) \
            | rng.choice((0, 0, 0x2, 0x200, 0x20000, 0x10000, 0x2000))
        case["words"][(me, c)] = word
        case["words"][(c, me)] = word if rng.random() < 0.5 else \
            rng.choice((0, 0x10, 0x100, 0x104))
    embassies = [c for c in range(8) if c != me and case["words"][(me, c)] & 0x104 == 0x100]

    def word_for(c):
        return case["words"][(me, c)]

    # The per-civ words: the gate compares 2 * word[c] > 3 * word[me], so the
    # generator correlates them instead of drawing both at random.
    mine = rng.choice((2, 4, 8, 10))
    case["unit_words"] = [mine if c == me else
                          rng.choice((0, 1, mine, mine + 1, 2 * mine, 3 * mine, 4 * mine, -4))
                          for c in range(8)]
    case["city_words"] = [rng.choice((0, 1, 2, 3, 4, 5, 6, 8, 12)) if c != me
                          else rng.choice((0, 0, 1, 1, 2, 2, 3, 5)) for c in range(8)]
    case["byte_69ad"] = [rng.choice((0, 0, 0, 1)) for _ in range(8)]
    case["stamps"] = [rng.choice((0, 1, 2, 4, 9, -2, 0x3FFF)) for _ in range(8)]
    case["type_count"] = rng.choice((0, 1, 2, 2, 3, 5))
    case["move_unit"] = rng.choice((1, 2, 3, 3, 4))

    # Base cities: mostly foreign, at most one of mine (the roll's first city).
    mine_at = None
    if case["cities"] and rng.random() < 0.85:
        k = rng.randrange(len(case["cities"]))
        case["cities"][k]["owner"] = me
        mine_at = case["cities"][k]["at"]
    for c in case["cities"]:
        if "size" not in c:
            c["size"] = rng.choice((2, 3, 4, 5, 6, 8, 10, 12, 15))
            c["sdi"] = rng.random() < 0.15
    tiles = list(sea.tiles_on_map())
    busy = {u["at"] for u in case["units"]} | {c["at"] for c in case["cities"]}
    free = [t for t in tiles if t not in busy]
    rng.shuffle(free)
    # Candidate cities of other civs, often large, some with a garrison stack
    # beside them (mine -2, an embassy holder + its size, anyone else -99).
    for _ in range(rng.choice((1, 2, 2, 3, 3, 4))):
        if not free:
            break
        at = free.pop()
        # Most targets belong to an embassy civ: the gate `& 0x104 == 0x100`.
        owner = rng.choice(embassies) if embassies and rng.random() < 0.6 else \
            rng.choice([c for c in range(0, 8) if c != me])
        case["cities"].append({"at": at, "owner": owner, "airport": False, "lifted": False,
                               "size": rng.choice((1, 3, 4, 5, 6, 8, 12, 15, 15, 15, 15)),
                               "sdi": rng.random() < 0.2})
        near = [t for t in ap.near(rng, at, 1) if t in free]
        while near and rng.random() < 0.5:
            spot = rng.choice(near)
            near.remove(spot)
            free.remove(spot)
            roll = rng.random()
            holder = me if roll < 0.1 else (rng.choice(embassies) if embassies and roll < 0.85
                                            else rng.randrange(8))
            stack_units(case, spot, holder, rng.choice((2, 3, 3, 4)), rng)
    # The roll: distance from my first live city to the improving candidates.
    # An embassy-held target must also pass the population gate, so its word
    # is raised (and sometimes given peace bit 0x10).
    for c in case["cities"]:
        if c["owner"] != me and case["words"][(me, c["owner"])] & 0x104 == 0x100:
            case["unit_words"][c["owner"]] = max(case["unit_words"][c["owner"]],
                                                 rng.choice((2, 3, 4)) * mine)
            if rng.random() < 0.3:
                case["words"][(me, c["owner"])] |= 0x10
    first_mine = next((c for c in case["cities"] if c["owner"] == me), None)
    targets = [c for c in case["cities"] if c["owner"] != me]
    if first_mine is not None and targets:
        w2 = 20  # the harness's logical width (stored 10), wrapping east-west
        dists = []
        for t in targets:
            dx = abs(first_mine["at"][0] - t["at"][0])
            if w2 // 2 < dx:
                dx = w2 - dx
            dists.append((dx + abs(first_mine["at"][1] - t["at"][1])) // 2)
        nearest = min(dists)
        case["allowance"] = max(0, case["move_unit"] * nearest
                                + rng.choice((-1, 0, 1, 2, 3, 5)))
    else:
        case["allowance"] = rng.choice((0, 3, 6, 9, 12, 18, 24, 30, 45, 60))
    case["city_count"] = max(1, au.CITY_SLOT + len(case["cities"]) - rng.choice((0, 0, 0, 1)))
    # A crafted duel (p ~ 0.12): one candidate whose fate hinges on a single
    # gate — peace only (the population gate fails), the population boundary
    # (2 * word[c] == 3 * word[me] exactly) or the own-stack penalty at the
    # threshold boundary. The other civs hold no candidates.
    if rng.random() < 0.15 and free:
        mode = rng.randrange(4)
        me = mover["owner"]
        case["unit_words"] = [0] * 8
        mine = 4
        case["unit_words"][me] = mine
        case["city_words"] = [1] * 8
        case["city_words"][me] = 2
        case["words"] = {}
        c = rng.choice([x for x in range(1, 8) if x != me])
        for other in range(8):
            if other == me:
                continue
            case["words"][(me, other)] = 0x4
            case["words"][(other, me)] = 0x4
        owner_word = {0: (0x110, 0), 1: (0x100, 3 * mine // 2), 2: (0x100, 4 * mine),
                      3: (0x100, 4 * mine)}[mode]
        case["words"][(me, c)] = owner_word[0]
        case["words"][(c, me)] = owner_word[0]
        case["unit_words"][c] = owner_word[1]
        target = None
        for t in rng.sample(free, k=min(len(free), 12)):
            if all(abs(t[0] - u["at"][0]) + abs(t[1] - u["at"][1]) >= 7 for u in case["units"]) \
                    and all(abs(t[0] - c["at"][0]) + abs(t[1] - c["at"][1]) >= 4 for c in case["cities"]):
                target = t
                break
        if target is None:
            return case
        case["cities"] = [
            {"at": (target[0] - 2, target[1] + 2) if (target[0] - 2, target[1] + 2) in free else (2, 2),
             "owner": me, "airport": False, "lifted": False, "size": 3, "sdi": False},
            {"at": target, "owner": c, "airport": False, "lifted": False, "size": 15, "sdi": False},
        ]
        # Keep the roll: my city within allowance of the target.
        near = (target[0] - 2, target[1] + 2)
        if near in free:
            case["cities"][0]["at"] = near
            free.remove(near)
        else:
            case["cities"][0]["at"] = (2, 2)
        case["placement"] = [mover["slot"]]
        case["units"] = [u for u in case["units"] if u["slot"] == mover["slot"]]
        if mode == 2:
            # An embassy stack of two and a single unit of mine in the ring:
            # the score is 7 with the -2, 6 under a -3.
            c2 = rng.choice([x for x in range(1, 8) if x not in (me, c)])
            case["words"][(me, c2)] = 0x100
            case["words"][(c2, me)] = 0x100
            spot = (target[0] + 1, target[1] - 1)
            mine_spot = (target[0] - 1, target[1] - 1)
            stack_units(case, spot, c2, 2, rng)
            stack_units(case, mine_spot, me, 1, rng)
        if mode == 3:
            # A hostile garrison inside the city: the centre tile of the
            # scoring ring costs 99 and the candidate dies with it.
            c3 = rng.choice([x for x in range(0, 8) if x not in (me, c)])
            case["words"][(me, c3)] = 0x4
            case["words"][(c3, me)] = 0x4
            stack_units(case, target, c3, 1, rng)
        case["type_count"] = rng.choice((2, 3))
        case["allowance"] = case["move_unit"] * 8 + 6
        case["city_count"] = au.CITY_SLOT + len(case["cities"])
    return case


def joined(values):
    return "+".join(map(str, values)) or "-"


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    # City records: size (+0x0b) and the SDI bit (record byte +0x36 + 2, bit 1).
    for k, c in enumerate(case["cities"]):
        rec = sea.CITIES + 92 * (au.CITY_SLOT + k)
        o.w(rec + 0x0B, c["size"], "<B")
        if c.get("sdi"):
            o.w(rec + 0x38, o.r(rec + 0x38, "<B") | 0x02, "<B")
    o.w(sea.CITY_COUNT, case["city_count"], "<h")
    for c in range(8):
        o.w(UNIT_WORDS + 3348 * c, case["unit_words"][c], "<h")
        o.w(CITY_WORD + 3348 * c, case["city_words"][c], "<h")
        o.w(BYTE_69AD + 3348 * c, case["byte_69ad"][c], "<B")
        o.w(STAMPS + 3348 * c + 2 * me, case["stamps"][c], "<h")
    o.w(TYPE_COUNTS + 3348 * me + mover["type"], case["type_count"], "<B")
    o.w(MOVE_UNIT, case["move_unit"], "<B")
    o.w(ACTIVE_MAP, 0, "<i")
    o.allowance = case["allowance"]
    for (a, b), word in case["words"].items():
        o.w(ua.TREATY + a * ua.CIV_STRIDE + 4 * b, word, "<I")
    o.w(ua.HUMANS, case["humans"], "<B")
    o.w(ua.DIFFICULTY, case["difficulty"], "<B")
    base = au.UNITS + 40 * mover["slot"]
    before_unit = (o.r(base, "<h"), o.r(base + 2, "<h"), o.r(base + 0x11, "<B"),
                   o.r(base + 6, "<H"))
    old_tile = ap.tile_word(o, mover["at"])
    # The tiles before the call: the launch moves the missile, and the replay
    # rebuilds the world it decided in.
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}" for t in sea.tiles_on_map())
    answer = o.call(ROUTINE, mover["slot"])
    after_unit = (o.r(base, "<h"), o.r(base + 2, "<h"), o.r(base + 0x11, "<B"),
                  o.r(base + 6, "<H"))
    after_old = ap.tile_word(o, mover["at"])
    # The launch tile is where the unit stands after the call.
    launch = sea.stored(after_unit[0], after_unit[1]) \
        if (after_unit[0], after_unit[1]) != (before_unit[0], before_unit[1]) else -1
    words_after = {f"{a}>{b}": o.r(ua.TREATY + a * ua.CIV_STRIDE + 4 * b, "<I")
                   for a in range(8) for b in range(8) if me in (a, b)}
    stamps_after = [o.r(STAMPS + 3348 * c + 2 * me, "<h") for c in range(8)]
    return encode(case, before_unit, answer, after_unit, old_tile, after_old, launch,
                  words_after, stamps_after, tiles), (
        answer, after_unit, launch)


def encode(case, before_unit, answer, after_unit, old_tile, after_old, launch,
           words_after, stamps_after, tiles):
    mover = case["units"][0]
    cities = joined(f"{c['at'][0]},{c['at'][1]},{c['owner']},{c['size']},{int(c.get('sdi', 0))}"
                    for c in case["cities"])
    units = joined(f"{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]},{u['slot']}"
                   for u in case["units"])
    treaties = joined(f"{a}>{b}:{case['words'][(a, b)]:#x}"
                      for (a, b) in sorted(case["words"]))
    words = joined(f"{k}:{v:#x}" for k, v in sorted(words_after.items(),
                                                    key=lambda kv: (int(kv[0].split('>')[0]),
                                                                    int(kv[0].split('>')[1]))))
    return " ".join(map(str, [
        f"{case['difficulty']},{case['humans']},{case['move_unit']},{case['allowance']},"
        f"{case['city_count']}",
        joined(case["unit_words"]), joined(case["city_words"]), joined(case["byte_69ad"]),
        joined(case["stamps"]), f"{case['type_count']}",
        f"{mover['slot']},{mover['type']},{mover['owner']},{mover['at'][0]},{mover['at'][1]},"
        f"{mover['damage']},{before_unit[0]},{before_unit[1]},{before_unit[2]:#x},{before_unit[3]:#x}",
        case["slot0"], cities, units, treaties, tiles, "->", answer,
        ",".join(map(str, after_unit)), f"{after_old:#x}", f"{launch:x}", words,
        joined(stamps_after)]))


HEADER = (
    "# missile launch 0x50cdf5: globals difficulty,humans,move_unit,allowance,city_count\n"
    "# unit_words(0x5f6916 civ 0..7) city_words(0x5f6910) byte_69ad stamps[c][me](word before)\n"
    "# type_count(0x5f6980 of me) unit(slot,type,owner,x,y,damage, x,y,orders,flags before)\n"
    "# slot0(first city slot) cities(x,y,owner,size,sdi) units(type,owner,x,y,slot placement order)\n"
    "# treaties(a>b:word) tiles(before the call: improvements byte +1, owner nibble, terrain, in map order)\n"
    "# -> answer unit_after(x,y,orders,flags) old_tile launch_tile(stored index, -1 none)\n"
    "# treaty_words_after(a>b for pairs touching me) stamps_after\n")


def run(binary, count, seed=575, tally=None):
    o = Original(binary)
    rng = random.Random(seed)
    slots = random.Random(f"slot0:{seed}")  # its own stream: the cases stay as they were
    results = []
    for _ in range(count):
        case = random_case(rng, slots)
        if tally is not None:
            low.tally(tally, case)
        results.append(run_case(o, case))
    return results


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
    slot0 = {}
    results = run(binary, args.cases, tally=slot0)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    launched = sum(1 for _, a in results if a[0] != 8)
    moved = sum(1 for _, a in results if a[2] >= 0)
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x50cdf5 with everything it calls (0x568da2 stubbed per case)",
              "cases": len(results), "slot0": dict(sorted(slot0.items())), "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
              "scope": __doc__.strip(), "launches": launched, "launch_tiles": moved}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
