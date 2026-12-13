#!/usr/bin/env python3
"""Original Incite a Revolt mission (#566): the handler 0x4a7596 of the Diplomat mission
routine 0x4a53ab(unit, city), with the Spy escape 0x4a46c6, the palace distance 0x4a4d03 and
the transfer 0x4a4e19 it calls, executed from the unpatched civ2.bak under Unicorn.

Like tools/steal_tech_check.py (whose case generator, world tables and stubs it reuses) the
whole routine runs from its first instruction, so a human's menu pick of mission 6 and a
computer's choice (0x4a59d8, hard difficulty, treaty bits 0x2010) both reach the handler. The
handler does the following, all run natively here:

* a victim under government 6 (Democracy) cannot be incited: a human thief gets a message box;
* 0x4a4d03(victim, x, y): the distance from the thief's tile to the victim's nearest Palace
  city (capped at 16); at most 1 refuses (a computer thief falls back to Steal Technology);
* the price: the victim's government 3 caps the distance at 10, a Courthouse halves it, then
  `((victim gold + 1000) / (distance + 3)) * city size`, 30000 when negative, halved by the
  city's disorder flag (+0x06 bit 0), by 0x57054f(city tile) < 0 and by the city being the
  thief's former city (+0x0c), and cut by a third (a veteran) or a sixth (other) for a Spy;
* a computer thief needs twice the price and no treaty bits 0xe, else it falls back to Steal
  Technology; a human gets the price menu (cancel, pay, and pay twice under a treaty when the
  price is at most 15000 and gold covers twice), a computer pays once;
* the payment `price * choice`, the thief's civ word +0x1c plus 2, the escape
  0x4a46c6(unit, 0, 0), then the incident 0x4a411a(thief, victim) for a plain payment, or the
  victim's treaty bit 0x10 and the city's former owner set to the thief for the double one;
* 0x4a4e19(city, thief, choice): the 21 tiles around the city are shown to and remembered by
  the new owner, every unit of the victim on the city's tile (or beside it, off a city tile)
  changes hands (type counts, home city, spent byte, orders 0xff unless 1 or 2), and the
  capture routine 0x53c765(city, thief, choice) follows.

Replaced callees: as in steal_tech_check (dialogs, questions, escape's placement and deletion,
CRT rand() from the case's draws), plus the price dialog and menu objects (the second
0x409580 call answers from the case), the tile routines 0x57054f/0x57042e (answered from the
case), 0x5711c9/0x57027a/0x57145c/0x571972/0x5719c8 (recorded; the 21 tiles as a count and
a checksum), the capture dispatcher 0x53c765 (recorded as CAPTURE:city:civ:mode, not
ported). Run unchanged: 0x4a4d03, 0x4a4e19's loops, 0x43002e, 0x566dad, 0x4030f0, 0x566ae2,
0x4a46c6, 0x4545d2, the menu and dispatch, the steal handler (the fallback). The vectors hold
synthetic numbers only.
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
import sabotage_check as sb  # noqa: E402
import steal_tech_check as sc  # noqa: E402

CITIES, CITY_SLOT, UNITS = sc.CITIES, sc.CITY_SLOT, sc.UNITS
CIVS, CIV_STRIDE = sc.CIVS, sc.CIV_STRIDE
GOLD_AT, WORD_AT, COUNTS_AT = 2, 0x1C, 0xD8
MAP_H = 0x6705A2
ORIGINAL_AT = 0x0C
INCITE = 6
EXTRA_CDECL = [0x41B080, 0x532E2A, 0x5711C9, 0x57027A, 0x57145C, 0x571972, 0x5719C8,
               0x53C765, 0x40D7E7, 0x57054F, 0x57042E]
EXTRA_THISCALL = {0x42F8D0: 4}
TYPE_COUNT = 48


class Original(sb.Original):
    """The sabotage probe's CPU: Incite a Revolt runs; only the network item stops it."""

    FIRST_STOP = 7
    THISCALL = sb.THISCALL

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address in EXTRA_CDECL:
            self.cpu.hook_add(UC_HOOK_CODE, self._extra(address, 0), begin=address, end=address)
        for address, pop in EXTRA_THISCALL.items():
            self.cpu.hook_add(UC_HOOK_CODE, self._extra(address, pop), begin=address,
                              end=address)

    def _stub(self, address, pop):
        base = super()._stub(address, pop)
        if address != 0x409580:
            return base

        def hook(cpu, _address, _size, user):
            if self.mark is None:  # the Spy Options menu
                return base(cpu, _address, _size, user)
            # The price menu: the items added since the Spy menu, the choice from the case.
            esp = cpu.reg_read(self.sp)
            offered = self.items[self.mark:]
            pick = self.case["choice"]
            result = pick if pick in offered else -1
            cpu.reg_write(self.ax, result & 0xFFFFFFFF)
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook

    def _extra(self, address, pop):
        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            args = struct.unpack("<6i", cpu.mem_read(esp + 4, 24))
            c = self.case
            result = 0
            if address == 0x41B080:
                self.mark = len(self.items)  # the price menu's items follow
                self.calls.append(f"price:{args[1]}")
            elif address == 0x532E2A:
                self.calls.append(f"refresh:{args[0]}")
            elif address == 0x5711C9:
                self.reveal.append((args[0], args[1], args[2]))
            elif address == 0x57027A:
                self.remember.append((args[0], args[1], args[2]))
            elif address == 0x57145C:
                self.calls.append(f"occupy:{args[0]}:{args[1]}:{args[2]}")
            elif address == 0x53C765:
                self.calls.append(f"capture:{args[0]}:{args[1]}:{args[2]}")
            elif address == 0x57054F:
                result = c["tile_units"]
            elif address == 0x57042E:
                result = 3 if (args[0], args[1]) in c["city_tiles"] else -1
            elif address == 0x40D7E7:
                self.calls.append("focus")
            cpu.reg_write(self.ax, result & 0xFFFFFFFF)
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook

    def call(self, routine, *args):
        self.mark = None
        self.reveal, self.remember = [], []
        try:
            sc.Original.call(self, routine, *args)
        except Exception:
            print('EIP', hex(self.cpu.reg_read(self.ip)), 'SP', hex(self.cpu.reg_read(self.sp)), self.dispatched, self.calls)
            raise


