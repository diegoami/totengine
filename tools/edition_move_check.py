#!/usr/bin/env python3
"""U02: the cost of one step and what refuses it, in Test of Time 1.1 and MGE 5.4.0f (#778).

Runs each program's whole move routine for one unit of a computer civilization
that no human sees, onto a neighbouring empty tile: roads, railroads, rivers,
cities and airbases at either end, damage, moves already spent, zones of control
and the lottery for a step the unit cannot fully pay. rand() returns the same
supplied sequence to both. Messages, drawing and sound are replaced; the unit's
relocation, sight and the end of the move are the original code.

  python3 tools/edition_move_check.py --out docs/evidence/editions/case-U02-step.json
"""
import random
import sys

import edition_case_check as case
import edition_combat_check as combat
import edition_pair_check as pairing
import edition_world_check as worlds

MOVE, LEFT, RAND = (0x54c69b, 0x59062c), (0x568f99, 0x5b2c3d), 0x5b11d0
ROUTINES = {'move': MOVE, 'allowance': (0x568da2, 0x5b2a39), 'left': LEFT, 'enemy_zoc': (0x56b307, 0x5b4d8c),
            'adjacent_zoc_unit': (0x56b1d3, 0x5b4c63), 'relocate': (0x569afe, 0x5b36df)}
FIELDS = ('returned', 'at', 'spent', 'left', 'draws')
EXECUTE, OWNER, ENEMY = 2, 2, 3
IGNORES_ZOC, ALPINE = 1 << 1, 1 << 9
CITY_BIT, ROAD, RAIL, FORTRESS, POLLUTION, RIVER = 2, 0x10, 0x20, 0x40, 0x80, 0x80
AIRBASE = FORTRESS | CITY_BIT
OCEAN = 10
AT = (10, 12)
QUIET = {**worlds.PRESENTATION, 0x4029f0: ('handle waiting window messages', 0),
         0x4ede27: ('refresh an open city window', 0)}
GROUND = (0, 0, 0, ROAD, ROAD, ROAD | RAIL, CITY_BIT | ROAD, CITY_BIT, AIRBASE, AIRBASE, FORTRESS, POLLUTION | ROAD)


def around(place):
    """The eight neighbours in the originals' direction order; none of these contexts reaches an edge."""
    return [(place[0] + dx, place[1] + dy) for dx, dy in worlds.RING]


def context(number):
    rng = random.Random('step %d' % number)
    sea = rng.random() < 0.08
    v = {'domain': 2 if sea else 0, 'moves': rng.choice((1, 1, 2, 3)), 'hits': rng.choice((10, 20, 30)),
         'damage': rng.choice((0, 0, 0, 3, 9)), 'flags': rng.choice((0, 0, 0, 0, IGNORES_ZOC, ALPINE)),
         'moved': rng.choice((0, 0, 1, 2, 3, 4)), 'direction': rng.randrange(8),
         'from': [OCEAN if sea else rng.randrange(10), rng.randint(0, 1), 0 if sea else rng.choice(GROUND)],
         'to': [OCEAN if sea or rng.random() < 0.05 else rng.randrange(10), rng.randint(0, 1), 0], 'enemies': [],
         'seed': rng.randrange(1 << 30)}
    if v['to'][0] != OCEAN:
        v['to'][2] = rng.choice(GROUND)
    there = around(AT)[v['direction']]
    if rng.random() < 0.35:
        for _ in range(rng.randint(1, 2)):
            place = rng.choice(around(rng.choice((AT, there))))
            if place not in (AT, there) and list(place) not in v['enemies']:
                v['enemies'].append(list(place))
    return v


def is_city(ground):
    return ground & (CITY_BIT | FORTRESS) == CITY_BIT


