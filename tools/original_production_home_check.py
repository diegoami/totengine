#!/usr/bin/env python3
"""Read the original home improvement loop's inputs, points, scores and choices.

Run with the private unpatched ToT 1.1 fixture and Unicorn/Capstone. The
vectors describe synthetic contexts and contain only numeric boundary data.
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


HOME_ITEMS = tuple(range(1, 27)) + (29, 33)
START, STOP = 0x480C63, 0x48286C
ASK, ELIGIBLE, WEIGH, SCORED = 0x480CBD, 0x480CD7, 0x48276F, 0x48282A
WONDERS = {0x4810D6: 0, 0x4814A6: 6, 0x480EF4: 10, 0x4813F6: 21}
REPORT = 'original-production-home.json'
VECTORS = 'original-production-home-vectors.txt'
RACE = 'original-production-race-vectors.txt'
# Advances 72 to 79 in a civ's own record, which 0x49c820 asks; bit 4 is 76, Space Flight.
SPACE_FLIGHT = 0x5F6900 + 9


class HomeProbe(chooser.Machine):
    def __init__(self):
        super().__init__()
        self.world = chooser.World(self.native)
        self.capture = None
        existing = {*self.tops, *self.inner, *chooser.ASKED, *chooser.POINTS, *chooser.SCORE}
        for address in {ASK, ELIGIBLE, *WONDERS, 0x4827E9, 0x482810} - existing:
            self.uc.hook_add(unicorn.UC_HOOK_CODE, self._code, None, address, address)
        self.uc.ctl_flush_tb()

    def put(self, address, fmt, value):
        self.uc.mem_write(address, struct.pack('<' + fmt, value))

    def _at(self, uc, address):
        case = self.capture
        if case is not None and address == WEIGH and case['weigh'] is not None:
            points, marked = case['weigh'][self.local(0x290)]
            self.put(self.ebp - 0x18, 'i', points)
            self.put(self.ebp - 0x90, 'i', marked)
        super()._at(uc, address)
        if case is None:
            return

        if address == START:
            self.apply_controls(case['controls'])
            case['fields'] = self.read_inputs()
            case['space'] = self.local(0x54)
            case['entry_draws'] = len(self.draws)
            self.spy = set()
        elif address == ASK:
            if self.local(0x290) not in HOME_ITEMS:
                # The other slices retain these scores, including their effects.
                uc.reg_write(ux.UC_X86_REG_EIP, 0x480CAA)
        elif address == ELIGIBLE:
            mask = case['mask']
            if mask is not None:
                applied = int(self.local(0x290) in mask)
                case['overridden'] += int(bool(uc.reg_read(ux.UC_X86_REG_EAX)) != bool(applied))
                uc.reg_write(ux.UC_X86_REG_EAX, applied)
        elif address in WONDERS:
            if uc.reg_read(ux.UC_X86_REG_EAX):
                case['active_wonders'] |= 1 << WONDERS[address]
        elif address == WEIGH:
            case['points'].append([self.local(key) for key in (0x290, 0x18, 0x90)])
        elif address == 0x4827E9:
            case['barracks'].add(int(bool(uc.reg_read(ux.UC_X86_REG_EAX))))
        elif address == 0x482810:
            case['shakespeare'].add(int(uc.reg_read(ux.UC_X86_REG_EAX) == self.args[0]))
        elif address == SCORED:
            case['points'][-1].append(self.local(0x18))
        elif address == STOP:
            case['best'] = [self.local(chooser.BEST[key]) for key in ('choice', 'score', 'building', 'building_score')]
            assert len(self.draws) == case['entry_draws'], 'the home improvement loop draws randomness'
            self.stopped = address
            uc.emu_stop()

    def apply_controls(self, controls):
        if controls is None:
            return
        carry, totals, city_size, city_bits, government, science, leader, wonder_city, stale_size, treaties = controls
        for offset, value in carry.items():
            self.put(self.ebp - offset, 'i', value)
        for address, fmt, value in totals:
            self.put(address, fmt, value)
        owner = self.local(0x3FC)
        city = 0x5FD150 + 92 * self.args[0]
        civ = 3348 * owner
        self.put(city + 11, 'b', city_size)
        self.put(city + 54, 'B', city_bits)
        self.put(0x5F68BD + civ, 'B', government)
        self.put(0x5F68BB + civ, 'B', science)
        trait = 0x606F48 + 60 * self.native.get(0x5F68AE + civ, '<h')
        self.put(trait, 'b', leader[0])
        self.put(trait + 2, 'b', leader[1])
        self.put(0x5FD15B + 92 * self.local(0x270), 'b', stale_size)
        for wonder in (0, 6, 10, 13, 21, 23):
            self.put(0x607736 + 2 * wonder, 'h', wonder_city.get(wonder, -1))
            self.put(0x5F5C18 + wonder, 'b', -1)
        for index, treaty in enumerate(treaties):
            self.put(0x5F68C8 + civ + 4 * index, 'I', treaty)

    def read_inputs(self):
        get, local = self.native.get, self.local
        owner = local(0x3FC)
        region = local(0x100)
        civ = 3348 * owner
        city = 0x5FD150 + 92 * self.args[0]
        human_civs = get(0x60765B, '<B')
        human_lead = 3348 * get(0x607770, '<B')
        leader = 0x606F48 + 60 * get(0x5F68AE + civ, '<h')
        size = get(city + 11, '<b')
        stale = get(0x5FD15B + 92 * local(0x270), '<b')
        bits = get(city + 54, '<B')
        city_civs = sum(1 << c for c in range(8) if get(0x5F6E70 + 3348 * c + region, '<B'))
        weights = [local(0xB0), get(leader + 2, '<b'), local(0x2B4), int(bool(bits & 4))]
        fields = [local(0xFC), int(bool(human_civs & (1 << owner))), get(0x607658, '<B'),
                  get(0x5F68BD + civ, '<B'), get(0x5F68BB + civ, '<B'), get(leader, '<b'), size, stale,
                  local(0x280), local(0x108), int(bool(bits & 2)), local(0xD8), get(0x65384C),
                  get(0x6537EC), get(0x653800), local(0x98), get(0x6537D0), get(0x653828), local(0x26C),
                  local(0x20), get(0x5F5EC1, '<B'), get(0x5F5EC2, '<B'), get(0x653864),
                  get(0x5F68C4 + human_lead, '<h'), get(0x5F69AD + human_lead, '<B'),
                  int(get(0x607764, '<h') != -1), human_civs, city_civs,
                  sum(bool(get(addr, '<B')) for addr in (0x60771A, 0x6076D2, 0x60771B))]
        return weights, fields, [get(0x5F68C8 + civ + 4 * c, '<I') for c in range(8)]

    def home(self, label, memory, args, controls=None, mask=None, weigh=None):
        self.capture = case = dict(points=[], active_wonders=0, barracks=set(), shakespeare=set(),
                                   controls=controls, mask=mask, weigh=weigh, overridden=0)
        try:
            result = self.whole(memory, args)
            if 'best' not in case:
                assert 'fields' not in case
                return 'early', None, set(), set(), 0
            weights, fields, treaties = case['fields']
            assert not case['barracks'] or case['barracks'] == {weights[3]}
            assert len(case['shakespeare']) <= 1
            weights += [next(iter(case['shakespeare']), 0)]
            fields += [case['active_wonders']]
            rows = [weights, fields, treaties, [x for point in case['points'] for x in point], case['best']]
            kind = 'space' if case['space'] else 'weight' if weigh is not None else 'home'
            race = []
            if kind == 'space':       # the race, and whether the owner knows Space Flight
                owner = self.local(0x3FC)
                race = [f"{case['space']} {int(bool(self.native.get(SPACE_FLIGHT + 3348 * owner, '<B') & 0x10))}"]
            line = ' | '.join([label, *race, *(' '.join(map(str, row)) for row in rows)])
            return kind, line, result['edges'], self.spy, case['overridden']
        finally:
            self.capture = None
            self.spy = None


@lru_cache(maxsize=20)
def directed_base(variant):
    """Native-prepared inputs for a fixed bank of synthetic maps."""
    state, raw = chooser.fresh_state(8800 + variant)
    city, _, computed, given = state['asks'][0]
    subject = state['cities'][city]
    owner = subject['owner'] or 2
    subject['owner'] = owner
    where = chooser.worlds.tile_index(subject['city_x'], subject['city_y'])
    state['tiles'][where + 5] = owner << 4 | 8
    state['world']['options'] |= 0x80
    state['asks'] = [(city, (city, chooser.OUT_UNIT, chooser.OUT_BUILDING), computed, given)]
    [(_, memory, args, _)] = chooser.prepared_contexts(MACHINE, variant, state, raw)
    return memory, args, owner


def directed_controls(index, kind, city, owner):
    """Keep the prefix and callees native, exercising selected input seams."""
    rng = random.Random(f'home improvement boundary {index}')
    pick = rng.choice
    city_size = pick((1, 2, 3, 5, 7, 8, 9, 10, 11, 12, 15, 20, 40))
    humans = pick((0, 2, 4, 10, 0xFE))
    if index % 2 == 0:
        humans |= 1 << owner
    else:
        humans &= ~(1 << owner)
    leading = next((c for c in range(1, 8) if humans & (1 << c)), 0)
    government, science = pick((1, 3, 4, 5, 6)), pick((0, 4))
    trait = pick((-2, -1, 0, 1, 2)), pick((-2, -1, 0, 1, 2))
    carry = {0xFC: pick((0, 1, 2, 3, 4, 5)), 0xB0: index % 2, 0xD8: index % 3,
             0x54: (1 + index % 2) if kind == 'space' else 0,
             0x280: pick((0, 0, 1, 2)), 0x108: pick((2, 3, 5, 7, 12)),
             0x2B4: pick((0, 1, 2, 3, 6, 15)), 0x98: pick((-5, -1, 0, 9, 13, 22, 38, 66)),
             0x26C: pick((-5, -1, 0, 1, 2, 5, 9, 16)), 0x20: pick((0, 1, 2, 5, 10))}
    totals = [(0x60765B, 'B', humans), (0x607658, 'B', index % 6), (0x607770, 'B', leading),
              (0x65384C, 'i', pick((0, 2, 3, 5, 12, 14, 30, 70))),
              (0x6537EC, 'i', pick((0, 2, 3, 4, 9))), (0x653800, 'i', pick((0, 1, 5, 14))),
              (0x6537D0, 'i', pick((0, 1, 2, 6))), (0x653828, 'i', pick((0, 1, 2, 6))),
              (0x653864, 'i', pick((0, 1, 2, 3, 9))), (0x5F5EC1, 'B', pick((8, 10))),
              (0x5F5EC2, 'B', pick((12, 16))), (0x5F68C4 + 3348 * leading, 'h', pick((-9, -5, 0, 5, 8))),
              (0x5F69AD + 3348 * leading, 'B', pick((0, 1)))]
    place = {w: city for w in (0, 6, 10, 13, 21, 23) if rng.random() < 0.3}
    for advance in (0, 72, 73, 76):
        totals.append((0x6076D2 + advance, 'B', pick((0, 1 << owner, 2))))
    bits = pick((0, 2, 4, 6))
    stale_size = pick((0, 4, 7, 9, 10, 11, 14, 15, 20, 28))
    treaties = [pick((0, 0x10, 0x2000, 0x2010, 0x1000)) for _ in range(8)]
    mask = HOME_ITEMS if index % 4 == 0 or kind == 'space' else tuple(item for item in HOME_ITEMS if rng.random() < 0.7)
    weigh = None
    if kind == 'weight':
        # Feed the exact weighting seam, independently of the home formulas.
        # Equal pairs keep the earlier ID, including when both exceed 999.
        points = (-17, -1, 0, 1, 12, 200, 399, 400, 401, 999)[index % 10]
        marked = (index // 2) % 2
        weigh = {5: (points, marked), 8: (points, marked)}
        mask = tuple(weigh)
        traits = (-128, -4, -2, -1, 0, 1, 2, 3, 127)
        trait = (trait[0], traits[index // 4 % len(traits)])
        bits = 4 if index % 3 else 0
        if index % 5:
            place[13] = city
        else:
            place.pop(13, None)
        carry[0x2B4] = index % 8
    if kind == 'space':
        totals.append((SPACE_FLIGHT + 3348 * owner, 'B', pick((0, 0x10))))
    controls = carry, totals, city_size, bits, government, science, trait, place, stale_size, treaties
    return controls, mask, weigh


def start_worker():
    global MACHINE
    MACHINE = HomeProbe()


def job(spec):
    kind, index = spec
    if kind != 'seed':
        memory, args, owner = directed_base(index % 20)
        controls, mask, weigh = directed_controls(index, kind, args[0], owner)
        return [MACHINE.home(f'{kind} {index} {args[0]}', memory, args, controls, mask, weigh)]
    state, raw = chooser.fresh_state(index)
    return [MACHINE.home(f'{kind} {index} {args[0]}', memory, args)
            for _, memory, args, _ in chooser.prepared_contexts(MACHINE, index, state, raw)]


def scoped_branches(machine):
    listing = machine.listing
    targets = [machine.native.u32(0x4826DF + 4 * i) for i in range(36)]
    ordered = sorted(set(targets))
    ranges = [(START, 0x480D06), (0x4826BF, STOP)]
    for low, high in zip(ordered, ordered[1:]):
        if any(item <= 36 and targets[item - 1] == low for item in HOME_ITEMS):
            ranges.append((low, high))
    return {(address, way) for address, ways in listing.branches.items()
            if any(lo <= address < hi for lo, hi in ranges) for way in ways}


def race(args):
    """The contexts with the chooser's local -0x54 at 1 and 2, in a file of their own."""
    with multiprocessing.Pool(args.jobs, initializer=start_worker) as pool:
        batches = pool.map(job, [('space', index) for index in range(1000, 1600)], chunksize=4)
    lines = [line for batch in batches for kind, line, *_ in batch if kind == 'space']
    text = ('# Native ToT 1.1 home improvement points in a space race: label | race, knows Space Flight | '
            'the fields of the other vectors.\n' + '\n'.join(lines) + '\n')
    if args.out:
        (args.out / RACE).write_text(text, encoding='utf-8')
    print(len(lines), Counter(line.split(' | ')[1] for line in lines))
    if args.check:
        same = (args.check / RACE).read_text(encoding='utf-8') == text
        print(f'{"ok" if same else "FAIL"} {RACE}')
        return int(not same)
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    target = ap.add_mutually_exclusive_group(required=True)
    target.add_argument('--out', type=Path)
    target.add_argument('--check', type=Path)
    ap.add_argument('--jobs', type=int, default=2)
    ap.add_argument('--seeds', type=int, default=160)
    ap.add_argument('--directed', type=int, default=1050)
    ap.add_argument('--race', action='store_true', help='only the contexts with a space race, 600 of them')
    args = ap.parse_args()
    if not os.environ.get('CIVTOT_HOME'):
        ap.error('CIVTOT_HOME must name the private ToT installation')
    if args.race:
        return race(args)
    specs = [('seed', index) for index in range(7100, 7100 + args.seeds)]
    specs += [('directed', index) for index in range(args.directed)]
    specs += [('weight', index) for index in range(80)]
    specs += [('space', index) for index in range(40)]
    lines, passed, points, writes = [], set(), Counter(), set()
    space_ways, counts, overridden = set(), Counter(), 0
    with multiprocessing.Pool(args.jobs, initializer=start_worker) as pool:
        for batch in pool.imap(job, specs, chunksize=4):
            for kind, line, edges, cells, substitutions in batch:
                counts[kind] += 1
                if kind == 'early':
                    continue
                if kind == 'space':
                    space_ways.update(edges)
                    continue
                lines.append(line)
                passed.update(edges)
                writes.update(cells)
                overridden += substitutions
                if kind == 'home':
                    flat = line.split(' | ')[4].split()
                    points.update(int(item) for item in flat[::4])
    native_ways = scoped_branches(chooser.Machine())
    result = '# Native ToT 1.1 home improvement inputs, points, scores and best choices.\n' + '\n'.join(lines) + '\n'
    report = {
        'edition': 'Test of Time 1.1 (civ2.bak, unpatched)',
        'executable_sha256': hashlib.sha256((Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()).hexdigest(),
        'command': 'CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_home_check.py --check docs/evidence',
        'boundary': 'Original recalculation and prefix. Retained the original improvement loop and its callees, '
                    'skipping candidate IDs owned by other slices. Directed contexts can supply carry values and '
                    'override eligibility after the call. Weight controls supply raw points and mark at 0x48276f. '
                    'The replay supplies recorded wonder answers, the separate landmass city/treaty data and '
                    'the final eligible IDs for the home loop.',
        'contexts': dict(sorted(counts.items())),
        'eligible_home_scores_by_item': dict(sorted(points.items())),
        'eligibility_answers_overridden': overridden,
        'conditional_branch_ways': [len(native_ways & passed), len(native_ways)],
        'uncovered_branch_ways': [f'{a:x}->{b:x}' for a, b in sorted(native_ways - passed)],
        'additional_branch_ways_in_space_controls': sorted(f'{a:x}->{b:x}' for a, b in (native_ways & space_ways) - passed),
        'writes_outside_stack': sorted(f'{part}:{address:x}/{size}' for part, address, size in writes),
        'vectors_sha256': hashlib.sha256(result.encode()).hexdigest(),
    }
    success = True
    for name, value in ((REPORT, json.dumps(report, indent=2) + '\n'), (VECTORS, result)):
        if args.out:
            (args.out / name).write_text(value, encoding='utf-8')
        if args.check:
            same = (args.check / name).read_text(encoding='utf-8') == value
            print(f'{"ok" if same else "FAIL"} {name}')
            success &= same
    print(json.dumps(report, indent=2))
    return int(not success)


if __name__ == '__main__':
    raise SystemExit(main())
