#!/usr/bin/env python3
"""What an ordinary step costs, refuses and rolls, for a person and for a computer player (#803).

Runs the whole unit move routine 0x54c69b(unit, direction, 3) of the unpatched civ2.bak under
Unicorn, one step a context, on an authored 40 x 24 world (track P's harness,
tools/edition_world_check.py; MGE is mapped by that harness and never run). Every native caller
passes flags 3. The mover belongs to civ 1, the person at the screen, or to civ 2, a computer
player. Contexts come in these kinds:

  plain     empty land to empty land: roads, railroads, rivers, own cities, airbases, fortresses
            and pollution at either end, types that treat all squares as road, movement already
            spent and damage, foreign units nearby in a third of them
  zone      the same with foreign units beside both ends: enemies, allies (either civ's word
            alone too), civs at peace, barbarians, ships and aircraft, on the same kind of ground or
            the other, inside cities or in the open; the type's flag 0x02
  stack     the destination holds one own unit
  capture   the destination is an undefended foreign city (the capture routine 0x53c765 is
            replaced and recorded: the unit as it is handed over)
  aboard    a land unit steps ashore from its ship
  board     a land unit steps onto the ocean, with or without an own ship there
  ship, air a ship on the ocean, an aircraft over any ground, with foreign units nearby
  edge      a step across the map's edge: the seam of a round world, a flat world's edge, the poles
  computer  what only a computer player's step meets and the engine does not model: a step straight
            back after a move, own stacks in the open, the twentieth refusal in a row. Recorded, not
            replayed.

rand() is the C runtime's own recurrence from the context's seed, so the draws and the state it is
left in are what the original would have. Messages, sound, drawing and the key state are replaced;
sight, contact, relocation and the end of the move are the original code.

  python3 tools/movement_step_check.py --vectors docs/evidence/movement-step-vectors.txt \\
      --report docs/evidence/movement-step.json
  python3 tools/movement_step_check.py --check       # run again and compare with the stored files
"""
import argparse
import collections
import hashlib
import json
import os
import random
import sys

import edition_case_check as case
import edition_pair_check as pairing
import edition_world_check as worlds

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'docs', 'evidence')
VECTORS, REPORT = os.path.join(ROOT, 'movement-step-vectors.txt'), os.path.join(ROOT, 'movement-step.json')
MOVE, LEFT, RAND, CAPTURE, HUT = 0x54c69b, 0x568f99, 0x5b11d0, 0x53c765, 0x57093f
POPUP, CHOOSE, SOUND, TALK = 0x40cf90, 0x436000, 0x45a4b0, 0x526aca
LOCAL, KEY_STATE, REFUSALS, TUTORIAL = 0x67a6e0, 0x691a7c, 0x607c68, 0x60763b
KEYS = pairing.SCRATCH + 0x3f000                    # stands for GetAsyncKeyState
PERSON, COMPUTER, ENEMY, ALLY, PEACE, THEIR_ALLY, OUR_ALLY, BARBARIAN = 1, 2, 3, 4, 5, 6, 7, 0
WORDS = {ENEMY: (0x2001, 0x2001), ALLY: (0x2009, 0x2009), PEACE: (0x2005, 0x2005), THEIR_ALLY: (0x2001, 0x2009),
         OUR_ALLY: (0x2009, 0x2001), BARBARIAN: (0x2001, 0x2001)}
IGNORES_ZONES, ALL_AS_ROAD = 1 << 1, 1 << 9
UNIT, CITY, ROAD, RAIL, FORTRESS, POLLUTION, RIVER, OCEAN = 1, 2, 0x10, 0x20, 0x40, 0x80, 0x80, 10
AIRBASE = FORTRESS | CITY
GROUND = (0, 0, 0, ROAD, ROAD, ROAD, ROAD | RAIL, ROAD | RAIL, CITY | ROAD, CITY, CITY | ROAD | RAIL, AIRBASE,
          AIRBASE | ROAD, FORTRESS, POLLUTION | ROAD)
