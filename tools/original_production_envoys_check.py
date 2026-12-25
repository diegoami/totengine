#!/usr/bin/env python3
"""Capture the original production chooser's envoy and trade-unit scores.

Run with the private unpatched ToT 1.1 fixture and Unicorn/Capstone. The
replay data contains synthetic numeric inputs and outputs only.
"""

import argparse
from collections import Counter
from functools import lru_cache
import hashlib
import json
import multiprocessing
import os
from pathlib import Path
import random
import struct

import unicorn
from unicorn import x86_const as ux

import original_production_check as chooser


START, STOP, UNIT_LIMIT = 0x483EF0, 0x484A01, 0x4862EE
ELIGIBLE, WEIGH, SCORED = 0x483F8F, 0x48492F, 0x4849C3
TYPES = (46, 47, 48, 49, 60, 74)
REPORT = 'original-production-envoys.json'
VECTORS = 'original-production-envoys-vectors.txt'


class EnvoyProbe(chooser.Machine):
    def __init__(self):
        super().__init__()
        self.world = chooser.World(self.native)
        self.capture = None
        for address in (UNIT_LIMIT, ELIGIBLE, 0x4849A9):
            self.uc.hook_add(unicorn.UC_HOOK_CODE, self._code, None, address, address)
        self.uc.ctl_flush_tb()

    def put(self, address, fmt, value):
        self.uc.mem_write(address, struct.pack('<' + fmt, value))

    def local_set(self, offset, value):
        self.put(self.ebp - offset, 'i', value)

    def best_slots(self):
        return [self.local(chooser.BEST[key]) for key in ('choice', 'score', 'building', 'building_score',
                                                        'unit', 'unit_score')]

    def _at(self, uc, address):
        case = self.capture
        if case is not None and address == WEIGH and case['weigh'] is not None:
            points, marked = case['weigh'][self.local(0xF8)]
            self.local_set(0x18, points)
            self.local_set(0x90, marked)
        super()._at(uc, address)
        if case is None:
            return

        if address == START:
            if case['controls'] is not None:
                self.apply_controls(case['controls'])
            case['fields'] = self.read_inputs()
            case['best_in'] = self.best_slots()
            case['space'] = self.local(0x54)
            case['entry_draws'] = len(self.draws)
            self.spy = set()
        elif address == ELIGIBLE:
            unit = self.local(0xF8)
            native = int(bool(uc.reg_read(ux.UC_X86_REG_EAX)))
            applied = native
            if case['mask'] is not None:
                applied = int(unit in case['mask'])
                case['overridden'] += int(applied != native)
                uc.reg_write(ux.UC_X86_REG_EAX, applied)
            case['queries'].append([unit, applied])
        elif address == WEIGH:
            case['scores'].append([self.local(key) for key in (0xF8, 0x18, 0x90)])
        elif address == 0x4849A9:
            assert int(bool(uc.reg_read(ux.UC_X86_REG_EAX))) == case['fields'][0][10]
        elif address == SCORED:
            case['scores'][-1].append(self.local(0x18))
        elif address in (STOP, UNIT_LIMIT):
            if 'fields' in case:
                case['best_out'] = [int(address == UNIT_LIMIT), *self.best_slots()]
                assert len(self.draws) == case['entry_draws'], 'envoy scoring drew randomness'
            self.stopped = address
            uc.emu_stop()

    def apply_controls(self, controls):
        carry, globals_, civs, types, buildings, traits, best, space = controls
        for offset, value in carry.items():
            self.local_set(offset, value)
        for address, fmt, value in globals_:
            self.put(address, fmt, value)
        owner, landmass = self.local(0x3FC), self.local(0x100)
        for civ, row in enumerate(civs):
            record = 3348 * civ
            rank, advances, gov, gold, military, cities, force, attack, treaty = row
            for address, fmt, value in ((0x5F68B8, 'B', advances), (0x5F68BD, 'B', gov),
                                        (0x5F68AA, 'i', gold), (0x5F6916, 'H', military),
                                        (0x5F6E70 + landmass, 'B', cities),
                                        (0x5F6A70 + 2 * landmass, 'H', force),
                                        (0x5F6C70 + 2 * landmass, 'H', attack)):
                self.put(address + record, fmt, value)
            self.put(0x607772 + civ, 'B', rank)
            self.put(0x5F68C8 + 3348 * owner + 4 * civ, 'I', treaty)
        for unit in range(80):
            self.put(0x5F4712 + 40 * unit, 'b', 0)
        for unit, role, local_queued, local_present, active, global_queued in types:
            self.put(0x5F4712 + 40 * unit, 'b', role)
            self.local_set(0x268 - 4 * unit, local_queued)
            self.local_set(0x3F8 - 4 * unit, local_present)
            self.put(0x5F6980 + 3348 * owner + unit, 'B', active)
            self.put(0x5F6A20 + 3348 * owner + unit, 'B', global_queued)
        self.put(0x5FD186 + 92 * self.args[0], 'B', buildings)
        leader = self.native.get(0x5F68AE + 3348 * owner, '<h')
        self.put(0x606F49 + 60 * leader, 'b', traits[0])
        self.put(0x606F4A + 60 * leader, 'b', traits[1])
        for key, value in zip(('choice', 'score', 'building', 'building_score', 'unit', 'unit_score'), best, strict=True):
            self.local_set(chooser.BEST[key], value)
        if space:
            self.prepare_space_control(owner, space)

    def prepare_space_control(self, owner, space):
        leading, variation = space
        self.put(0x607638, 'H', self.native.get(0x607638, '<H') & ~0x80)
        self.put(0x607640, 'H', self.native.get(0x607640, '<H') & ~2)
        self.put(0x607768, 'h', leading)
        self.put(0x60765B, 'B', 1 << leading)
        self.put(0x607658, 'B', 2 + variation % 4)
        self.put(0x5F739E + 3348 * owner, 'B', 0)
        self.put(0x5F739E + 3348 * leading, 'B', 2)
        for advance in (32, 76, 80, 81, 82):
            for civ, knows in ((owner, variation % 5 == 0), (leading, True)):
                address = 0x5F6900 + 3348 * civ + advance // 8
                previous = self.native.get(address, '<B') & ~(1 << advance % 8)
                self.put(address, 'B', previous | int(knows) << advance % 8)
        for item, advance in enumerate((80, 81, 82), 36):
            self.put(0x5F6686 + 8 * item, 'b', advance)

    def read_inputs(self):
        get, local = self.native.get, self.local
        owner, landmass = local(0x3FC), local(0x100)
        civ, city = 3348 * owner, 92 * self.args[0]
        trait = 60 * get(0x5F68AE + civ, '<h')
        human = get(0x60765B, '<B')
        common = [owner, get(0x607770, '<B'), get(0x5F68E8 + civ, '<B'), get(0x5F690E + civ, '<h'),
                  get(0x5F6910 + civ, '<h'), get(0x5F7070 + civ + landmass, '<B'), local(0xFC),
                  get(0x607658, '<B'), local(0xB0), get(0x5FD156 + city, '<I'),
                  int(bool(get(0x5FD186 + city, '<B') & 4)), get(0x5FD18C + city, '<b'),
                  get(0x653850), get(0x606F49 + trait, '<b'), get(0x606F4A + trait, '<b')]
        civs = []
        for c in range(8):
            record = 3348 * c
            civs += [int(bool(human & (1 << c))), get(0x607772 + c, '<B'), get(0x5F68B8 + record, '<B'),
                     get(0x5F68BD + record, '<B'), get(0x5F68AA + record), get(0x5F6916 + record, '<H'),
                     get(0x5F6E70 + record + landmass, '<B'), get(0x5F6A70 + record + 2 * landmass, '<H'),
                     get(0x5F6C70 + record + 2 * landmass, '<H'), get(0x5F68C8 + civ + 4 * c, '<I')]
        types = []
        for unit in range(80):
            role = get(0x5F4712 + 40 * unit, '<b')
            if role in (6, 7):
                types += [unit, role, local(0x268 - 4 * unit), local(0x3F8 - 4 * unit),
                          get(0x5F6980 + civ + unit, '<B'), get(0x5F6A20 + civ + unit, '<B')]
        return common, civs, types

    def envoys(self, label, memory, args, controls=None, mask=None, weigh=None):
        self.capture = case = dict(controls=controls, mask=mask, weigh=weigh, queries=[], scores=[], overridden=0)
        try:
            if controls is None:
                self.whole(memory, args)
            else:
                self.restore(memory)
                self._begin(bytes(0x20000), args, 'whole', None, None)
                self.uc.reg_write(ux.UC_X86_REG_EBP, self.ebp)
                self.uc.reg_write(ux.UC_X86_REG_ESP, self.ebp - chooser.FRAME - chooser.SAVED)
                self._go(START)
            if 'best_out' not in case:
                assert 'fields' not in case
                return 'early', None, set(), set(), 0
            kind = 'space' if case['space'] else 'weight' if weigh is not None else 'envoys'
            rows = [*case['fields'], case['best_in'], [x for row in case['queries'] for x in row],
                    [x for row in case['scores'] for x in row], case['best_out']]
            line = ' | '.join([label, *(' '.join(map(str, row)) for row in rows)])
            return kind, line, self.edges, self.spy, case['overridden']
        finally:
            self.capture = None
            self.spy = None


