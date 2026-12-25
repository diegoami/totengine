#!/usr/bin/env python3
"""Replay ToT's framed production wonder loop with synthetic seam inputs."""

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
from unicorn.x86_const import UC_X86_REG_EBP, UC_X86_REG_ESP

from edition_pair_check import Native
from original_production_check import CHOOSER, FRAME, SAVED, STRAY


ENTER, ELIGIBLE, RAW, WEIGHTED, STOP = 0x482928, 0x482ABE, 0x483AF4, 0x483E4A, 0x483EF0
CIVS, CITIES, STRIDE = 0x5F68A0, 0x5FD150, 3348
LOCATIONS, EXPIRY = 0x607736, 0x5F5C18
IDENTITY = "f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14"
REPORT = "original-production-wonders.json"
VECTORS = "original-production-wonders-vectors.txt"


@dataclass(frozen=True)
class Civ:
    cities: int = 5
    known: int = 12
    government: int = 3
    gold: int = 0
    groups: tuple = (0, 0, 0, 0)
    government_score: int = 0
    reputation: int = 0
    military: int = 20
    knows_73: bool = False
    rank: int = 3
    treaty: int = 0


@dataclass(frozen=True)
class Rule:
    advance: int = -2
    place: int = -1
    obsolete: bool = False
    cost: int = 60
    rivalry: int = 0


@dataclass
class Case:
    label: str
    rules: tuple = (Rule(-1),) * 28
    civs: tuple = (Civ(),) * 8
    owner: int = 2
    humans: int = 2
    first_human: int = 1
    strongest: int = 1
    difficulty: int = 3
    turn: int = 50
    aggression: int = 0
    expansion: int = 0
    civilization: int = 0
    knows_15: bool = False
    advance_12_knowers: int = 0x06
    minimum: tuple = (0, 0, 0, 0)
    production: int = 8
    city_size: int = 8
    city_flags: int = 0
    buildings: int = 0
    shield_box: int = 0
    shield_row: int = 10
    productive: int = 10
    net_trade: int = 6
    cached_shields: int = 6
    city_wonders: int = 0
    underway: bool = False
    region_flags: int = 0
    region_cities: int = 5
    region_size: int = 40
    policy: int = 2
    war: bool = False
    other_wonders: int = 0
    foreign_units: int = 0
    foreign_same: int = 0
    own_more: int = 0
    defence_short: int = 0
    best_productive: int = 10
    civ_wonders: int = 0
    barracks: int = 0
    galley_types: tuple = (2, 4)
    navy_other: int = 3
    navy_last: int = 4
    previous_choice: int = 999
    previous_score: int = 999
    previous_improvement: int = 999
    previous_improvement_score: int = 999
    previous_raw: int | None = None
    overlap_counter: int = 0
    poison: int = 0
    human_projects: tuple = field(default_factory=tuple)

    def production_rows(self):
        rows = [(self.owner, self.production, True), (self.owner, 0, False)]
        people = [i for i in range(1, 8) if self.humans & (1 << i)]
        computer = next((i for i in range(1, 8) if i not in people), None)
        if computer is not None:
            rows.append((computer, -40, True))
        if people:
            rows.extend((people[0], -40 - project, True) for project in self.human_projects)
        return rows

    def eligibility(self, index):
        rule = self.rules[index]
        assert rule.advance in (-2, -1, 12)
        return rule.place == -1 and (rule.advance == -1 or (
            rule.advance == 12 and self.owner != 0 and self.advance_12_knowers >> self.owner & 1))

    def human_building(self, index):
        return any(live and self.humans >> civ & 1 and production == -40 - index
                   for civ, production, live in self.production_rows())

    def advance_73_knowers(self):
        return sum(int(civ.knows_73) << i for i, civ in enumerate(self.civs))