WILD = tuple(g for g in GROUND if g & AIRBASE != CITY)
MOVER, OTHER_LAND, OTHER_SHIP, OTHER_AIR = 20, 21, 22, 23
COUNTS = {'plain': 800, 'zone': 500, 'stack': 100, 'capture': 100, 'aboard': 80, 'board': 60, 'ship': 60, 'air': 60,
          'edge': 160, 'computer': 80}
MOVE_COST = (1, 1, 1, 2, 2, 3, 1, 2, 2, 2, 1)       # @TERRAIN's move column in the Original rules
QUIET = {**{a: v[1] for a, v in worlds.PRESENTATION.items()}, 0x4029f0: 0, 0x45711a: 0, 0x5373eb: 0,
         0x45a815: 0, 0x468ade: 0, 0x58fa3b: 0, 0x58fa59: 0, 0x58fa88: 0, 0x4ede27: (0, 16), HUT: 0, 0x467d9d: 0, TALK: 0}
BRANCHES = {0x54cdcc: 'zone', 0x54ec1b: 'roll-failed', 0x54e931: 'no-moves', 0x54eeb2: 'straight-back',
            0x54ef4b: 'crowded', 0x54c8f2: 'off-map', 0x54d3cf: 'no-ship', 0x54d3ef: 'no-room', 0x54ccbc: 'closed-ground'}


def around(place, flat):
    out = []
    for dx, dy in worlds.RING:
        x, y = place[0] + dx, place[1] + dy
        if not flat:
            x %= worlds.WIDTH
        out.append((x, y) if 0 <= x < worlds.WIDTH and 0 <= y < worlds.HEIGHT else None)
    return out


def is_city(ground):
    return ground & (CITY | FORTRESS) == CITY


