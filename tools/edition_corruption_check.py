#!/usr/bin/env python3
"""C03: corruption and waste, in Test of Time 1.1 and MGE 5.4.0f (#778).

Two boundaries over the same authored world (tools/edition_world_check.py):

  loss    the corruption routine alone: one amount, a supplied capital distance,
          every government, celebration, Courthouse and Palace, and the scores it
          keeps for the other governments while a turn is processed
  city    the whole city recalculation: worker allocation, tile yields, support,
          the capital search, routes' second corruption, waste, moods

No call is replaced in either. The specification and the engine are evaluated
from their text; at the city boundary they get the gross amounts the original
they are compared with computed, and say only what is lost of them.

  python3 tools/edition_corruption_check.py --out docs/evidence/editions/case-C03-corruption.json
"""
import random
import sys

import edition_case_check as case
import edition_pair_check as pairing
import edition_world_check as worlds

LOSS, RECALCULATE = (0x4c35a2, 0x4e989a), (0x4c5268, 0x4eb4ed)
ROUTINES = {'loss': LOSS, 'divisor': (0x4c3551, 0x4e9849), 'capital': (0x4c13fe, 0x4e7967),
            'shields': (0x4c3919, 0x4e9c14), 'trade_and_moods': (0x4c45ff, 0x4ea8e4), 'recalculate': RECALCULATE}
FIELDS = ('lost', 'scores', 'trade_lost', 'shield_waste', 'capital_distance', 'capital_link', 'trade_now',
          'shields_now', 'shield_support', 'worked')
CITY = FIELDS[2:]
COMMUNISM, FUNDAMENTALISM, DEMOCRACY = 3, 4, 6