def start_worker():
    global MACHINE
    MACHINE = EnvoyProbe()


@lru_cache(maxsize=16)
def directed_base(variant):
    state, raw = chooser.fresh_state(10300 + variant)
    city, _, computed, given = state['asks'][0]
    record = state['cities'][city]
    owner = record['owner'] or 2
    record['owner'] = owner
    at = chooser.worlds.tile_index(record['city_x'], record['city_y'])
    state['tiles'][at + 5] = owner << 4 | 8
    state['world']['options'] |= 0x80
    state['asks'] = [(city, (city, chooser.OUT_UNIT, chooser.OUT_BUILDING), computed, given)]
    [(_, memory, args, _)] = chooser.prepared_contexts(MACHINE, variant, state, raw)
    return memory, args, owner, state['tiles'][at + 3]


def directed_controls(index, kind, city, owner, landmass):
    rng = random.Random(f'production envoys boundary {index}')
    pick = rng.choice
    family = index % 12
    human = pick((0, 2, 4, 10, 0xFE))
    leading = next(civ for civ in range(1, 8) if civ != owner)
    unit_total = pick((0, 10, 80, 400, 511))
    if kind == 'limit':
        unit_total = (-1, 511, 512, 513, 32767)[index % 5]
    flags = pick((0, 0, 0, 0, 0x10, 0x1000, 0x1010))
    options = 0x80 if kind != 'space' else 0
    at_war, policy = pick((0, 1)), pick((0, 1, 2, 4, 5))
    if family in (0, 1, 2, 3):
        policy = 4
    carry = {0x3FC: owner, 0x100: landmass, 0x54: int(kind == 'space'), 0xFC: policy,
             0xB0: at_war, 0x2B0: pick((0, 0, 0, 1, 2))}
    record = 3348 * owner
    civs = []
    for civ in range(8):
        cities = pick((0, 0, 0, 0, 1, 2, 4))
        if family in (0, 1, 2, 3) and civ != owner:
            cities = 0
        treaty = pick((0, 0, 2, 4, 6, 8, 10, 12, 14, 0x2001))
        civs.append([pick((0, 1, 2, 4, 7)), pick((0, 5, 15, 20, 23, 28, 31, 39)), pick((1, 3, 5, 6)),
                     pick((0, 200, 400, 800, 1200, 2000)), pick((0, 12, 20, 60, 100)), cities,
                     pick((0, 6, 20, 36, 90)), pick((0, 6, 20, 36, 90)), treaty])
    if family in (4, 5, 6):
        # Two equally situated neighbours differ only in the fields used for
        # the score. This discriminates last match from first or best rank.
        for rival, advances in zip((c for c in (5, 6, 7) if c != owner), (5, 15, 28)):
            civs[rival][1], civs[rival][5], civs[rival][8] = advances, 2, 0
    if family in (7, 8, 9):
        # A contacted human with fewer than eight advances of advantage
        # can distinguish the Spy, rank-seven, and advance-count exceptions.
        human = (human | 1 << leading) & ~(1 << owner)
        civs[leading][0:3] = [pick((0, 2, 4, 7)), civs[owner][1] + pick((7, 8)), pick((4, 5))]
        civs[leading][5], civs[leading][8] = 2, pick((2, 4, 6, 14))
    if family in (0, 1, 2):
        human &= ~(1 << owner)
    civs[owner][5] = 3 if family not in (10, 11) else pick((0, 1, 5))
    types = []
    for unit, role in zip(TYPES, (6, 6, 7, 7, 6, 7), strict=True):
        present = pick((0, 0, 0, 1, 2, 3))
        queued = pick((0, 0, 0, 1, 2))
        if family in (0, 1, 2, 4, 5, 6, 7, 8, 9) and unit <= 47:
            queued = 0
            present = 1 if family in (2, 5) else 0
        types.append((unit, role, queued, present, pick((0, 0, 1, 2, 4, 12)), pick((0, 0, 0, 1, 4))))
    traits = (pick((-2, -1, 0, 1, 2)), pick((-2, -1, 0, 1, 2)))
    buildings = pick((0, 4))
    best = [pick((999, -9, 49)), pick((-1, 0, 22, 100, 999)), pick((999, -12, 46)),
            pick((-1, 0, 100, 200, 999)), pick((999, 13)), pick((999, 20, 400))]
    mask = tuple(unit for unit in TYPES if rng.random() < 0.8)
    weigh = None
    if kind == 'weight':
        points = (-17, -1, 0, 1, 12, 200, 399, 400, 401, 999)[index % 10]
        marked = (index // 2) % 2
        weigh = {48: (points, marked), 49: (points, marked)}
        mask = tuple(weigh)
        flags = 0
        traits = (traits[0], (-128, -4, -2, -1, 0, 1, 2, 3, 127)[index // 4 % 9])
        best = [999, 999, 999, 999, 13, 30]
    if kind == 'space':
        flags = 1 if index % 7 == 0 else 0
        civs[owner][5] = 3
        mask = (46, 47)
        if index % 3:
            best[0] = (-36, -37, -38)[index % 3]
        if index % 2:
            carry[0x2B0] = 0
        if index % 9 == 1:
            flags = 0
            carry[0x2B0] = 0
            best[0] = -40
            types[0] = (46, 6, 0, 0, 0, 0)
            civs[leading][5], civs[leading][8] = 2, 0
    if kind == 'limit' and index % 2 == 0:
        best[0] = 999
    globals_ = [(0x607638, 'H', options), (0x60765B, 'B', human), (0x607658, 'B', index % 6),
                (0x607770, 'B', leading), (0x5FD156 + 92 * city, 'I', flags),
                (0x5FD18C + 92 * city, 'b', pick((0, 1, 2, 3, 4))), (0x653850, 'i', pick((0, 1, 5, 14, 30, 70))),
                (0x5F690E + record, 'h', unit_total), (0x5F6910 + record, 'h', pick((0, 1, 4, 8, 20, 40, 100))),
                (0x5F68E8 + record, 'B', pick((0, 2, 4, 6, 97, 100))),
                (0x5F7070 + record + landmass, 'B', pick((0, 1, 2, 3, 8, 40)))]
    space = (leading, index) if kind == 'space' else None
    controls = carry, globals_, civs, types, buildings, traits, best, space
    return controls, mask, weigh


def job(spec):
    kind, index = spec
    if kind != 'seed':
        memory, args, owner, landmass = directed_base(index % 16)
        controls, mask, weigh = directed_controls(index, kind, args[0], owner, landmass)
        return [MACHINE.envoys(f'{kind} {index} {args[0]}', memory, args, controls, mask, weigh)]
    state, raw = chooser.fresh_state(index)
    return [MACHINE.envoys(f'{kind} {index} {args[0]}', memory, args)
            for _, memory, args, _ in chooser.prepared_contexts(MACHINE, index, state, raw)]


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    targets = ap.add_mutually_exclusive_group(required=True)
    targets.add_argument('--out', type=Path)
    targets.add_argument('--check', type=Path)
    ap.add_argument('--jobs', type=int, default=2)
    ap.add_argument('--seeds', type=int, default=48)
    ap.add_argument('--directed', type=int, default=1050)
    args = ap.parse_args()
    if not os.environ.get('CIVTOT_HOME'):
        ap.error('CIVTOT_HOME must name the private ToT installation')
    specs = [('seed', index) for index in range(10100, 10100 + args.seeds)]
    specs += [('directed', index) for index in range(args.directed)]
    specs += [('limit', index) for index in range(50)]
    specs += [('weight', index) for index in range(80)]
    specs += [('space', index) for index in range(72)]
    lines, passed, writes, excluded_edges = [], set(), set(), set()
    counts, candidates, overrides, stopped = Counter(), Counter(), 0, 0
    with multiprocessing.Pool(args.jobs, initializer=start_worker) as pool:
        for batch in pool.imap(job, specs, chunksize=4):
            for kind, line, edges, cells, substitutions in batch:
                counts[kind] += 1
                if kind == 'early':
                    continue
                if kind == 'space':
                    excluded_edges.update(edges)
                    continue
                lines.append(line)
                passed.update(edges)
                writes.update(cells)
                overrides += substitutions
                parts = line.split(' | ')
                stopped += int(parts[-1].split()[0])
                candidates[kind] += len(parts[-2].split()) // 4
    listing = chooser.Machine().listing
    native_ways = {(address, way) for address, ways in listing.branches.items()
                   if START <= address < STOP for way in ways}
    value = '# Native ToT 1.1 envoy inputs, eligibility, scores and best-choice slots.\n' + '\n'.join(lines) + '\n'
    report = {
        'edition': 'Test of Time 1.1 (civ2.bak, unpatched)',
        'executable_sha256': hashlib.sha256((Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()).hexdigest(),
        'command': 'CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_envoys_check.py --check docs/evidence',
        'routine': '0x483ef0..0x484a01 with a stop at 0x4862ee for the unit limit',
        'boundary': 'Seeded worlds run original city recalculation and the chooser prefix. Directed seam contexts '
                    'reuse a bank of native-prepared cities and supply the carry, eligibility and numeric facts. '
                    'All callees execute; controlled eligibility replaces its answer after the call. Weight '
                    'controls supply raw points and mark just before scaling. Space-pressure controls are native only.',
        'contexts': dict(sorted(counts.items())),
        'scored_candidates': dict(sorted(candidates.items())),
        'unit_limit_stops': stopped,
        'eligibility_answers_overridden': overrides,
        'conditional_branch_ways': [len(native_ways & passed), len(native_ways)],
        'uncovered_branch_ways': [f'{a:x}->{b:x}' for a, b in sorted(native_ways - passed)],
        'additional_branch_ways_in_space_controls': sorted(f'{a:x}->{b:x}' for a, b in (native_ways & excluded_edges) - passed),
        'writes_outside_stack': sorted(f'{part}:{address:x}/{size}' for part, address, size in writes),
        'vectors_sha256': hashlib.sha256(value.encode()).hexdigest(),
    }
    success = True
    for name, result in ((REPORT, json.dumps(report, indent=2) + '\n'), (VECTORS, value)):
        if args.out:
            (args.out / name).write_text(result, encoding='utf-8')
        if args.check:
            same = (args.check / name).read_text(encoding='utf-8') == result
            print(f'{"ok" if same else "FAIL"} {name}')
            success &= same
    print(json.dumps(report, indent=2))
    return int(not success)


if __name__ == '__main__':
    raise SystemExit(main())