def context(kind, number):
    rng = random.Random('%s %d' % (kind, number))
    flat = rng.random() < (0.5 if kind == 'edge' else 0.2)
    civ = COMPUTER if kind == 'computer' or rng.random() < 0.5 else PERSON
    domain = {'ship': 2, 'air': 1}.get(kind, 0)
    while True:
        y = rng.choice((0, 1, 22, 23)) if kind == 'edge' and rng.random() < 0.5 else rng.randrange(3, 21)
        x = rng.randrange(20) * 2 + y % 2
        if kind == 'edge' and 4 <= y <= 19:
            x = rng.choice((y % 2, 38 + y % 2))
        direction = rng.randrange(8)
        there = around((x, y), flat)[direction]
        if kind == 'edge' or there:
            break
    v = {'kind': kind, 'civ': civ, 'flat': flat, 'at': (x, y), 'direction': direction, 'there': there,
         'domain': domain, 'moves': rng.choice((1, 1, 2, 3)) if domain == 0 else rng.randint(3, 6),
         'hits': rng.choice((1, 2, 3)), 'damage': rng.choice((0, 0, 0, 3, 9)),
         'flags': rng.choice((0, 0, 0, 0, IGNORES_ZONES, ALL_AS_ROAD)), 'range': 2 if domain == 1 else 0,
         'role': rng.choice((0, 1, 5)) if domain == 0 else 2, 'spent': rng.choice((0, 0, 1, 2, 3, 4, 5)),
         'order': 0xff, 'last': 0xff, 'refusals': 0, 'seed': rng.randrange(1 << 31), 'tutorial': rng.random() < 0.5}
    if kind == 'capture' and v['role'] == 5:            # the engine lets no Settlers take a city
        v['role'] = 1
    if rng.random() < 0.9:                              # a unit with nothing left cannot be ordered to move
        v['spent'] = min(v['spent'], 3 * v['moves'] - 1)
    if civ == PERSON and rng.random() < 0.3:
        v['order'] = 0x0c
    tiles, units, cities = {}, [], []

    def tile(place, terrain, river, ground):
        tiles[place] = (terrain, bool(river) and terrain != OCEAN, 0 if terrain == OCEAN else ground)

    def unit(place, owner, sort=None):
        ocean = tiles.get(place, (2, 0, 0))[0] == OCEAN
        units.append((*place, owner, sort or (OTHER_SHIP if ocean else OTHER_LAND)))

    land = lambda: rng.randrange(10)                                                    # noqa: E731
    water_from = kind in ('aboard', 'ship') or kind == 'air' and rng.random() < 0.5
    water_to = kind in ('board', 'ship') or kind == 'air' and rng.random() < 0.5
    empty = kind in ('capture', 'computer', 'stack')
    wet, bare = (0.9, 0.5) if kind == 'edge' else (0.5, 0)        # rivers across the seam, seldom beside a road
    tile((x, y), OCEAN if water_from else land(), rng.random() < wet, rng.choice(GROUND if domain == 0 else (0, ROAD)))
    if there:
        ground = CITY | rng.choice((0, ROAD, ROAD | RAIL)) if kind == 'capture' else \
            rng.choice(WILD if empty else GROUND if domain == 0 else (0, ROAD))
        if kind == 'edge' and rng.random() < bare:
            ground = 0
        tile(there, OCEAN if water_to else land(), rng.random() < wet, ground)
    owners = {place: civ for place, (_t, _r, g) in tiles.items() if is_city(g)}
    if kind == 'capture':
        owners[there] = ENEMY
    if kind == 'aboard':
        unit((x, y), civ)
    if kind == 'board' and rng.random() < 0.7:
        unit(there, civ)
    if kind == 'stack':
        unit(there, civ)
    if kind == 'computer':
        what = number % 3
        if what == 0:
            v['last'], v['spent'], v['moves'] = direction ^ 4, 1, 2
        elif what == 1:
            for _ in range(rng.randint(1, 4)):
                unit(there, civ)
        else:
            v['refusals'] = rng.choice((18, 19, 20))
    ring = [p for end in ((x, y), there) if end for p in around(end, flat) if p and p not in tiles]
    near = {'plain': 0.35, 'edge': 0.7, 'zone': 1, 'ship': 0.6, 'air': 0.6, 'aboard': 0.6, 'stack': 0.7, 'capture': 0.5,
            'board': 0.4, 'computer': 1 if number % 3 == 2 else 0}[kind]
    if rng.random() < near:
        beside = [rng.choice(ring) for _ in range(rng.randint(1, 3))]
        if kind == 'zone' or kind == 'computer':
            beside += [rng.choice([p for p in around(end, flat) if p in ring]) for end in ((x, y), there)]
        for place in sorted(set(beside)):
            owner = rng.choice((ENEMY,) * 5 + (ALLY, ALLY, PEACE, THEIR_ALLY, OUR_ALLY, BARBARIAN, civ))
            tile(place, OCEAN if rng.random() < (0.7 if kind == 'ship' else 0.2) else land(), False, 0)
            sort = OTHER_AIR if rng.random() < 0.1 else None
            if tiles[place][0] != OCEAN and rng.random() < 0.15 and owner != BARBARIAN:
                tile(place, tiles[place][0], False, CITY | ROAD)
                owners[place] = owner
                if rng.random() < 0.3:
                    continue                            # a city without units
            unit(place, owner, sort)
    for place, owner in owners.items():
        cities.append((*place, owner))
    v.update(tiles=tiles, units=units, cities=cities)
    if v['order'] == 0x0c:
        v['goto'] = (4, 12)
    return v


