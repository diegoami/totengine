#!/usr/bin/env python3
"""Native evidence for the original production chooser's roles 0–5 (#119).

Enter the unit seam on authored single-map contexts. Original callees run
unmodified. Keep numeric rule inputs, caller seams, eligibility and sea
answers, candidate points, scores and outgoing best slots.
"""

import argparse
import collections
import hashlib
import json
import multiprocessing
import os
from pathlib import Path
import random
import struct
import tempfile

import unicorn
from unicorn import x86_const as ux

import edition_world_check as worlds
import original_production_check as production

ENTRY, NEXT, RETURN = 0x484a01, 0x485fba, 0x4862e9
ASKED, COUNT = 0x484aa7, 0x484f3b
SEAMS = (0x4853f1, 0x48566c, 0x485aa5, 0x485be9, 0x485f02)
CHOICE = (0x58, 0x2c, 0x28c, 0x2b8)
CITY, CIV, TYPES, REGIONS = 0x5fd150, 0x5f68a0, 0x5f4700, 0x61bca8
LAND, OWNER, LEADING_HUMAN = 1, 2, 1
TYPES_COUNT, CONTEXTS = 80, 1536
KNOWN = (3, 5, 16, 17, 18, 19, 43)
HEADER = '# Unit production scores and caller seams, unpatched ToT 1.1, v1\n'


def civ_addr(civ):
    return CIV + 3348 * civ


def flatten(rows):
    return [cell for row in rows for cell in row]


def render(number, groups):
    return ' | '.join([f'U{number:04d}', *(' '.join(str(int(cell)) for cell in group) for group in groups)]) + '\n'


class SyntheticWorld(worlds.World):
    def __init__(self, native, layout):
        self.tot = native
        self.where, self.advanced, self.maps, self.active_map = layout


