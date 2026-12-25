#!/usr/bin/env python3
"""Replay ToT's production eligibility routines in synthetic single-map states.

The vectors contain rule inputs and native answers only. The game executable is
private, and its original instructions and callees execute without substitutions.
"""

import argparse
from collections import Counter
from dataclasses import astuple, dataclass, field, replace
import hashlib
import json
import os
from pathlib import Path
import random

import capstone
from capstone import x86
from unicorn import UC_HOOK_MEM_WRITE

from edition_pair_check import Native


ENTRIES = {"U": 0x49ED55, "I": 0x49F381, "W": 0x49F2AB}
ACTIVE_WONDER = 0x444A61
UNIT_RULES, ITEM_RULES = 0x5F4700, 0x5F6686
CIVS, CITIES = 0x5F68A0, 0x5FD150
WONDER_PLACES, WONDER_EXPIRY = 0x607736, 0x5F5C18
IDENTITY = "f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14"
REPORT = "original-production-eligibility.json"
VECTORS = "original-production-eligibility-vectors.txt"


@dataclass(frozen=True)
class UnitRule:
    role: int = 5
    domain: int = 0
    moves: int = 3
    attack: int = 1
    defence: int = 1
    prerequisite: int = -1
    obsolete: int = -1
    civ_mask: int = 0xFF
    forbidden_maps: int = 0


@dataclass
class Case:
    label: str
    entry: str
    item: int
    civ: int = 2
    human: bool = True
    government: int = 4
    road: int = 3
    scenario: bool = False
    scenario_flags: int = 0
    player: int = 1
    city: bool = True
    city_flags: int = 0x200880
    buildings: int = 0
    known: tuple = ()
    units: dict = field(default_factory=dict)
    item_advances: dict = field(default_factory=dict)
    # Wonder slot -> (city index, obsolete advance). City 0 belongs to the
    # queried civ and city 1 belongs to another civ.
    wonders: dict = field(default_factory=dict)
    turn: int = 1
    options: int = 0
    launched: bool = False


class Probe:
    def __init__(self, path):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        if digest != IDENTITY:
            raise SystemExit(f"expected unpatched ToT 1.1 SHA-256 {IDENTITY}, got {digest}")
        self.native = Native(path, "tot")
        self.seen = set()
        self.writes = set()
        self.native.uc.hook_add(UC_HOOK_MEM_WRITE, self.on_write, None, 0x5C5000, 0x7FFFFF)
        self.branches = {}
        for key, entry in ENTRIES.items():
            ways = set()
            for ins in self.native.function(entry):
                if ins.group(capstone.CS_GRP_JUMP) and ins.mnemonic != "jmp":
                    operand = ins.operands[0]
                    assert operand.type == x86.X86_OP_IMM
                    ways.add((ins.address, ins.address + ins.size))
                    ways.add((ins.address, operand.imm))
            self.branches[key] = ways

    def on_write(self, _uc, _kind, address, size, _value, _data):
        self.writes.add((address, size))

    def run(self, case):
        native = self.native
        native.reset()
        put = native.put
        known = sum(1 << advance for advance in set(case.known))
        civ = CIVS + 3348 * case.civ
        for owner in range(8):
            native.uc.mem_write(CIVS + 3348 * owner + 0x60, bytes(13))
        native.uc.mem_write(civ + 0x60, known.to_bytes(13, "little"))
        put(civ + 0x1D, case.government, "<B")
        put(civ + 0xAFE, 2 * case.launched, "<B")
        put(0x60765B, int(case.human) << case.civ, "<B")
        put(0x607657, case.player, "<B")
        put(0x607640, 0x80 * case.scenario, "<H")
        put(0x5F5E50, case.scenario_flags, "<H")
        put(0x5F5EB8, case.road, "<B")
        put(0x6762F8, 0, "<B")
        put(0x607652, 0, "<B")
        put(0x607638, case.options, "<H")
        put(0x60764A, case.turn, "<h")
        put(CITIES + 4, 0, "<B")
        put(CITIES + 6, case.city_flags, "<I")
        native.uc.mem_write(CITIES + 0x36, case.buildings.to_bytes(5, "little"))
        put(CITIES + 0xA, case.civ, "<B")
        put(CITIES + 92 + 0xA, (case.civ + 1) % 8, "<B")
        native.uc.mem_write(WONDER_PLACES, b"\xff" * 56)
        native.uc.mem_write(WONDER_EXPIRY, b"\xff" * 28)
        for wonder, (city, expiry) in case.wonders.items():
            put(WONDER_PLACES + 2 * wonder, city, "<h")
            put(WONDER_EXPIRY + wonder, expiry, "<b")
        for item, advance in case.item_advances.items():
            put(ITEM_RULES + 8 * item, advance, "<b")
        for index, rule in case.units.items():
            address = UNIT_RULES + 40 * index
            for offset, value, fmt in ((8, rule.obsolete, "<b"), (9, rule.domain, "<b"),
                                       (10, rule.moves, "<b"), (12, rule.attack, "<b"),
                                       (13, rule.defence, "<b"), (18, rule.role, "<b"),
                                       (19, rule.prerequisite, "<b"), (20, rule.civ_mask, "<B"),
                                       (21, rule.forbidden_maps, "<B")):
                put(address + offset, value, fmt)
        # Only the authored records are candidates, even if the image's static data changes.
        for index in set(range(80)) - case.units.keys():
            put(UNIT_RULES + 40 * index + 20, 0, "<B")
        active = sum((1 << wonder) for wonder in case.wonders
                     if native.run(ACTIVE_WONDER, (case.civ, wonder)))
        args = (case.civ, case.item) if case.entry == "W" else (case.civ, 0 if case.city else -1, case.item)
        trail = []
        result = native.run(ENTRIES[case.entry], args, trail=trail)
        assert result in (0, 1)
        self.seen.update(zip(trail, trail[1:]))
        return result, known, active


