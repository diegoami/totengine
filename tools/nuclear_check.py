#!/usr/bin/env python3
"""Original nuclear detonation (#562): the blast 0x540a13(attacker, x, y, missile) and its
tile effects 0x570b62, executed from the unpatched civ2.bak under Unicorn on the 20x20
wrapping map of tools/air_units_check.py.

* the SDI check (missile attacks only: a city of another civ with the Defense improvement 0x11
  within 3 of the target turns the missile back; the blast returns 0 and nothing changes);
* the blast: every unit on the 3x3 around the target dies (the whole stack, the attacker's own
  too); when the stack's top unit belongs to another civ, that civ gets treaty bits 0x110
  against the attacker, the attacker gets 0x20000 against it, and its attitude towards the
  attacker is raised to 100 by 0x447160;
* the tile effects: a city on the 3x3 loses half its size (signed byte), any other land
  tile loses a fortress, 0x20 on a coin flip, and rails/roads (bits 8 and 4) by two more
  flips; every tile on the 3x3 is remembered by all seven civs and gets fallout (bit 0x80)
  unless the per-map landing table says -2 (the ocean).

Original callees run unchanged: the tile and city accessors, the stack walkers, the unit
killer 0x56a8c2, the tile writer 0x570f40, the remembered-tile writer 0x571819, the
attitude helper 0x447160, the distance 0x566c40 and the CRT rand() 0x5b11d0 (seeded from
the case). Replaced callees (declared in the report): the blast animation 0x540633, message
and network notices (0x4f0910, 0x4a9a60, 0x45711a, 0x47a074, 0x40cef0) and the area redraws
0x467c89/0x467d19/0x571972/0x5719c8. The vectors hold synthetic maps and numbers only.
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
import sea_transport_check as sea  # noqa: E402

BLAST = 0x540A13
LANDING = 0x66F8C6
FALLOUT_COUNT = 0x607662
ATTITUDE = 0x5F68E8
SDI = 0x11
CITIES_BYTES = 0x36
KNOWN = sea.TILE_BASE + 0x2000  # per-civ remembered improvement bytes, 0x200 each
LOCAL, ENEMY, THIRD = 1, 2, 3
OFFSETS = ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2), (0, 0))
IMPROVEMENT_STATES = (0, 0x04, 0x0C, 0x10, 0x20, 0x24, 0x2C, 0x40, 0x44, 0x4C, 0x60, 0x64,
                      0x80, 0x84, 0xA0, 0xC4, 0x08, 0x28, 0x68, 0x14, 0x30, 0x1C, 0x3C, 0xFC)
SIZES = (1, 1, 2, 3, 4, 5, 7, 8, 12, 16, 21, 31, 60, 120, 127, 0)


class Original(ap.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address in (0x540633, 0x47A074, 0x571972, 0x5719C8):
            self.cpu.hook_add(UC_HOOK_CODE, self._fixed(0, 0), begin=address, end=address)

    def _seen(self, address):
        def hook(cpu, _address, _size, _):
            self.popups.append(f"MSG:{address:x}")
            self._return(cpu, 0)
        return hook


def onmap(origin):
    return [t for t in sea.window(origin) if 0 <= t[0] < 20 and 0 <= t[1] < 20]


def random_case(rng):
    origin = (rng.randrange(0, 20), rng.randrange(0, 20))
    if (origin[0] + origin[1]) % 2:
        origin = (origin[0] + 1 if origin[0] < 19 else origin[0] - 1, origin[1])
    attacker = rng.choice((LOCAL, LOCAL, ENEMY, THIRD))
    land = rng.random()
    terrain = {t: (au.OCEAN if rng.random() > land else rng.choice((0, 1, 2, 3, 4, 5, 6, 7, 8, 9)))
               for t in sea.tiles_on_map()}
    flags = {}
    block = [((origin[0] + dx) % 20, origin[1] + dy) for dx, dy in OFFSETS + ((-2, 2), (2, -2))]
    block = [t for t in block if 0 <= t[1] < 20 and (t[0] + t[1]) % 2 == 0]
    for t in block:
        flags[t] = rng.choice(IMPROVEMENT_STATES) if rng.random() < 0.8 else rng.randrange(256) & ~3
    cities = []
    reach = onmap(origin)
    rng.shuffle(reach)
    for _ in range(rng.choice((0, 0, 1, 1, 2, 3, 4))):
        at = reach.pop() if rng.random() < 0.5 else rng.choice(
            [t for t in block if 0 <= t[1] < 20])
        if any(c["at"] == (at[0] % 20, at[1]) for c in cities):
            continue
        cities.append({"at": (at[0] % 20, at[1]), "owner": rng.choice((LOCAL, ENEMY, THIRD)),
                       "size": rng.choice(SIZES), "sdi": rng.random() < 0.45})
    units = []
    spots = [t for t in block if all(c["at"] != t for c in cities) or rng.random() < 0.5]
    slots = list(range(2, au.SLOTS))
    rng.shuffle(slots)
    for _ in range(rng.choice((0, 1, 2, 3, 5, 7))):
        if not spots or not slots:
            break
        at = rng.choice(spots)
        outside = rng.random() < 0.2
        if outside:
            at = rng.choice(onmap(origin))
        # A tile's stack belongs to one civ.
        holder = next((u["owner"] for u in units if u["at"] == at),
                      rng.choice((LOCAL, ENEMY, THIRD, attacker)))
        units.append({"type": rng.choice(au.LAND * 2 + au.SHIPS[:2] + au.AIR[:2]),
                      "owner": holder, "at": at,
                      "orders": 0xFF, "spent": 0, "counter": 0, "damage": 0, "veteran": 0,
                      "slot": slots.pop()})
    # The base setup steps one tile from the first unit: keep that unit off the map's edge.
    inner = [u for u in units if 2 <= u["at"][0] <= 17 and 2 <= u["at"][1] <= 17]
    if inner:
        units.remove(inner[0])
        units.insert(0, inner[0])
    else:
        far = [(x, y) for x in range(2, 18) for y in range(2, 18) if (x + y) % 2 == 0
               and min(abs(x - origin[0]), 20 - abs(x - origin[0])) > 3 and abs(y - origin[1]) > 3]
        units.insert(0, {"type": 20, "owner": rng.choice((LOCAL, ENEMY, THIRD)),
                         "at": rng.choice(far), "orders": 0xFF, "spent": 0, "counter": 0,
                         "damage": 0, "veteran": 0, "slot": slots.pop()})
    # The unit tile's owner nibble is claimed by the placement; keep the map's own.
    case = {"kind": "work", "terrain": terrain, "units": units, "cities": cities,
            "seed": rng.randrange(1 << 31), "difficulty": rng.randrange(6),
            "humans": rng.choice((2, 2, 6, 14)), "net": 1, "range": 4, "treaties": {},
            "verdict": 0, "answer": 0, "pick": -1, "target": origin, "origin_flags": 0,
            "variant": "nuke", "flag10": 0, "memory": [rng.randrange(256) for _ in range(8)],
            "choice": 0, "slot0": 0, "owner_tile": 15, "attacker": attacker,
            "missile": int(rng.random() < 0.45), "flags": flags,
            "placement": [u["slot"] for u in units],
            "fallout": rng.choice((0, 0, 1, 40)),
            "attitudes": {(a, b): rng.choice((0, 30, 50, 99, 100))
                          for a in range(1, 4) for b in range(1, 4)}}
    for a in range(1, 4):
        for b in range(1, 4):
            if a != b:
                case["treaties"][(a, b)] = rng.choice((0, 0, 0x2000, 2, 4, 0x20000, 0x110, 0x0E))
    return case


def setup(o, case):
    au.CITY_SLOT = 1
    case["cities"] = [dict(c, airport=False, lifted=False) for c in case["cities"]]
    ap.setup(o, case)
    for t, flag in case["flags"].items():
        here = sea.TILE_BASE + sea.stored(*t) * 6 + 1
        o.w(here, o.r(here, "<B") | flag, "<B")
    for i, c in enumerate(case["cities"]):
        base = sea.CITIES + 92 * (au.CITY_SLOT + i)
        o.w(base + 0x0B, c["size"], "<B")
        if c["sdi"]:
            o.w(base + CITIES_BYTES + SDI // 8, 1 << (SDI % 8), "<B")
    for civ in range(8):
        o.w(0x5DEAD0 + 4 * civ, KNOWN + 0x200 * civ, "<I")
        o.cpu.mem_write(KNOWN + 0x200 * civ, bytes([case["memory"][civ]]) * 0x200)
    o.cpu.mem_write(LANDING - 6, bytes(11 * 24))
    o.w(LANDING + 24 * au.OCEAN, -2, "<b")
    o.w(FALLOUT_COUNT, case["fallout"], "<h")
    for (a, b), value in case["attitudes"].items():
        o.w(ATTITUDE + 3348 * a + b, value, "<B")


def block(case):
    x, y = case["target"]
    return [((x + dx) % 20, y + dy) for dx, dy in OFFSETS if 0 <= y + dy < 20]


def run_case(o, case):
    setup(o, case)
    placed = sorted(u["slot"] for u in case["units"])
    before = {s: o.r(au.UNITS + 40 * s + 0x1E, "<I") != 0 for s in placed}
    spots = sorted({u["at"] for u in case["units"]})
    case["stacks"] = [(t, sea.stack(o, t)) for t in spots]
    result = o.call(BLAST, case["attacker"], *case["target"], case["missile"])
    tiles = {t: o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 1, "<B") for t in block(case)}
    memory = {civ: [o.r(KNOWN + 0x200 * civ + sea.stored(*t), "<B") for t in block(case)]
              for civ in range(8)}
    words = {f"{a}>{b}": o.r(ap.TREATY + 3348 * a + 4 * b, "<I")
             for a in range(1, 4) for b in range(1, 4)}
    attitudes = [o.r(ATTITUDE + 3348 * a + b, "<B") for a in range(1, 4) for b in range(1, 4)]
    sizes = [o.r(sea.CITIES + 92 * (au.CITY_SLOT + i) + 0x0B, "<B")
             for i in range(len(case["cities"]))]
    alive = [int(o.r(au.UNITS + 40 * s + 0x1E, "<I") != 0) for s in placed]
    nxt = o.call(0x5B11D0)
    return encode(case, before, {
        "result": result & 0xFFFFFFFF, "popups": o.popups, "tiles": tiles, "memory": memory,
        "words": words, "attitudes": attitudes, "sizes": sizes, "alive": alive,
        "fallout": o.r(FALLOUT_COUNT, "<h"), "next": nxt & 0x7FFF})


def joined(values):
    return "+".join(map(str, values)) or "-"


def encode(case, before, out):
    x, y = case["target"]
    cities = joined(f"{c['at'][0]},{c['at'][1]},{c['owner']},{c['size']},{int(c['sdi'])}"
                    for c in case["cities"])
    units = joined(f"{u['slot']},{u['at'][0]},{u['at'][1]},{u['type']},{u['owner']}"
                   for u in case["units"])
    treaties = joined(f"{a}>{b}:{w:#x}" for (a, b), w in sorted(case["treaties"].items()))
    attitudes = joined(case["attitudes"][k] for k in sorted(case["attitudes"]))
    flags = joined(f"{t[0]},{t[1]}:{f:#x}" for t, f in sorted(case["flags"].items()))
    terrain = joined(case['terrain'][t] for t in block(case))
    stacks = joined(f"{t[0]},{t[1]}:" + "/".join(map(str, order)) for t, order in case["stacks"])
    words = ",".join(f"{k}:{v:#x}" for k, v in sorted(out["words"].items()))
    memory = ",".join("".join(f"{b:02x}" for b in out["memory"][civ]) for civ in range(8))
    return " ".join(map(str, [
        f"{case['attacker']},{x},{y},{case['missile']}", case["seed"], case["humans"],
        cities, units, treaties, attitudes, case["fallout"], joined(case["memory"]), flags,
        terrain, stacks, "->", out["result"], joined(out["popups"]),
        "".join(f"{out['tiles'][t]:02x}" for t in block(case)), memory, words,
        joined(out["attitudes"]), joined(out["sizes"]), "".join(map(str, out["alive"])),
        out["fallout"], out["next"]]))


HEADER = (
    "# attacker,x,y,missile seed human_mask cities(x,y,owner,size,sdi) units(slot,x,y,type,owner) "
    "treaties(a>b:word) attitudes(1>1..3>3) fallout_count memory(per civ 0..7) "
    "tile_flags(x,y:improvement byte) terrain(ids of the 3x3 in table order) stacks(x,y:slots head to tail) -> "
    "result popups(MSG:addr: a message) improvements(after, the 3x3 in table order) "
    "remembered(civ 0..7, the 3x3) treaty_words(after) attitudes(after) city_sizes(after) "
    "unit_alive(by slot) fallout_count(after) next_rand\n"
    "# the 3x3 in table order: (1,-1) (2,0) (1,1) (0,2) (-1,1) (-2,0) (-1,-1) (0,-2) (0,0); "
    "civ 0 has no memory, so its seed stays\n")


def run(binary, count, seed=562):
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
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x540a13 (blast), 0x570b62 (tile effects), 0x570aba (fallout), "
                    "0x56ad46 (stack kill), 0x447160 (attitude)",
        "replacement_callees": {
            "0x540633": "blast animation (UI)",
            "0x4f0910/0x4a9a60/0x40cef0": "notices and text (recorded as MSG:address)",
            "0x45711a/0x47a074": "network notice and civ name (UI)",
            "0x467c89/0x467d19/0x571972/0x5719c8": "area redraws (UI)"},
        "cases": len(lines),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "vectors_sha256")}))


if __name__ == "__main__":
    main()