class Probe(production.Machine):
    def __init__(self, layout):
        super().__init__()
        self.world = SyntheticWorld(self.native, layout)
        self.capturing = False
        self.candidate_seams = {address: i for i, address in enumerate(SEAMS)}
        for address in (ASKED, COUNT, RETURN):
            self.uc.hook_add(unicorn.UC_HOOK_CODE, self._code, None, address, address)
        self.uc.ctl_flush_tb()

    def _at(self, uc, address):
        super()._at(uc, address)
        if not self.capturing:
            return
        if address in (NEXT, RETURN):
            self.stopped = address
            uc.emu_stop()
        elif address == ASKED:
            uid = self.local(0xf8)
            allowed = int(production.s32(uc.reg_read(ux.UC_X86_REG_EAX)) != 0)
            self.asked.append((uid, allowed))
            if allowed:
                self.candidates[uid] = [False, *(None for _ in SEAMS)]
        elif address == COUNT:
            self.candidates[self.local(0xf8)][0] = True
        elif address in self.candidate_seams:
            self.candidates[self.local(0xf8)][1 + self.candidate_seams[address]] = self.local(0x18)

    def byte(self, address):
        return self.native.get(address, '<B')

    def signed(self, address):
        return self.native.get(address, '<b')

    def word(self, address):
        return self.native.get(address, '<h')

    def dword(self, address):
        return self.native.get(address, '<I')

    def helper(self, address, *args):
        """Accessor results taken before entering the traced scoring seam."""
        sp = production.STACK + 0x17000 - 4 * len(args)
        self.uc.mem_write(sp, struct.pack('<' + 'I' * (1 + len(args)), production.SENTINEL,
                                           *(a & 0xffffffff for a in args)))
        self.uc.reg_write(ux.UC_X86_REG_ESP, sp)
        self.uc.reg_write(ux.UC_X86_REG_EBP, production.STACK + 0x1f000)
        self.mode, self.stopped, self.errors, self.draws = 'off', None, [], []
        self.supply, self.supplied, self.part = None, None, 'accessor'
        self.uc.emu_start(address, production.SENTINEL)
        at = self.uc.reg_read(ux.UC_X86_REG_EIP)
        if self.errors or at != production.SENTINEL:
            raise RuntimeError(f'accessor {address:x} stopped at {at:x}: {self.errors}')
        return production.s32(self.uc.reg_read(ux.UC_X86_REG_EAX))

    def unit_segment(self, memory, locals_):
        self.restore(memory)
        self.asked, self.candidates = [], {}
        self.capturing, self.spy = True, set()
        self._begin(bytes(0x20000), (0,), 'whole', None, None)
        self.uc.reg_write(ux.UC_X86_REG_EBP, self.ebp)
        self.uc.reg_write(ux.UC_X86_REG_ESP, self.ebp - production.FRAME - production.SAVED)
        for offset, value in locals_.items():
            self.native.put(self.ebp - offset, value)
        try:
            self._go(ENTRY)
            assert self.stopped in (NEXT, RETURN)
            assert not self.draws, self.draws
            assert not self.spy, self.spy
            return self.edges
        finally:
            self.capturing, self.spy = False, None

    def row(self, number):
        state, raw, locals_, cached, active_slots = authored(number)
        self.build(state, raw)
        self.helper(production.RECALCULATE, 0, 1)
        assert self.helper(0x55376f) == 0
        for key, value in cached.items():
            self.native.put(production.TOTALS[key], value)
        get = self.native.get
        civ = civ_addr(OWNER)
        known = [int(self.helper(0x49c820, OWNER, self.signed(TYPES + 40 * i + 19)) != 0) for i in KNOWN]
        sea_id = self.helper(0x4359f9, 0, 0, 0)
        sea_touches = self.helper(0x570ebc, sea_id) if 0 < (sea_id & 63) < 63 else 0
        sea_tiles = self.word(REGIONS + 40 * sea_id + 4) if 0 <= sea_id < 255 else 0
        pyramids = int(self.helper(0x444a61, OWNER, 0) != 0)
        if locals_[0x26c] is None:
            locals_[0x26c] = (get(production.TOTALS['food']) - self.signed(CITY + 11) * self.byte(0x5f5eba)
                              - get(production.TOTALS['settlers']) * get(production.TOTALS['settler_food']))
        memory = self.memory()
        building_bits = int.from_bytes(self.uc.mem_read(CITY + 54, 5), 'little')
        city = [self.signed(CITY + 11), self.dword(CITY + 6), building_bits, pyramids]
        land = [self.byte(0x5f7270 + 3348 * OWNER + LAND), self.byte(0x5f6e70 + 3348 * OWNER + LAND),
                self.word(0x5f6a70 + 3348 * OWNER + 2 * LAND) & 0xffff, self.word(REGIONS + 40 * LAND),
                self.byte(0x5f7170 + 3348 * OWNER + LAND), locals_[0xb0], locals_[0x30], locals_[0x104]]
        defense = [locals_[offset] for offset in (0x80, 0x2b0, 0x38, 0xd8)]
        economy = [locals_[0x26c], *(get(production.TOTALS[key]) for key in ('settler_food', 'settlers', 'shields',
                                                                            'support', 'supported_units'))]
        leader = [self.signed(0x606f48 + 60 * self.word(civ + 14) + col) for col in range(3)]
        leading = civ_addr(LEADING_HUMAN)
        opponent_air = [*(self.byte(leading + (0x5f6980 - CIV) + i) for i in (28, 29, 31, 41)),
                        int(bool(self.byte(civ + (0x5f68c8 - CIV) + 4 * LEADING_HUMAN) & 4))]
        options = [self.word(civ + 110), locals_[0x128], locals_[0x124], locals_[0x4c], self.byte(civ + 29),
                   int(bool(self.byte(0x60765b) & (1 << OWNER))), int(get(0x5d5668) != 0), int(bool(self.byte(civ) & 2)),
                   self.byte(0x607782), int(bool(self.word(0x607638) & 0x10)), int(bool(self.word(0x607640) & 4)),
                   self.byte(0x5f5eb8)]
        choices = [locals_[offset] for offset in CHOICE]
        types, counts = [], []
        for i in active_slots:
            t = TYPES + 40 * i
            types.append([i, *(self.signed(t + field) for field in (18, 9, 12, 13, 10, 16, 14, 15)), self.word(t + 4) & 0xffff])
        for i in range(TYPES_COUNT):
            count = [locals_.get(0x268 - 4 * i, 0), locals_.get(0x3f8 - 4 * i, 0),
                     self.byte(civ + (0x5f6a20 - CIV) + i), self.byte(civ + (0x5f6980 - CIV) + i)]
            if any(count):
                counts.append([i, *count])
        edges = self.unit_segment(memory, locals_)
        for address in (production.OWN_STATE, production.RAND_STATE):
            assert self.dword(address) == struct.unpack_from('<I', memory[0], address - production.DATA)[0]
        final = [self.local(offset) for offset in CHOICE] + [int(self.stopped == RETURN)]
        traces = []
        for i, (counting, *points) in self.candidates.items():
            mask = int(counting) | sum(1 << (stage + 1) for stage, point in enumerate(points) if point is not None)
            traces.append([i, mask, *(point for point in points if point is not None)])
        groups = [city + land + defense + economy + leader + [sea_id, sea_touches, sea_tiles] + opponent_air + known + choices + options,
                  [len(types), *flatten(types)], [len(counts), *flatten(counts)], [len(self.asked), *flatten(self.asked)],
                  [len(traces), *flatten(traces)], final]
        stats = ['ceiling'] if final[-1] else []
        if final[-1] and choices[0] == 999:
            stats.append('capitalization')
        if final[0] != choices[0]:
            stats.append('changed-choice')
        if final[2] != choices[2]:
            stats.append('changed-best-unit')
        if final[0] != choices[0] and final[1] >= choices[1] and not final[-1]:
            stats.append('defence-override')
        return render(number, groups), edges, stats, sum(bool(mask & 0x20) for _, mask, *_ in traces)