def random_case(rng, worlds):
    case = sb.random_case(rng, worlds)
    case["pick"] = rng.choice((6, 6, 6, 6, 6, 6, 6, 0, 1, 2, 3, 4))
    if case["pick"] == 4:
        case["type"] = sc.SPY
    # The computer's choice reaches Incite under difficulty >= 4 (or 3 with the owner's word
    # above 5), treaty bits 0x2010 and a non-Democracy victim: bias the case that way.
    if rng.random() < 0.45:
        case["human"] &= ~(1 << case["civ"])
        case["difficulty"] = rng.choice((3, 4, 5, 5))
        case["owner_word"] = rng.randint(0, 9)
        case["treaty"] = (case["treaty"] | rng.choice((0x10, 0x2000, 0x2010))) & ~0x0C
        case["draws"][0] -= case["draws"][0] % 3 - rng.choice((0, 1, 2))
        case["owner_gov"] = rng.choice((0, 1, 2, 3, 4, 5, 6, 7))
        case["active"] = rng.randint(0, 7)
    else:
        case["owner_gov"] = rng.choice((0, 1, 2, 3, 3, 4, 5, 6, 7))
    case["choice"] = rng.choice((-1, 0, 1, 1, 1, 2, 2))
    case["victim_gold"] = rng.choice((0, 50, rng.randint(0, 2000), rng.randint(0, 40000),
                                      rng.randint(0, 1_000_000), -rng.randint(1, 3000),
                                      rng.randint(0, 0x7FFFFF00)))
    case["thief_gold"] = rng.choice((0, 100, rng.randint(0, 5000), rng.randint(0, 40000),
                                     rng.randint(0, 3_000_000), rng.randint(0, 0x7FFFFFFF),
                                     rng.randint(-5000, 0)))
    case["size"] = rng.choice((1, 2, 3, 6, 12, 25, rng.randint(1, 60), rng.randint(0, 255)))
    case["original"] = rng.choice((case["civ"], case["owner"], rng.randint(0, 7)))
    case["courthouse"] = rng.random() < 0.3
    case["tile_units"] = rng.choice((-1, -1, 3, 0))
    width = case["width"]
    cy = rng.choice((0, 1, 2, 3, 10, 10, 17, rng.randint(0, 29)))
    cx = rng.choice((0, 1, 2, 10, 12, width - 1, width - 2, rng.randint(0, width - 1)))
    cx = (cx + (cx + cy) % 2) % width
    case["city_at"] = (cx, cy)
    case["unit_at"] = (rng.randint(0, 40), rng.randint(0, 20))
    case["victim_cities"] = [(rng.randint(0, 40), rng.randint(0, 20), rng.random() < 0.55)
                             for _ in range(rng.choice((0, 1, 1, 2, 3)))]
    case["map_height"] = rng.choice((30, 40, 60))
    # Never on the city tile itself: its stack is the defenders' chain (the steal fallback
    # walks it); the defenders already cover that tile.
    offsets = [(dx, dy) for dx in range(-2, 3) for dy in range(-2, 3) if (dx, dy) != (0, 0)]
    case["bystanders"] = []
    for _ in range(rng.choice((0, 1, 2, 3, 4))):
        dx, dy = rng.choice(offsets)
        if not 0 <= cy + dy < case["map_height"]:
            continue
        case["bystanders"].append((
            rng.choice((1, 2, 3, sc.DIPLOMAT, sc.SPY)), (cx + dx) % width, cy + dy,
            rng.choice((0xFF, 0xFF, 1, 2, 3)), rng.choice((case["owner"],) * 3 + (case["civ"], 0)),
            rng.choice((0, 0, 0, 1)), int(rng.random() < 0.2)))
    case["counts"] = [rng.randint(0, 9) for _ in range(2 * 6)]
    case["civ_word"] = rng.randint(-5, 30000)
    return case


