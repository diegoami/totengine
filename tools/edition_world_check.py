#!/usr/bin/env python3
"""One small authored world written into both originals, for the MGE/ToT cases (#778, #779).

A state is written in the terms of the game (a city's size, a civ's government,
a tile's terrain). `World` knows each field by the address ToT's code uses, takes
its size and record stride from the instructions, and finds MGE's address, size
and stride through the paired routines (tools/edition_pair_check.py). Nothing
comes from a save, a rules file or a map of either game: the rule tables are
authored numbers, the same in both.

ToT's extra dimension is set to what MGE has: one map, number 0.

  python3 tools/edition_world_check.py     # the correspondence, and a state read back from both programs
"""
import random
import struct
import sys

import edition_pair_check as pairing

WIDTH, HEIGHT = 40, 24                       # doubled x coordinates, as both programs store them
TILE, CIVS = 6, range(8)
TILES = pairing.SCRATCH + 0x10000            # the map block; one more per civ behind it
ROOTS = [(0x4c5268, 0x4eb4ed, 4), (0x4cb01d, 0x4f0a9c, 3), (0x47e26b, 0x498e8b, 1)]
SITES = {   # operands the alignment cannot tell apart: the instruction that reads each, in both
    0x5fd152: (0x47e2f3, 0x498ef9),          # a city's y
    0x607c5a: (0x569714, 0x5b335f),          # a unit's y
    0x5dd53c: (0x554a61, 0x59a754),          # the state of the computer player's own generator
    0x5dead0: (0x5700b4, 0x5b89a2)}          # a civ's remembered map, a table of pointers