class Probe:
    def __init__(self, path):
        image = self.image = Native(path, "tot")
        digest = hashlib.sha256(image.data).hexdigest()
        if digest != IDENTITY:
            raise SystemExit(f"expected unpatched ToT 1.1 SHA-256 {IDENTITY}, got {digest}")
        self.branches = {}
        for ins in image.function(CHOOSER):
            if ENTER <= ins.address < STOP and ins.mnemonic != "jmp" and ins.group(capstone.CS_GRP_JUMP):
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
        for i, civ in enumerate(case.civs):
            base = CIVS + STRIDE * i
            put(base + 0xA, civ.gold)
            put(base + 0xE, int(i == case.owner), "<h")
            put(base + 0x18, civ.known, "<B")
            put(base + 0x1D, civ.government, "<B")
            image.uc.mem_write(base + 0x1F, bytes(civ.groups))
            put(base + 0x26, civ.reputation, "<B")
            put(base + 0x70, civ.cities, "<h")
            put(base + 0x76, civ.military, "<H")
            put(0x5F737C + STRIDE * i, civ.government_score, "<h")
            put(0x607772 + i, civ.rank, "<B")
            advances = (int(bool(case.advance_12_knowers & (1 << i))) << 12
                        | int(i == case.owner and case.knows_15) << 15
                        | int(i == 1) << 18
                        | int(civ.knows_73) << 73)
            image.uc.mem_write(base + 0x60, advances.to_bytes(13, "little"))
            put(CIVS + STRIDE * case.owner + 0x28 + 4 * i, civ.treaty, "<I")
        put(0x606F48 + 60, case.aggression, "<b")
        put(0x606F49 + 60, case.expansion, "<b")
        put(0x606F4A + 60, case.civilization, "<b")
        put(0x607648, case.turn, "<h")
        put(0x607658, case.difficulty, "<B")
        put(0x60765B, case.humans, "<B")
        put(0x607640, 0, "<H")
        put(0x607652, 0, "<B")
        put(0x607770, case.first_human, "<B")
        put(0x607771, case.first_human, "<B")
        put(0x607781, case.strongest, "<B")
        put(0x6076D2 + 12, case.advance_12_knowers, "<B")
        put(0x6076D2 + 73, case.advance_73_knowers(), "<B")
        image.uc.mem_write(0x6287E8, bytes(case.minimum))
        put(0x5F7170 + STRIDE * case.owner + 2, case.region_flags, "<B")
        put(0x5F6E70 + STRIDE * case.owner + 2, case.region_cities, "<B")
        put(0x5F6F70 + STRIDE * case.owner + 2, case.region_size, "<B")
        put(0x5F7370 + STRIDE * case.owner, case.best_productive, "<h")
        image.uc.mem_write(0x5F6980 + STRIDE * case.owner, bytes(80))
        for kind, count, domain in ((32, case.galley_types[0], 2), (33, case.galley_types[1], 2),
                                    (6, case.navy_other, 2), (79, case.navy_last, 2), (62, 33, 1)):
            put(0x5F6980 + STRIDE * case.owner + kind, count, "<B")
            put(0x5F4709 + 40 * kind, domain, "<b")
        put(0x65384C, case.cached_shields)
        put(0x6537FC, case.shield_row)
        for index, rule in enumerate(case.rules):
            put(LOCATIONS + 2 * index, rule.place, "<h")
            put(EXPIRY + index, 18 if rule.obsolete else -1, "<b")
            put(0x5F6684 + 8 * (40 + index), rule.cost, "<B")
            put(0x5F6686 + 8 * (40 + index), rule.advance, "<b")
        rows = case.production_rows()
        put(0x607668, len(rows), "<h")
        for index, (owner, production, live) in enumerate(rows):
            base = CITIES + 92 * index
            put(base + 0xA, owner, "<B")
            put(base + 0x3B, production, "<b")
            put(base + 0x56, index + 1 if live else 0)
        put(CITIES + 6, case.city_flags, "<I")
        put(CITIES + 0xB, case.city_size, "<b")
        put(CITIES + 0x1E, case.shield_box, "<h")
        image.uc.mem_write(CITIES + 0x36, case.buildings.to_bytes(5, "little"))

    def run(self, case):
        self.place_state(case)
        image = self.image
        trail, traces, raw_rows, weighted_rows = [], [], {}, {}
        stray_bytes = [-1] * 28
        eligible = set()

        def frame(native, _args):
            self.ebp = native.uc.reg_read(UC_X86_REG_ESP) - 4
            native.uc.reg_write(UC_X86_REG_EBP, self.ebp)
            native.uc.reg_write(UC_X86_REG_ESP, self.ebp - FRAME - SAVED)
            for offset, value in {
                0x3FC: case.owner, 0x100: 2, 0xFC: case.policy, 0xB0: int(case.war),
                0x78: int(case.underway), 0x8C: case.city_wonders, 0x14: case.civ_wonders,
                0x284: case.other_wonders, 0xD4: case.foreign_units,
                0xA4: case.foreign_same, 0x2AC: case.own_more, 0x2B0: case.defence_short,
                0x48: case.productive, 0x98: case.net_trade, 0x2B4: case.barracks,
                0x58: case.previous_choice, 0x2C: case.previous_score,
                0x2A0: case.previous_improvement, 0x1C: case.previous_improvement_score,
                4: case.previous_raw or 0, 0xF8: case.overlap_counter,
            }.items():
                native.put(self.ebp - offset, value)
            native.uc.mem_write(self.ebp - 0xCC, bytes(rule.rivalry for rule in case.rules))
            native.put(self.ebp - 0xF4, case.poison, "<B")

        def record_eligible(_native, _args):
            eligible.add(self.local(0x74))

        def stray(native, _args):
            if case.production > -40:
                byte = native.get(self.ebp - 0xF4 - case.production, "<B")
                traces.append(byte)
                if case.production != 0:
                    stray_bytes[self.local(0x74)] = byte

        def raw(_native, _args):
            raw_rows[self.local(0x74)] = (self.local(0x18), self.local(0x90))

        def weighted(_native, _args):
            weighted_rows[self.local(0x74)] = (self.local(0x18), self.local(0x90))

        image.run(ENTER, (0,), stops=(STOP,), trail=trail, watch={
            ENTER: frame, ELIGIBLE: record_eligible, STRAY: stray, RAW: raw, WEIGHTED: weighted,
        })
        assert image.stopped == STOP, case.label
        if 0x482A72 in trail:
            assert eligible == {i for i in range(28) if case.eligibility(i)}, (case.label, eligible)
        assert raw_rows.keys() == weighted_rows.keys(), case.label
        candidates = {index: (*raw, weighted_rows[index][1], weighted_rows[index][0])
                      for index, raw in raw_rows.items()}
        best = [self.local(offset) for offset in (0x58, 0x2C, 0x2A0, 0x1C)]
        best.extend((int(best[0] <= -40), self.local(4) if best[0] <= -40 else 0))
        self.seen.update(zip(trail, trail[1:]))
        return stray_bytes, candidates, best, traces

    def local(self, offset):
        return self.image.get(self.ebp - offset)


