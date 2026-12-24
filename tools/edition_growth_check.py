#!/usr/bin/env python3
"""C05: food and growth at a turn transition, in Test of Time 1.1 and MGE 5.4.0f (#778).

Runs each program's own city turn from its entry to the call of the production
phase. That stretch holds the food phase (famine, or growth with granary,
aqueduct and sewer), the full recalculation and this turn's food collection.
Messages, drawing and sound are replaced; the production choice an AI city makes
on reaching size 2 and the check whether a civ is eliminated are recorded, not
run. A second boundary runs the routine that
sets the food box's rows alone, over difficulty, turn, rank, wonders and advances.

  python3 tools/edition_growth_check.py --out docs/evidence/editions/case-C05-growth.json
"""
import random
import sys

import edition_case_check as case
import edition_pair_check as pairing
import edition_world_check as worlds

TURN, PRODUCTION, ROWS = (0x4cb01d, 0x4f0a9c), (0x4c6208, 0x4ec3fe), (0x4c19e0, 0x4e7eb1)
ROUTINES = {'city_turn': TURN, 'food_phase': (0x4c596b, 0x4ebbde), 'rows': ROWS,
            'missing_facility': (0x434ce5, 0x441a79), 'recalculate': (0x4c5268, 0x4eb4ed)}
CHOOSE, WINDOW, ELIMINATED = 0x434d81, 0x411c50, 0x48bb52
FIELDS = ('reached_production', 'size', 'food_box', 'city_lost', 'units_left', 'calls', 'food_surplus', 'food_now',
          'worked', 'food_rows', 'settler_food')
ROCKETRY, FISSION, SPACE_FLIGHT = 73, 58, 76


def cut(a, b):
    return abs(a) // b * (1 if a >= 0 else -1)


def signed8(v):
    return (v & 255) - 256 if v & 128 else v & 255


def specification_rows(v):
    """C05, "Food-factor entry" and "Shared AI factor algorithm"."""
    settler = v['cosmic'][5 if v['government'] <= 2 else 6]
    if v['humans'] >> v['civ'] & 1:
        return {'food_rows': v['cosmic'][3], 'settler_food': settler}
    rows = 13 - v['difficulty'] + (v['difficulty'] < 3) + (v['difficulty'] == 0)
    if v['turn'] > 200 and v['difficulty'] > 1 and v['humans'] >> v['top_rank'] & 1:
        def human(mask):
            return mask & v['humans'] != 0

        def other(mask):                       # a nonhuman knows it, or civilization 7 does
            return mask & ~v['humans'] & 255 != 0 or mask >> 7 & 1
        p = 2
        if v['manhattan'] != -1 and other(v['rocketry']):
            p = 1
            if not human(v['rocketry']) or not human(v['fission']):
                p = 0
        a = p
        if v['apollo'] != -1 and other(v['space_flight']):
            a = p - 1
            if not human(v['space_flight']):
                a = p - 2
        rows -= min(max(a, 0), 2)
    if v['cosmic'][3] != 10:
        rows = cut(v['cosmic'][3] * rows, 10)
        rows += rows & 1
    return {'food_rows': rows, 'settler_food': settler}