FIELDS = {
    # one value
    'options': 0x607638, 'game_flags': 0x607640, 'turn': 0x607648, 'network': 0x607652, 'current_civ': 0x607655, 'player': 0x607657,
    'difficulty': 0x607658, 'living': 0x60765a, 'humans': 0x60765b, 'unit_slots': 0x607666, 'city_slots': 0x607668,
    'wonder_city': 0x607736, 'known_map': 0x5dead0, 'width': 0x6705a0, 'height': 0x6705a2, 'map': 0x5deaa8, 'city_turn': 0x5d75a8,
    'cached_city': 0x5d75b8, 'cosmic': 0x5f5eb8, 'expires': 0x5f5c18, 'top_rank': 0x607781,
    'knowledge': 0x6076d2, 'tax_total': 0x6537d4, 'food_surplus': 0x65389c, 'unassigned': 0x6537cc,
    'luxury': 0x65387c, 'home_attack': 0x6537dc, 'aggressive': 0x653864, 'angry_now': 0x65381c,
    'happy_stage': 0x6538a0, 'unhappy_stage': 0x653870, 'angry_stage': 0x6538a8, 'capital_link': 0x6537f4,
    'capital_city': 0x653880, 'food_rows': 0x6537e0, 'settler_food': 0x653888, 'food_routes_out': 0x653830,
    'food_partner': 0x6537f0, 'garrison': 0x6537e4,
    # rule records
    'improvement_cost': 0x5f6684, 'improvement_upkeep': 0x5f6685, 'improvement_advance': 0x5f6686,
    'type_flags': 0x5f4704, 'type_flags_high': 0x5f4705, 'type_obsolete': 0x5f4708, 'type_domain': 0x5f4709,
    'type_moves': 0x5f470a, 'type_range': 0x5f470b, 'type_attack': 0x5f470c, 'type_defense': 0x5f470d,
    'type_hits': 0x5f470e, 'type_fire': 0x5f470f, 'type_cost': 0x5f4710, 'type_hold': 0x5f4711,
    'type_role': 0x5f4712, 'type_advance': 0x5f4713,
    'ground_moves': 0x5d11f0, 'ground_defense': 0x5d11f1, 'ground_food': 0x5d11f2, 'ground_shields': 0x5d11f3,
    'ground_trade': 0x5d11f4, 'ground_irrigated': 0x5d11f8, 'ground_mined': 0x5d11f9,
    # civ, city and unit records
    'civ_flags': 0x5f68a0, 'gold': 0x5f68aa, 'leader': 0x5f68ae, 'science_rate': 0x5f68bb, 'tax_rate': 0x5f68bc,
    'government': 0x5f68bd, 'government_score': 0x5f7372,
    'city_known': 0x5fd15e, 'treaty': 0x5f68c8, 'advances': 0x5f6900, 'units_total': 0x5f690e,
    'cities_total': 0x5f6910,
    'city_x': 0x5fd150, 'city_y': 0x5fd152, 'city_flags': 0x5fd156, 'owner': 0x5fd15a, 'size': 0x5fd15b,
    'founder': 0x5fd15c, 'food_box': 0x5fd16c, 'shield_box': 0x5fd16e, 'base_trade': 0x5fd170,
    'worked': 0x5fd182, 'buildings': 0x5fd186, 'production': 0x5fd18b, 'routes': 0x5fd18c,
    'science': 0x5fd19c, 'tax': 0x5fd19e, 'trade': 0x5fd1a0, 'food': 0x5fd1a2, 'shields': 0x5fd1a3,
    'happy': 0x5fd1a4, 'unhappy': 0x5fd1a5, 'city_id': 0x5fd1a6,
    'unit_x': 0x607c58, 'unit_y': 0x607c5a, 'unit_flags': 0x607c5e, 'unit_type': 0x607c60, 'unit_owner': 0x607c61,
    'unit_moved': 0x607c62, 'unit_damage': 0x607c64, 'unit_order': 0x607c69, 'unit_last_direction': 0x607c65, 'unit_home': 0x607c6a,
    'unit_previous': 0x607c72, 'unit_next': 0x607c74, 'unit_id': 0x607c76,
    # what the computer player keeps
    'autoplay': 0x6031b8, 'ai_random': 0x5dd53c, 'best_human_rank': 0x607770, 'worst_human_rank': 0x607771, 'civ_by_rank': 0x607772,
    'trait_aggression': 0x606f48, 'trait_expansion': 0x606f49, 'trait_civilization': 0x606f4a,
    'region_policy': 0x5f7170, 'region_flags': 0x5f7270, 'region_cities': 0x5f6e70, 'region_size': 0x5f6f70,
    'region_trade': 0x5f7070, 'region_military': 0x5f6a70, 'region_attack': 0x5f6c70, 'goal_kind': 0x5f7538,
    'types_active': 0x5f6980, 'types_queued': 0x5f6a20, 'military': 0x5f6916, 'military_strength': 0x5f737c,
    # what a city recalculation publishes
    'happy_now': 0x6537d0, 'unhappy_now': 0x653828, 'shield_support': 0x6537e8, 'shield_waste': 0x6537ec,
    'trade_lost': 0x653800, 'capital_distance': 0x653808, 'food_now': 0x653848, 'shields_now': 0x65384c,
    'trade_now': 0x653850, 'settlers': 0x653858}
WIDTHS = {'worked': 4, 'city_flags': 4, 'treaty': 4}      # read by byte or word in places; stored whole


TRANSPORTER = 35                             # an improvement of ToT alone: the later numbers are one higher


def item_number(native, item):
    """An improvement, spaceship part, Capitalization or wonder by MGE's number, as this program numbers it."""
    return item + (native.label == 'tot' and item >= TRANSPORTER)


def common_item(native, production):
    """A production value (a unit type, or minus an item) in MGE's numbers; ToT's Transporter has none."""
    if production >= 0 or native.label == 'mge' or production > -TRANSPORTER:
        return production
    return 'transporter' if production == -TRANSPORTER else production + 1