def choose_rules(*indices, **changes):
    return tuple(replace(Rule(-1), **changes) if i in indices else Rule() for i in range(28))


def set_civ(civs, index, **changes):
    return tuple(replace(civ, **changes) if i == index else civ for i, civ in enumerate(civs))


def directed():
    base = Case("all-wonders")
    yield base
    yield replace(base, label="weighted-tie-keeps-improvement", rules=choose_rules(0),
                  previous_choice=-2, previous_score=20,
                  previous_improvement=-3, previous_improvement_score=30)
    for difficulty in (1, 2):
        yield replace(base, label=f"easy-points-sentinel-{difficulty}", difficulty=difficulty,
                      civs=set_civ(base.civs, 2, gold=-198200), rules=choose_rules(0))
    for index in range(28):
        yield replace(base, label=f"separate-{index}", rules=choose_rules(index))
        yield replace(base, label=f"obsolete-{index}", rules=choose_rules(index, obsolete=True), difficulty=4)
    for cities in (3, 4):
        for size in (2, 3):
            for flags in (0, 1, 0x10):
                for city_flags in (0, 0x4000, 0xC000):
                    yield replace(base, label=f"opening-{cities}-{size}-{flags}-{city_flags}",
                                  rules=choose_rules(0, 2), region_cities=cities, city_size=size,
                                  region_flags=flags, city_flags=city_flags)
    yield replace(base, label="insufficient-global", civs=set_civ(base.civs, 2, cities=3), region_cities=3)
    for production in (0, 4, 8, 12, -32):
        for policy in (0, 1, 4):
            for owner in (1, 2, 4):
                yield replace(base, label=f"stray-{production}-{policy}-{owner}", production=production,
                              owner=owner, foreign_units=6, policy=policy, overlap_counter=14)
    for rival in (0, 1, 2, 4, 6):
        for shields in (40, 100, 300, 450, 700):
            for local_wonders in (0, 1, 2, 3):
                rules = tuple(Rule(-1, -1, False, 60, rival) if i == 2 else Rule(-1)
                              for i in range(28))
                yield replace(base, label=f"continuation-{rival}-{shields}-{local_wonders}", production=-42,
                              underway=True, rules=rules, shield_box=shields, other_wonders=local_wonders, war=True,
                              own_more=int(shields == 40), foreign_same=int(shields == 40), city_size=2)
    for obsolete in (False, True):
        for shortage in (0, 1, 2):
            for policy in (1, 2, 4):
                yield replace(base, label=f"continuation-extra-{int(obsolete)}-{shortage}-{policy}",
                              rules=choose_rules(0, 1, 2, obsolete=obsolete), production=-42, underway=True,
                              shield_box=400, defence_short=shortage, other_wonders=2, own_more=2,
                              foreign_same=1, war=True, policy=policy)
    for difficulty in (1, 2):
        for humans in (2, 4, 6):
            for military in (5, 15, 20, 30):
                civs = set_civ(set_civ(base.civs, 1, military=15, knows_73=True),
                               2, military=military, knows_73=military != 5)
                yield replace(base, label=f"technology-{difficulty}-{humans}-{military}", civs=civs,
                              humans=humans, difficulty=difficulty, advance_12_knowers=4,
                              rules=choose_rules(0, 2, 23, advance=12), human_projects=(0,))
    for best in (4, 5, 6, 8, 9, 10, 11, 12):
        for output in (4, 5, 6):
            for human in (False, True):
                yield replace(base, label=f"production-{best}-{output}-{int(human)}",
                              rules=choose_rules(0, 1, 2), best_productive=best, productive=output,
                              humans=6 if human else 2, city_flags=0x100 if output == 6 else 0,
                              buildings=(1 << 1 | 1 << 2) if human else 0, barracks=3)
    for reputation in (3, 4, 5):
        for cities in (7, 8):
            for rank in (5, 6, 7):
                civs = set_civ(set_civ(base.civs, 1, reputation=reputation, cities=cities), 2, rank=rank)
                yield replace(base, label=f"rank-{reputation}-{cities}-{rank}", rules=choose_rules(20, 24), civs=civs)
    for case_no, (first, second) in enumerate(((24, 21), (20, 27), (10, 15), (10, 16))):
        for human in (False, True):
            yield replace(base, label=f"best-slots-{case_no}-{int(human)}", rules=choose_rules(first, second),
                          humans=6 if human else 2, previous_improvement=-4, previous_improvement_score=25)