def specification_turn(state, i, seen):
    """C05, "Food turn" and "This turn's food accumulation"; the yields are the original's own."""
    city = state['cities'][i]
    owner, civ, cosmic = city['owner'], state['civs'][city['owner']], state['world']['cosmic']
    human = state['world']['humans'] >> owner & 1
    built = sum(b << 8 * k for k, b in city['buildings'].items())
    size, box, calls = city['size'], city['food_box'], []
    alive = [j for j, u in enumerate(state['units'])]
    settlers = [j for j in alive if state['types'][state['units'][j]['unit_type']]['type_role'] == 5
                and state['units'][j]['unit_home'] == i]
    rows = specification_rows({**state['world'], 'civ': owner, 'government': civ['government'],
                               'manhattan': state['world']['wonder_city'][23],
                               'apollo': state['world']['wonder_city'][25], 'rocketry': 0, 'fission': 0,
                               'space_flight': 0})['food_rows']
    lost = 0
    if box < 0:
        if not settlers:
            size -= 1
            if size < 1:
                return {'reached_production': 0, 'city_lost': 1, 'calls': ['check_civ_eliminated']}
        elif human or state['world']['humans'] & city['city_known']:
            alive.remove(settlers[0])
        box = 0
    elif box >= (size + 1) * rows:
        wanting = cosmic[9] <= size and not built >> 9 & 1 or cosmic[10] <= size and not built >> 23 & 1
        size += 1
        wonder = state['world']['wonder_city'][0]
        pyramids = wonder >= 0 and state['cities'][wonder]['owner'] == owner
        box = (size + 1) * (cosmic[3] // 2) if built >> 3 & 1 or pyramids else 0
        size -= bool(wanting)
        if not human and size == 2:
            calls.append('choose_production')
    left = seen['settlers'] * seen['settler_food']
    surplus = seen['food_now'] - (size * cosmic[2] + left)
    if surplus >= 0:                           # C02's food-stock marker, set while the workers are assigned
        box = max(box, 0)
    elif box == 0:
        box = -1
    return {'reached_production': 1, 'size': size, 'food_box': box + surplus, 'city_lost': lost,
            'units_left': alive, 'calls': calls, 'food_surplus': surplus}


def engine_rows(v):
    """growth.rs `food_rows`, that is production.rs `production_rows` with the turn less one."""
    cosmic, d, humans = v['cosmic'][3], v['difficulty'], v['humans']
    if humans & 1 << (v['civ'] & 31):
        return {'food_rows': cosmic}
    rows = 13 - d + int(d < 3) + int(d == 0)
    if v['turn'] - 1 >= 200 and d > 1 and humans & 1 << (v['top_rank'] & 31):
        adjustment = 2
        if v['manhattan'] != -1 and signed8(v['rocketry']) & ~humans:
            adjustment -= 1
            if v['rocketry'] & humans == 0 or v['fission'] & humans == 0:
                adjustment -= 1
        if v['apollo'] != -1 and signed8(v['space_flight']) & ~humans:
            adjustment -= 1
            if v['space_flight'] & humans == 0:
                adjustment -= 1
        rows -= max(0, min(adjustment, 2))
    if cosmic != 10:
        rows = cosmic * rows // 10
        rows += rows & 1
    return {'food_rows': rows}


def engine_turn(state, i, seen):
    """city_phase.rs `run_city_phase` up to production, with growth.rs and the marker of workers.rs."""
    city, world = state['cities'][i], state['world']
    has = {b: city['buildings'][b // 8] >> b % 8 & 1 for b in (3, 9, 23)}
    size, box = city['size'], city['food_box']
    units = list(range(len(state['units'])))
    if box < 0:
        settler = next((j for j, u in enumerate(state['units'])
                        if u['unit_home'] == i and state['types'][u['unit_type']]['type_role'] == 5), None)
        if settler is None:
            size -= 1
            if size <= 0:
                return {'city_lost': 1}
        elif world['humans'] & 1 << city['owner'] or signed8(city['city_known']) & world['humans']:
            units.remove(settler)
        box = 0
    elif (size + 1) * seen['food_rows'] <= box:
        blocked = size >= world['cosmic'][9] and not has[9] or size >= world['cosmic'][10] and not has[23]
        pyramids = world['wonder_city'][0]
        granary = has[3] or pyramids >= 0 and state['cities'][pyramids]['owner'] == city['owner']
        box = (size + 2) * (world['cosmic'][3] // 2) if granary else 0
        size = size if blocked else size + 1
    eaten = size * world['cosmic'][2] + seen['settlers'] * seen['settler_food']
    if eaten <= seen['food_now']:
        box = 0 if box < 0 else box
    elif box == 0:
        box = -1
    return {'city_lost': 0, 'size': size, 'food_box': box + seen['food_now'] - eaten, 'units_left': units}


def turn_state(number):
    rng = random.Random('growth %d' % number)
    state = worlds.random_state(rng, cities=5, units=10)
    state['world'].update(cosmic=[*worlds.COSMIC[:3], rng.choice((10, 10, 10, 9, 8)), *worlds.COSMIC[4:]],
                          top_rank=rng.choice((1, 2)), city_turn=0, current_civ=1)
    for city in state['cities']:
        city['size'] = rng.choice((1, 1, 2, 3, 7, 8, 9, 11, 12, 13, rng.randrange(1, 20)))
        rows = 10
        city['food_box'] = rng.choice((-1, -3, 0, (city['size'] + 1) * rows - 1, (city['size'] + 1) * rows,
                                       (city['size'] + 1) * 8, 300, rng.randrange(0, 120)))
        city['city_known'] = rng.choice((0, 0xff, 0xff))
        city['production'], city['shield_box'] = 3, 0
    for unit in state['units']:
        if rng.random() < 0.4 and state['types'][unit['unit_type']]['type_domain'] == 0:
            unit['unit_type'] = 0                                    # a settler type
    return state


def turn_rows(pair, world, number):
    state, rows = turn_state(number), []
    quiet = worlds.presentation(pair)
    choose, window, gone = ((a, pair.callee(a)) for a in (CHOOSE, WINDOW, ELIMINATED))
    for i, city in enumerate(state['cities']):
        taken = {}

        def run(native):
            side, calls = 0 if native is pair.tot else 1, []
            world.load(native, state)
            replace = {**quiet[native.label], window[side]: lambda *_: -1,
                       choose[side]: lambda *_: calls.append('choose_production'),
                       gone[side]: lambda *_: calls.append('check_civ_eliminated')}
            native.run(TURN[side], (i,), replace=replace, stops=(PRODUCTION[side],), count=5_000_000)
            alive = world.get(native, 'city_id', i) != 0
            seen = {'reached_production': int(native.stopped is not None), 'city_lost': int(not alive), 'calls': calls}
            if native.stopped is not None:
                seen.update({f: world.get(native, f, i) for f in ('size', 'food_box', 'worked')},
                            units_left=[j for j in range(len(state['units'])) if world.get(native, 'unit_id', j)],
                            **{f: world.get(native, f) for f in ('food_surplus', 'food_now', 'food_rows',
                                                                 'settler_food')})
                taken[native.label] = {**seen, 'settlers': world.get(native, 'settlers')}
            else:
                taken[native.label] = {'settlers': 0, 'settler_food': 0, 'food_now': 0, 'food_rows': 1 << 20}
            return seen
        row = case.paired_row({'case': 'turn: world %d, city %d' % (number, i), 'turn': state['world']['turn'],
                               'phase': 'food', 'actor': i},
                              {'size': city['size'], 'food_box': city['food_box'], 'owner': city['owner'],
                               'known_to': city['city_known'], 'buildings': city['buildings'],
                               'difficulty': state['world']['difficulty']}, pair, run)
        row['specification'] = specification_turn(state, i, taken['mge'])
        row['engine'] = engine_turn(state, i, taken['tot'])
        rows.append(row)
    return rows


def rows_row(pair, world, number):
    rng = random.Random('rows %d' % number)
    state = worlds.random_state(rng, cities=1, units=0)

    def mask():
        return rng.choice((0, rng.randrange(256), 0x80))
    v = {'civ': rng.randrange(1, 8), 'humans': rng.choice((2, 6, 0x82, 0x80)), 'difficulty': rng.randrange(6),
         'turn': rng.choice((1, 199, 200, 201, 202, 400)), 'top_rank': rng.randrange(8),
         'government': rng.randrange(7), 'manhattan': rng.choice((-1, -2, 0)), 'apollo': rng.choice((-1, -2, 0)),
         'rocketry': mask(), 'fission': mask(), 'space_flight': mask(),
         'cosmic': [2, 2, 2, rng.choice((10, 10, 8, 9, 15, 20)), 10, 1, 2]}
    wonders = [-1] * 28
    wonders[23], wonders[25] = v['manhattan'], v['apollo']
    masks = [0] * 100
    masks[ROCKETRY], masks[FISSION], masks[SPACE_FLIGHT] = v['rocketry'], v['fission'], v['space_flight']
    state['world'].update(humans=v['humans'], difficulty=v['difficulty'], turn=v['turn'], top_rank=v['top_rank'],
                          wonder_city=wonders, knowledge=masks, cosmic=[*v['cosmic'], *worlds.COSMIC[7:]])
    state['civs'][v['civ']]['government'] = v['government']

    def run(native):
        world.load(native, state)
        native.run(ROWS[0 if native is pair.tot else 1], (0, v['civ']))
        return {f: world.get(native, f) for f in ('food_rows', 'settler_food')}
    return [case.paired_row({'case': 'rows %d' % number, 'turn': v['turn'], 'phase': 'rows', 'actor': v['civ']}, v,
                            pair, run, specification=specification_rows(v), engine=engine_rows(v))]


def setup(pair):
    world = worlds.World(pair)
    for name in ('city_turn', 'food_phase'):
        pair.align(*ROUTINES[name])
    return lambda job: (turn_rows if job[0] == 'turn' else rows_row)(pair, world, job[1])


def experiment(pair):
    aligned = {name: pair.align(*entries, name) for name, entries in ROUTINES.items()}
    rows = case.spread(setup, [('turn', n) for n in range(110)] + [('rows', n) for n in range(1200)])
    return case.build({
        'case': 'C05-growth',
        'command': 'python3 tools/edition_growth_check.py --check '
                   'docs/evidence/editions/case-C05-growth.json',
        'rule': {'specification': 'C05, food-factor entry, food turn and food accumulation; C02, food-stock marker',
                 'engine': 'crates/engine/src/city_phase.rs, growth.rs, production.rs, workers.rs', 'issues': [778, 779]},
        'profile': {'mode': 'single player', 'patched': False},
        'executables': case.executables(pair),
        'routines': {k: pairing.summary(v) for k, v in aligned.items()},
        'initial_state': 'authored worlds of tools/edition_world_check.py with five cities, settlers and food boxes around '
                         'each threshold',
        'supplied_inputs': 'none during a turn; the rows contexts supply every value the routine reads',
        'substitutions': [text for text, _v in dict.fromkeys(worlds.PRESENTATION.values())]
        + ['no city window is open', "the production choice of an AI city reaching size 2, and the check whether losing a city ends its "
           'civ, are recorded, not run'],
        'observation_boundary': 'the call of the production phase, or the end of the turn if the city is lost. The texts get '
                                'the food the original they are compared with harvested',
        'bounds': 'sizes 1 to 19, food box -3 to 300, no food trade routes; the engine is read for size, box, '
                  'units and loss of the city, given the food rows ToT computed',
        'unknown': ['famine with food trade routes', 'production, support and disorder later in the same turn',
                    'the messages shown', 'either game in play']},
        rows, FIELDS)


if __name__ == '__main__':
    sys.exit(case.probe_main(experiment, __doc__))
