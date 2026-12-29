#!/usr/bin/env python3
"""Whole ToT chooser evidence for the independent Rust composition (#119)."""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path

from unicorn import UC_HOOK_CODE
from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_ESP

import edition_world_check as worlds
import original_production_check as production
import original_production_effects_check as effects

REPORT = "original-production-composed.json"
VECTORS = "original-production-composed-vectors.txt"
RACE = "original-production-race-composed-vectors.txt"
SHIPS = "original-production-ships-composed-vectors.txt"
SPACE_FLIGHT = 76
IDENTITY = "f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14"
NONE = -2147483648


class Probe(effects.Probe):
    def __init__(self):
        super().__init__()
        self.whole_capture, self.racing, self.shipping = None, False, False
        assert hashlib.sha256(self.native.data).hexdigest() == IDENTITY
        for address in (0x4862EE, 0x4862E9, 0x4862BB, 0x4826AE):
            self.uc.hook_add(UC_HOOK_CODE, self._code, None, address, address)
        self.uc.ctl_flush_tb()

    def _at(self, uc, address):
        capture = self.whole_capture
        if capture is not None and address == 0x4300AF and self.part == "sales":
            sp = uc.reg_read(UC_X86_REG_ESP)
            get = self.native.get
            city, item, built = (get(sp + offset) for offset in (4, 8, 12))
            assert (city, built) == (self.args[0], 0)
            self.capture["sales"].append([item, get(effects.civ_address(self.local(0x3FC)) + 10)])
        else:
            super()._at(uc, address)
        if capture is None:
            return
        if address == 0x47E704:
            capture["space"] = self.local(0x54)
        elif address == effects.CENSUS:
            capture["ring"] = [self.local(f) for f in (0x26C, 0xAC, 0x60, 0xD4, 0x20)]
        elif address == effects.SALES:
            capture["defence"] = [self.local(f) for f in (0x30, 0x278, 0x80, 0x2B0)]
        elif address == effects.SCORING:
            capture["comparison"] = self.local(0x270)
        elif address == 0x4826AE:                 # the best score so far is forgotten for a part of a ship
            capture["forgot"] = True
        elif address in (0x4862EE, 0x4862E9):
            capture["ceiling"] = True
        elif address == 0x4862BB:
            capture["final_stack"] = production.s32(uc.reg_read(UC_X86_REG_EAX))
        elif address == production.STRAY and capture["legacy"] and capture["production"] > -40:
            mark = self.byte(self.ebp - 0xF4 - capture["production"]) if self.supplied is None else 0
            capture["stray"][self.local(0x74)] = mark

    def before(self, args, compact):
        self.args = args
        city = effects.city_address(args[0])
        owner = self.byte(city + 10)
        c_base = effects.civ_address(owner)
        x, y = self.coord(city)
        landmass = self.byte(self.tile(x, y) + 3)
        trait = 60 * self.word(c_base + 14)
        ci = self.word(0x607668)
        nu = self.word(0x607666)
        get = self.native.get
        initial = {
            "wonder_places": [self.helper(0x444A28, i) for i in range(28)],
            "wonder_owners": [self.helper(0x444A61, owner, i) for i in range(28)],
        }
        # Old saves retain a stale map word in deleted slots. The shared
        # input decoder requires zero even there. Neutralize just those
        # unused words during its read and leave the native call untouched.
        deleted_map_words = {}
        if compact:
            for count, record, live_at in ((ci, effects.city_address, 86), (nu, effects.unit_address, 30)):
                for index in range(count):
                    slot = record(index)
                    if not self.dword(slot + live_at) and self.word(slot + 4):
                        deleted_map_words[slot + 4] = self.word(slot + 4)
                        self.native.put(slot + 4, 0, "<h")
        self.capture = initial
        try:
            base = production.SituationProbe.read_situation_inputs(self)
        finally:
            for address, word in deleted_map_words.items():
                self.native.put(address, word, "<h")
            self.capture = None
        self.helper(0x42FFCC, x, y, 0, owner, -2, -1)
        distance = get(0x5E6F70)
        tiles, places = self.ring_inputs(x, y, owner, self.dword(city + 50))
        head = self.helper(0x5691ED, x, y, 0)
        defence = [self.helper(0x56B92F, head, role) for role in (1, 2, 4)]
        defence.append(int(bool(defence[0] and self.helper(0x56B1D3, x, y, owner, 0))))
        sea_id = self.helper(0x4359F9, args[0], 0, 0)
        sea = [int(bool(self.helper(0x4358F8, args[0], 1))), sea_id,
               self.helper(0x570EBC, sea_id) if 0 < (sea_id & 63) < 63 else 0,
               self.word(0x61BCAC + 40 * sea_id) if 0 <= sea_id < 255 else 0]
        # Stack and movement inputs are facts for the airlift helper,
        # captured before the chooser can perform an effect.
        cities, positions = self.airlift_cities(ci, owner)
        units, units_kinds = self.airlift_units(nu, positions, compact)
        options = self.word(0x607638)
        game_flags = self.word(0x607640)
        game = [
            self.word(0x607648), self.byte(0x607655), self.byte(0x607770), self.byte(0x607771),
            self.byte(0x607781), self.byte(0x607657), self.byte(0x607782), bool(game_flags & 0x80),
            self.word(0x5F5E50) & 0xFFFF, bool(options & 0x10), bool(game_flags & 4),
            bool(get(0x5D5668)), bool(get(0x5D5664)),
            self.byte(0x5F5EB8), self.byte(0x5F5EC1), self.byte(0x5F5EC2),
            *(self.byte(0x5F6684 + 8 * i) for i, _ in effects.SALES_ORDER),
            *(self.signed(0x606F48 + trait + i) for i in range(3)),
            *(get(production.TOTALS[k]) for k in ("waste", "aggressive", "supported_units")),
            self.byte(0x5F7170 + 3348 * owner + landmass),
            self.byte(0x5F6F70 + 3348 * owner + landmass),
            self.word(0x61BCA8 + 40 * landmass),
            self.byte(0x5F7070 + 3348 * owner + landmass),
            self.byte(c_base + 0x48), self.signed(effects.city_address(ci) + 11),
            self.signed(city + 60), self.word(0x5F7370 + 3348 * owner),
            *(self.byte(0x6287E8 + i) for i in range(4)), self.dword(production.OWN_STATE),
        ]
        civs = []
        for i in range(8):
            c = effects.civ_address(i)
            civs.append([
                self.word(c + 0x70), self.byte(c + 0x18), self.byte(c + 0x1D), get(c + 10),
                *self.uc.mem_read(c + 0x1F, 4), self.word(0x5F737C + 3348 * i), self.byte(c + 0x26),
                self.word(c + 0x76) & 0xFFFF, bool(self.helper(0x49C820, i, 73)), self.byte(0x607772 + i),
                self.word(c + 0x6E), self.word(c) & 0xFFFF, self.byte(c + 0x1B), self.word(c + 0x24),
                self.byte(0x5F69AD + 3348 * i), self.dword(c + 0x28 + 4 * owner),
                self.word(0x5F6A70 + 3348 * i + 2 * landmass) & 0xFFFF,
                self.word(0x5F6C70 + 3348 * i + 2 * landmass) & 0xFFFF,
                *self.uc.mem_read(0x5F6980 + 3348 * i, 80),
            ])
        rules = [
            self.signed(0x5F6686 + 8 * i) for i in range(68)
        ] + [
            self.word(0x607736 + 2 * i) for i in range(28)
        ] + [
            bool(self.helper(0x4449B0, i)) for i in range(28)
        ]
        unit_rules = []
        for i in range(80):
            t = effects.TYPES + 40 * i
            unit_rules.append([*(self.signed(t + f) for f in (9, 12, 13, 10, 16, 14, 15)), self.byte(t + 21)])
        queues = [*self.uc.mem_read(c_base + 0x60, 13), *self.uc.mem_read(0x5F6A20 + 3348 * owner, 80)]
        groups = [*base, game, effects.flatten(civs), rules, effects.flatten(unit_rules), queues,
                  [distance, *effects.flatten(tiles)],
                  [*defence, *sea], effects.flatten(cities), effects.flatten(units)]
        return groups, places, units_kinds

    def ring_inputs(self, x, y, owner, worked):
        tiles, places = [], []
        for i, (dx, dy) in enumerate(self.offsets):
            tx, ty = self.helper(0x566AE2, x + dx), y + dy
            if not self.helper(0x4030F0, tx, ty):
                tiles.append([-1])
                places.append(None)
                continue
            tile = self.tile(tx, ty)
            terrain = self.helper(0x5700FF, tx, ty, 0) & 255
            advertised = self.helper(0x57054F, tx, ty, 0)
            head = self.helper(0x5691ED, tx, ty, 0)
            head_owner = self.byte(effects.unit_address(head) + 9) if head >= 0 else -1
            count = self.helper(0x56B64B, head, 2) if head >= 0 else 0
            tiles.append([terrain, (worked >> i) & 1, advertised, head_owner, count,
                          self.byte(tile + 1), self.helper(0x56CF7A, owner, tx, ty, 0),
                          self.signed(0x5D11F6 + 24 * terrain), bool(self.helper(0x5707A6, tx, ty, 0)),
                          self.byte(tile + 4), self.byte(tile) >> 7])
            places.append((tx, ty))
        return tiles, places

    def airlift_cities(self, n, owner):
        cities, positions = [], []
        for i in range(n):
            c = effects.city_address(i)
            x, y = self.coord(c)
            positions.append((x, y))
            live = self.dword(c + 86) != 0
            region = self.helper(0x5701D1, x, y, 0)
            foreign = self.helper(0x56B0D3, x, y, owner, 0) if live else 0
            head = self.helper(0x5691ED, x, y, 0) if live else -1
            members = []
            defenders = count = -1
            if head >= 0:
                defenders, count = self.helper(0x56B92F, head, 1), self.helper(0x56B64B, head, 2)
                while head >= 0:
                    assert head not in members
                    members.append(head)
                    head = self.helper(0x568FDF, head)
            cities.append([live, self.byte(c + 10), self.buildings(i), self.dword(c + 6), region,
                           self.byte(0x5F7270 + 3348 * owner + region), bool(foreign),
                           defenders, count, len(members), *members])
        return cities, positions

    def airlift_units(self, n, positions, compact):
        units, unit_types = [], []
        for i in range(n):
            u = effects.unit_address(i)
            if self.dword(u + 30) == 0:
                units.append([-1])
                unit_types.append(-1)
                continue
            x, y = self.coord(u)
            kind = self.byte(u + 8)
            unit_types.append(kind)
            distances = (x, y) if compact else (self.helper(0x566C40, cx, cy, x, y) for cx, cy in positions)
            units.append([self.byte(u + 9), self.signed(effects.TYPES + 40 * kind + 18),
                          self.word(u + 6) & 0xFFFF, self.helper(0x568DA2, i), *distances])
        return units, unit_types

    def compare_row(self, label, state, raw, computed, advice, cache):
        self.build(state, raw)
        self.helper(production.RECALCULATE, computed, 1)
        for address, fmt, value in cache:
            self.native.put(address, value, "<" + fmt)
        args = (0, production.OUT_UNIT if advice & 1 else 0, production.OUT_BUILDING if advice & 2 else 0)
        return self.compare_memory(label, self.memory(), args, {})

    def compare_memory(self, label, memory, args, oracle):
        self.restore(memory)
        city = effects.city_address(args[0])
        owner = self.byte(city + 10)
        item = self.signed(city + 59)
        race = self.helper(0x55376F) + self.helper(0x5537C9, owner)
        if race and not self.racing or -38 <= item <= -36 and not self.shipping:
            return None, "space race"
        if any(self.dword(0x6762E8 + 4 * index) for index in range(1, 5)):
            return None, "several maps"
        for count, record, live_at in ((0x607668, effects.city_address, 86), (0x607666, effects.unit_address, 30)):
            if any(self.dword(record(index) + live_at) and self.word(record(index) + 4)
                   for index in range(self.word(count))):
                return None, "off-map city or unit"
        if self.byte(0x60765B) & (1 << owner) and (self.native.get(0x5D5664) or self.native.get(0x5D5668)):
            return None, "player preferences"
        legacy = label.startswith(("saved-", "track-p-"))
        groups, positions, types = self.before(args, legacy)
        ships = self.ships(owner) if self.shipping else None
        data = {"stray": [-1] * 28, "production": item, "legacy": legacy or label.startswith("wrapper-"),
                "comparison": -1, "ceiling": False, "final_stack": -1}
        self.whole_capture = data
        self.capture = effect_read = {
            "stop": -1, "sales": [], "interceptions": [], "notice": 0, "transport_scanned": 0,
        }
        try:
            result = self.whole(memory, args, supply=oracle.get("supply", lambda: None)(),
                                supplied=oracle.get("supplied"))
        finally:
            self.capture, self.whole_capture = None, None
        assert data["space"] == race
        if self.racing:
            label = f"race{race}-{label}"
        if ships:                                 # behind the last group of the other vectors
            chosen = max(0, -result["answer"])
            self.parts_chosen[chosen if 36 <= chosen <= 38 else 0] += 1
        assert not any(draw[1] == "rand" for draw in result["draws"])
        if "answer" in oracle:
            assert (result["answer"], self.dword(production.OWN_STATE), self.dword(production.RAND_STATE)) == (
                oracle["answer"], oracle["own"], oracle["rand"]), label
        cbase = effects.civ_address(owner)
        final_gold = self.native.get(cbase + 10)
        gift_i, gift_bits = -1, 0
        if "gift" in effect_read:
            x, y, gift_bits, *_ = effect_read["gift"]
            gift_i = positions.index((x, y))
        scores = result["best"]
        end = 0 if scores is None else 1 if data["ceiling"] else 2
        best = [scores[k] for k in ("choice", "score", "building", "building_score", "unit", "unit_score")] if scores else []
        groups += [
            types,
            data["stray"],
            [result["answer"], self.native.get(args[1]) if args[1] else NONE,
             self.native.get(args[2]) if args[2] else NONE, end, self.dword(production.OWN_STATE), *best],
            [*data["ring"], gift_i, gift_bits],
            data.get("defence", []),
        ]
        if end == 0:
            groups += [[], [], []]
        else:
            sales = [[item, next_gold - gold]
                     for (item, gold), next_gold in zip(effect_read["sales"],
                         [s[1] for s in effect_read["sales"][1:]] + [final_gold], strict=True)] if effect_read["sales"] else []
            source, unit = effect_read.get("move", [-1, -1])[:2]
            groups += [
                [final_gold, self.buildings(args[0]), data["comparison"], effect_read["transport_scanned"],
                 source, unit, effect_read["notice"], data["final_stack"],
                 self.word(cbase + 0x6E), *self.uc.mem_read(0x5F6980 + owner * 3348, 80)],
                effects.flatten(sales), effects.flatten(effect_read["interceptions"]),
            ]
        for kind in ("I", "W", "E", "U"):
            groups.append(effects.flatten([
                [ident, NONE if points is None else points, NONE if score is None else score]
                for k, ident, points, score in result["scores"] if k == kind
            ]))
        if ships:
            groups.append([*ships, "forgot" in data])
            self.parts_chosen["forgot"] += "forgot" in data
        stats = [
            ("early", end == 0), ("ceiling", end == 1), ("gift", gift_i >= 0),
            ("sale", bool(effect_read["sales"])), ("airlift", "move" in effect_read),
            ("shot-down", effect_read["notice"] == 2),
            ("interceptions", len(effect_read["interceptions"])),
            ("final-stack-query", data["final_stack"] >= 0),
            ("scored-improvements", sum(k == "I" and s is not None for k, _, _, s in result["scores"])),
            ("scored-wonders", sum(k == "W" and s is not None for k, _, _, s in result["scores"])),
            ("scored-envoys", sum(k == "E" and s is not None for k, _, _, s in result["scores"])),
            ("scored-units", sum(k == "U" and s is not None for k, _, _, s in result["scores"])),
        ]
        line = " | ".join([label, *(" ".join(str(int(v)) for v in group) for group in groups)]).rstrip()
        return (line, stats, result["edges"]), None


    def ships(self, owner):
        """What the choice reads of the ships, after 0x5519b3 has settled the owner's; the whole run begins afresh."""
        self.helper(0x5519B3, owner, 0)
        out = [self.word(0x60764A), self.native.get(0x65B64C)]
        out += [self.helper(0x5515D0, owner, k) for k in range(6)]
        out += [self.byte(0x5F6684 + 8 * i) for i in (36, 37, 38)]
        for civ in range(8):
            at = effects.civ_address(civ)
            out += [self.byte(at + 0xAFE), self.word(at + 0xB00), *(self.word(at + 0xB06 + 2 * k) for k in range(6))]
        return out