def position(v):
    state = worlds.random_state(random.Random(4), cities=2, units=0)
    there = around(AT)[v['direction']]
    for y in range(AT[1] - 6, AT[1] + 7):                       # plain, empty, unowned ground around the step
        for x in range(y % 2, 30, 2):
            at = worlds.tile_index(x, y)
            state['tiles'][at:at + 6] = bytes([2, 0, 0, 1, 0, 0xf8])
    spots = [i for i, tile in enumerate((v['from'], v['to'])) if is_city(tile[2])]
    for i, city in enumerate(state['cities']):
        place = (AT, there)[i] if i in spots else (34, 3 + 16 * i)
        city.update(city_x=place[0], city_y=place[1], owner=OWNER if i in spots else 1, size=3)
    for place, tile in ((AT, v['from']), (there, v['to'])):
        at = worlds.tile_index(*place)
        owner = OWNER if place == AT or is_city(tile[2]) else 15
        state['tiles'][at:at + 6] = bytes([tile[0] | (RIVER if tile[1] and tile[0] != OCEAN else 0),
                                           tile[2] | (place == AT), 0, 2 if tile[0] == OCEAN else 1, 0, owner << 4 | 8])
    units = [(AT, OWNER, 20)] + [(tuple(place), ENEMY, 21) for place in v['enemies']]
    state['units'] = []
    for i, (place, owner, kind) in enumerate(units):
        state['units'].append({
            'unit_x': place[0], 'unit_y': place[1], 'unit_flags': 0, 'unit_type': kind, 'unit_owner': owner,
            'unit_moved': v['moved'] if i == 0 else 0, 'unit_damage': v['damage'] if i == 0 else 0, 'unit_order': 0xff,
            'unit_last_direction': 0xff, 'unit_home': 0xff, 'unit_previous': -1, 'unit_next': -1, 'unit_id': i + 1})
        if i:
            at = worlds.tile_index(*place)
            state['tiles'][at + 1] |= 1
            state['tiles'][at + 5] = owner << 4 | 8
    state['types'][20] = {
        'type_flags': v['flags'] & 255, 'type_flags_high': v['flags'] >> 8, 'type_obsolete': -1,
        'type_domain': v['domain'], 'type_moves': 3 * v['moves'], 'type_range': 0, 'type_attack': 2, 'type_defense': 2,
        'type_hits': v['hits'], 'type_fire': 1, 'type_cost': 4, 'type_hold': 0, 'type_role': 0, 'type_advance': -1}
    state['types'][21] = {**state['types'][20], 'type_domain': 0, 'type_flags': 0, 'type_flags_high': 0}
    for civ in state['civs']:
        civ['treaty'] = {o: 0x2001 for o in worlds.CIVS}
    state['world'].update(options=0x10, living=0xff, humans=2, player=1, current_civ=OWNER, wonder_city=[-1] * 28)
    return state


def controlled(v, place, city):
    """U02, "In enemy ZOC": no city here, and an enemy unit on a neighbour of the same medium."""
    grounds = {AT: v['from'][0], around(AT)[v['direction']]: v['to'][0]}
    here = grounds[place] == OCEAN
    return not city and any(list(n) in v['enemies'] and (grounds.get(n) == OCEAN) == here for n in around(place))


def specification(v):
    """U02, "Land checks" 1, boarding and landfall refusals, "Cost of an ordinary step" and the lottery."""
    r, there = worlds.COSMIC[0], around(AT)[v['direction']]
    land = v['domain'] == 0
    allowed = combat.allowance({**v, 'domain': combat.SEA if not land else combat.LAND})
    left, spent = max(allowed - v['moved'], 0), v['moved']
    stay = {'returned': 0, 'at': list(AT), 'spent': spent, 'left': left, 'draws': 0}
    if land and controlled(v, AT, is_city(v['from'][2])) and controlled(v, there, is_city(v['to'][2])) \
            and not v['flags'] & IGNORES_ZOC:
        return stay
    if land and v['to'][0] == OCEAN or left == 0:
        return stay
    a, b = v['from'][2], v['to'][2]
    dx, dy = worlds.RING[v['direction']]
    if not land:
        cost = r
    elif a & (CITY_BIT | RAIL) and b & (CITY_BIT | RAIL):       # "a City component does not require a city record"
        cost = 0
    elif v['flags'] & ALPINE:
        cost = 1
    elif a & (CITY_BIT | ROAD) and b & (CITY_BIT | ROAD):
        cost = 1
    elif v['from'][1] and v['to'][1] and abs(dx) == 1 and abs(dy) == 1:
        cost = 1
    else:
        cost = worlds.grounds()[v['to'][0]]['ground_moves'] * r
    drawn = 0
    if left < cost and land and spent:
        roll = 0
        if cost > 1:
            roll, drawn = next(combat.draws(v['seed'])) % cost, 1
        if left <= roll:
            return {'returned': 1, 'at': list(AT), 'spent': allowed, 'left': 0, 'draws': drawn}
    return {'returned': 1, 'at': list(there), 'spent': spent + cost, 'left': max(allowed - spent - cost, 0),
            'draws': drawn}