class World:
    def __init__(self, pair, roots=()):
        self.pair, self.tot, self.mge = pair, pair.tot, pair.mge
        for a, b, depth in [*ROOTS, *roots]:
            pair.learn(a, b, depth)
        self.where = {}
        missing = []
        for name, address in FIELDS.items():
            try:
                self.where[name] = dict(zip(('tot', 'mge'), self._find(address)))
            except pairing.Unpaired as error:
                missing.append('%s (%s)' % (name, error))
        if missing:
            raise pairing.Unpaired('; '.join(missing))
        self.advanced = 0x5f4714             # ToT alone: which civs may build a unit type
        self.maps = 0x6762e8                 # ToT alone: the four map blocks and the active map's number
        self.active_map = 0x6762f8

    def _find(self, address):
        if address in SITES:
            t, m = SITES[address]
            assert self.tot.displacement(t) == address
            strides = self.pair.votes.get(address) or {(0, (4, (4,)), (4, (4,))): 1}
            some = max(strides, key=lambda k: strides[k])
            return (address, *some[1]), (self.mge.displacement(m), *some[2])
        try:
            found = self.pair.place(address)
            if self.pair.supported(address):
                return found
        except pairing.Unpaired:
            pass
        return self.pair.beside(address)

    def address(self, native, name, *index):
        base, _size, strides = self.where[name][native.label]
        assert len(index) <= max(1, len(strides)), (name, strides)
        return base + sum(i * s for i, s in zip(index, strides or (1,)))

    def put(self, native, name, value, *index):
        size = WIDTHS.get(name) or self.where[name][native.label][1] or 1
        native.uc.mem_write(self.address(native, name, *index), (value & (1 << 8 * size) - 1).to_bytes(size, 'little'))

    def get(self, native, name, *index, signed=True):
        size = WIDTHS.get(name) or self.where[name][native.label][1] or 1
        return int.from_bytes(native.uc.mem_read(self.address(native, name, *index), size), 'little', signed=signed)

    def load(self, native, state):
        """Write a whole state over a fresh image."""
        native.reset()
        values = {'width': WIDTH, 'height': HEIGHT, 'map': TILES, 'cached_city': -1, 'network': 0, 'city_turn': 0,
                  'unit_slots': len(state['units']), 'city_slots': len(state['cities'])}
        for name, value in {**values, **state['world']}.items():
            for i, v in enumerate(value) if isinstance(value, (list, tuple)) else [(0, value)]:
                if name == 'wonder_city':
                    native.put(self.address(native, name) + 2 * i, v, '<h')
                elif name in ('cosmic', 'expires', 'knowledge', 'civ_by_rank'):
                    native.put(self.address(native, name) + i, v & 0xff, '<B')
                else:
                    self.put(native, name, v)
        native.uc.mem_write(TILES, bytes(state['tiles']))
        for civ in CIVS:
            self.put(native, 'known_map', TILES + 0x4000 + 0x400 * civ, civ)
        if native is self.tot:
            native.put(self.maps, TILES)
            native.put(self.active_map, 0)
            for kind in range(80):
                native.put(self.advanced + 40 * kind, 0xff, '<B')
                if kind >= 62:                   # MGE has no such types: no civ can build them here
                    self.put(native, 'type_advance', -2, kind)
            self.put(native, 'improvement_advance', -2, TRANSPORTER)
        for table in ('leaders', 'types', 'improvements', 'grounds', 'civs', 'cities', 'units'):
            for i, record in enumerate(state.get(table, ())):
                if table == 'improvements':
                    i = item_number(native, i)
                for name, value in record.items():
                    if isinstance(value, dict):
                        for j, v in value.items():
                            self.put(native, name, v, i, j)
                    else:
                        self.put(native, name, value, i)
        return native


# --- authored states -------------------------------------------------------
RING = [(1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2)]
COSMIC = [3, 2, 2, 10, 10, 1, 2, 7, 14, 8, 12, 10, 20, 3, 3, 8, 0, 50, 50, 10, 75, 5]
MONARCHY, COMMUNISM, FUNDAMENTALISM, REPUBLIC, DEMOCRACY = 2, 3, 4, 5, 6
ROLES = 'attack defend sea-superiority air-superiority sea-transport settle diplomacy trade'.split()