def position(v):
    state = worlds.random_state(random.Random(4), cities=6, units=0)
    for y in range(worlds.HEIGHT):
        for x in range(y % 2, worlds.WIDTH, 2):
            at = worlds.tile_index(x, y)
            state['tiles'][at:at + 6] = bytes([2, 0, 0, 1, 0, 0xf8])
    while len(state['cities']) < len(v['cities']):
        state['cities'].append(dict(state['cities'][0], city_id=len(state['cities']) + 1))
    del state['cities'][len(v['cities']):]
    for city, (x, y, owner) in zip(state['cities'], v['cities']):
        city.update(city_x=x, city_y=y, owner=owner, size=3)
    holders = {(x, y): owner for x, y, owner in v['cities']}
    occupied = {(x, y): owner for x, y, owner, _k in v['units']}
    occupied[v['at']] = v['civ']
    for place, (terrain, river, ground) in v['tiles'].items():
        at = worlds.tile_index(*place)
        owner = occupied.get(place, holders.get(place, 15))
        state['tiles'][at:at + 6] = bytes([terrain | (RIVER if river else 0), ground | (UNIT if place in occupied else 0),
                                           0, 2 if terrain == OCEAN else 1, 0, owner << 4 | 8])
    state['units'] = []
    stacks = {}
    for x, y, owner, sort in [(*v['at'], v['civ'], MOVER)] + v['units']:
        i = len(state['units'])
        before = stacks.get((x, y), -1)
        if before >= 0:
            state['units'][before]['unit_next'] = i
        stacks[(x, y)] = i
        state['units'].append({
            'unit_x': x, 'unit_y': y, 'unit_flags': 0, 'unit_type': sort, 'unit_owner': owner, 'unit_moved': 0,
            'unit_damage': 0, 'unit_order': 0xff, 'unit_last_direction': 0xff, 'unit_home': 0xff,
            'unit_previous': before, 'unit_next': -1, 'unit_id': i + 1})
    state['units'][0].update(unit_moved=v['spent'], unit_damage=v['damage'], unit_order=v['order'],
                             unit_last_direction=v['last'])
    plain = {'type_flags': 0, 'type_flags_high': 0, 'type_obsolete': -1, 'type_domain': 0, 'type_moves': 3, 'type_range': 0,
             'type_attack': 2, 'type_defense': 2, 'type_hits': 10, 'type_fire': 1, 'type_cost': 4, 'type_hold': 0,
             'type_role': 1, 'type_advance': -1}
    state['types'][MOVER] = {**plain, 'type_flags': v['flags'] & 255, 'type_flags_high': v['flags'] >> 8,
                             'type_domain': v['domain'], 'type_moves': 3 * v['moves'], 'type_range': v['range'],
                             'type_hits': 10 * v['hits'], 'type_role': v['role']}
    state['types'][OTHER_LAND] = plain
    state['types'][OTHER_SHIP] = {**plain, 'type_domain': 2, 'type_hold': 2, 'type_moves': 9, 'type_role': 4}
    state['types'][OTHER_AIR] = {**plain, 'type_domain': 1, 'type_range': 2, 'type_moves': 18, 'type_role': 3}
    for terrain, cost in enumerate(MOVE_COST):
        state['grounds'][terrain]['ground_moves'] = cost
    for civ in state['civs']:
        civ.update(treaty={o: 0x2001 for o in worlds.CIVS}, advances={b: 0 for b in range(13)})
    for other, (ours, theirs) in WORDS.items():
        state['civs'][v['civ']]['treaty'][other] = ours
        state['civs'][other]['treaty'][v['civ']] = theirs
    state['world'].update(options=0x10 | (0x8000 if v['flat'] else 0), living=0xff, humans=1 << PERSON, player=PERSON,
                          current_civ=v['civ'], wonder_city=[-1] * 28)
    return state


def joined(values):
    return '+'.join(','.join(map(str, value)) for value in values) or '-'