def normalize(state, raw):
    state["world"]["wonder_city"][25] = -1
    for city in state["cities"]:
        if -38 <= city["production"] <= -36:
            city["production"] = -3
    if state["cities"][0]["production"] > -40:
        state["cities"][0]["production"] = 8
    raw.extend((0x5F6686 + 8 * i, "b", -2) for i in (36, 37, 38))
    raw += [(0x5D5664, "i", 0), (0x659248, "i", -1)]


def cases():
    for index in range(96):
        state, raw = production.fresh_state(3000 + index)
        normalize(state, raw)
        computed = index % len(state["cities"])
        yield f"fresh-{index:03}", state, raw, computed, index % 4, []
    for index in range(32):
        state, raw, surplus, settlers, worked = effects.ring_world(index)
        normalize(state, raw)
        cache = []
        if settlers == 0 and surplus == 0:
            cache = [(production.TOTALS["settlers"], "i", 0),
                     (production.TOTALS["food"], "i", state["cities"][0]["size"] * worlds.COSMIC[2])]
        if worked is not None:
            cache.append((effects.CITY + 50, "I", worked))
        yield f"ring-{index:03}", state, raw, 0, index % 4, cache
    for index in range(48):
        state, raw, _shortage, _carry = effects.post_world(index)
        normalize(state, raw)
        yield f"effects-{index:03}", state, raw, 0, index % 4, []
    for index in range(12):
        state, raw, _shortage, _carry = effects.post_world(20)
        normalize(state, raw)
        owner = state["cities"][0]["owner"]
        state["civs"][owner]["units_total"] = 512
        for item, _ in enumerate(state["improvements"]):
            state["improvements"][item]["improvement_advance"] = -2
        if index % 3 == 0:
            state["cities"][0]["production"] = -1
        if index % 3 == 1:
            state["world"]["humans"] |= 1 << owner
            state["cities"][0]["city_flags"] = 0x10 | 0x1000000
        yield f"ceiling-{index:03}", state, raw, 0, index % 4, []
    for index in range(8):
        state, raw, _shortage, _carry = effects.post_world(20)
        normalize(state, raw)
        state["cities"][0]["owner"] = 0
        state["cities"][0]["production"] = -3
        yield f"early-{index:03}", state, raw, 0, index % 4, []


