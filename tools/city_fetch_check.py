#!/usr/bin/env python3
"""A computer's city fetches a unit when it chooses what to build, on several maps: the sales, the airlift and the
Transporter of the chooser 0x47e26b (0x47fc61..0x480c63), executed from the unpatched civ2.bak under Unicorn.

The harness, the worlds and the format are those of tools/original_production_effects_check.py, whose worlds have one map.
Here every city and unit but the choosing city has a map of its own among three, and the cities have Airports and
Transporters (improvement 35) at random. Every callee runs, the gameplay generator too. The maps hold the same tiles.
The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/city_fetch_check.py [--check]
"""
import argparse
import collections
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

import unicorn

import edition_world_check as worlds
import original_production_check as production
import original_production_effects_check as effects
from original_production_effects_check import CITY, SALES, SALES_ORDER, TYPES, city_address, civ_address, flatten, unit_address

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
REPORT, VECTORS = EVIDENCE / "city-fetch.json", EVIDENCE / "city-fetch-vectors.txt"
AIRPORT, TRANSPORTER, LIFTED, FETCHED = 1 << 32, 1 << 35, 0x10000, 0x20000000
SPEND, MOVE, LOST = 0x480892, 0x4808E5, 0x480BB5
LAST_MAP, OTHER_TILES = 0x6705AE, worlds.TILES + 0x7000


def fetch_world(number):
    state, raw, shortage, _ = effects.post_world(rng_mode(number))
    rng = random.Random(f"city fetch {number}")
    maps = [0] + [rng.choice((0, 1, 1, 2)) for _ in state["cities"][1:]]
    for i, city in enumerate(state["cities"]):
        built = 2 | (AIRPORT if rng.random() < 0.5 else 0) | (TRANSPORTER if rng.random() < (0.85 if i == 0 else 0.8) else 0)
        city.update(buildings={b: built >> 8 * b & 255 for b in range(5)},
                    city_flags=(LIFTED if rng.random() < 0.1 else 0) | (FETCHED if rng.random() < 0.1 else 0))
        if i and rng.random() < 0.1:
            city.update(owner=1)
    wanted = rng.choice((0, 0, 1, 1, 2, 3, 4, 5))
    state["civs"][2]["region_flags"] = {1: wanted, 2: rng.randrange(6), 3: rng.randrange(6)}
    return state, raw, rng.choice((shortage, 2)), rng.randrange(5), maps, rng


