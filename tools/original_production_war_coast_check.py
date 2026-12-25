#!/usr/bin/env python3
"""Replay the original's war/coast improvement cases at the framed chooser seam.

The original eligibility, candidate bodies, weighting and best-choice logic run.
Cached totals and earlier local values are supplied as synthetic seam inputs.
"""

import argparse
from collections import Counter
from dataclasses import dataclass, field, replace
import hashlib
import json
import os
from pathlib import Path
import random

import capstone
from capstone import x86
from unicorn import UC_HOOK_MEM_WRITE
from unicorn.x86_const import UC_X86_REG_EBP, UC_X86_REG_ESP

from edition_pair_check import Native, SCRATCH
from original_production_check import CHOOSER, FRAME, SAVED


ENTER, RAW, WEIGHTED, PREFERENCES = 0x480C63, 0x48276F, 0x48282A, 0x48286C
AFTER_PREFERENCES, RETURN = 0x482928, 0x4862F3
OWNED_CASES = (0x481780, 0x48226E)
SEA_NEIGHBOUR = 0x4358F8
ITEMS = (27, 28, 30, 31, 32, 34, 35, 39)
CIV, CITY, STRIDE = 0x5F68A0, 0x5FD150, 3348
ITEM_ADVANCE, COUNTS = 0x5F6686, 0x5F6980
MAP = SCRATCH + 0x10000
IDENTITY = "f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14"
REPORT = "original-production-war-coast.json"
VECTORS = "original-production-war-coast-vectors.txt"


@dataclass(frozen=True)
class Threat:
    aircraft: tuple = (0, 0, 0, 0)
    ships: tuple = (0, 0, 0, 0, 0)
    reputation: int = 0
    outgoing: int = 0
    incoming: int = 0


@dataclass
class Case:
    label: str
    candidates: tuple = ITEMS
    city_flags: int = 0
    buildings: int = 0
    mood: int = 0
    ocean: int = 0
    food: int = 1
    shields: int = 12
    support: int = 3
    city_size: int = 8
    inherited_city_size: int = 8
    # 0 inland, 1 or 2 for an adjacent sea of that ID, 3 for land with ID 1.
    sea: int = 1
    port_distance: int = 10
    local_ships: int = 0
    cities: int = 5
    policy: int = 2
    region_marked: bool = False
    airports: int = 0
    transporters: int = 0
    ports: int = 0
    owner: int = 2
    humans: int = 2
    leading: int = 1
    war: bool = False
    aggression: int = 0
    civilization: int = 0
    advance_zero: bool = True
    game_family: int = 1
    pending_barracks: int = 0
    shakespeare: bool = False
    civs: tuple = field(default_factory=lambda: (Threat(),) * 8)
    preferences: tuple = ()
    game_flags: int = 0
    apollo: int = -1


