#!/usr/bin/env python3
"""Whole ToT chooser evidence for the independent Rust composition (#119)."""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path

from unicorn import UC_HOOK_CODE
from unicorn.x86_const import UC_X86_REG_EAX

import edition_world_check as worlds
import original_production_check as production
import original_production_effects_check as effects

REPORT = "original-production-composed.json"
VECTORS = "original-production-composed-vectors.txt"
IDENTITY = "f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14"
NONE = -2147483648


class Probe(effects.Probe):
    def __init__(self):
        super().__init__()
        self.whole_capture = None
        assert hashlib.sha256(self.native.data).hexdigest() == IDENTITY
        for address in (0x4862EE, 0x4862E9, 0x4862BB):
            self.uc.hook_add(UC_HOOK_CODE, self._code, None, address, address)
        self.uc.ctl_flush_tb()

    def _at(self, uc, address):
        super()._at(uc, address)
        capture = self.whole_capture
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
        elif address in (0x4862EE, 0x4862E9):
            capture["ceiling"] = True
        elif address == 0x4862BB:
            capture["final_stack"] = production.s32(uc.reg_read(UC_X86_REG_EAX))
        elif address == production.STRAY and capture["production"] == 4:
            capture["stray"][self.local(0x74)] = self.byte(self.ebp - 0xF8)

    def before(self, args):
        self.args = args
        owner = self.byte(effects.CITY + 10)
        c_base = effects.civ_address(owner)
        x, y = self.coord(effects.CITY)
        landmass = self.byte(self.tile(x, y) + 3)
        trait = 60 * self.word(c_base + 14)
        ci = self.word(0x607668)
        nu = self.word(0x607666)
        get = self.native.get
        initial = {
            "wonder_places": [self.helper(0x444A28, i) for i in range(28)],
            "wonder_owners": [self.helper(0x444A61, owner, i) for i in range(28)],
        }
        self.capture = initial
        try:
            base = production.SituationProbe.read_situation_inputs(self)
        finally:
            self.capture = None
        self.helper(0x42FFCC, x, y, 0, owner, -2, -1)
        distance = get(0x5E6F70)
        tiles, places = self.ring_inputs(x, y, owner)
        head = self.helper(0x5691ED, x, y, 0)
        defence = [self.helper(0x56B92F, head, role) for role in (1, 2, 4)]
        defence.append(int(bool(defence[0] and self.helper(0x56B1D3, x, y, owner, 0))))
        sea_id = self.helper(0x4359F9, 0, 0, 0)
        sea = [int(bool(self.helper(0x4358F8, 0, 1))), sea_id,
               self.helper(0x570EBC, sea_id) if 0 < (sea_id & 63) < 63 else 0,
               self.word(0x61BCAC + 40 * sea_id) if 0 <= sea_id < 255 else 0]
        # Stack and movement inputs are facts for the airlift helper,
        # captured before the chooser can perform an effect.
        cities, positions = self.airlift_cities(ci, owner)
        units, units_kinds = self.airlift_units(nu, positions)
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
            self.signed(effects.CITY + 60), self.word(0x5F7370 + 3348 * owner),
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

    def ring_inputs(self, x, y, owner):
        tiles, places = [], []
        worked = self.dword(effects.CITY + 50)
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

    def airlift_units(self, n, positions):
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
            units.append([self.byte(u + 9), self.signed(effects.TYPES + 40 * kind + 18),
                          self.word(u + 6) & 0xFFFF, self.helper(0x568DA2, i),
                          *(self.helper(0x566C40, cx, cy, x, y) for cx, cy in positions)])
        return units, unit_types

    def compare_row(self, label, state, raw, computed, advice, cache):
        self.build(state, raw)
        self.helper(production.RECALCULATE, computed, 1)
        for address, fmt, value in cache:
            self.native.put(address, value, "<" + fmt)
        if self.helper(0x55376F) or self.helper(0x5537C9, self.byte(effects.CITY + 10)):
            return None, "space race"
        memory = self.memory()
        args = (0, production.OUT_UNIT if advice & 1 else 0, production.OUT_BUILDING if advice & 2 else 0)
        groups, positions, types = self.before(args)
        data = {"stray": [-1] * 28, "production": self.signed(effects.CITY + 59),
                "comparison": -1, "ceiling": False, "final_stack": -1}
        self.whole_capture = data
        self.capture = effect_read = {
            "stop": -1, "sales": [], "interceptions": [], "notice": 0, "transport_scanned": 0,
        }
        try:
            result = self.whole(memory, args)
        finally:
            self.capture, self.whole_capture = None, None
        assert data["space"] == 0
        assert not any(draw[1] == "rand" for draw in result["draws"])
        owner = self.byte(effects.CITY + 10)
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
                [final_gold, self.buildings(0), data["comparison"], effect_read["transport_scanned"],
                 source, unit, effect_read["notice"], data["final_stack"],
                 self.word(cbase + 0x6E), *self.uc.mem_read(0x5F6980 + owner * 3348, 80)],
                effects.flatten(sales), effects.flatten(effect_read["interceptions"]),
            ]
        for kind in ("I", "W", "E", "U"):
            groups.append(effects.flatten([
                [ident, NONE if points is None else points, NONE if score is None else score]
                for k, ident, points, score in result["scores"] if k == kind
            ]))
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--out", type=Path)
    mode.add_argument("--check", type=Path)
    parser.add_argument("--limit", type=int)
    args = parser.parse_args()
    if not os.environ.get("CIVTOT_HOME"):
        parser.error("set CIVTOT_HOME to the original Test of Time installation")
    outputs = evidence(args.limit)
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
    print(outputs[REPORT].decode(), end="")


if __name__ == "__main__":
    main()