def tile_index(x, y):
    return TILE * ((WIDTH // 2) * y + x // 2)


def unit_types():
    """Sixty-two authored unit types, a spread of domains and roles; no game table is copied."""
    rows = []
    for t in range(62):
        role = (5, 5, 1, 0, 0, 1, 0, 1, 4, 2, 6, 7, 3)[t % 13]
        domain = {4: 2, 2: 2, 3: 1}.get(role, 0)
        rows.append({'type_flags': 0, 'type_flags_high': 0, 'type_obsolete': -1, 'type_domain': domain,
                     'type_moves': 3 * (1 + t % 3), 'type_range': 0, 'type_attack': 0 if role in (5, 6, 7) else 1 + t % 9,
                     'type_defense': 1 + t * 5 % 7, 'type_hits': 10 * (1 + t % 3), 'type_fire': 1 + t % 2,
                     'type_cost': 2 + t % 11, 'type_hold': 4 if role == 4 else 0, 'type_role': role,
                     'type_advance': -1 if t < 20 else t})
    return rows


def grounds():
    """Eleven authored terrains and two resources of each: yields only, no game table is copied."""
    return [{'ground_moves': 1 + g % 3, 'ground_defense': 2 + g % 4, 'ground_food': g * 7 % 5,
             'ground_shields': g * 3 % 4, 'ground_trade': 2 if g % 11 == 10 else g % 3,
             'ground_irrigated': g % 2, 'ground_mined': 1 + g % 3} for g in range(33)]


def random_state(rng, cities=6, units=14):
    """A valid world: every city on its own land tile, owned and known, units in real stacks."""
    land = rng.random() * 0.4 + 0.5
    tiles = bytearray()
    for _ in range(WIDTH // 2 * HEIGHT):
        ocean = rng.random() > land
        ground = 0 if ocean else rng.choice((0, 0, 0x10, 0x14, 0x30, 0x80, 0x18))
        tiles += bytes([10 if ocean else rng.randrange(10) | (0x80 if rng.random() < 0.15 else 0), ground, 0,
                        2 if ocean else 1, 0xff, 0xf8])
    places, own = [], []
    while len(places) < cities:
        y = rng.randrange(3, HEIGHT - 3)
        x = rng.randrange(0, WIDTH // 2) * 2 + y % 2
        if all(min(abs(x - a), WIDTH - abs(x - a)) + abs(y - b) >= 4 for a, b in places):
            places.append((x, y))
    civs = []
    for civ in CIVS:
        civs.append({'gold': rng.randrange(0, 2000), 'government': rng.randrange(7), 'leader': civ,
                     'tax_rate': 0, 'science_rate': 0,
                     'treaty': {o: 0 for o in CIVS}, 'cities_total': 0, 'units_total': 0,
                     'advances': {b: rng.randrange(256) & rng.randrange(256) for b in range(13)}})
        rate = rng.randrange(0, 7)
        civs[-1]['science_rate'], civs[-1]['tax_rate'] = rate, rng.randrange(0, 11 - rate)
    for i, (x, y) in enumerate(places):
        owner = rng.choice((1, 1, 2, 3))
        at = tile_index(x, y)
        tiles[at] = rng.randrange(7)
        tiles[at + 1], tiles[at + 3], tiles[at + 5] = 0x12, 1, owner << 4 | 8
        size = rng.randrange(1, 21)
        built = 0
        for bit in range(1, 35):
            built |= (rng.random() < 0.25) << bit
        own.append({'city_x': x, 'city_y': y, 'city_flags': 0, 'owner': owner, 'size': size,
                    'founder': owner, 'food_box': rng.randrange(0, 60), 'shield_box': rng.randrange(0, 120),
                    'base_trade': 0, 'worked': 0, 'production': rng.randrange(0, 10), 'routes': 0,
                    'buildings': {b: built >> 8 * b & 0xff for b in range(5)}, 'city_id': i + 1})
        civs[owner]['cities_total'] += 1
    for owner in (1, 2, 3):                                  # at most one palace each
        mine = [c for c in own if c['owner'] == owner]
        for c in mine:
            c['buildings'][0] &= ~2
        if mine and rng.random() < 0.9:
            rng.choice(mine)['buildings'][0] |= 2
    record, stacks = [], {}
    for i in range(units):
        home = rng.randrange(cities)
        city = own[home]
        dx, dy = rng.choice([(0, 0), *RING])
        x, y = (city['city_x'] + dx) % WIDTH, city['city_y'] + dy
        kind = rng.randrange(62)
        if tiles[tile_index(x, y)] & 15 == 10:
            kind = 8
        elif (kind % 13) in (8, 9, 12):
            kind = 5
        if any(record[j]['unit_owner'] != city['owner'] for j in stacks.get((x, y), [])):
            x, y = city['city_x'], city['city_y']
        unit = {'unit_x': x, 'unit_y': y, 'unit_flags': 0, 'unit_type': kind, 'unit_owner': city['owner'],
                'unit_moved': 0, 'unit_damage': 0, 'unit_order': 0xff, 'unit_home': home, 'unit_previous': -1,
                'unit_next': -1, 'unit_id': i + 1}
        for j in stacks.get((x, y), [])[-1:]:
            unit['unit_previous'], record[j]['unit_next'] = j, i
        stacks.setdefault((x, y), []).append(i)
        at = tile_index(x, y)
        tiles[at + 1] |= 1
        tiles[at + 5] = city['owner'] << 4 | tiles[at + 5] & 15
        civs[city['owner']]['units_total'] += 1
        record.append(unit)
    wonders = [rng.choice((-1, -1, rng.randrange(cities))) for _ in range(28)]
    return {'world': {'turn': rng.randrange(1, 300), 'difficulty': rng.randrange(6), 'living': 0x0f, 'humans': 2,
                      'player': 1, 'current_civ': 1, 'options': 0, 'game_flags': 0, 'cosmic': COSMIC,
                      'expires': [-1] * 28, 'wonder_city': wonders},
            'tiles': tiles, 'types': unit_types(),
            'improvements': [{'improvement_cost': 4 + i % 9, 'improvement_upkeep': i % 4,
                              'improvement_advance': -1} for i in range(34)],
            'grounds': grounds(), 'civs': civs, 'cities': own, 'units': record}


PRESENTATION = {   # ToT's address, what the replaced call returns
    0x40cef0: ('copy a name into a message', 0), 0x41b050: ('copy a name into a message', 0),
    0x41f4b8: ('copy a label into a message', 0), 0x4a24f0: ('put a number into a message', 0),
    0x4c52ec: ('city notice with a picture', 0), 0x4c558f: ('city picture popup', 0),
    0x4cbc30: ('city notice', 0), 0x467c89: ('redraw the map', 0),
    0x467d19: ('redraw the map', 0), 0x4edddc: ('close the city window', 0), 0x45a4b0: ('play a sound', 0),
    0x45aa97: ('play music', 0), 0x479f98: ('a ruler\'s title', 0)}


def presentation(pair, used=PRESENTATION):
    """The message, drawing and sound calls a phase makes, replaced in both programs."""
    out = {'tot': {}, 'mge': {}}
    for address in used:
        votes = pair.call_votes[address]
        other = max(votes, key=votes.get)
        assert votes[other] >= 3 * sum(v for k, v in votes.items() if k != other), hex(address)
        for label, entry in (('tot', address), ('mge', other)):
            out[label][entry] = lambda _n, _a, value=used[address][1]: value
    return out


def readable(state):
    """A state as JSON can hold it."""
    return {**state, 'tiles': bytes(state['tiles']).hex()}


def main():
    pair = pairing.open_pair()
    world = World(pair)
    for name in FIELDS:
        t, m = (world.where[name][e] for e in ('tot', 'mge'))
        print('%-20s ToT %x size %d strides %-10s MGE %x size %d strides %s' % (
            name, t[0], t[1], list(t[2]), m[0], m[1], list(m[2])))
    state = random_state(random.Random(1))
    for native in (pair.tot, pair.mge):
        world.load(native, state)
        for table in ('civs', 'cities', 'units', 'types'):
            for i, record in enumerate(state.get(table, ())):
                if table == 'improvements':
                    i = item_number(native, i)
                for name, value in record.items():
                    for index, v in value.items() if isinstance(value, dict) else [(None, value)]:
                        got = world.get(native, name, *((i,) if index is None else (i, index)), signed=False)
                        size = WIDTHS.get(name) or world.where[name][native.label][1]
                        assert got == v & (1 << 8 * size) - 1, (native.label, name, i, index, got, v)
    print('ok    a state reads back from both programs')
    return 0


if __name__ == '__main__':
    sys.exit(main())