def run_case(o, case, worlds):
    sc.setup(o, case, worlds)
    civ, owner = case["civ"], case["owner"]
    o.w(MAP_H, case["map_height"], "<h")
    cbase = CITIES + 92 * CITY_SLOT
    cx, cy = case["city_at"]
    o.w(cbase, cx, "<h")
    o.w(cbase + 2, cy, "<h")
    for slot in range(1, 1 + len(case["defenders"])):
        o.w(UNITS + 40 * slot, cx, "<h")
        o.w(UNITS + 40 * slot + 2, cy, "<h")
    o.cpu.mem_write(cbase + 0x0B, bytes([case["size"] & 0xFF]))
    o.cpu.mem_write(cbase + ORIGINAL_AT, bytes([case["original"]]))
    if case["courthouse"]:
        o.cpu.mem_write(cbase + sb.IMPROVEMENTS_AT,
                        bytes([o.r(cbase + sb.IMPROVEMENTS_AT, "<B") | 0x80]))
    o.w(CIVS + civ * CIV_STRIDE + GOLD_AT, case["thief_gold"], "<i")
    o.w(CIVS + owner * CIV_STRIDE + GOLD_AT, case["victim_gold"], "<i")
    o.w(CIVS + civ * CIV_STRIDE + WORD_AT, case["civ_word"], "<h")
    for who, offset in ((civ, 0), (owner, 6)):
        for t in range(6):
            o.w(CIVS + who * CIV_STRIDE + COUNTS_AT + (1, 2, 3, sc.DIPLOMAT, sc.SPY, 5)[t],
                case["counts"][offset + t], "<B")
    # The thief's tile, the victim's other cities (some with a Palace).
    x, y = case["unit_at"]
    thief = UNITS + 40 * sc.THIEF_SLOT
    o.w(thief, x, "<h")
    o.w(thief + 2, y, "<h")
    count = o.r(sc.CITY_COUNT, "<h")
    for k, (cx, cy, palace) in enumerate(case["victim_cities"]):
        slot = count + k
        rec = bytearray(92)
        struct.pack_into("<hhh", rec, 0, cx, cy, 0)
        rec[0x0A], rec[0x0B] = owner, 3
        struct.pack_into("<I", rec, 0x56, 1000 + slot)
        if palace:
            rec[0x36] |= 1 << 1
        o.cpu.mem_write(CITIES + 92 * slot, bytes(rec))
    o.w(sc.CITY_COUNT, count + len(case["victim_cities"]), "<h")
    # Bystanders: units around the city, some of the victim.
    ucount = o.r(sc.UNIT_COUNT, "<h")
    # A city tile with an owner: every city of the world, and the bystanders flagged as such.
    case["city_tiles"] = {(cx, cy)} | set(case["own_cities"]) | {
        (a, b) for a, b, _ in case["victim_cities"]}
    for k, (t, bx, by, orders, who, vet, in_city) in enumerate(case["bystanders"]):
        slot = ucount + k
        rec = bytearray(40)
        struct.pack_into("<hhh", rec, 0, bx, by, 0)
        rec[8], rec[9], rec[0x0A], rec[0x11], rec[0x12] = t, who, 2, orders, 200
        struct.pack_into("<h", rec, 6, 0x2000 if vet else 0)
        struct.pack_into("<hh", rec, 0x1A, -1, -1)
        struct.pack_into("<I", rec, 0x1E, 300 + slot)
        o.cpu.mem_write(UNITS + 40 * slot, bytes(rec))
        if in_city:
            case["city_tiles"].add((bx, by))
    o.w(sc.UNIT_COUNT, ucount + len(case["bystanders"]), "<h")
    o.case = case
    o.call(sc.dc.MISSION, sc.THIEF_SLOT, CITY_SLOT)
    unit = UNITS + 40 * sc.THIEF_SLOT
    units = []
    for slot in range(o.r(sc.UNIT_COUNT, "<h")):
        base = UNITS + 40 * slot
        units.append((o.r(base + 9, "<B"), o.r(base + 0x12, "<B"), o.r(base + 0x0A, "<B"),
                      o.r(base + 0x11, "<B")))
    counts = [[o.r(CIVS + who * CIV_STRIDE + COUNTS_AT + t, "<B")
               for t in (1, 2, 3, sc.DIPLOMAT, sc.SPY, 5)] for who in (civ, owner)]
    return {
        "items": list(o.items), "dispatched": list(o.dispatched), "stopped": o.stopped,
        "calls": list(o.calls), "draws": o.draws_used,
        "reveal": list(o.reveal), "remember": list(o.remember),
        "treaty": o.r(sc.TREATY + civ * CIV_STRIDE + 4 * owner, "<I"),
        "back": o.r(sc.TREATY + owner * CIV_STRIDE + 4 * civ, "<I"),
        "spent": o.r(unit + 0x0A, "<B"), "x": o.r(unit, "<h"), "y": o.r(unit + 2, "<h"),
        "word": o.r(unit + 6, "<H"),
        "flags": o.r(cbase + 6, "<I"),
        "thief_gold": o.r(CIVS + civ * CIV_STRIDE + GOLD_AT, "<i"),
        "civ_word": o.r(CIVS + civ * CIV_STRIDE + WORD_AT, "<h"),
        "original": o.r(cbase + ORIGINAL_AT, "<B"),
        "units": units, "counts": counts,
    }