def authored(number):
    rng = random.Random(f'production unit scoring {number}')
    state = worlds.random_state(rng, cities=3, units=0)
    mode = number % 96
    state['tiles'] = bytearray((1, 0, 0, LAND, 0xff, 0xf0)) * (worlds.WIDTH // 2 * worlds.HEIGHT)
    positions = ((12, 10), (6, 8), (18, 16))
    built = (1 << 3 if mode % 4 == 2 else 0) | (1 << 32 if mode % 5 == 3 else 0) | (1 << 34 if mode % 6 == 3 else 0)
    city_size = rng.choice((2, 3, 4, 6, 9, 12)) if mode != 19 else 1
    sea = 0 if mode in (24, 64) else 63 if mode in (25, 65) else 2
    sea_tiles = 47 if mode in (26, 66) else 48 if mode in (27, 67) else rng.choice((20, 48, 80))
    touching = 1 if mode in (26, 27, 66, 67) else rng.choice((1, 2, 2, 3))
    flags = 0x200080 if mode not in (28, 68) else 0
    if mode % 9 == 2:
        flags |= 1
    for slot, (city, (x, y)) in enumerate(zip(state['cities'], positions, strict=True)):
        owner = OWNER if slot < 2 else LEADING_HUMAN
        city.update(city_x=x, city_y=y, owner=owner, founder=owner, size=city_size, city_flags=flags,
                    buildings={b: (built >> (b * 8)) & 255 for b in range(5)}, worked=0,
                    production=-3, city_id=slot + 1)
        at = worlds.tile_index(x, y)
        state['tiles'][at:at + 6] = bytes((1, 0x12, 0, LAND, 0xff, (owner << 4) | 8))
    if sea:
        for x, y in ((13, 9), (14, 10), (13, 11), (12, 12)):
            at = worlds.tile_index(x, y)
            state['tiles'][at:at + 6] = bytes((10, 0, 0, sea, 0xff, 0xf0))
    humans = 6 if mode % 6 == 0 or mode in (12, 13, 14, 15, 70, 71, 72) else 2
    military = 512 if mode == 0 else 513 if mode == 1 else rng.choice((4, 20, 68, 160, 511))
    own_units = 120 if mode % 8 == 3 else 119 if mode % 8 == 4 else rng.choice((6, 10, 22, 38, 102, 119))
    policies = (0, 1, 2, 3, 4, 5)
    policy = rng.choice(policies)
    if mode in (26, 27, 28, 59, 66, 67, 68, 89):
        policy = 4
    support_boundary = mode in (29, 77)
    if support_boundary:
        policy = 5 if mode == 29 else 3
    land_cities = rng.choice((1, 2, 3, 4, 6, 9, 14))
    regional_military = rng.choice((0, 3, 4, 7, 8, 24))
    if mode in (24, 25, 26, 27, 28, 64, 65, 66, 67, 68):
        regional_military, land_cities = 24, 3
    government = rng.randrange(7)
    if mode in (30, 31, 32, 33):
        government = mode - 28
    treaty = 4 if mode % 5 == 3 else 0
    known_types = {i: rng.randrange(3) == 0 for i in KNOWN}
    if mode in (12, 13, 14, 15, 70, 71, 72):
        known_types[(3, 5, 16, 17, 18, 19, 43)[(12, 13, 14, 15, 70, 71, 72).index(mode)]] = True
    enabled_advance = {58, *(10 + i for i, known in known_types.items() if known)}
    gov_bits = {b: sum(1 << (i % 8) for i in enabled_advance if i // 8 == b) for b in range(13)}
    state['civs'][OWNER].update(government=government, advances=gov_bits, units_total=military,
                                cities_total=3, civ_flags=2 if mode % 4 == 1 else 0,
                                treaty={i: treaty if i == LEADING_HUMAN else 0 for i in worlds.CIVS},
                                region_flags={LAND: policy}, region_policy={LAND: 16 if mode % 3 == 0 else 0},
                                region_military={LAND: regional_military}, region_cities={LAND: land_cities})
    state['civs'][LEADING_HUMAN]['types_active'] = {i: rng.randrange(6) for i in (28, 29, 31, 41)}
    state['leaders'] = [{'trait_aggression': rng.choice((-1, 0, 1)), 'trait_expansion': rng.choice((-1, 0, 1)),
                         'trait_civilization': rng.choice((-1, 0, 1))} for _ in worlds.CIVS]
    wonders = [-1] * 28
    if mode % 7 == 2:
        wonders[0] = 0
    if mode % 5 not in (0, 1):
        wonders[23] = 0
    state['world'].update(humans=humans, current_civ=OWNER, living=0xff, autoplay=1, best_human_rank=LEADING_HUMAN,
                          options=0x10 if mode % 3 != 0 else 0, game_flags=4 if mode % 5 == 1 else 0,
                          expires=[-1] * 28, wonder_city=wonders)
    # The table is synthetic. Slots that carry a special rule remain addressable.
    candidates = {
        0: (5, 0), 1: (5, 0), 2: (1, 0), 4: (0, 0), 5: (0, 0), 6: (0, 0), 7: (1, 0),
        9: (1, 0), 10: (1, 0), 12: (1, 0), 13: (0, 1), 14: (1, 1), 15: (0, 0),
        16: (0, 0), 17: (0, 0), 18: (0, 0), 19: (0, 0), 21: (0, 0), 26: (2, 1),
        27: (3, 1), 30: (3, 1), 35: (2, 2), 42: (0, 0), 43: (4, 2), 44: (4, 1),
        46: (6, 0), 49: (7, 0), 53: (2, 2), 57: (5, 1), 64: (1, 0), 79: (1, 0),
    }
    state['types'] += [dict(state['types'][i]) for i in range(TYPES_COUNT - len(state['types']))]
    for i, record in enumerate(state['types']):
        role, domain = candidates.get(i, (7, 0))
        record.update(type_role=role, type_domain=domain, type_advance=-2 if i not in candidates else -1,
                      type_attack=0 if role == 5 or i in (6, 21) else 99 if i == 26 else rng.randrange(1, 11),
                      type_defense=0 if role == 5 and mode % 4 == 1 else rng.randrange(1, 10),
                      type_moves=rng.choice((3, 3, 3, 6, 9, 12)), type_hits=rng.choice((10, 20, 40)),
                      type_fire=rng.choice((1, 2, 3, 4)), type_obsolete=-1, type_cost=rng.randrange(1, 32),
                      type_flags_high=(1 if i == 26 else 0) | (4 if mode % 5 == 2 else 0)
                      | (0x40 if i in (13, 26, 30) else 0))
        if i in KNOWN:
            record['type_advance'] = 10 + i
        if i == 64 and mode % 5 == 0:
            record['type_advance'] = -2
        if i == 79 and mode % 3 == 1:
            record['type_obsolete'] = 58
        if i in (5, 16, 17, 18, 19, 43) and mode % 11 == 0:
            enabled_advance.add(10 + i)
    state['civs'][OWNER]['advances'] = {b: sum(1 << (i % 8) for i in enabled_advance if i // 8 == b) for b in range(13)}
    raw = [(0x659248, 'i', -1), (0x60771e, 'B', 0), (0x607782, 'B', 2 if mode % 3 == 1 else 0),
           (0x5d5668, 'i', int(mode % 6 in (0, 1))), (REGIONS + 40 * LAND, 'h', rng.choice((1, 199, 200, 201, 399, 450))),
           (REGIONS + 40 * sea + 4, 'h', sea_tiles)]
    if sea:
        raw += [(REGIONS + 40 * i + 7 + sea // 8, 'B', 1 << (sea % 8)) for i in range(1, touching + 1)]
    shortage = rng.choice((0, 0, 0, 0, 1, 2))
    mood = rng.choice((0, 0, 1, 2))
    serious = 2 if shortage == 2 else rng.randrange(2) if shortage == 1 else 0
    if mode in (24, 25, 26, 27, 28, 64, 65, 66, 67, 68):
        shortage, serious = 0, 0
    if support_boundary:
        shortage, serious = 0, 0
    if mode >= 88:
        shortage, serious, mood = (2, 2, 1) if mode < 92 else (1, 1, 1)
    at_war = int(not support_boundary and (policy <= 1 or mode % 4 == 1))
    choice = 999 if mode == 0 else -rng.choice((3, 11, 40)) if mode % 3 != 1 else 5
    choice_score = rng.choice((-12, 0, 4, 75, 120, 999)) if mode < 88 else -4000
    best = [choice, choice_score, 999 if mode % 5 else 7, rng.choice((-4, 0, 5, 500, 999))]
    if mode == 1:
        best[0] = 6
    locals_ = {0x3fc: OWNER, 0x100: LAND, 0xfc: policy, 0xb0: at_war, 0x30: mode % 4 == 1,
               0x80: shortage, 0x2b0: serious, 0xd8: mood, 0x38: rng.randrange(9),
               0x104: rng.choice((0, 1, 2)), 0x128: own_units, 0x124: rng.choice((0, 1, 2)),
               0x4c: rng.choice((0, 1, 2)), 0x26c: rng.choice((None, -1, 0, 1, 2, 3, 6)),
               **dict(zip(CHOICE, best, strict=True))}
    cached = {} if mode % 8 == 7 else {'settler_food': rng.choice((0, 1, 2)), 'settlers': rng.choice((0, 0, 1, 2, 4)),
                 'shields': rng.choice((0, 1, 2, 6, 10, 16)), 'support': rng.choice((0, 1, 2, 5)),
                 'supported_units': rng.choice((0, 1, 3, 6, 10))}
    if support_boundary:
        # With the civ flag set, equality still doubles the score in peace.
        cached.update(shields=6, support=2, supported_units=6)
    local_queue, local_present = {}, {}
    global_queue, global_active = {}, {}
    for i in range(TYPES_COUNT):
        present = rng.choice((0, 0, 0, 1, 2, 4)) if i in candidates else 0
        queued = rng.choice((0, 0, 0, 1, 2)) if i in candidates else 0
        active = present + (rng.choice((0, 0, 1, 2)) if i in candidates else 0)
        worldwide = queued + (rng.choice((0, 0, 1)) if i in candidates else 0)
        if i in (0, 1) and mode % 7 == 0:
            present = queued = active = worldwide = 0
        if i in (35, 43, 53) and mode in (24, 25, 26, 27, 28, 64, 65, 66, 67, 68):
            active, worldwide = 0, 1
        local_queue[i], local_present[i], global_queue[i], global_active[i] = queued, present, worldwide, active
        locals_[0x268 - 4 * i], locals_[0x3f8 - 4 * i] = queued, present
    state['civs'][OWNER]['types_active'] = global_active
    state['civs'][OWNER]['types_queued'] = global_queue
    return state, raw, locals_, cached, sorted(candidates)


def initializer(layout):
    global PROBE
    PROBE = Probe(layout)


def run_job(number):
    return PROBE.row(number)


def evidence(output):
    binary = Path(os.environ['CIVTOT_HOME'], 'civ2.bak')
    native = production.pairing.Native(str(binary), 'tot')
    world = production.World(native)
    layout = world.where, world.advanced, world.maps, world.active_map
    with multiprocessing.Pool(min(os.cpu_count() or 1, 2), initializer=initializer, initargs=(layout,)) as pool:
        rows = list(pool.imap(run_job, range(CONTEXTS), chunksize=8))
    vectors = (HEADER + ''.join(row[0] for row in rows)).encode()
    assert len(vectors) < 6_000_000
    ways = set().union(*(row[1] for row in rows))
    listing = production.Listing(native)
    all_ways = {(address, target) for address, targets in listing.branches.items() if ENTRY <= address < NEXT
                for target in targets}
    starts = (ENTRY, 0x484f3b, *SEAMS, NEXT)
    coverage = {}
    for start, end in zip(starts[:-1], starts[1:], strict=True):
        possible = {edge for edge in all_ways if start <= edge[0] < end}
        coverage[f'{start:x}..{end:x}'] = [len(possible & ways), len(possible)]
    report = {
        'edition': 'Test of Time 1.1 (civ2.bak, unpatched)',
        'executable_sha256': hashlib.sha256(binary.read_bytes()).hexdigest(),
        'command': 'CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_units_check.py --check docs/evidence',
        'contexts': CONTEXTS,
        'scored_candidates': sum(row[3] for row in rows),
        'outcomes': dict(sorted(collections.Counter(stat for row in rows for stat in row[2]).items())),
        'branch_ways_total': [len(ways & all_ways), len(all_ways)],
        'branch_ways_by_seam': coverage,
        'uncovered_branch_ways': [f'{a:x}->{b:x}' for a, b in sorted(all_ways - ways)],
        'writes_outside_stack': [],
        'vectors_sha256': hashlib.sha256(vectors).hexdigest(),
        'boundary': ('Author-created single-map worlds with original recalculation and optional seam controls. '
                     'Unit eligibility and the other original scoring callees run unmodified. '
                     'The replay supplies their native answers and the caller\'s census, choice and situation fields.'),
    }
    output.mkdir(parents=True, exist_ok=True)
    (output / 'original-production-units-vectors.txt').write_bytes(vectors)
    (output / 'original-production-units.json').write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(report, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--out', type=Path)
    mode.add_argument('--check', type=Path)
    options = parser.parse_args()
    if options.out:
        evidence(options.out)
        return
    with tempfile.TemporaryDirectory() as temp:
        at = Path(temp)
        evidence(at)
        for path in sorted(at.iterdir()):
            if path.read_bytes() != (options.check / path.name).read_bytes():
                raise SystemExit(f'changed {path.name}')
            print(f'ok {path.name}')


if __name__ == '__main__':
    main()
