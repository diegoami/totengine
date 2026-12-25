#!/usr/bin/env python3
"""Observe the original production wrapper's application of the choice (#119).

The original 1,374 survey calls run with their original chooser and are
compared to the existing model. Supported runs and directed synthetic runs
also retain oracle vectors for the Rust wrapper. Directed chooser responses
are supplied at its entry. Presentation calls are recorded without a window.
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

import capstone
import unicorn
from unicorn import x86_const as ux

import edition_world_check as worlds
import original_production_check as production

WRAPPER = production.WRAPPER
WORK = 0x434e75
CITY, CIV, COUNTS = 0x5fd150, 0x5f68a0, 0x5f6a20
NOTICES, WONDERS, COSTS = 0x5e6e90, 0x607736, 0x5f6684
DISPLAY = {0x43528d: 0, 0x435444: 1, 0x435748: 2}
STORES = {0x434ec5: 1, 0x4350a4: 1, 0x43559e: 1, 0x434edd: 0, 0x435353: 0,
          0x4351ea: 2, 0x43568b: 2}
UI = {**production.WINDOW, 0x41f4b8: 0, 0x42f8d0: 4, 0x5590e8: 12, 0x5590c4: 4, 0x409580: 4}
HEADER = '# Native Test of Time production wrapper inputs and ordered effects v1\n'
DIRECTED = 640
AUTHORED_CHOOSER = 160


def city_address(slot):
    return CITY + 92 * slot


def civ_address(civ):
    return CIV + 3348 * civ


def flatten(rows):
    return [cell for row in rows for cell in row]


def render(name, groups):
    return ' | '.join([name, *(' '.join(str(int(cell)) for cell in group) for group in groups)]) + '\n'


class SyntheticWorld(worlds.World):
    def __init__(self, native, layout):
        self.tot = native
        self.where, self.advanced, self.maps, self.active_map = layout


class Probe(production.Machine):
    def __init__(self, layout):
        super().__init__()
        self.world = SyntheticWorld(self.native, layout)
        self.capture = None
        self.wrapper_code = {i.address: i for i in self.native.function(WRAPPER)}
        self.branch_targets = {}
        for address, ins in self.wrapper_code.items():
            if ins.group(capstone.CS_GRP_JUMP) and ins.mnemonic != 'jmp':
                self.branch_targets[address] = (address + ins.size, ins.operands[0].imm)
        self.terminators = {}
        for address in (WORK, 0x43562d, 0x435632, *DISPLAY, *UI):
            self.uc.hook_add(unicorn.UC_HOOK_CODE, self._code, None, address, address)
        self.uc.hook_add(unicorn.UC_HOOK_BLOCK, self._wrapper_block, None, WRAPPER, 0x4357eb)
        self.uc.hook_add(unicorn.UC_HOOK_MEM_WRITE, self._wrapper_write, None, NOTICES, 0x6077ff)
        self.uc.ctl_flush_tb()

    def _wrapper_block(self, _uc, address, _size, _data):
        if self.capture is None:
            return
        prev = self.previous_wrapper_block
        self.previous_wrapper_block = address
        if prev is None:
            return
        if prev not in self.terminators:
            pointer = prev
            transfer = None
            while pointer in self.wrapper_code:
                ins = self.wrapper_code[pointer]
                if pointer in self.branch_targets:
                    transfer = pointer
                    break
                if ins.group(capstone.CS_GRP_JUMP) or ins.mnemonic in ('call', 'ret'):
                    break
                pointer += ins.size
            self.terminators[prev] = transfer
        transfer = self.terminators[prev]
        if transfer is not None and address in self.branch_targets[transfer]:
            self.wrapper_edges.add((transfer, address))

    def _wrapper_write(self, uc, _access, address, size, value, _data):
        if self.capture is None:
            return
        origin = uc.reg_read(ux.UC_X86_REG_EIP)
        effect = STORES.get(origin)
        if effect is None:
            return
        if effect in (0, 1):
            slot, offset = divmod(address - CITY, 92)
            assert (offset, size) == ((59, 1) if effect == 0 else (30, 2))
            modulus = 1 << (size * 8)
            value = (value + modulus // 2) % modulus - modulus // 2
            self.capture['effects'].append([effect, slot, value])
        else:
            owner, wonder = divmod(address - NOTICES, 28)
            assert size == 1 and owner == self.capture['owner']
            self.capture['effects'].append([2, wonder, value & 0xff])

    def _at(self, uc, address):
        super()._at(uc, address)
        capture = self.capture
        if capture is None:
            return
        if address == production.CHOOSER:
            capture['counts_at_choice'] = self.counts(capture['owner'])
            if capture['supplied'] is not None:
                self.return_from_call(uc, capture['supplied'])
        elif address == WORK:
            apply_frame = uc.reg_read(ux.UC_X86_REG_EBP)
            capture['answer'] = self.native.get(apply_frame + 12)
            capture['application'] = self.memory()
        elif address == 0x43562d:
            sp = uc.reg_read(ux.UC_X86_REG_ESP)
            capture['wonder_queries'].append([self.native.get(sp), self.native.get(sp + 4)])
        elif address == 0x435632:
            active = int(production.s32(uc.reg_read(ux.UC_X86_REG_EAX)) != 0)
            capture['wonder_queries'][-1].append(active)
        elif address in DISPLAY:
            old = -capture['old'] - 40 if capture['old'] <= -40 else -1
            now = -self.native.get(city_address(capture['city']) + 59, '<b') - 40
            kind = DISPLAY[address]
            capture['effects'].append([3, kind, now if kind in (0, 1) else old, old if kind == 1 else -1])
        if address in UI:
            self.return_from_call(uc, 0, UI[address])

    def return_from_call(self, uc, value, purge=0):
        sp = uc.reg_read(ux.UC_X86_REG_ESP)
        uc.reg_write(ux.UC_X86_REG_EAX, value & 0xffffffff)
        uc.reg_write(ux.UC_X86_REG_EIP, self.native.get(sp, '<I'))
        uc.reg_write(ux.UC_X86_REG_ESP, sp + 4 + purge)

    def counts(self, owner):
        return list(self.uc.mem_read(COUNTS + 3348 * owner, 80))

    def space_race(self, memory):
        return self.whole(memory, (), routine=0x55376f)['answer'] != 0

    def run_wrapper(self, name, memory, city, request, race, supplied=None, baseline=False):
        old_mem = production.Memory(memory[0])
        rec = city_address(city)
        old, owner = old_mem.get(rec + 59, 'b'), old_mem.get(rec + 10, 'B')
        self.capture = {'owner': owner, 'old': old, 'city': city, 'supplied': supplied, 'effects': [], 'wonder_queries': []}
        self.previous_wrapper_block, self.wrapper_edges = None, set()
        try:
            out = self.whole(memory, (city, request), routine=WRAPPER)
            capture = self.capture
        finally:
            self.capture = None
        answer = capture['answer']
        before, after = production.Memory(capture['application'][0]), production.Memory(out['after'][0])
        humans = old_mem.get(0x60765b, 'B')
        if baseline:
            # Keep the existing model comparison as a regression over all old runs.
            queries = iter(capture['wonder_queries'])
            def has_wonder(civ, wonder):
                actual_civ, actual_wonder, active = next(queries)
                assert (civ, wonder) == (actual_civ, actual_wonder), name
                return active
            production.wrapper_model(before, city, answer, old, has_wonder)
            assert next(queries, None) is None, name
            assert bytes(before.data) == out['after'][0] and capture['application'][1] == out['after'][1], name
            before = production.Memory(capture['application'][0])
        human = humans >> owner & 1
        if race:
            return None, self.wrapper_edges, 'space-race', ()
        if -38 <= old <= -36:
            return None, self.wrapper_edges, 'spaceship-production', ()
        if human and request >= 99:
            return None, self.wrapper_edges, 'human-chooser', ()
        if -38 <= answer <= -36:
            return None, self.wrapper_edges, 'spaceship-production', ()
        if not (-67 <= old < 80 and (answer >= 99 or -67 <= answer < 80)):
            return None, self.wrapper_edges, 'opaque-production', ()

        ncity = old_mem.get(0x607668, 'h')
        city_rows = []
        for slot in range(ncity):
            r = city_address(slot)
            fields = ((86, 'I'), (10, 'B'), (59, 'b'), (30, 'h'))
            city_row = [old_mem.get(r + offset, fmt) for offset, fmt in fields]
            assert city_row == [before.get(r + offset, fmt) for offset, fmt in fields], (name, slot)
            city_rows.append([int(city_row[0] != 0), *city_row[1:]])
        counts = [old_mem.get(COUNTS + 3348 * owner + i, 'B') for i in range(80)]
        at_application = [before.get(COUNTS + 3348 * owner + i, 'B') for i in range(80)]
        count_after = [after.get(COUNTS + 3348 * owner + i, 'B') for i in range(80)]
        count_at_choice = capture.get('counts_at_choice', [])
        assert (len(count_at_choice) == 80) == (request >= 99), name
        if count_at_choice:
            assert count_at_choice == at_application, name
        places = [before.get(WONDERS + 2 * i, 'h') for i in range(28)]
        notices = [before.get(NOTICES + 28 * owner + i, 'B') for i in range(28)]
        costs = [before.get(COSTS + 8 * (40 + i), 'B') for i in range(28)]
        groups = [before.get(civ_address(civ) + 31 + group, 'B') for civ in range(8) for group in range(4)]
        switch_kind = 0 if not human else 1 if before.get(0x5d50d0, 'I') else 2
        switch_data = [before.get(0x653824, 'i'), before.get(0x6537a8, 'h'), before.get(0x5f5eca, 'B')]
        if switch_kind != 2:
            switch_data = [0, 0, 0]
        assert switch_kind != 2 or 0 <= switch_data[0] <= 2, name
        common = [city, request, answer, humans, before.get(0x607658, 'B'), int(before.get(0x6031b8, 'h') != 0),
                  switch_kind, *switch_data]
        queries = capture['wonder_queries']
        effects = capture['effects']
        assert len(queries) <= 1
        # Every production, shield and notice write must account for the original's final state.
        for kind, idx, *values in effects:
            if kind == 0:
                city_rows[idx][2] = values[0]
            elif kind == 1:
                city_rows[idx][3] = values[0]
        assert all(city_rows[slot][2:] == [after.get(city_address(slot) + 59, 'b'),
                                          after.get(city_address(slot) + 30, 'h')]
                   for slot in range(ncity)), name
        original_cities = [[int(old_mem.get(city_address(slot) + 86, 'I') != 0),
                            old_mem.get(city_address(slot) + 10, 'B'), old_mem.get(city_address(slot) + 59, 'b'),
                            old_mem.get(city_address(slot) + 30, 'h')] for slot in range(ncity)]
        projected_notices = notices.copy()
        for kind, idx, *values in effects:
            if kind == 2:
                projected_notices[idx] = values[0]
        assert projected_notices == [after.get(NOTICES + 28 * owner + i, 'B') for i in range(28)], name
        stats = ['true-chooser' if request >= 99 and supplied is None
                 else 'supplied-chooser' if request >= 99 else 'explicit']
        if answer >= 99:
            stats.append('keep')
        if queries:
            stats.append('wonder-active-query')
        for effect in effects:
            if effect[0] == 3:
                stats.append(('started-notice', 'switched-notice', 'abandoned-notice')[effect[1]])
            elif effect[0] == 0 and effect[1] != city:
                stats.append('following-city')
            elif effect[0] == 2:
                stats.append('notice-flag-write')
        row = render(name, [common, [ncity, *flatten(original_cities)], counts, places + notices + costs + groups,
                            [int(bool(count_at_choice)), *count_at_choice], [len(queries), *flatten(queries)],
                            [after.get(rec + 59, 'b'), *count_after], [len(effects), *flatten(effects)]])
        return row, self.wrapper_edges, None, stats


def authored(number, genuine=False):
    rng = random.Random(f'production wrapper {number}')
    state = worlds.random_state(rng, cities=6, units=0)
    mode, repeat = number % 32, number // 32
    city, owner = repeat % 6, 2
    human = mode in (22, 23, 24, 25, 26, 27, 28, 29)
    humans = 6 if human else (3 if mode == 20 else 2 if repeat % 5 == 0 else 0)
    autoplay = repeat % 4 == 0
    old, new, stock = (2, 4, 9)
    supplied = None
    if mode == 0:
        old, new, supplied = 0, 99, 99 if repeat % 2 == 0 else 124
    elif mode == 1:
        old, new, supplied = 79, 0, 0
    elif mode == 2:
        if repeat % 2:
            old, new = 7, 7
        else:
            old, new, stock, humans = -40, -40, 0, 0
    elif mode in (3, 4):
        old, new, stock = -3, -40, 13 if mode == 3 else -13
    elif mode == 5:
        old, new, stock = 12, -67, -1
    elif mode in (6, 7, 8, 9, 10, 11):
        old, new, stock = -40, -41, 12
    elif mode in (12, 13, 14, 15, 16, 17):
        old, new, stock = -45, -1, 30
    elif mode in (18, 19, 20, 21):
        old, new, stock = -1, -54, 0
    elif mode == 22:
        old, new = 0, -39
    elif mode == 23:
        old, new = -40, 79
    elif mode == 24:
        old, new = -45, -67
    elif mode == 25:
        old, new = -7, -39
    elif mode == 26:
        old, new = -35, 3
    elif mode == 27:
        old, new = 3, 3
    elif mode == 28:
        old, new = -5, -49
    elif mode == 29:
        old, new = -5, 0
    elif mode == 30:
        old, new, supplied = -50, -67, -67
    elif mode == 31:
        old, new, supplied = -42, 4, 4
    base_item = -39 if mode == 22 else old
    places = [-1] * 28
    groups = [[0] * 4 for _ in range(8)]
    peers = [slot for slot in range(6) if slot != city]
    for i, record in enumerate(state['cities']):
        pov = owner if i == city or i in peers[:3] else 1
        record.update(owner=pov, founder=pov, production=old if i == city else -8,
                      shield_box=stock if i == city else 10 + i, city_id=i + 1)
    if mode in (6, 7, 9, 10, 13, 15):
        for slot in peers[:2]:
            state['cities'][slot]['production'] = old
    if mode == 9:
        state['cities'][peers[2]]['production'] = new
    if mode == 10:
        state['cities'][peers[1]]['city_id'] = 0
        state['cities'][peers[4]]['production'] = old
    if mode == 15:
        for slot in peers[:2]:
            state['cities'][slot]['city_id'] = 0
        state['cities'][peers[4]]['production'] = old
    if mode in (6, 9, 10):
        places[-old - 40] = -2 if mode == 6 else peers[4]
    if mode == 14:
        places[-old - 40] = city
    if mode == 16:
        places[-old - 40] = peers[0]
    if mode == 17:
        places[-old - 40] = peers[4]
    if mode in (18, 19, 20, 21):
        humans = {18: 0, 19: 10 if repeat % 2 else 2, 20: 3, 21: 2}[mode]
        if mode in (19, 20, 21):
            groups[3 if mode == 19 and repeat % 2 else 1][2] = 1
        if mode == 21:
            groups[owner][2] = 1
    if genuine:
        humans = 0
        autoplay = True
    for civ in worlds.CIVS:
        state['civs'][civ]['types_queued'] = {i: rng.choice((0, 1, 2, 255)) for i in range(80)} if civ == owner else {}
    if mode == 0:
        state['civs'][owner]['types_queued'][0] = 0
    if mode == 1:
        state['civs'][owner]['types_queued'][0] = 255
    difficulty = 0 if mode in (26, 29) else repeat % 5 + 1
    state['world'].update(autoplay=int(autoplay), humans=humans, current_civ=owner, difficulty=difficulty,
                          expires=[-1] * 28, wonder_city=places)
    state['improvements'] = [{'improvement_cost': rng.choice((10, 12, 200, 255)), 'improvement_upkeep': 0,
                              'improvement_advance': -1} for _ in range(67)]
    shield_cache = 0x12340000 | 50000 if mode == 28 else -31 if mode == 23 else 101 + repeat
    raw = [(0x659248, 'i', -1), (0x60771e, 'B', 0), (0x5d50d0, 'I', int(mode == 25)), (0x6537a8, 'i', shield_cache),
           (0x653824, 'i', production.category(base_item)), (0x5f5eca, 'B', rng.choice((0, 25, 50, 100, 255)))]
    raw += [(civ_address(civ) + 31 + group, 'B', count)
            for civ, row in enumerate(groups) for group, count in enumerate(row)]
    notice = [rng.choice((0, 0, 0, 0x80)) for _ in range(28)]
    if mode in (7, 11):
        notice[-new - 40] |= 1
    if mode == 17:
        notice[-old - 40] |= 2
    raw += [(NOTICES + 28 * owner + i, 'B', flag) for i, flag in enumerate(notice)]
    return state, raw, city, 99 if genuine or supplied is not None else new, None if genuine else supplied


def initializer(layout):
    global PROBE
    PROBE = Probe(layout)


def job(item):
    mode, number = item
    if mode == 'baseline':
        results = []
        for label, memory, args, _ in production.fresh_contexts(PROBE, number):
            city = args[0]
            old = production.Memory(memory[0]).get(city_address(city) + 59, 'b')
            race = PROBE.space_race(memory)
            for request in (99, old - 1 if old > -67 else 3, -41):
                results.append(PROBE.run_wrapper(f'{label} apply {request}', memory, city, request, race, baseline=True))
        return results
    genuine = mode == 'authored-chooser'
    state, raw, city, request, supplied = authored(number, genuine)
    memory = PROBE.build(state, raw)
    assert not PROBE.space_race(memory), (mode, number)
    return [PROBE.run_wrapper(f'{mode} {number:04d}', memory, city, request, False, supplied=supplied)]


def evidence(output):
    binary = Path(os.environ['CIVTOT_HOME'], 'civ2.bak')
    native = production.pairing.Native(str(binary), 'tot')
    world = production.World(native)
    layout = world.where, world.advanced, world.maps, world.active_map
    baseline = [('baseline', n) for n in [*range(0, production.FRESH, 5), *production.SOUGHT]]
    jobs = baseline + [('directed', n) for n in range(DIRECTED)]
    jobs += [('authored-chooser', n) for n in range(DIRECTED, DIRECTED + AUTHORED_CHOOSER)]
    with multiprocessing.Pool(min(os.cpu_count() or 1, 2), initializer=initializer, initargs=(layout,)) as pool:
        results = list(pool.imap(job, jobs, chunksize=4))
    assert sum(map(len, results[:len(baseline)])) == 1374
    rows = [row for group in results for row in group]
    retained = [row for row in rows if row[0] is not None]
    vectors = (HEADER + ''.join(row[0] for row in retained)).encode()
    assert len(vectors) < 6_000_000
    ways = set().union(*(row[1] for row in retained))
    branches = {(ins.address, target) for ins in native.function(WRAPPER)
                if ins.group(capstone.CS_GRP_JUMP) and ins.mnemonic != 'jmp'
                for target in (ins.address + ins.size, ins.operands[0].imm)}
    report = {
        'edition': 'Test of Time 1.1 (civ2.bak, unpatched)',
        'executable_sha256': hashlib.sha256(binary.read_bytes()).hexdigest(),
        'command': 'CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_wrapper_check.py --check docs/evidence',
        'baseline_native_calls': 1374,
        'baseline_model_differences': 0,
        'directed_native_calls': DIRECTED,
        'authored_native_chooser_calls': AUTHORED_CHOOSER,
        'replay_contexts': len(retained),
        'excluded_native_calls': dict(sorted(collections.Counter(row[2] for row in rows if row[2]).items())),
        'outcomes': dict(sorted(collections.Counter(stat for row in retained for stat in row[3]).items())),
        'branch_ways': [len(branches & ways), len(branches)],
        'uncovered_branch_ways': [f'{a:x}->{b:x}' for a, b in sorted(branches - ways)],
        'vectors_sha256': hashlib.sha256(vectors).hexdigest(),
        'boundary': ('The original wrapper writes the compared fields. Baseline and authored-chooser calls run the original chooser. '
                     'Directed chooser replies are supplied. Presentation routines are recorded stubs. '
                     'The Rust replay uses oracle chooser replies and wonder-ownership answers.'),
    }
    output.mkdir(parents=True, exist_ok=True)
    (output / 'original-production-wrapper-vectors.txt').write_bytes(vectors)
    (output / 'original-production-wrapper.json').write_text(json.dumps(report, indent=2) + '\n')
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