def tiles_digest(tiles):
    return f"{len(tiles)}:{sum((x + 1) * 1009 + y * 7 + m for x, y, m in tiles)}"


def encode(case, result, worlds):
    left, right = sc.encode(case, result, worlds).split(" -> ")
    by = sc.joined(f"{t}:{bx}:{by_}:{o}:{w}:{v}:{c}"
                   for t, bx, by_, o, w, v, c in case["bystanders"])
    left += (f" {case['choice']} {case['victim_gold']} {case['thief_gold']} {case['original']}"
             f" {int(case['courthouse'])} {case['tile_units']} {case['unit_at'][0]}:"
             f"{case['unit_at'][1]} "
             f"{sc.joined(f'{x}:{y}:{int(p)}' for x, y, p in case['victim_cities'])} "
             f"{case['map_height']} {by} {sc.joined(case['counts'])} {case['civ_word']} "
             f"{case['city_at'][0]}:{case['city_at'][1]}")
    items, dispatched, stopped, draws, treaty, back, spent, x, y, word, flags, calls = \
        right.split(" ")
    units = sc.joined(f"{o}:{h}:{s}:{r}" for o, h, s, r in result["units"])
    counts = sc.joined(v for row in result["counts"] for v in row)
    right = " ".join((items, dispatched, stopped, draws, treaty, back, spent, x, y, word,
                      flags, calls, str(result["thief_gold"]), str(result["civ_word"]),
                      str(result["original"]), units, counts,
                      tiles_digest(result["reveal"]), tiles_digest(result["remember"])))
    return f"{left} -> {right}"


HEADER = sc.HEADER.replace(
    "barb_option ->",
    "barb_option choice victim_gold thief_gold original courthouse tile_units unit_at "
    "victim_cities(x:y:palace) map_height bystanders(type:x:y:orders:owner:vet:city) "
    "counts(thief 6, victim 6) civ_word city_at ->").replace(
    "city_flags(hex) calls",
    "city_flags(hex) calls thief_gold_after civ_word_after original_after "
    "units_after(owner:home:spent:orders) counts_after reveal(count:sum) remember(count:sum)")