def evidence(limit=None):
    probe = Probe()
    rows = ["# Whole unpatched ToT chooser, synthetic framed-state input and complete native output"]
    stats, skipped, edges = Counter(), Counter(), set()
    for number, (label, state, raw, computed, advice, cache) in enumerate(cases()):
        if limit is not None and number >= limit:
            break
        result, skip = probe.compare_row(label, state, raw, computed, advice, cache)
        if skip:
            skipped[skip] += 1
            continue
        line, counts, ways = result
        rows.append(line)
        stats.update({kind: value for kind, value in counts})
        edges.update(ways)
    vectors = ("\n".join(rows) + "\n").encode()
    report = {
        "edition": "Test of Time 1.1 (civ2.bak, unpatched)",
        "executable_sha256": IDENTITY,
        "command": "CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_composed_check.py --check docs/evidence",
        "contexts": len(rows) - 1,
        "skipped": dict(skipped),
        "outcomes": dict(sorted(stats.items())),
        "conditional_branch_ways": sum((a, b) in edges for a, ways in probe.listing.branches.items() for b in ways),
        "vectors_sha256": hashlib.sha256(vectors).hexdigest(),
    }
    return {REPORT: (json.dumps(report, indent=2) + "\n").encode(), VECTORS: vectors}


def race_cases():
    """The worlds above with the Apollo Program standing and no part of a ship to be built, since ToTEngine has none. In
    half of them the people know Space Flight, so that a computer civ may fear them."""
    for number, (label, state, raw, computed, advice, cache) in enumerate(cases()):
        world = state["world"]
        world["wonder_city"][25] = 0
        world["options"] &= ~0x80
        world["game_flags"] &= ~2
        world["difficulty"] = max(1, world["difficulty"])
        for civ in worlds.CIVS:
            byte, bit = SPACE_FLIGHT // 8, 1 << SPACE_FLIGHT % 8
            known = state["civs"][civ]["advances"]
            knows = number % 2 and world["humans"] >> civ & 1 or number % 5 == 0
            known[byte] = known.get(byte, 0) | bit if knows else known.get(byte, 0) & ~bit
        yield label, state, raw, computed, advice, cache