class Probe:
    def __init__(self, path):
        image = self.image = Native(path, "tot")
        digest = hashlib.sha256(image.data).hexdigest()
        if digest != IDENTITY:
            raise SystemExit(f"expected unpatched ToT 1.1 SHA-256 {IDENTITY}, got {digest}")
        self.branches = {}
        for ins in image.function(CHOOSER):
            if OWNED_CASES[0] <= ins.address < OWNED_CASES[1] and ins.mnemonic != "jmp" and ins.group(capstone.CS_GRP_JUMP):
                operand = ins.operands[0]
                assert operand.type == x86.X86_OP_IMM
                self.branches[ins.address] = (ins.address + ins.size, operand.imm)
        self.seen, self.writes = set(), set()
        image.uc.hook_add(UC_HOOK_MEM_WRITE, self.on_write, None, 0x5C5000, 0x7FFFFF)

    def on_write(self, _uc, _kind, address, size, _value, _data):
        self.writes.add((address, size))

    def place_state(self, case):
        image = self.image
        image.reset()
        put = image.put
        owner = CIV + STRIDE * case.owner
        for index, threat in enumerate(case.civs):
            civ = CIV + STRIDE * index
            for kind, count in zip((28, 29, 31, 44, 36, 37, 38, 39, 40), (*threat.aircraft, *threat.ships), strict=True):
                put(COUNTS + STRIDE * index + kind, count, "<B")
            put(civ + 0x26, threat.reputation, "<B")
            put(owner + 0x28 + 4 * index, threat.outgoing, "<I")
            if index != case.owner:
                put(civ + 0x28 + 4 * case.owner, threat.incoming, "<I")
        put(owner + 0x0E, 1, "<h")
        put(owner + 0x60, int(case.advance_zero), "<B")
        put(0x606F48 + 60, case.aggression, "<b")
        put(0x606F4A + 60, case.civilization, "<b")
        put(0x5F7270 + STRIDE * case.owner + 2, case.policy, "<B")
        put(0x5F7170 + STRIDE * case.owner + 2, 0x10 * case.region_marked, "<B")
        put(0x5F6E70 + STRIDE * case.owner + 2, case.cities, "<B")
        put(0x60765B, case.humans, "<B")
        put(0x607770, case.leading, "<B")
        put(0x607782, case.game_family, "<B")
        put(0x607640, case.game_flags, "<H")
        put(0x60764A, 10, "<h")
        put(0x607652, 0, "<B")
        put(0x607638, 0, "<H")
        put(0x65384C, case.shields)
        put(0x6537E8, case.support)
        image.uc.mem_write(0x607736, b"\xff" * 56)
        image.uc.mem_write(0x5F5C18, b"\xff" * 28)
        put(0x607736 + 2 * 13, 0 if case.shakespeare else -1, "<h")
        put(0x607736 + 2 * 25, case.apollo, "<h")
        for item in range(1, 68):
            put(ITEM_ADVANCE + 8 * item, -1 if item in case.candidates else -2, "<b")
        put(CITY, 10, "<h")
        put(CITY + 2, 10, "<h")
        put(CITY + 6, case.city_flags | 0x200080, "<I")
        put(CITY + 10, case.owner, "<B")
        put(CITY + 11, case.city_size, "<b")
        put(CITY + 92 + 11, case.inherited_city_size, "<b")
        image.uc.mem_write(CITY + 0x36, case.buildings.to_bytes(5, "little"))
        put(0x6705A0, 20, "<h")
        put(0x6705A2, 20, "<h")
        put(0x6705A4, 200, "<h")
        put(0x6762F8, 0)
        put(0x5DEAA8, MAP, "<I")
        image.uc.mem_write(MAP, b"\x02\x00\x00\x02\x00\x00" * 200)
        tile = MAP + 6 * (9 * 10 + 11 // 2)
        if case.sea in (1, 2):
            put(tile, 10, "<B")
            put(tile + 3, case.sea, "<B")
        elif case.sea == 3:
            put(tile + 3, 1, "<B")
        put(0x5D5664, len(case.preferences))
        for index, item in enumerate(case.preferences):
            put(0x6289E0 + 4 * index, item)

    def run(self, case, preferences=False):
        image = self.image
        self.place_state(case)
        coastal = image.run(SEA_NEIGHBOUR, (0, 1))
        assert coastal == int(case.sea == 1), (case.label, case.sea, coastal)
        raw_rows, weighted_rows, trail = [], [], []

        def frame(native, _args):
            self.ebp = native.uc.reg_read(UC_X86_REG_ESP) - 4
            native.uc.reg_write(UC_X86_REG_EBP, self.ebp)
            native.uc.reg_write(UC_X86_REG_ESP, self.ebp - FRAME - SAVED)
            for offset, value in {
                0x3FC: case.owner, 0x100: 2, 0xB0: int(case.war), 0xD8: case.mood,
                0x60: case.ocean, 0x26C: case.food, 0x270: 1, 0xAC: case.port_distance,
                0x278: case.local_ships, 0x6C: case.airports, 0x40: case.transporters,
                0xE0: case.ports, 0x2B4: case.pending_barracks,
                # The ship control hits the option refusal before asking for parts.
                0x54: 0,
            }.items():
                native.put(self.ebp - offset, value)

        def raw(_native, _args):
            raw_rows.append((self.local(0x290), self.local(0x18), self.local(0x90)))

        def weighted(_native, _args):
            weighted_rows.append((self.local(0x290), self.local(0x18)))

        stops = (AFTER_PREFERENCES, RETURN) if preferences else (PREFERENCES,)
        image.run(ENTER, (0, 0, 0), stops=stops, trail=trail,
                  watch={ENTER: frame, RAW: raw, WEIGHTED: weighted})
        assert image.stopped in stops
        self.seen.update(zip(trail, trail[1:]))
        scores = []
        for (item, points, marked), (weighted_item, score) in zip(raw_rows, weighted_rows, strict=True):
            assert item == weighted_item and marked in (0, 1)
            scores.append((item, points, marked, score))
        best = tuple(self.local(offset) for offset in (0x58, 0x2C, 0x2A0, 0x1C))
        return coastal, scores, best

    def local(self, offset):
        return self.image.get(self.ebp - offset)


def bits(*buildings):
    return sum(1 << item for item in set(buildings))


def threat_by_civ(**civs):
    return tuple(civs.get(f"c{index}", Threat()) for index in range(8))


def directed():
    yield Case("all-eligible")
    yield Case("none-eligible", candidates=())
    yield Case("tie-harbor-platform", candidates=(30, 31))
    yield Case("skip-tie-then-improve", candidates=(30, 31, 32))
    yield Case("capitalization-sentinel", candidates=(39,))
    for sea in range(4):
        yield Case(f"sea-neighbour-{sea}", candidates=(28, 34), sea=sea)
    for item in (27, 28):
        for human in (False, True):
            for war in (False, True):
                for reputation in (4, 5):
                    for outgoing, incoming in ((0, 0), (0x2000, 0), (0, 0x10), (0x10, 0x2000)):
                        civs = threat_by_civ(c1=Threat((1, 0, 0, 0), (1, 1, 1, 0, 0), reputation, outgoing, incoming))
                        name = f"threat-{item}-{int(human)}-{int(war)}-{reputation}-{outgoing}-{incoming}"
                        yield Case(name, candidates=(item,), war=war, humans=6 if human else 2, civs=civs)
    for index in range(4):
        aircraft = tuple(int(i == index) for i in range(4))
        for human in (False, True):
            yield Case(f"aircraft-slot-{index}-{int(human)}", candidates=(27,), humans=6 if human else 2,
                       civs=threat_by_civ(c1=Threat(aircraft=aircraft, outgoing=0x2000)))
    for index in range(5):
        ships = tuple(3 * int(i == index) for i in range(5))
        for human in (False, True):
            yield Case(f"ship-slot-{index}-{int(human)}", candidates=(28,), humans=6 if human else 2,
                       civs=threat_by_civ(c1=Threat(ships=ships, outgoing=0x2000)))
    for flags in (0x2_0000, 0x4_0000, 0x8_0000):
        yield Case(f"air-defense-flag-{flags}", candidates=(27,), city_flags=flags,
                   civs=threat_by_civ(c1=Threat(aircraft=(4, 0, 0, 0))))
    for owner in (0, 1, 2, 7):
        yield Case(f"human-range-{owner}", candidates=(27, 28), owner=owner, humans=1 << owner,
                   civs=threat_by_civ(c0=Threat((1, 2, 0, 0), (2, 0, 0, 0, 0)),
                                      c2=Threat((0, 1, 0, 0), (0, 0, 2, 0, 0)),
                                      c7=Threat((0, 0, 1, 0), (0, 0, 0, 2, 0))))
    for mood in (0, 1, 2):
        for ocean in (0, 1, 14, 15, 16, 20):
            for food in (-1, 0, 1):
                yield Case(f"harbor-{mood}-{ocean}-{food}", candidates=(30,), mood=mood, ocean=ocean, food=food)
    for buildings in (0, bits(15), bits(16), bits(15, 16)):
        for inherited_size in (0, 6, 8, 10, 12):
            for shields, support in ((0, 0), (3, 2), (3, 1), (5, 0), (6, 4), (6, 3)):
                yield Case(f"platform-{buildings}-{inherited_size}-{shields}-{support}", candidates=(31,),
                           city_size=19, inherited_city_size=inherited_size, ocean=20,
                           shields=shields, support=support, buildings=buildings)
    for item in (32, 35):
        for count in (0, 1, 2):
            for cities, marked in ((1, False), (2, False), (2, True)):
                for policy in (2, 4):
                    for palace, aggression in ((False, 1), (True, 1), (True, 12)):
                        label = f"infrastructure-{item}-{count}-{cities}-{int(marked)}-{policy}-{int(palace)}-{aggression}"
                        yield Case(label, candidates=(item,), airports=count, transporters=count, cities=cities,
                                   region_marked=marked, policy=policy, buildings=bits(1) if palace else 0,
                                   aggression=aggression, advance_zero=policy == 2, war=count == 1)
    yield Case("transporter-standard", candidates=(35,), game_family=0, war=True)
    for distance in (0, 3, 4, 39, 40, 41, 9999):
        for aggression, civilization in ((-1, 1), (0, 0), (1, -1)):
            for ports, ships in ((0, 0), (1, 2), (4, 0)):
                yield Case(f"port-{distance}-{aggression}-{ports}-{ships}", candidates=(34,),
                           port_distance=distance, aggression=aggression, civilization=civilization,
                           ports=ports, local_ships=ships)


def seeded_cases():
    rng = random.Random("original production war/coast slice 6")
    pick = rng.choice
    for index in range(1100):
        owner = rng.randrange(1, 8)
        civs = tuple(Threat(
            aircraft=tuple(pick((0, 0, 0, 1, 2, 15, 255)) for _ in range(4)),
            ships=tuple(pick((0, 0, 0, 1, 2, 15, 255)) for _ in range(5)),
            reputation=pick((0, 4, 5, 8)), outgoing=pick((0, 0, 0x2000, 0x10)),
            incoming=pick((0, 0, 0x10, 0x2000)),
        ) for _ in range(8))
        yield Case(f"seeded-{index}", candidates=tuple(item for item in ITEMS if rng.randrange(3)),
                   city_flags=pick((0, 0, 0x4_0000)), buildings=bits(*[b for b in (1, 2, 15, 16) if rng.randrange(2)]),
                   mood=rng.randrange(3), ocean=rng.randrange(49), food=rng.randrange(-4, 6),
                   shields=rng.randrange(0, 32), support=rng.randrange(0, 16), city_size=rng.randrange(1, 32),
                   inherited_city_size=rng.randrange(0, 32), sea=rng.randrange(4),
                   port_distance=pick((0, 3, 6, 10, 39, 40, 41, 9999)), local_ships=rng.randrange(5),
                   cities=rng.randrange(20), policy=pick((0, 2, 4, 5)), region_marked=bool(rng.randrange(2)),
                   airports=pick((0, 1, 2, 3, 32, 150)), transporters=pick((0, 1, 2, 3, 32, 150)),
                   ports=rng.randrange(8), owner=owner, humans=rng.randrange(256), leading=rng.randrange(8),
                   war=bool(rng.randrange(2)), aggression=pick((-1, 0, 1, 8)), civilization=pick((-1, 0, 1)),
                   advance_zero=bool(rng.randrange(2)), game_family=rng.randrange(3), pending_barracks=rng.randrange(10),
                   shakespeare=bool(rng.randrange(2)), civs=civs)


def encode(case, coastal, candidates, best):
    fields = [case.label, case.city_flags, case.buildings, case.mood, case.ocean, case.food, case.shields,
              case.support, case.city_size, case.inherited_city_size, coastal, case.port_distance, case.local_ships,
              case.cities, case.policy, case.region_marked, case.airports, case.transporters, case.ports,
              case.owner, case.humans, case.leading, case.war, case.aggression, case.civilization,
              case.advance_zero, case.game_family, case.pending_barracks, case.shakespeare]
    for c in case.civs:
        fields.extend((*c.aircraft, *c.ships, c.reputation, c.outgoing, c.incoming))
    fields.extend(("|", len(candidates)))
    for candidate in candidates:
        fields.extend(candidate)
    fields.extend(("|", *best))
    return " ".join(str(int(value) if isinstance(value, bool) else value) for value in fields)


def evidence(path):
    probe = Probe(path)
    rows = ["# label city(flags buildings mood ocean food shields support size inherited_size sea_1 port_distance "
            "local_ships) region(cities policy marked airports transporters ports) "
            "owner humans leading war aggression civilization advance_0 game_family barracks shakespeare "
            "8*civ(air28 air29 air31 air44 ship36 ship37 ship38 ship39 ship40 reputation outgoing incoming) "
            "| n*(item raw marked weighted) | choice best_score improvement improvement_score"]
    counts, ties = Counter(), 0
    for cases in (directed(), seeded_cases()):
        for case in cases:
            coastal, candidates, best = probe.run(case)
            assert {item for item, *_ in candidates} == set(case.candidates), case.label
            rows.append(encode(case, coastal, candidates, best))
            counts.update(str(item) for item, *_ in candidates)
            running = 999
            for *_, weighted in candidates:
                ties += running == weighted
                running = min(running, weighted)
    all_ways = {(address, target) for address, ways in probe.branches.items() for target in ways}
    covered = probe.seen & all_ways
    exclusions = {}
    for item in (36, 37, 38):
        case = Case(f"native-only-ship-{item}", candidates=(item,), game_flags=2, apollo=0)
        _coastal, candidates, best = probe.run(case)
        exclusions[case.label] = {"candidates": candidates, "best": best}
    case = Case("native-only-preferences", candidates=(27, 30, 31), preferences=(2, 31, 30),
                buildings=bits(2), owner=1)
    _coastal, candidates, best = probe.run(case, preferences=True)
    exclusions[case.label] = {"candidates": candidates, "best": best}
    assert not probe.writes, sorted(probe.writes)
    vectors = ("\n".join(rows) + "\n").encode()
    report = {
        "edition": "Test of Time 1.1 (civ2.bak, unpatched)",
        "executable_sha256": IDENTITY,
        "command": "CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_war_coast_check.py --check docs/evidence",
        "boundary": "Synthetic earlier-frame locals and cached shield totals at 0x480c63. All callees execute; "
                    "the Rust input uses the answer of the native sea-1 query.",
        "contexts": len(rows) - 1,
        "candidates": dict(sorted(counts.items())),
        "ties_with_running_score": ties,
        "owned_conditional_branch_ways": [len(covered), len(all_ways)],
        "uncovered_ways": [f"{a:x}->{b:x}" for a, b in sorted(all_ways - covered)],
        "outside_replay": exclusions,
        "writes_to_image_data": [],
        "vectors_sha256": hashlib.sha256(vectors).hexdigest(),
    }
    return {REPORT: (json.dumps(report, indent=2) + "\n").encode(), VECTORS: vectors}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--out", type=Path)
    mode.add_argument("--check", type=Path)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        parser.error("set CIVTOT_HOME to the original Test of Time installation")
    outputs = evidence(Path(home) / "civ2.bak")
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