def engine(v):
    """movement.rs `move_unit_with_routes` with no route supplied and the lottery on, as capture.rs calls it."""
    there = around(AT)[v['direction']]
    allowed = combat.allowance({**v, 'domain': combat.SEA if v['domain'] == 2 else combat.LAND})
    remaining = max(allowed - v['moved'], 0)
    if remaining == 0 or v['domain'] == 0 and v['to'][0] == OCEAN:
        return {'at': list(AT), 'left': remaining, 'draws': 0}
    if v['domain'] == 2:
        cost = 3
    elif v['to'][2] & RAIL:
        cost = 0
    elif v['to'][2] & ROAD:
        cost = 1
    else:
        cost = max(worlds.grounds()[v['to'][0]]['ground_moves'], 1) * 3
    watched = [any(list(n) in v['enemies'] for n in around(place)) for place in (AT, there)]
    ended, drawn = all(watched), 0
    if v['domain'] == 0 and not ended and remaining < allowed and remaining < cost:
        drawn = 1
        if next(combat.draws(v['seed'])) % cost >= remaining:
            return {'at': list(AT), 'left': 0, 'draws': drawn}
    return {'at': list(there), 'left': 0 if ended else max(remaining - cost, 0), 'draws': drawn}


def step_row(pair, world, number):
    v = context(number)
    state, quiet = position(v), worlds.presentation(pair, QUIET)
    rand = (RAND, pair.callee(RAND))

    def run(native):
        side = 0 if native is pair.tot else 1
        world.load(native, state)
        sequence, used = combat.draws(v['seed']), [0]

        def draw(*_):
            used[0] += 1
            return next(sequence)
        returned = native.run(MOVE[side], (0, v['direction'], EXECUTE), replace={**quiet[native.label], rand[side]: draw},
                              count=5_000_000)
        return {'returned': returned, 'at': [world.get(native, 'unit_x', 0), world.get(native, 'unit_y', 0)],
                'spent': world.get(native, 'unit_moved', 0, signed=False), 'left': native.run(LEFT[side], (0,)),
                'draws': used[0]}
    return [case.paired_row({'case': 'step %d' % number, 'turn': state['world']['turn'], 'phase': 'move', 'actor': 0},
                            v, pair, run, specification=specification(v), engine=engine(v))]


def causes(rows):
    """Where the differing rows lie: every difference between the originals must have an airbase in it."""
    editions, own = {}, {}
    for row in rows:
        v = row['inputs']
        ends = [v['from'][2], v['to'][2]]
        if row['tot'] != row['mge']:
            what = 'an airbase at an end of the step' if AIRBASE in [g & AIRBASE for g in ends] else 'other'
            editions[what] = editions.get(what, 0) + 1
        said = engine(v)
        if any(said[f] != row['tot'][f] for f in said):
            watched = [any(list(n) in v['enemies'] for n in around(p)) for p in (AT, around(AT)[v['direction']])]
            what = 'both tiles next to an enemy unit' if all(watched) else \
                'a road, railroad or city at an end' if any(g & (ROAD | RAIL) or is_city(g) for g in ends) else \
                'a unit that treats all squares as road' if v['flags'] & ALPINE else \
                'a river at both ends' if v['from'][1] and v['to'][1] else 'other'
            own[what] = own.get(what, 0) + 1
    return {'mge_vs_tot': editions, 'engine_vs_tot': own}


def setup(pair):
    world = worlds.World(pair, [(*MOVE, 2)])
    pair.align(*MOVE)
    return lambda job: step_row(pair, world, job)


def experiment(pair):
    aligned = {name: pair.align(*entries, name) for name, entries in ROUTINES.items()}
    rows = case.spread(setup, range(2400))
    return case.build({
        'case': 'U02-step',
        'command': 'python3 tools/edition_move_check.py --check '
                   'docs/evidence/editions/case-U02-step.json', 'causes': causes(rows),
        'rule': {'specification': 'U02, allowance, enemy zone of control, cost of an ordinary step, charge',
                 'engine': 'crates/engine/src/movement.rs', 'issues': [778, 779]},
        'profile': {'mode': 'single player, a computer civilization unseen by the human', 'patched': False},
        'executables': case.executables(pair),
        'routines': {k: pairing.summary(v) for k, v in aligned.items()},
        'initial_state': 'one land unit or ship with authored moves, damage and flags, two authored tiles with terrain, '
                         'river, road, railroad, own city, airbase, fortress or pollution, and up to two enemy units nearby',
        'supplied_inputs': 'the sequence rand() returns; how many values were taken is observed',
        'substitutions': [text for text, _v in dict.fromkeys(QUIET.values())],
        'observation_boundary': 'the return of the move routine, the unit\'s tile, its spent and remaining moves',
        'bounds': 'an empty destination, no order, no hut, no cargo, one map; the engine is read for a call without a '
                  'supplied route',
        'unknown': ['a human player\'s move and its messages', 'attacks, boarding, landfall, aircraft and Go To',
                    'moves between ToT\'s maps', 'either game in play']},
        rows, FIELDS)


if __name__ == '__main__':
    sys.exit(case.probe_main(experiment, __doc__))