def unit_case(label, unit=UnitRule(), item=0, peer=None, **context):
    units = {7: UnitRule(defence=3, civ_mask=0), 19: UnitRule(attack=4, defence=2, prerequisite=50, civ_mask=0)}
    units[item] = unit
    if peer is not None:
        units[79] = peer
    return Case(label, "U", item, units=units, **context)


def unit_controls():
    def rule(**changes):
        return replace(UnitRule(), **changes)

    def ask(label, unit=UnitRule(), **context):
        return unit_case("unit-" + label, unit, **context)

    yield ask("base")
    yield ask("civ-mask", rule(civ_mask=2))
    yield ask("civ-seven", rule(civ_mask=0x80), civ=7)
    for city in (False, True):
        for mask in (0, 1, 2):
            yield ask(f"map-mask-{int(city)}-{mask}", rule(forbidden_maps=mask), city=city)
    for advance in (-3, -2, -1, 0, 89, 99, 100):
        for civ in (0, 2):
            for is_known in (False, True) if advance >= 0 else (False,):
                yield ask(f"prerequisite-{advance}-{civ}-{int(is_known)}", rule(prerequisite=advance),
                          civ=civ, known=(advance,) if is_known else ())
    for advance in (-2, -1, 0, 89, 99, 100):
        yield ask(f"obsolete-{advance}", rule(obsolete=advance), known=(advance,) if advance >= 0 else ())
    yield ask("obsolete-not-known", rule(obsolete=11))
    for role, defence in ((1, 2), (1, 3), (0, 2)):
        for tech in ((), (35,)):
            yield ask(f"musketeer-{role}-{defence}-{len(tech)}", rule(role=role, defence=defence), known=tech)
    for number, (role, moves, attack, defence, tech) in enumerate((
        (0, 6, 4, 1, (50,)), (0, 6, 4, 1, ()), (0, 5, 4, 1, (50,)),
        (0, 7, 4, 1, (50,)), (0, 6, 5, 1, (50,)), (0, 6, 4, 2, (50,)),
        (0, 6, 3, 1, (50,)), (1, 6, 4, 1, (50,)),
    )):
        yield ask(f"knight-{number}", rule(role=role, moves=moves, attack=attack, defence=defence), known=tech)
    for attack in (98, 99, 100):
        for place in (-2, -1, 0):
            for tech in ((), (58,)):
                yield ask(f"nuclear-{attack}-{place}-{len(tech)}", rule(attack=attack),
                          wonders={23: (place, -1)}, known=tech)
    for domain in (0, 1, 2):
        for flags in (0, 0x80, 0x200000, 0x200080):
            yield ask(f"coast-{domain}-{flags}", rule(domain=domain), city_flags=flags)
    yield ask("no-city-ship", rule(domain=2), city=False, city_flags=0)
    for government in (3, 4, 5):
        yield ask(f"fanatic-{government}", item=8, government=government)
    candidate = rule(moves=7, attack=4, defence=4)
    peer = rule(moves=4, attack=5, defence=4)
    alternatives = (
        ("attack", peer), ("defence", replace(peer, attack=4, defence=5)),
        ("equal", replace(peer, attack=4)), ("poor-attack", replace(peer, attack=3, defence=6)),
        ("poor-defence", replace(peer, attack=6, defence=3)), ("road-speed", replace(peer, moves=3)),
        ("role", replace(peer, role=6)), ("domain", replace(peer, domain=1)),
        ("mask", replace(peer, civ_mask=2)), ("advance", replace(peer, prerequisite=12)),
        ("obsolete-map", replace(peer, obsolete=2, forbidden_maps=1)),
    )
    for label, other in alternatives:
        yield ask(f"peer-{label}", candidate, peer=other, human=False, known=(2,))
    yield ask("peer-human", candidate, peer=peer)
    yield ask("peer-slow-candidate", replace(candidate, moves=3), peer=peer, human=False)
    yield ask("peer-both-at-speed", replace(candidate, moves=4), peer=peer, human=False)
    yield ask("peer-not-land", replace(candidate, domain=1), peer=replace(peer, domain=1), human=False)