def cut(a, b):
    """Division toward zero, as idiv does."""
    return int(a / b) if abs(a) < 1 << 50 else (abs(a) // abs(b)) * (1 if (a < 0) == (b < 0) else -1)


def specification_loss(v):
    """C03, "Corruption helper and analysis scores"."""
    scores = [1000 + g for g in range(1, 6)]
    if v['amount'] < 1:
        return {'lost': 0, 'scores': scores}

    def divisor(g):
        return 4 if g <= 0 else 5 if g == 1 else 6 if g == 2 else 7 if g in (3, 4) else 8

    def distance_loss(g, d):
        a = d
        if g < 2 and d and v['human']:
            a = min(max(d + v['difficulty'], 0), 32)
        return cut(a * v['amount'] * 3, divisor(g) * 20)
    communist, g = v['government'] == COMMUNISM, v['government'] + v['celebrating']
    d = min(v['distance'], 16) if v['cap'] else v['distance']
    updating = v['processing'] and v['update']
    by_communism = cut(v['communism_distance'] * v['amount'] * 3, divisor(g) * 20)
    lost = min(max(by_communism if communist else distance_loss(g, d), 0), v['amount'])
    lost >>= v['courthouse'] or v['palace']
    if updating:
        for other in range(1, 6):
            if other == COMMUNISM:
                scores[other - 1] -= by_communism
            elif other != FUNDAMENTALISM:
                scores[other - 1] -= distance_loss(other + v['celebrating'], d)
    return {'lost': lost, 'scores': scores}


def engine_loss(v):
    """yields.rs `corruption`; its capital distance never leaves 0..32, and it keeps no scores."""
    if not 0 <= v['distance'] <= 32:
        return None
    if v['amount'] <= 0:
        return {'lost': 0}
    g = v['government'] + v['celebrating']
    f = 4 + (g >= 1) + (g >= 2) + (g >= 3) + (g >= 5)
    if v['government'] == COMMUNISM:
        d = v['communism_distance']
    else:
        d = min(v['distance'], 16) if v['cap'] else v['distance']
        if g <= 1 and d and v['human']:
            d = min(max(v['difficulty'] + d, 0), 32)
    lost = min(max(cut(v['amount'] * d * 3, f * 20), 0), v['amount'])
    return {'lost': lost >> (v['courthouse'] or v['palace'])}


def city_inputs(state, i, seen):
    city = state['cities'][i]
    civ = state['civs'][city['owner']]
    return {'government': civ['government'], 'celebrating': city['city_flags'] >> 1 & 1,
            'human': state['world']['humans'] >> city['owner'] & 1, 'difficulty': state['world']['difficulty'],
            'distance': seen['capital_distance'], 'communism_distance': state['world']['cosmic'][16],
            'courthouse': city['buildings'][0] >> 7 & 1, 'palace': city['buildings'][0] >> 1 & 1,
            'processing': 0, 'update': 0}


def specification_city(state, i, seen):
    """C03: "Shield waste" and the final trade corruption, from the gross amounts MGE computed."""
    v = city_inputs(state, i, seen)
    exempt = v['government'] in (FUNDAMENTALISM, DEMOCRACY)
    gross = seen['shields_now'] + seen['shield_waste']
    raw = specification_loss({**v, 'amount': gross - seen['shield_support'], 'cap': 1})['lost']
    w = cut(cut((3 - seen['capital_link']) * raw, 3), (v['government'] >> 1) + 1)
    waste = max(min(w, gross - (seen['shield_support'] + 1)), 0)
    building_palace = state['cities'][i]['production'] == -1 and seen['capital_city'] < 0
    if exempt or building_palace:
        waste = 0
    trade = specification_loss({**v, 'amount': seen['trade_now'], 'cap': 0})['lost']
    return {'trade_lost': 0 if exempt else trade, 'shield_waste': waste}


def engine_city(state, i, seen):
    """yields.rs `city_output`, from the gross amounts ToT computed."""
    v = city_inputs(state, i, seen)
    exempt = v['government'] in (FUNDAMENTALISM, DEMOCRACY)
    gross = seen['shields_now'] + seen['shield_waste']
    waste = 0 if exempt else engine_loss({**v, 'amount': gross - seen['shield_support'], 'cap': 1})['lost']
    if waste > 0:
        waste = min(max(cut(cut(waste * (3 - seen['capital_link']), 3), (v['government'] >> 1) + 1), 0), gross)
    return {'trade_lost': 0 if exempt else engine_loss({**v, 'amount': seen['trade_now'], 'cap': 0})['lost'],
            'shield_waste': waste}


def run_loss(world, native, state, v):
    side = 0 if native is world.tot else 1
    world.load(native, state)
    world.put(native, 'capital_distance', v['distance'])
    world.put(native, 'city_turn', v['processing'])
    for g in range(1, 6):
        world.put(native, 'government_score', 1000 + g, 1, g)
    lost = native.run(LOSS[side], (0, v['amount'], v['cap'], v['update']))
    return {'lost': lost, 'scores': [world.get(native, 'government_score', 1, g) for g in range(1, 6)]}


def loss_contexts():
    rng = random.Random(303)
    base = {'amount': 100, 'cap': 0, 'update': 0, 'processing': 0, 'government': 2, 'celebrating': 0, 'human': 1,
            'difficulty': 3, 'distance': 10, 'communism_distance': 10, 'courthouse': 0, 'palace': 0}
    yield 'the base case', base
    for g in range(7):
        yield 'government %d' % g, {**base, 'government': g}
        yield 'government %d, celebrating' % g, {**base, 'government': g, 'celebrating': 1}
        yield 'government %d while a turn is processed' % g, {**base, 'government': g, 'processing': 1, 'update': 1}
    for amount in (-5, 0, 1, 2, 19, 20, 21, 500):
        yield 'amount %d' % amount, {**base, 'amount': amount}
    for distance in (0, 1, 15, 16, 17, 32):
        yield 'distance %d, capped' % distance, {**base, 'distance': distance, 'cap': 1, 'government': 1}
        yield 'distance %d' % distance, {**base, 'distance': distance, 'government': 1}
    for court, palace in ((1, 0), (0, 1), (1, 1)):
        yield 'courthouse %d, palace %d' % (court, palace), {**base, 'courthouse': court, 'palace': palace}
    for n in range(2000):
        yield 'generated %d' % n, {
            'amount': rng.choice((rng.randrange(-3, 40), rng.randrange(400))), 'cap': rng.randint(0, 1),
            'update': rng.randint(0, 1), 'processing': rng.randint(0, 1), 'government': rng.randrange(7),
            'celebrating': rng.randint(0, 1), 'human': rng.randint(0, 1), 'difficulty': rng.randrange(6),
            'distance': rng.randrange(33), 'communism_distance': rng.choice((0, 10, 20)),
            'courthouse': rng.randint(0, 1), 'palace': rng.randint(0, 1)}


def loss_row(pair, world, name, v):
    state = worlds.random_state(random.Random(1), cities=1, units=0)
    state['cities'][0].update(owner=1, city_flags=2 * v['celebrating'],
                              buildings={0: v['courthouse'] << 7 | v['palace'] << 1, 1: 0, 2: 0, 3: 0, 4: 0})
    state['civs'][1]['government'] = v['government']
    state['world'].update(humans=2 * v['human'], difficulty=v['difficulty'],
                          cosmic=[*worlds.COSMIC[:16], v['communism_distance'], *worlds.COSMIC[17:]])
    return case.paired_row({'case': 'loss: ' + name, 'turn': None, 'phase': 'loss', 'actor': 0}, v, pair,
                           lambda n: run_loss(world, n, state, v),
                           specification=specification_loss(v), engine=engine_loss(v))


def city_rows(pair, world, number):
    rng, rows = random.Random('corruption %d' % number), []
    state = worlds.random_state(rng, cities=6, units=14)
    state['world']['cosmic'] = [*worlds.COSMIC[:16], rng.choice((0, 10)), *worlds.COSMIC[17:]]
    for city in state['cities']:
        city['city_flags'] = rng.choice((0, 0, 2))
        city['production'] = rng.choice((3, 3, -1))              # -1 is the Palace in both
        if rng.random() < 0.5:                                   # an industrial city, for the waste
            city['buildings'][1] |= 0x80
            city['buildings'][2] |= 1
    for i, city in enumerate(state['cities']):
        taken = {}

        def run(native):
            world.load(native, state)
            native.run(RECALCULATE[0 if native is pair.tot else 1], (i, 1), count=20_000_000)
            seen = {f: world.get(native, f, i) if f == 'worked' else world.get(native, f) for f in CITY}
            taken[native.label] = {**seen, 'capital_city': world.get(native, 'capital_city')}
            return seen
        row = case.paired_row({'case': 'city: world %d, city %d' % (number, i), 'turn': state['world']['turn'],
                               'phase': 'recalculation', 'actor': i},
                              {**city_inputs(state, i, {'capital_distance': None}), 'distance': 'found by the run',
                               'production': city['production']}, pair, run)
        row['specification'] = specification_city(state, i, taken['mge'])
        row['engine'] = engine_city(state, i, taken['tot'])
        rows.append(row)
    return rows


def causes(rows):
    """The city rows where the engine's waste is not ToT's, by whether the exemption for a first Palace applies."""
    out = {}
    for row in rows:
        if row['phase'] == 'recalculation' and row['engine']['shield_waste'] != row['tot']['shield_waste']:
            first = row['inputs']['production'] == -1 and row['tot']['capital_distance'] == 32
            key = 'a city without a capital builds a Palace' if first else 'other'
            out[key] = out.get(key, 0) + 1
    return {'engine_vs_tot': out}


def setup(pair):
    world = worlds.World(pair)
    return lambda job: city_rows(pair, world, job) if isinstance(job, int) else [loss_row(pair, world, *job)]


def experiment(pair):
    aligned = {name: pair.align(*entries, name) for name, entries in ROUTINES.items()}
    rows = case.spread(setup, [*loss_contexts(), *range(70)])
    return case.build({
        'case': 'C03-corruption',
        'command': 'python3 tools/edition_corruption_check.py --check '
                   'docs/evidence/editions/case-C03-corruption.json', 'causes': causes(rows),
        'rule': {'specification': 'C03, corruption helper, shield waste and final trade corruption',
                 'engine': 'crates/engine/src/yields.rs', 'issues': [778, 779]},
        'profile': {'mode': 'single player', 'patched': False},
        'executables': case.executables(pair),
        'routines': {k: pairing.summary(v) for k, v in aligned.items()},
        'initial_state': 'authored worlds of tools/edition_world_check.py: 40x24, one map, up to six cities; one city '
                         'for the loss contexts',
        'supplied_inputs': 'loss: the amount, the capital distance and the processing flag; city: none',
        'substitutions': [],
        'observation_boundary': 'loss: the return and five government scores; city: the shared results after the '
                                'recalculation. The texts are given the gross amounts of the original they are compared with',
        'bounds': 'governments 0 to 6, amounts -3 to 500, distance 0 to 32, authored rule tables, at most one Palace a civ, '
                  'no trade routes, one map',
        'unknown': ['a capital on another map (ToT alone: the capital link is then 0 by the instructions at 0x4c189b)',
                    'corruption with trade routes', 'the original rule tables of either game', 'either game in play']},
        rows, FIELDS)


if __name__ == '__main__':
    sys.exit(case.probe_main(experiment, __doc__))
