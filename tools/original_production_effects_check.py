#!/usr/bin/env python3
"""Replay the original production ring and post-defence effects (#119, slice 4).

Enter two chooser seams using synthetic single-map frames. The original
callees run and the original RNG advances. The harness records the notice
call without opening a window. Only numeric inputs and outputs are retained.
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

RING, CENSUS, SALES, SCORING = 0x47e704, 0x47eb86, 0x47fc61, 0x480c63
RING_CONTEXTS, EFFECT_CONTEXTS = 512, 1024
CITY, UNIT, TYPES, CIV = 0x5fd150, 0x607c58, 0x5f4700, 0x5f68a0
SALES_ORDER = ((3, 0), (26, 26), (33, 21), (11, 10))
STOPS = {RING: CENSUS, SALES: SCORING}
HOOKS = (0x47eb78, 0x4300af, 0x48020a, 0x48025d, 0x480262, 0x48049a, 0x48049f,
         0x4804b3, 0x48050e, 0x48054f, 0x4805bf)
HEADER = '# Original production effects, numeric ToT 1.1 single-map seam vectors v1\n'


def city_address(slot):
    return CITY + 92 * slot


def unit_address(slot):
    return UNIT + 40 * slot


def civ_address(owner):
    return CIV + 3348 * owner


def flatten(rows):
    return [cell for row in rows for cell in row]


class SyntheticWorld(worlds.World):
    def __init__(self, native, layout):
        self.tot = native
        self.where, self.advanced, self.maps, self.active_map = layout


class Probe(production.Machine):
    def __init__(self, layout=None):
        super().__init__()
        self.capture = None
        self.world = (production.World(self.native) if layout is None else SyntheticWorld(self.native, layout))
        self.offsets = list(zip(struct.unpack('<20b', self.native.read(0x5d1620, 20)),
                                struct.unpack('<20b', self.native.read(0x5d1650, 20)), strict=True))
        for address in HOOKS:
            self.uc.hook_add(unicorn.UC_HOOK_CODE, self._code, None, address, address)
        self.uc.ctl_flush_tb()

    def _at(self, uc, address):
        super()._at(uc, address)
        capture = self.capture
        if capture is None:
            return
        if address == capture['stop']:
            self.stopped = address
            uc.emu_stop()
            return
        sp = uc.reg_read(ux.UC_X86_REG_ESP)
        def args(count):
            return [self.native.get(sp + 4 * i) for i in range(count)]

        if address == 0x47eb78:
            capture['gift'] = args(6)
        elif address == 0x4300af and self.part == 'sales':
            _return, city, item, built = args(4)
            assert (city, built) == (0, 0)
            capture['sales'].append([item, self.native.get(civ_address(self.local(0x3fc)) + 10)])
        elif address == 0x48020a:
            capture['spend'] = args(1)[0]
        elif address == 0x48025d:
            capture['move'] = [self.local(0x270), *args(5)]
        elif address == 0x480262:
            capture['landing'] = self.coord(unit_address(capture['move'][1]))
        elif address == 0x48049a:
            capture['interceptions'].append([self.local(0x2a4), *args(2)])
        elif address == 0x48049f:
            capture['interceptions'][-1].append(production.s32(uc.reg_read(ux.UC_X86_REG_EAX)))
        elif address == 0x4804b3:
            capture['lost'] = args(2)
        elif address in (0x48050e, 0x48054f):
            capture['notice'] = 2 if address == 0x48050e else 1
        elif address == 0x4805bf:
            capture['transport_scanned'] = 1

    def byte(self, address):
        return self.native.get(address, '<B')

    def signed(self, address):
        return self.native.get(address, '<b')

    def word(self, address):
        return self.native.get(address, '<h')

    def dword(self, address):
        return self.native.get(address, '<I')

    def coord(self, addr):
        return self.word(addr), self.word(addr + 2)

    def buildings(self, slot):
        return int.from_bytes(self.uc.mem_read(city_address(slot) + 54, 5), 'little')

    def tile(self, x, y):
        return self.dword(0x5deaa8) + (y * (self.word(0x6705a0) // 2) + x // 2) * 6

    def helper(self, address, *args):
        """Query original accessors on the prepared state, before restoring it for the traced seam."""
        sp = production.STACK + 0x17000 - 4 * len(args)
        self.uc.mem_write(sp, struct.pack('<' + 'I' * (1 + len(args)), production.SENTINEL,
                                           *(a & 0xffffffff for a in args)))
        self.uc.reg_write(ux.UC_X86_REG_ESP, sp)
        self.uc.reg_write(ux.UC_X86_REG_EBP, production.STACK + 0x1f000)
        self.mode, self.stopped, self.errors, self.draws = 'off', None, [], []
        self.supply, self.supplied, self.part = None, None, 'accessor'
        # Reuse translations across these bounded accessor calls on authored tables.
        # A per-call instruction counter would instrument and retranslate each call.
        self.uc.emu_start(address, production.SENTINEL)
        at = self.uc.reg_read(ux.UC_X86_REG_EIP)
        if self.errors or at != production.SENTINEL:
            raise RuntimeError(f'accessor {address:x} stopped at {at:x}: {self.errors}')
        return production.s32(self.uc.reg_read(ux.UC_X86_REG_EAX))

    def segment(self, memory, start, locals_):
        self.restore(memory)
        capture = {'stop': STOPS[start], 'sales': [], 'interceptions': [], 'notice': 0, 'transport_scanned': 0}
        self.capture, self.spy = capture, set()
        self._begin(bytes(0x20000), (0,), 'whole', None, None)
        self.uc.reg_write(ux.UC_X86_REG_EBP, self.ebp)
        self.uc.reg_write(ux.UC_X86_REG_ESP, self.ebp - production.FRAME - production.SAVED)
        for offset, value in locals_.items():
            self.native.put(self.ebp - offset, value)
        try:
            self._go(start)
            assert self.stopped == STOPS[start]
            return capture, self.edges, self.spy
        finally:
            self.capture, self.spy = None, None

    def ring_row(self, number):
        state, raw, surplus, settlers, worked = ring_world(number)
        self.build(state, raw)
        self.helper(production.RECALCULATE, 0, 1)
        assert self.helper(0x55376f) == 0
        # Some authored cases fix these inputs at the ring seam to cover decision boundaries.
        owner, humans, flags = self.byte(CITY + 10), self.byte(0x60765b), self.dword(CITY + 6)
        if worked is not None:
            self.native.put(CITY + 50, worked, '<I')
        if settlers is None:
            settlers = self.native.get(production.TOTALS['settlers'])
        else:
            self.native.put(production.TOTALS['settlers'], settlers)
        if surplus is None:
            surplus = (self.native.get(production.TOTALS['food']) - self.signed(CITY + 11) * self.byte(0x5f5eba)
                       - settlers * self.native.get(production.TOTALS['settler_food']))
        memory = self.memory()
        x, y = self.coord(CITY)
        self.helper(0x42ffcc, x, y, 0, owner, -2, -1)
        nearest = self.native.get(0x5e6f70)
        tiles, places = [], []
        worked_mask = self.dword(CITY + 50)
        for i, (dx, dy) in enumerate(self.offsets):
            tx, ty = self.helper(0x566ae2, x + dx), y + dy
            if not self.helper(0x4030f0, tx, ty):
                tiles.append([-1])
                places.append(None)
                continue
            tile = self.tile(tx, ty)
            terrain = self.helper(0x5700ff, tx, ty, 0) & 0xff
            advertised = self.helper(0x57054f, tx, ty, 0)
            # In legal contexts the marker and the head agree. Read each independently.
            head = self.helper(0x5691ed, tx, ty, 0)
            head_owner = self.byte(unit_address(head) + 9) if head >= 0 else -1
            units = self.helper(0x56b64b, head, 2) if head >= 0 else 0
            improvements = self.helper(0x570f15, tx, ty, 0) & 0xff
            irrigate = self.helper(0x56cf7a, owner, tx, ty, 0)
            resource = self.helper(0x5707a6, tx, ty, 0)
            rule = self.signed(0x5d11f6 + 24 * terrain)
            tiles.append([terrain, (worked_mask >> i) & 1, advertised, head_owner, units, improvements,
                          irrigate, rule, int(resource != 0), self.byte(tile + 4), self.byte(tile) >> 7])
            places.append((tx, ty, self.byte(tile + 1)))
        capture, edges, writes = self.segment(memory, RING, {0x3fc: owner, 0x26c: surplus, 0x60: 0})
        assert not self.draws and self.dword(production.OWN_STATE) == get_before(memory, production.OWN_STATE, 'I')
        assert self.dword(production.RAND_STATE) == get_before(memory, production.RAND_STATE, 'I')
        gift = capture.get('gift')
        i, bits = -1, 0
        if gift:
            tx, ty, bits, on, notify, map_num = gift
            assert (on, notify, map_num) == (1, 1, 0), gift
            i = next(i for i, p in enumerate(places) if p and p[:2] == (tx, ty))
        for j, p in enumerate(places):
            if p:
                assert self.byte(self.tile(*p[:2]) + 1) == p[2] | (bits if j == i else 0)
        row = [[owner, humans, flags, surplus, settlers, nearest], flatten(tiles),
               [self.local(offset) for offset in (0x26c, 0xac, 0x60, 0xd4, 0x20)] + [i, bits]]
        stats = ['ring-gift'] if gift else []
        if gift:
            stats.append('ring-irrigation-only' if bits == 4 else 'ring-irrigation-and-road')
        return render('R', number, row), edges, summarize_writes(writes), stats

    def post_row(self, number):
        state, raw, shortage, carry = post_world(number)
        self.build(state, raw)
        self.helper(production.RECALCULATE, 0, 1)
        assert self.helper(0x55376f) == 0
        memory = self.memory()
        ncity, nunit = self.word(0x607668), self.word(0x607666)
        owner, humans, current = self.byte(CITY + 10), self.byte(0x60765b), self.byte(0x607655)
        policies = civ_address(owner) + (0x5f7270 - CIV)
        cities, positions = [], []
        for i in range(ncity):
            c = city_address(i)
            x, y = self.coord(c)
            positions.append((x, y))
            live = int(self.dword(c + 86) != 0)
            region = self.helper(0x5701d1, x, y, 0)
            foreign = self.helper(0x56b0d3, x, y, owner, 0) if live else 0
            head = self.helper(0x5691ed, x, y, 0) if live else -1
            members = []
            defenders = count = -1
            if head >= 0:
                defenders = self.helper(0x56b92f, head, 1)
                count = self.helper(0x56b64b, head, 2)
                while head >= 0:
                    assert head not in members and head < nunit
                    members.append(head)
                    head = self.helper(0x568fdf, head)
            cities.append([live, self.byte(c + 10), self.buildings(i), self.dword(c + 6), region,
                           self.byte(policies + region), foreign, defenders, count, len(members), *members])
        units = []
        for i in range(nunit):
            u = unit_address(i)
            if self.dword(u + 30) == 0:
                units.append([-1])
                continue
            x, y = self.coord(u)
            role = self.signed(TYPES + 40 * self.byte(u + 8) + 18)
            movement = self.helper(0x568da2, i)
            distances = [self.helper(0x566c40, cx, cy, x, y) for cx, cy in positions]
            units.append([self.byte(u + 9), role, self.word(u + 6) & 0xffff, movement, *distances])
        active, costs = 0, []
        for item, wonder in SALES_ORDER:
            active |= (self.helper(0x444a61, owner, wonder) != 0) << wonder
            costs.append(self.byte(0x5f6684 + 8 * item))
        war = sum(1 << i for i in range(8) if self.byte(civ_address(i) + 41 + 4 * owner) & 0x20)
        movement = self.byte(0x5f5eb8)
        treasury = self.native.get(civ_address(owner) + 10)
        shield_row = self.native.get(production.TOTALS['row'])
        initial_seed = get_before(memory, production.OWN_STATE, 'I')
        capture, edges, writes = self.segment(memory, SALES, {0x3fc: owner, 0x100: cities[0][4], 0xfc: cities[0][5],
                                                              0x80: shortage, 0x270: carry})
        final_treasury = self.native.get(civ_address(owner) + 10)
        actual_sales = [[item, next_gold - gold]
                        for (item, gold), next_gold in zip(capture['sales'],
                            [s[1] for s in capture['sales'][1:]] + [final_treasury])]
        actual_draws = capture['interceptions']
        assert [d[1] for d in self.draws] == ['own'] * len(actual_draws) + (['notice 0x5d56a4'] if capture['notice'] == 2
                    else ['notice 0x5d56ac'] if capture['notice'] == 1 else []), self.draws
        assert self.dword(production.RAND_STATE) == get_before(memory, production.RAND_STATE, 'I')
        source = unit = -1
        stats = ['post-sale'] if actual_sales else []
        if len(actual_sales) == 4:
            stats.append('post-sold-all')
        if capture['transport_scanned']:
            stats.append('post-transporter-scanned')
        if capture.get('move'):
            source, unit, x, y, map_num, active_move = capture['move']
            assert (x, y) == positions[0] and (map_num, active_move) == (0, 1)
            assert capture['spend'] == unit
            assert capture['landing'] == (x, y), capture
            stats.append('post-airlift')
            if capture['notice'] == 2:
                assert capture['lost'] == [unit, 1] and self.dword(unit_address(unit) + 30) == 0
                stats.append('post-shot-down')
            else:
                assert self.dword(unit_address(unit) + 30) != 0 and self.coord(unit_address(unit)) == (x, y)
                if capture['notice'] == 1:
                    stats.append('post-survived-attack')
                else:
                    stats.append('post-no-attack')
        else:
            assert not ({'spend', 'lost'} & capture.keys())
        if len(actual_draws) > 1:
            stats.append('post-multiple-draws')
        for i, city in enumerate(cities):
            assert self.dword(city_address(i) + 6) == city[3] | (0x10000 if unit >= 0 and i in (0, source) else 0)
        assert all(part != 'transporter' for part, _, _ in writes)
        for i in range(nunit):
            if i != unit:
                addr = unit_address(i)
                assert self.coord(addr) == (get_before(memory, addr, 'h'), get_before(memory, addr + 2, 'h'))
                assert self.dword(addr + 30) == get_before(memory, addr + 30, 'I')
        expected = [final_treasury, self.buildings(0), self.local(0x270), capture['transport_scanned'],
                    source, unit, capture['notice'], self.dword(production.OWN_STATE)]
        row = [[humans, current, war, active, shield_row, treasury, shortage, carry, movement, initial_seed, *costs],
               [ncity, *flatten(cities)], [nunit, *flatten(units)], expected,
               [len(actual_sales), *flatten(actual_sales)], [len(actual_draws), *flatten(actual_draws)]]
        return render('P', number, row), edges, summarize_writes(writes), stats


def get_before(memory, address, fmt):
    return struct.unpack_from('<' + fmt, memory[0], address - production.DATA)[0]


def render(tag, number, groups):
    return ' | '.join([f'{tag}{number:04d}', *(' '.join(map(str, group)) for group in groups)]) + '\n'


def summarize_writes(writes):
    def target(address):
        if worlds.TILES <= address < worlds.TILES + 0x1000:
            return 'map tiles'
        if worlds.TILES + 0x4000 <= address < worlds.TILES + 0x6400:
            return 'remembered map tiles'
        if CITY <= address < CITY + 92 * 256:
            return 'city records'
        if UNIT <= address < UNIT + 40 * 2048:
            return 'unit records'
        if CIV <= address < CIV + 3348 * 8:
            return 'civilization records'
        return f'{address:06x}'
    return {f'{part}: {target(address)} (width {size})' for part, address, size in writes}


def ring_world(number):
    rng = random.Random(f'production ring {number}')
    state = worlds.random_state(rng, cities=4, units=rng.choice((2, 8, 16)))
    city = state['cities'][0]
    city['owner'] = city['founder'] = 2
    city['city_flags'] = 0x40 if number % 13 == 0 else 0
    city['buildings'][4] |= 4 if number % 7 == 0 else 0
    mode = number % 16
    if mode in (0, 1):
        old = worlds.tile_index(city['city_x'], city['city_y'])
        state['tiles'][old + 1] &= ~2
        city['city_x'], city['city_y'] = (0, 0) if mode == 0 else (0, 10)
    x, y = city['city_x'], city['city_y']
    tile = worlds.tile_index(x, y)
    state['tiles'][tile:tile + 6] = bytes((0, 0x12, 0, 1, 0xff, 0x28))
    state['world'].update(humans=6 if mode == 3 else 2, current_civ=2, autoplay=1,
                          options=0x8000 if number % 4 == 0 else 0)
    state['world']['wonder_city'][25] = -1
    state['civs'][2]['government'] = 3
    state['civs'][2]['advances'][8] |= 1 << 6
    for at in range(0, len(state['tiles']), 6):
        if not state['tiles'][at + 1] & 2:
            state['tiles'][at + 4] = rng.choice((0x04, 0x04, 0x04, 0xff))
    # Add an actual foreign stack and some farmland within the city's ring.
    if number % 4 in (1, 2):
        pos = ((x + 2) % worlds.WIDTH, y)
        if all((c['city_x'], c['city_y']) != pos for c in state['cities']):
            for i, unit in enumerate(state['units'][:3]):
                unit.update(unit_x=pos[0], unit_y=pos[1], unit_owner=1, unit_type=i, unit_home=0xff)
            at = worlds.tile_index(*pos)
            state['tiles'][at:at + 4] = bytes((1 | 0x80, 0x1c, 0, 1))
    if mode in (4, 5, 6, 7, 8):
        # A controlled cluster of river and non-river candidates, some seen.
        for i, (dx, dy) in enumerate(worlds.RING):
            tx, ty = (x + dx) % worlds.WIDTH, y + dy
            if not 0 <= ty < worlds.HEIGHT:
                continue
            at = worlds.tile_index(tx, ty)
            if state['tiles'][at + 1] & 2:
                continue
            state['tiles'][at] = 10 if i in (2, 3) else 1 | (0x80 if mode in (4, 6) else 0)
            state['tiles'][at + 1] = 0
            state['tiles'][at + 4] = 0xff if mode in (6, 7) or mode == 8 and i == 7 else 0x04
    production.restack(state)
    # Both fields belong to the rules table. Negative means the tile is improved in place.
    raw = [(0x659248, 'i', -1), (0x60771e, 'B', 0)]
    raw += [(0x5d11f6 + 24 * terrain, 'b', (3 if mode in (9, 10) and terrain == 1 else -2))
            for terrain in range(10)]
    raw += [(0x5d11fc + 24 * terrain, 'b', 1) for terrain in range(10)]
    surplus = None if mode == 15 else 2 if mode == 13 else -2 if mode == 14 else 0
    settlers = None if mode == 15 else 1 if mode == 12 else 0
    worked = None if number % 2 else rng.getrandbits(20)
    return state, raw, surplus, settlers, worked


def post_world(number):
    rng = random.Random(f'production effects {number}')
    state = worlds.random_state(rng, cities=4, units=0)
    state['tiles'] = bytearray((1, 0, 0, 1, 0xff, 0xf0)) * (worlds.WIDTH // 2 * worlds.HEIGHT)
    mode = number % 48
    places = ((8, 8), (22, 8), (18, 16), (30, 16))
    regions = [1, 1 if mode in (12, 13) else 2, 3, 3]
    people = 0x06 if mode == 1 else 0x02
    wonder_cities = [-1] * 28
    present = rng.randrange(16) if mode != 40 else 15
    replacements = rng.randrange(16) if mode not in (40, 41) else 15
    if mode == 41:
        present = 0
    for i, (__item, wonder) in enumerate(SALES_ORDER):
        if replacements >> i & 1:
            wonder_cities[wonder] = 0
    state['world'].update(humans=people, current_civ=1 if mode == 3 else 2, autoplay=1, living=0xff,
                          ai_random=rng.getrandbits(32), wonder_city=wonder_cities, options=0)
    dest_policy = {5: 4, 6: 5, 28: 3, 29: 2, 31: 1, 32: 1}.get(mode, 0)
    source_policy = (dest_policy if mode == 14 else 4 if mode == 17 else 5 if mode == 18
                     else 0 if mode in (31, 32) else 1)
    state['civs'][2]['region_flags'] = {1: dest_policy, 2: source_policy, 3: 4}
    state['civs'][1]['treaty'][2] = 0 if mode == 30 else 0x2001
    state['civs'][3]['treaty'][2] = 0x2001
    state['civs'][2]['treaty'][1] = 8 if mode == 33 else 0
    for i, (city, (x, y), region) in enumerate(zip(state['cities'], places, regions, strict=True)):
        owner = 1 if i == 1 and mode == 8 else 2
        airport = i != 3 and not (i == 0 and mode == 2 or i == 1 and mode == 9)
        built = (1 << 32 if airport else 0) | 2
        if i == 0:
            built |= sum(1 << item for s, (item, _) in enumerate(SALES_ORDER) if present >> s & 1)
            if mode in (3, 5, 6, 7, 24, 25, 34, 35, 38, 42):
                built |= 1 << 35
        flags = 0x10000 if i == 0 and mode == 4 or i == 1 and mode == 10 else 0
        if i == 0 and mode == 25:
            flags |= 0x20000000
        if i == 0 and mode == 37:
            flags |= 0x800
        city.update(city_x=x, city_y=y, owner=owner, founder=owner, city_flags=flags, size=6,
                    buildings={b: (built >> (8 * b)) & 255 for b in range(5)}, worked=0,
                    city_id=0 if i == 1 and mode == 7 else i + 1)
        at = worlds.tile_index(x, y)
        state['tiles'][at:at + 6] = bytes((1, 0x12, 0, region, 0xff, (owner << 4) | 8))
    state['civs'][2]['units_total'] = 14
    state['civs'][2]['cities_total'] = 4
    state['civs'][1]['units_total'] = 4
    for kind, role, domain, moves in ((0, 0, 0, 3), (1, 1, 0, 3), (2, 2, 2, 6), (27, 3, 1, 6),
                                      (28, 3, 1, 9), (29, 0, 1, 6), (30, 3, 1, 3), (31, 3, 1, 5), (32, 3, 1, 0)):
        state['types'][kind].update(type_role=role, type_domain=domain, type_moves=moves, type_attack=3, type_defense=2)
    units = state['units']
    def place(kind, owner, xy, veteran=False, moved=0, live=True):
        index = len(units)
        x, y = xy
        units.append(dict(unit_x=x, unit_y=y, unit_flags=0x2000 if veteran else 0, unit_type=kind, unit_owner=owner,
                          unit_moved=moved, unit_damage=0, unit_order=0xff, unit_home=0xff, unit_previous=-1,
                          unit_next=-1, unit_id=index + 1 if live else 0))
    if mode != 20:
        place(27, 1, (12, 8) if mode != 21 else (14, 14), mode % 3 == 0, live=mode != 26)
        place(28 if mode != 27 else 29, 1, (18, 8) if mode != 22 else (16, 8), mode % 3 != 0)
        if mode in (11, 33):
            place(28, 1, (24, 8))
        if mode in (22, 36, 44):
            place(31, 1, (10, 8), True, moved=4)
        place(28, 3, (8, 12), True)
        if mode == 43:
            place(32, 1, (6, 8))
    to_type = (0, 1, 2, 27, 0, 0)[dest_policy]
    shape = [1, to_type, 1, to_type]
    if mode in (17, 18):
        shape = [0, to_type]
    elif mode == 15:
        shape = []
    elif mode == 19:
        shape = [1, 1, 1]
    elif mode == 31:
        shape = [0, 0, 1]
    elif mode == 32:
        shape = [0, 1, 1]
    elif mode == 39:
        shape = [to_type]
    for i, kind in enumerate(shape):
        place(kind, 1 if mode == 8 else 2, places[1], moved=i % 2)
    if mode not in (34, 39, 42):
        for kind in (to_type, 1, 1):
            place(kind, 2, places[2])
    if mode == 45:
        place(1, 2, places[0])
    production.restack(state)
    raw = [(0x659248, 'i', -1), (0x60771e, 'B', 0), (production.RAND_STATE, 'I', rng.getrandbits(32))]
    shortage = 2 if mode in (12, 37, 46) else 1 if mode in (13, 47) else 0
    carry = rng.randrange(5) if mode % 8 == 3 else 4
    return state, raw, shortage, carry


def worker_init(layout):
    global PROBE
    PROBE = Probe(layout)


def run_job(job):
    kind, number = job
    return PROBE.ring_row(number) if kind == 'R' else PROBE.post_row(number)


def evidence(output):
    jobs = [('R', n) for n in range(RING_CONTEXTS)] + [('P', n) for n in range(EFFECT_CONTEXTS)]
    native = production.pairing.Native(os.path.join(os.environ['CIVTOT_HOME'], 'civ2.bak'), 'tot')
    world = production.World(native)
    layout = world.where, world.advanced, world.maps, world.active_map
    with multiprocessing.Pool(min(os.cpu_count() or 1, 2), initializer=worker_init, initargs=(layout,)) as pool:
        rows = list(pool.imap(run_job, jobs, chunksize=8))
    vectors = (HEADER + ''.join(row[0] for row in rows)).encode()
    ways = set().union(*(row[1] for row in rows))
    listing = production.Listing(native)
    ranges = ((RING, CENSUS), (SALES, 0x47fe19), (0x47fe19, 0x480561), (0x480561, SCORING))
    per_part = {}
    missed = {}
    for lo, hi in ranges:
        name = f'{lo:x}..{hi:x}'
        all_ways = {(address, target) for address, targets in listing.branches.items() if lo <= address < hi
                    for target in targets}
        per_part[name] = [len(all_ways & ways), len(all_ways)]
        missed[name] = [f'{a:x}->{b:x}' for a, b in sorted(all_ways - ways)]
    report = {
        'edition': 'Test of Time 1.1 (civ2.bak, unpatched)',
        'executable_sha256': hashlib.sha256(Path(os.environ['CIVTOT_HOME'], 'civ2.bak').read_bytes()).hexdigest(),
        'command': 'CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_effects_check.py --check docs/evidence',
        'contexts': {'ring': RING_CONTEXTS, 'post_defence': EFFECT_CONTEXTS},
        'outcomes': dict(sorted(collections.Counter(stat for row in rows for stat in row[3]).items())),
        'branch_ways': per_part,
        'uncovered_branch_ways': missed,
        'writes_outside_stack': sorted(set().union(*(row[2] for row in rows))),
        'vectors_sha256': hashlib.sha256(vectors).hexdigest(),
        'boundary': ('Author-created single-map worlds with original recalculation and optional seam controls. '
                     'Both production segments run their original callees, including the gameplay RNG. '
                     'Notice calls are recorded without a window. Detached original accessor answers are replay inputs.'),
    }
    output.mkdir(parents=True, exist_ok=True)
    (output / 'original-production-effects-vectors.txt').write_bytes(vectors)
    (output / 'original-production-effects.json').write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(report, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    output = parser.add_mutually_exclusive_group(required=True)
    output.add_argument('--out', type=Path)
    output.add_argument('--check', type=Path)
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