def improvement(label, item, **kwargs):
    return Case("improvement-" + label, "I", item, item_advances={item: -1}, **kwargs)


def buildings(*items):
    return sum(1 << item for item in set(items))


def improvement_controls():
    for item in (*range(1, 36), 39):
        yield improvement(f"empty-{item}", item)
        yield improvement(f"built-{item}", item, buildings=buildings(item))
        yield improvement(f"no-city-{item}", item, city=False, city_flags=0)
    for first, item in ((5, 10), (6, 12), (15, 16), (10, 22), (12, 26)):
        for known in ((), (9,)):
            base = improvement(f"predecessor-{item}-{len(known)}", item,
                               buildings=buildings(first), known=known)
            base.item_advances[first] = 9
            yield base
    for item, wonder in ((3, 0), (11, 10), (19, 22), (20, 22), (21, 22), (26, 26), (33, 21)):
        for city, expiry, known in ((0, -1, ()), (1, -1, ()), (0, 10, (10,)), (0, 10, ())):
            base = improvement(f"wonder-{item}-{city}-{expiry}-{len(known)}", item,
                               buildings=buildings(12, 15), known=known, wonders={wonder: (city, expiry)})
            base.item_advances.update({12: -1, 15: -1})
            yield base
    for item in (19, 20, 21, 29):
        for factory in (15, 16):
            for other in (0, 19, 20, 21, 29):
                for flags in (0, 0x800):
                    yield improvement(f"power-{item}-{factory}-{other}-{flags}", item,
                                      buildings=buildings(factory, *([other] if other else [])), city_flags=flags)
    for item in (28, 30, 31, 34):
        for flags in (0, 0x80, 0x200000, 0x200080):
            yield improvement(f"site-{item}-{flags}", item, city_flags=flags)
    for item, first in ((7, 1), (23, 9)):
        yield improvement(f"building-{item}-{first}", item, buildings=buildings(first))
    for advance in (-3, -2, -1, 0, 89, 99, 100):
        for tech in ((), (advance,)) if advance >= 0 else ((),):
            base = improvement(f"technology-{advance}-{len(tech)}", 2, known=tech)
            base.item_advances[2] = advance
            yield base


def wonder_controls():
    for wonder in range(28):
        for city in (-2, -1, 0):
            yield Case(f"wonder-place-{wonder}-{city}", "W", wonder, wonders={wonder: (city, -1)},
                       item_advances={40 + wonder: -1})
    for wonder in (22, 23, 24):
        for scenario in (False, True):
            for flags in (0, 4, 0x8000, 0x8004):
                for player in (0, 2):
                    # The target is intentionally a different civ from the local player.
                    yield Case(f"wonder-scenario-{wonder}-{int(scenario)}-{flags}-{player}", "W", wonder,
                               civ=1, scenario=scenario, scenario_flags=flags, player=player,
                               item_advances={40 + wonder: -1})
    for entry in ("W", "I"):
        for advance in (-3, -2, -1, 0, 89, 99, 100):
            for tech in ((), (advance,)) if advance >= 0 else ((),):
                yield Case(f"wonder-technology-{entry}-{advance}-{len(tech)}", entry,
                           4 if entry == "W" else 44, city=False, known=tech, item_advances={44: advance})