def run(binary, count, seed=5665):
    o = Original(binary)
    rng = random.Random(seed)
    worlds = [sc.make_world(rng) for _ in range(sc.WORLDS)]
    lines = [HEADER] + [sc.world_line(i, w) for i, w in enumerate(worlds)]
    summary = {"cases": count, "human": 0, "computer": 0, "reached": 0, "democracy": 0,
               "too_close": 0, "fell_back": 0, "paid": 0, "paid_twice": 0, "cancelled": 0,
               "transferred": 0, "escaped": 0, "lost": 0, "incident": 0, "price_asked": 0}
    for _ in range(count):
        case = random_case(rng, worlds)
        result = run_case(o, case, worlds)
        calls, d = result["calls"], result["dispatched"]
        summary["human" if result["items"] else "computer"] += 1
        if INCITE in d:
            summary["reached"] += 1
            if len(d) > 1 and d[-1] == 2:
                summary["fell_back"] += 1
            if any(c.startswith("box:") and c == "box:NOREVOLT" for c in calls):
                summary["democracy"] += 1
        if any(c.startswith("price:") for c in calls):
            summary["price_asked"] += 1
        if any(c.startswith("capture:") for c in calls):
            summary["transferred"] += 1
            paid = case["thief_gold"] - result["thief_gold"]
            summary["paid_twice" if calls[[c.startswith("capture:") for c in calls].index(True)
                                      ].endswith(":2") else "paid"] += 1
            if paid < 0:
                summary["too_close"] += 0
        if any(c.startswith("place:") for c in calls):
            summary["escaped"] += 1
        if any(c.startswith("delete:0") for c in calls):
            summary["lost"] += 1
        if any(c.startswith("incident:") for c in calls):
            summary["incident"] += 1
        lines.append(encode(case, result, worlds))
        # Boundary variants: the gold exactly at, and one short of, the price and its double.
        price = next((int(c[6:]) for c in calls if c.startswith("price:")), None)
        if price is not None and rng.random() < 0.8:
            variant = dict(case)
            gold = rng.choice((price, price - 1, 2 * price, 2 * price - 1))
            variant["thief_gold"] = (gold + 2**31) % 2**32 - 2**31
            variant["choice"] = rng.choice((1, 2))
            variant["treaty"] = case["treaty"] | rng.choice((0, 0, 0x2))
            lines.append(encode(variant, run_case(o, variant, worlds), worlds))
            summary["boundary"] = summary.get("boundary", 0) + 1
    return lines, summary


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    lines, summary = run(binary, a.count)
    text = "\n".join(lines) + "\n"
    report = {
        "source": "civ2.bak",
        "source_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x4a7596 (Incite a Revolt) inside 0x4a53ab, with 0x4a4d03, 0x4a4e19, "
                   "0x4a46c6",
        "executed_unchanged": ["0x4a4d03", "0x4a4e19 (its loops)", "0x43002e", "0x566dad",
                               "0x4030f0", "0x566ae2", "0x4a46c6", "0x4a4bda", "0x4545d2",
                               "0x42fffc/0x435dd0", "0x4a5f29 (the steal fallback)",
                               "0x4a5bc7", "0x4a5d7c", "0x4a59d8 (the computer's choice)"],
        "replaced": {
            "0x41b190/0x411c20/0x41f290": "the questions, answered from the case",
            "0x41b080/0x42f8d0/0x409580 (second call)": "the price dialog and menu: the "
                                                        "choice is answered from the case",
            "0x57054f/0x57042e": "tile queries (units on the city tile, city tile beside it), "
                                 "answered from the case",
            "0x5711c9/0x57027a": "show/remember the 21 tiles (recorded as count and checksum)",
            "0x57145c/0x467d19": "tile occupant and refresh (recorded)",
            "0x53c765": "the capture dispatcher (recorded as capture:city:civ:mode; not ported)",
            "0x49dedf/0x4a411a": "technology grant and incident routine (recorded)",
            "0x569afe/0x56cddc": "unit placement and movement exhaustion",
            "0x56a8c2/0x56c652": "unit deletion (recorded)",
            "0x5b11d0": "CRT rand() answered from the case's draws",
        },
        "summary": summary,
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(summary))


if __name__ == "__main__":
    main()