def seeded_cases():
    rng = random.Random("original production wonders")
    pick = rng.choice
    for number in range(1060):
        owner = rng.randrange(1, 8)
        humans = rng.randrange(256)
        production = pick((0, 4, 8, 12, -32, -40 - rng.randrange(28)))
        underway = production <= -40 and bool(rng.randrange(2))
        civs = tuple(Civ(
            cities=rng.randrange(1, 31), known=rng.randrange(80), government=rng.randrange(7),
            gold=pick((0, 199, 200, 201, 1400, 6000, -600)), groups=tuple(rng.randrange(8) for _ in range(4)),
            government_score=rng.randrange(-3, 4), reputation=rng.randrange(9), military=rng.randrange(120),
            knows_73=bool(rng.randrange(6) == 0), rank=rng.randrange(8), treaty=pick((0, 2, 4, 6, 8, 14)),
        ) for _ in range(8))
        rules = tuple(Rule(pick((-2, -1, -1, -1, 12)), pick((-1, -1, -1, -1, -2, 1)),
                           rng.randrange(8) == 0, rng.randrange(1, 115), pick((0, 0, 1, 2, 4, 7, 255)))
                      for _ in range(28))
        yield Case(
            f"seeded-{number}", rules=rules, civs=civs, owner=owner, humans=humans,
            first_human=rng.randrange(8), strongest=rng.randrange(8), difficulty=rng.randrange(6),
            turn=rng.randrange(500), aggression=rng.randrange(-1, 2), expansion=rng.randrange(-1, 2),
            civilization=rng.randrange(-1, 2), knows_15=bool(rng.randrange(2)),
            advance_12_knowers=rng.randrange(256), minimum=tuple(rng.randrange(8) for _ in range(4)),
            production=production, city_size=rng.randrange(1, 23), city_flags=pick((0, 0, 0x100, 0x4000, 0xC000)),
            buildings=pick((0, 0, 2, 4, 6, 32, 38)), shield_box=rng.randrange(40 if underway else 0, 900),
            shield_row=rng.randrange(1, 14), productive=rng.randrange(-2, 80), net_trade=rng.randrange(-5, 40),
            cached_shields=rng.randrange(0, 40), city_wonders=rng.randrange(4), underway=underway,
            region_flags=pick((0, 0, 1, 4, 16)), region_cities=rng.randrange(12), region_size=rng.randrange(120),
            policy=pick((0, 1, 2, 4, 5)), war=bool(rng.randrange(2)), other_wonders=rng.randrange(6),
            foreign_units=rng.randrange(12), foreign_same=rng.randrange(6), own_more=rng.randrange(6),
            defence_short=pick((0, 0, 0, 1, 2)), best_productive=rng.randrange(50),
            civ_wonders=rng.randrange(10), barracks=rng.randrange(12),
            galley_types=(rng.randrange(20), rng.randrange(20)), navy_other=rng.randrange(20), navy_last=rng.randrange(20),
            previous_choice=pick((0, -10, -13, 999)), previous_score=rng.randrange(30, 200),
            previous_improvement=pick((-3, -9, 999)), previous_improvement_score=rng.randrange(30, 200),
            overlap_counter=rng.randrange(128), human_projects=tuple(rng.sample(range(28), rng.randrange(5))),
        )