def seeded_cases():
    rng = random.Random("ToT production eligibility 3")
    for i in range(1000):
        civ = rng.randrange(8)
        road = rng.choice((2, 3, 4))
        known = tuple(rng.sample((0, 2, 8, 9, 12, 20, 33, 35, 50, 58, 89, 99), rng.randrange(13)))
        context = dict(civ=civ, human=rng.choice((False, True)), government=rng.randrange(7), road=road,
                       scenario=rng.choice((False, True)), scenario_flags=rng.choice((0, 4, 0x8000, 0x8004)),
                       player=rng.randrange(3), city=rng.choice((False, True, True)), city_flags=rng.getrandbits(24),
                       buildings=rng.getrandbits(36), known=known)
        if i % 2:
            unit = UnitRule(role=rng.randrange(8), domain=rng.randrange(3), moves=rng.randrange(1, 10),
                            attack=rng.choice((0, 1, 3, 4, 6, 99)), defence=rng.randrange(6),
                            prerequisite=rng.choice((-3, -2, -1, -1, 2, 20, 99)),
                            obsolete=rng.choice((-1, -1, 8, 50)), civ_mask=rng.choice((255, 255, 1 << civ)),
                            forbidden_maps=rng.choice((0, 0, 0, 1, 2)))
            yield unit_case(f"seeded-unit-{i}", unit, item=rng.randrange(79),
                            peer=replace(unit, prerequisite=-1, attack=unit.attack + 1), **context)
        elif i % 4:
            item = rng.choice((*range(1, 36), 39))
            advances = {item: rng.choice((-2, -1, -1, 2, 8, 89))}
            advances.update({first: rng.choice((-2, -1, 2, 8)) for first in (5, 6, 10, 12, 15) if first != item})
            yield Case(f"seeded-improvement-{i}", "I", item, item_advances=advances,
                       wonders={w: (rng.choice((-1, 0, 1)), rng.choice((-1, 9, 12))) for w in (0, 10, 21, 22, 26)},
                       **context)
        else:
            wonder = rng.randrange(28)
            yield Case(f"seeded-wonder-{i}", "W", wonder,
                       item_advances={40 + wonder: rng.choice((-2, -1, -1, 2, 8, 89))},
                       wonders={wonder: (rng.choice((-2, -1, -1, 0, 1)), -1)}, **context)


def spaceship_controls():
    for item in (36, 37, 38):
        for scenario, apollo, launch, turn, options in (
            (False, 0, False, 1, 0), (False, 0, False, 1, 128),
            (False, -1, False, 1, 0), (False, 0, False, 0, 0),
            (True, 0, False, 0, 0), (False, 0, True, 1, 0),
        ):
            yield improvement(f"space-{item}-{int(scenario)}-{apollo}-{int(launch)}-{turn}-{options}", item,
                              scenario=scenario, wonders={25: (apollo, -1)}, launched=launch, turn=turn, options=options)


def row(case, answer, known, active):
    values = [case.label, case.entry, case.item, answer, case.civ, int(case.human),
              case.government, case.road, int(case.scenario), case.scenario_flags,
              case.player, int(case.city), case.city_flags, case.buildings, format(known, "x"), active]
    for entries in (case.units.items(), case.item_advances.items(),
                    ((i, pair[0]) for i, pair in case.wonders.items())):
        entries = sorted(entries)
        values.append(len(entries))
        for slot, data in entries:
            values.append(slot)
            values.extend(astuple(data) if isinstance(data, UnitRule) else [data])
    return " ".join(map(str, values))


def evidence(path):
    probe = Probe(path)
    rows = ["# label query item answer civ human government road scenario scenario_flags player "
            "has_city city_flags buildings advances_hex active_wonders units item_advances wonder_places"]
    counts = Counter()
    for cases in (unit_controls(), improvement_controls(), wonder_controls(), seeded_cases()):
        for case in cases:
            # Fill the unused first-tier records consistently with the Rust
            # replay, rather than inheriting their prerequisites from the image.
            if case.entry == "I":
                for first in (5, 6, 10, 12, 15):
                    case.item_advances.setdefault(first, -2)
            answer, known, active = probe.run(case)
            rows.append(row(case, answer, known, active))
            counts[case.entry, str(answer)] += 1
    covered = set(probe.seen)
    outside = {case.label: probe.run(case)[0] for case in spaceship_controls()}
    assert not probe.writes, sorted(probe.writes)
    vectors = ("\n".join(rows) + "\n").encode()
    report = {
        "edition": "Test of Time 1.1 (civ2.bak, unpatched)",
        "executable_sha256": IDENTITY,
        "command": "CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_eligibility_check.py "
                   "--check docs/evidence",
        "boundary": "Synthetic single-map city or civ-wide query. Original routines and all callees run. "
                    "The replay supplies active-wonder answers from 0x444a61.",
        "contexts": len(rows) - 1,
        "answers": {key: {answer: counts[key, answer] for answer in ("0", "1")} for key in ENTRIES},
        "routines": {key: hex(entry) for key, entry in ENTRIES.items()},
        "branch_ways": {key: [len(covered & ways), len(ways)] for key, ways in probe.branches.items()},
        "uncovered_branch_ways": {key: [f"{a:x}->{b:x}" for a, b in sorted(ways - covered)]
                                  for key, ways in probe.branches.items()},
        "spaceship_controls_outside_replay": outside,
        "additional_branch_ways_in_spaceship_controls": {
            key: len((probe.seen - covered) & ways) for key, ways in probe.branches.items()},
        "writes_outside_stack": [],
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