def step(tot, world, v):
    world.load(tot, position(v))
    tot.put(LOCAL, PERSON)
    tot.put(KEY_STATE, KEYS, '<I')
    tot.put(TUTORIAL, 1 if v['tutorial'] else 0, '<B')
    tot.put(REFUSALS, v['refusals'], '<B')
    if 'goto' in v:
        tot.put(world.address(tot, 'unit_x', 0) + 0x14, v['goto'][0], '<h')
        tot.put(world.address(tot, 'unit_x', 0) + 0x16, v['goto'][1], '<h')
    random_state, used, messages, branch = [v['seed']], [0], [], []

    def draw(*_):
        used[0] += 1
        random_state[0] = random_state[0] * 214013 + 2531011 & 0xffffffff
        return random_state[0] >> 16 & 0x7fff

    def message(native, argument):
        name = native.read(argument(0) & 0xffffffff, 24).split(b'\0')[0].decode('latin1')
        messages.append(name)
        return 0

    def sound(_native, argument):
        messages.append('sound:%x' % argument(0))
        return 0

    def capture(native, _argument):
        messages.append('CAPTURE:%d:%d:%d' % (world.get(native, 'unit_damage', 0),
                                              world.get(native, 'unit_moved', 0, signed=False), used[0]))
        return 0
    replace = {address: (lambda _n, _a, value=value: value) for address, value in QUIET.items()}
    replace.update({RAND: draw, POPUP: message, CHOOSE: message, SOUND: sound, CAPTURE: capture, KEYS: lambda *_: (0, 4)})
    bit = 1 << v['civ']
    result = tot.run(MOVE, (0, v['direction'], 3), replace=replace, count=5_000_000,
                     watch={a: (lambda *_, name=name: branch.append(name)) for a, name in BRANCHES.items()})
    tiles = tot.uc.mem_read(worlds.TILES, worlds.TILE * worlds.WIDTH // 2 * worlds.HEIGHT)
    seen = [(x, y) for y in range(worlds.HEIGHT) for x in range(y % 2, worlds.WIDTH, 2)
            if tiles[worlds.tile_index(x, y) + 4] & bit]
    at = (world.get(tot, 'unit_x', 0), world.get(tot, 'unit_y', 0))
    done = ('moved' if at != v['at'] else 'stay') if not branch else '/'.join(branch)
    left = tot.run(LEFT, (0,))
    stay = at == v['at']
    return ' '.join(map(str, [
        v['kind'], v['civ'], int(v['flat']), ','.join(str(v[k]) for k in ('domain', 'moves', 'hits', 'flags', 'range', 'role')),
        v['damage'], v['spent'], '%x' % v['order'], '%d,%d,%d' % (*v['at'], v['direction']),
        joined((*p, t, int(r), g) for p, (t, r, g) in sorted(v['tiles'].items())), joined(v['units']), joined(v['cities']),
        v['seed'], '%x,%d,%d' % (v['last'], v['refusals'], v['tutorial']),
        result, done, '%d,%d' % at, world.get(tot, 'unit_moved', 0, signed=False), left,
        '%x' % world.get(tot, 'unit_order', 0, signed=False), used[0], random_state[0], '+'.join(messages) or '-',
        joined(seen) if stay else '*', '%x' % world.get(tot, 'unit_flags', 0, signed=False),
        tot.get(REFUSALS, '<B')]))


HEADER = '''# tools/movement_step_check.py: one step of 0x54c69b(unit, direction, 3) in civ2.bak a line.
# kind civ(1 person, 2 computer) flat type(domain,moves,hits,flags,range,role) damage spent orders x,y,direction
# tiles(x,y,terrain,river,improvements; elsewhere bare grassland) other_units(x,y,owner,type) cities(x,y,owner) seed
# extra(last direction,refusals in a row,tutorial)
# -> result branch x,y spent left orders draws crt_state messages seen(tiles the civ sees after a step that stays) flags refusals
# types: 21 land, 22 ship (hold 2), 23 aircraft. Diplomacy word of the mover's civ about, and from: 3 enemy; 4 ally;
# 5 peace; 6 ally by its own word only; 7 ally by the mover's word only; 0 barbarians. Move costs: %s
''' % ','.join(map(str, MOVE_COST))


def setup(pair):
    world = worlds.World(pair, [(MOVE, 0x59062c, 2)])
    return lambda job: [step(pair.tot, world, context(*job))]


def summary(lines):
    counts = collections.defaultdict(collections.Counter)
    zone, roll, refused = collections.Counter(), collections.Counter(), collections.Counter()
    for line in lines:
        f = line.split()
        who = 'person' if f[1] == '1' else 'computer'
        counts[f[0]][f[14]] += 1
        if f[14] == 'zone':
            zone['%s: %s, spent %s, orders %s, %s' % (
                who, f[21], 'unchanged' if f[5] == f[16] else 'all', f[18],
                'shows units' if f[22] != '-' else 'shows nothing')] += 1
        if int(f[19]) and f[0] != 'capture':
            roll['%s: %s' % (who, 'fails' if f[14] == 'roll-failed' else 'passes')] += 1
        if f[14] == 'roll-failed':
            refused['%s: result %s, left %s, orders %s' % (who, f[13], f[17], 'kept' if f[18] == f[6] else 'changed')] += 1
    return {'branches_by_kind': {k: dict(sorted(c.items())) for k, c in counts.items()}, 'zone_refusals': dict(sorted(zone.items())),
            'partial_move_rolls': dict(sorted(roll.items())), 'failed_rolls': dict(sorted(refused.items()))}


def build():
    pair = pairing.open_pair()
    jobs = [(kind, i) for kind, count in COUNTS.items() for i in range(count)]
    lines = case.spread(setup, jobs)
    text = HEADER + '\n'.join(lines) + '\n'
    report = {
        'command': 'python3 tools/movement_step_check.py --check', 'edition': 'ToT 1.1 (civ2.bak, unpatched)',
        'binary_sha256': hashlib.sha256(pair.tot.data).hexdigest(), 'source': 'native probe',
        'routines': {'move': '0x54c69b', 'enemy zone': '0x56b307 / 0x56b1d3', 'what a zone refusal shows': '0x54bde1',
                     'movement left': '0x568f99', 'spend all': '0x56cddc', 'partial-move roll': '0x54eb47'},
        'replaced': {'0x5b11d0': 'rand: the C runtime recurrence from the context\'s seed',
                     '0x53c765': 'the capture of a city: damage and movement spent at the call recorded',
                     '0x40cf90, 0x436000': 'messages: name recorded, answered 0', '0x45a4b0': 'sound: number recorded',
                     '0x57093f': 'the village test: no village', '0x526aca': 'the conversation of two civs that meet: not held',
                     'GetAsyncKeyState': '0',
                     'presentation': sorted(hex(a) for a in QUIET if a not in (HUT, TALK))},
        'contexts': len(lines), 'counts': COUNTS, 'vectors_sha256': hashlib.sha256(text.encode()).hexdigest(),
        'summary': summary(lines),
        'not_reached': ['attacks', 'villages', 'caravans and Diplomats', 'an allied city (rest)', 'other maps',
                        'ground closed to all units', 'a computer player\'s Go To (0x54ed2a)', 'network play',
                        'a second person at the same machine'],
        'uncertain': ['a road multiplier other than 3', 'a terrain whose move cost is 0']}
    return text, json.dumps(report, indent=1, sort_keys=True) + '\n'


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--vectors')
    ap.add_argument('--report')
    ap.add_argument('--check', action='store_true')
    args = ap.parse_args()
    text, report = build()
    for path, content in ((args.vectors, text), (args.report, report)):
        if path:
            with open(path, 'w', encoding='utf-8') as f:
                f.write(content)
    if args.check:
        same = [open(p, encoding='utf-8').read() == c for p, c in ((VECTORS, text), (REPORT, report))]
        print('ok' if all(same) else 'FAIL', same)
        return 0 if all(same) else 1
    print(json.dumps(json.loads(report)['summary'], indent=1))
    return 0


if __name__ == '__main__':
    sys.exit(main())