def encode(case, data):
    stray, candidates, best, _traces = data
    row = [
        case.label, case.owner, case.humans, case.first_human, case.strongest, case.difficulty, case.turn,
        case.aggression, case.expansion, case.civilization, case.knows_15, case.advance_73_knowers(),
        *case.galley_types, *case.minimum, case.production, case.city_size, case.city_flags, case.buildings,
        case.shield_box, case.shield_row, case.productive, case.net_trade, case.cached_shields,
        case.city_wonders, case.underway, case.region_flags, case.region_cities, case.region_size, case.policy,
        case.war, case.other_wonders, case.foreign_units, case.foreign_same, case.own_more,
        case.defence_short, case.best_productive, case.civ_wonders, case.barracks,
        sum(case.galley_types) + case.navy_other + case.navy_last,
        case.previous_choice, case.previous_score, case.previous_improvement, case.previous_improvement_score,
        case.previous_raw is not None, case.previous_raw or 0,
    ]
    for civ in case.civs:
        cities, known, gov, gold, groups, gov_score, rep, military, knows, rank, treaty = astuple(civ)
        row.extend((cities, known, gov, gold, *groups, gov_score, rep, military, knows, rank, treaty))
    for i, rule in enumerate(case.rules):
        row.extend((case.eligibility(i), rule.place == -1, rule.obsolete, rule.cost, rule.advance,
                    case.advance_12_knowers if rule.advance == 12 else 0, case.human_building(i),
                    rule.rivalry, stray[i]))
    row.extend(("|", len(candidates)))
    for index, facts in candidates.items():
        row.extend((index, *facts))
    row.extend(("|", *best))
    return " ".join(str(int(value) if isinstance(value, bool) else value) for value in row)


def evidence(path):
    probe = Probe(path)
    rows = ["# label globals leader city situation previous-best 8*civ 28*(wonder-rule stray-byte-or--1) "
            "| n*(index raw raw-mark effective-mark weighted) | best-choice scores and kept raw"]
    counts = Counter()
    variation, variation_scores = 0, 0
    defined, undefined, opened, poison_controls, retained_score_floors = 0, 0, 0, 0, 0
    for cases in (directed(), seeded_cases()):
        for case in cases:
            data = probe.run(case)
            stray, candidates, best, traces = data
            rows.append(encode(case, data))
            counts.update(candidates.keys())
            defined += sum(byte >= 0 for byte in stray)
            undefined += len(traces) if case.production == 0 else 0
            opened += bool(candidates)
            winner = candidates.get(-best[0] - 40)
            if winner is not None and winner[3] > best[1]:
                retained_score_floors += 1
            if case.production == 0 and traces:
                assert not any(traces), case.label
                alternate = probe.run(replace(case, poison=1 << case.owner))
                poison_controls += 1
                variant = alternate[1] != candidates or alternate[2] != best
                variation += variant
                variation_scores += sum(alternate[1].get(i) != value for i, value in candidates.items())
    ways = {(address, target) for address, targets in probe.branches.items() for target in targets}
    covered = ways & probe.seen
    assert not probe.writes, sorted(probe.writes)
    vectors = ("\n".join(rows) + "\n").encode()
    report = {
        "edition": "Test of Time 1.1 (civ2.bak, unpatched)",
        "executable_sha256": IDENTITY,
        "command": "CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_wonders_check.py --check docs/evidence",
        "boundary": "Synthetic carried locals at 0x482928. Native eligibility, cases, obsolescence, weighting and best comparisons run.",
        "contexts": len(rows) - 1,
        "contexts_with_scored_candidates": opened,
        "scored_candidates": sum(counts.values()),
        "candidates": {str(40 + i): counts[i] for i in range(28)},
        "winner_weighted_score_above_kept_floor": retained_score_floors,
        "branch_ways": [len(covered), len(ways)],
        "uncovered_ways": [f"{a:x}->{b:x}" for a, b in sorted(ways - covered)],
        "defined_nonwonder_stray_reads": defined,
        "undefined_nonwonder_stray_reads_zeroed": undefined,
        "undefined_poison_controls": poison_controls,
        "undefined_changed_contexts_with_poison": variation,
        "undefined_changed_candidates_with_poison": variation_scores,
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