def race_evidence():
    probe = Probe()
    probe.racing = True
    rows, skipped, chosen = [], Counter(), Counter()
    for label, state, raw, computed, advice, cache in race_cases():
        result, skip = probe.compare_row(label, state, raw, computed, advice, cache)
        if skip:
            skipped[skip] += 1
            continue
        rows.append(result[0])
        chosen[result[0][:5]] += 1
    print(len(rows), dict(chosen), dict(skipped))
    head = "# Whole unpatched ToT chooser with a space race on (its local -0x54 is the digit in the label), no part to be built"
    return {RACE: ("\n".join([head, *rows]) + "\n").encode()}


def ship_cases():
    """The race's worlds, with ships and with cities at work on their parts."""
    import random
    import itertools
    again = itertools.chain(race_cases(), race_cases())
    for number, (label, state, raw, computed, advice, cache) in enumerate(again):
        if label.startswith(("early", "ceiling")):
            continue
        label = f"ships-{label}-{number}"
        rng = random.Random(f"ships {number}")
        some, pick = lambda p: rng.random() < p, rng.choice
        spread = (-1,) if some(0.7) else (-1, SPACE_FLIGHT, -2)
        raw += [(0x5F6686 + 8 * i, "b", pick(spread)) for i in (36, 37, 38)]
        raw += [(0x5F6684 + 8 * i, "B", pick((8, 16, 32))) for i in (36, 37, 38)]
        if some(0.1):
            state["world"]["game_flags"] |= 2
        if some(0.7):                                         # a city that lacks little: the parts have a chance
            raw += [(0x5F6686 + 8 * i, "b", -2) for i in rng.sample(range(1, 36), 28)]
            raw += [(0x5F6686 + 8 * i, "b", -2) for i in rng.sample(range(40, 68), 24)]
            raw += [(effects.TYPES + 40 * i + 14, "b", -2) for i in rng.sample(range(62), 50)]
            state["cities"][0]["city_flags"] &= ~1
        if some(0.5):
            raw.append((0x5F7370 + 3348 * state["cities"][0]["owner"], "h", pick((0, 5, 12, 40, 60, 90))))
        if some(0.08):
            state["world"]["difficulty"] = 0
        building = pick((0, 0, 0.2, 0.6))
        for city in state["cities"]:
            if some(building):
                city["production"] = -pick((36, 37, 38))
        year = pick((1900, 1990, 2020))
        raw.append((0x60764A, "h", year if some(0.95) else -5))
        frame = pick((0, 6, 14, 37))
        for civ in worlds.CIVS:
            at = effects.civ_address(civ)
            flags = pick((0, 0, 1, 1, 1, 3)) if some(0.6) else 0
            parts = [min(39, frame + rng.randrange(5)), *(rng.randrange(pick((1, 3, 9))) for _ in range(2)),
                     *(rng.randrange(pick((1, 2, 5))) for _ in range(3))] if flags or some(0.3) else [0] * 6
            raw += [(at + 0xAFE, "B", flags), (at + 0xB00, "h", year + pick((3, 9, 20, 40)) if flags & 2 else 0)]
            raw += [(at + 0xB06 + 2 * k, "h", n) for k, n in enumerate(parts)]
        yield label, state, raw, computed, advice, cache