def rng_mode(number):
    """The worlds of the other tool without those that try one thing about the airlift alone."""
    return (0, 11, 12, 14, 17, 21, 22, 27, 28, 29, 31, 32, 36, 43, 44, 46)[number % 16] + 48 * (number // 16)


class Probe(effects.Probe):
    def __init__(self):
        super().__init__()
        for address in (SPEND, MOVE, LOST):
            self.uc.hook_add(unicorn.UC_HOOK_CODE, self._code, None, address, address)
        self.uc.ctl_flush_tb()

    def _at(self, uc, address):
        super()._at(uc, address)
        if self.capture is None or address not in (SPEND, MOVE, LOST):
            return
        sp = uc.reg_read(effects.ux.UC_X86_REG_ESP)
        args = [self.native.get(sp + 4 * i) for i in range(5)]
        if address == SPEND:
            self.capture["fetch_spend"] = args[0]
        elif address == MOVE:
            self.capture["fetch"] = [self.local(0x270), *args]
        else:
            raise AssertionError("somebody interrupts")

    def row(self, number):
        state, raw, shortage, carry, maps, rng = fetch_world(number)
        self.build(state, raw)
        self.helper(production.RECALCULATE, 0, 1)
        nunit, ncity = self.word(0x607666), self.word(0x607668)
        size = worlds.WIDTH // 2 * worlds.HEIGHT * 6
        assert size <= 0x1000
        tiles = bytes(self.uc.mem_read(self.dword(0x5DEAA8), size))
        self.native.put(LAST_MAP, 2, "<h")
        for m in (1, 2):
            self.uc.mem_write(OTHER_TILES + 0x1000 * m, tiles)
            self.native.put(self.world.maps + 4 * m, OTHER_TILES + 0x1000 * m, "<I")
        places = {}
        for i in range(ncity):
            self.native.put(city_address(i) + 4, maps[i], "<h")
            places[self.coord(city_address(i))] = maps[i]
        unit_maps = []
        for i in range(nunit):
            at = self.coord(unit_address(i))
            unit_maps.append(places[at] if at in places else rng.choice((0, 0, 1, 2)))
            self.native.put(unit_address(i) + 4, unit_maps[i], "<h")
        memory = self.memory()
        owner, humans, current = self.byte(CITY + 10), self.byte(0x60765B), self.byte(0x607655)
        policies = civ_address(owner) + (0x5F7270 - effects.CIV)
        cities, positions = [], []
        for i in range(ncity):
            c = city_address(i)
            x, y = self.coord(c)
            positions.append((x, y))
            live = int(self.dword(c + 86) != 0)
            region = self.helper(0x5701D1, x, y, maps[i])
            foreign = self.helper(0x56B0D3, x, y, owner, 0) if live and maps[i] == 0 else 0
            head = self.helper(0x5691ED, x, y, maps[i]) if live else -1
            members, defenders, count = [], -1, -1
            if head >= 0:
                defenders, count = self.helper(0x56B92F, head, 1), self.helper(0x56B64B, head, 2)
                while head >= 0:
                    members.append(head)
                    head = self.helper(0x568FDF, head)
            cities.append([live, self.byte(c + 10), self.buildings(i), self.dword(c + 6), region, self.byte(policies + region),
                           foreign, maps[i], defenders, count, len(members), *members])
        units = []
        for i in range(nunit):
            u = unit_address(i)
            if self.dword(u + 30) == 0:
                units.append([-1])
                continue
            x, y = self.coord(u)
            units.append([self.byte(u + 9), self.signed(TYPES + 40 * self.byte(u + 8) + 18), self.word(u + 6) & 0xFFFF,
                          self.helper(0x568DA2, i), unit_maps[i], *(self.helper(0x566C40, cx, cy, x, y) for cx, cy in positions)])
        active, costs = 0, []
        for item, wonder in SALES_ORDER:
            active |= (self.helper(0x444A61, owner, wonder) != 0) << wonder
            costs.append(self.byte(0x5F6684 + 8 * item))
        war = sum(1 << i for i in range(8) if self.byte(civ_address(i) + 41 + 4 * owner) & 0x20)
        movement, treasury = self.byte(0x5F5EB8), self.native.get(civ_address(owner) + 10)
        shield_row, seed = self.native.get(production.TOTALS["row"]), effects.get_before(memory, production.OWN_STATE, "I")
        capture, _, _ = self.segment(memory, SALES, {0x3FC: owner, 0x100: cities[0][4], 0xFC: cities[0][5], 0x80: shortage,
                                                     0x270: carry})
        source = unit = from_city = fetched = -1
        if capture.get("move"):
            source, unit = capture["move"][:2]
        if capture.get("fetch"):
            from_city, fetched, x, y, m, _ = capture["fetch"]
            assert ((x, y), m) == (positions[0], 0) and capture["fetch_spend"] == fetched
            u, before = unit_address(fetched), lambda at, fmt: effects.get_before(memory, unit_address(fetched) + at, fmt)
            assert (self.coord(u), self.word(u + 4)) == (positions[0], 0)
            assert self.byte(u + 17) == before(17, "B"), "the orders stay"
            assert self.byte(u + 10) >= self.helper(0x568DA2, fetched) & 0xFF, "the movement is spent"
        for i, city in enumerate(cities):
            marks = (LIFTED if unit >= 0 and i in (0, source) else 0) | (FETCHED if fetched >= 0 and i in (0, from_city) else 0)
            assert self.dword(city_address(i) + 6) == city[3] | marks
        assert not capture["sales"]
        draws = capture["interceptions"]
        expected = [self.native.get(civ_address(owner) + 10), self.buildings(0), self.local(0x270), capture["transport_scanned"],
                    source, unit, capture["notice"], from_city, fetched, self.dword(production.OWN_STATE)]
        row = [[humans, current, war, active, shield_row, treasury, shortage, carry, movement, seed, *costs],
               [ncity, *flatten(cities)], [nunit, *flatten(units)], expected, [0], [len(draws), *flatten(draws)]]
        near = any(c[0] and c[7] and c[2] & AIRPORT and c[1] == owner for c in cities)
        stats = {"fetched": fetched >= 0, "airlifted": unit >= 0, "both": min(fetched, unit) >= 0, "shot down": capture["notice"] == 2,
                 "scanned in vain": capture["transport_scanned"] and fetched < 0,
                 "an Airport on another map, no airlift": near and unit < 0}
        return effects.render("F", number, row), [name for name, on in stats.items() if on]


def build(binary, count=1200):
    probe, lines, seen = Probe(), [], collections.Counter()
    for number in range(count):
        line, stats = probe.row(number)
        lines.append(line)
        seen.update(stats)
    body = ("# humans current war-on-owner wonders shield-row gold shortage slot multiplier seed costs | cities (live owner buildings "
            "flags land policy foreign-near map defenders units members) | units (owner role flags movement map distances) | "
            "gold buildings slot scanned airlift-from unit notice fetched-from unit seed | sales, none | interceptions\n" + "".join(lines))
    report = {"source": "native probe", "binary_sha256": hashlib.sha256(binary).hexdigest(), "declaration": " ".join(__doc__.split()),
              "contexts": count, "seen": dict(sorted(seen.items())), "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    return json.dumps(report, indent=1) + "\n", body


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true", help="fail unless the committed files regenerate")
    a = p.parse_args()
    report, body = build((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes())
    for path, content in ((REPORT, report), (VECTORS, body)):
        if not a.check:
            path.write_text(content)
        elif path.read_text() != content:
            sys.exit(f"{path.name}: does not regenerate")
    print(json.loads(report)["seen"])


if __name__ == "__main__":
    main()