def ship_evidence():
    probe = Probe()
    probe.racing = probe.shipping = True
    probe.parts_chosen = Counter()
    rows, skipped = [], Counter()
    for label, state, raw, computed, advice, cache in ship_cases():
        result, skip = probe.compare_row(label, state, raw, computed, advice, cache)
        if skip:
            skipped[skip] += 1
            continue
        rows.append(result[0])
    print(len(rows), dict(probe.parts_chosen), dict(skipped))
    head = ("# Whole unpatched ToT chooser with a space race and ships, whose parts may be built. The last group: year, "
            "arrival, carried x6, costs x3, ships of civs 0..7(flags arrives parts x6), whether "
            "the best score so far was forgotten for a part (0x4826ae)")
    return {SHIPS: ("\n".join([head, *rows]) + "\n").encode()}


def legacy_evidence(directory, suite, limit):
    """Keep installed-save inputs outside Git in independently bounded chunks."""
    probe = Probe()
    probe.worlds = {}
    directory.mkdir(parents=True, exist_ok=True)
    existing = sorted(directory.glob("chooser-legacy-*.txt"))
    if existing:
        raise ValueError(f"{directory} already contains legacy vectors; use a new directory")
    sources = {"saved": "saved", "authored": "track-p"}
    suites = tuple(sources) if suite == "all" else ({"saved": "saved", "track-p": "authored"}[suite],)
    report = {name: {"checked_native": 0, "eligible": 0, "skipped": Counter()} for name in sources.values()
              if name == suite or suite == "all"}
    chunks, payload = {}, bytearray()
    for job in production.jobs_of(suites):
        source = sources[job[0]]
        totals = report[source]
        for name, memory, args, oracle in production.contexts_of(probe, job):
            if limit is not None and totals["checked_native"] >= limit:
                break
            label = f"{source}-" + name.replace(" ", "-")
            totals["checked_native"] += 1
            result, skip = probe.compare_memory(label, memory, args, oracle)
            if skip:
                totals["skipped"][skip] += 1
                continue
            totals["eligible"] += 1
            row = (result[0] + "\n").encode()
            if payload and len(payload) + len(row) >= 5_000_000:
                name = f"chooser-legacy-{len(chunks):02}.txt"
                (directory / name).write_bytes(payload)
                chunks[name] = hashlib.sha256(payload).hexdigest()
                payload.clear()
            assert len(row) < 5_000_000, label
            payload.extend(row)
        if all(limit is not None and tally["checked_native"] >= limit for tally in report.values()):
            break
    if payload:
        name = f"chooser-legacy-{len(chunks):02}.txt"
        (directory / name).write_bytes(payload)
        chunks[name] = hashlib.sha256(payload).hexdigest()
    results = {"corpora": report, "chunks_sha256": chunks}
    if "saved" in report:
        results["unavailable_saved_contexts"] = sum(
            len(cases) for (label, _difficulty), cases in production.saved_jobs().items()
            if label in production.ABSENT
        )
    (directory / "report.json").write_text(json.dumps(results, indent=2) + "\n")
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--out", type=Path)
    mode.add_argument("--check", type=Path)
    mode.add_argument("--legacy-out", type=Path)
    parser.add_argument("--legacy-suite", choices=("all", "saved", "track-p"), default="all")
    parser.add_argument("--limit", type=int)
    parser.add_argument("--race", action="store_true", help="only the contexts with a space race")
    parser.add_argument("--ships", action="store_true", help="only the contexts with spaceships")
    args = parser.parse_args()
    if not os.environ.get("CIVTOT_HOME"):
        parser.error("set CIVTOT_HOME to the original Test of Time installation")
    if args.legacy_out:
        print(json.dumps(legacy_evidence(args.legacy_out, args.legacy_suite, args.limit), indent=2))
        return
    outputs = race_evidence() if args.race else ship_evidence() if args.ships else evidence(args.limit)
    if args.out:
        args.out.mkdir(parents=True, exist_ok=True)
        for name, data in outputs.items():
            (args.out / name).write_bytes(data)
    else:
        differ = [name for name, data in outputs.items() if (args.check / name).read_bytes() != data]
        if differ:
            raise SystemExit("does not match: " + ", ".join(differ))
        for name in outputs:
            print("ok", name)
    print(outputs.get(REPORT, b"").decode(), end="")


if __name__ == "__main__":
    main()
