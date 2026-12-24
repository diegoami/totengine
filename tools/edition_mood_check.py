#!/usr/bin/env python3
"""C04: happiness, disorder and celebration, in Test of Time 1.1 and MGE 5.4.0f (#778).

Two boundaries over the same authored worlds (tools/edition_world_check.py):

  stages      a whole city recalculation, no call replaced: the five normalized
              mood stages, the final counters and what fed them
  transition  the phase that follows it in a city's turn: disorder, its duration,
              order restored, tax, celebration and celebration growth. Messages,
              drawing and sound are replaced, and so are the production choice and
              the change of government: they are recorded as calls, not run

  python3 tools/edition_mood_check.py --out docs/evidence/editions/case-C04-mood.json
"""
import random
import sys

import edition_case_check as case
import edition_pair_check as pairing
import edition_world_check as worlds

RECALCULATE, PHASE = (0x4c5268, 0x4eb4ed), (0x4c998e, 0x4ef578)
ROUTINES = {'stages': (0x4c45ff, 0x4ea8e4), 'normalize': (0x4c3d3b, 0x4ea031), 'phase': PHASE,
            'support': (0x4c1bdf, 0x4e80b1), 'missing_facility': (0x434ce5, 0x441a79)}
CHILDREN = {'choose_production': 0x434d81, 'change_government': 0x52588e}
STAGES = ('happy_by_stage', 'unhappy_by_stage', 'angry_by_stage')
FEEDS = ('luxury', 'unassigned', 'aggressive', 'home_attack')
AFTER = ('size', 'city_flags', 'gold', 'calls')
FIELDS = (*STAGES, 'happy', 'unhappy', 'returned', *FEEDS, *AFTER)
MONOTHEISM = 55
FLAGS = (0, 1, 2, 3, 0x4000, 0x4001, 0x6001, 0x106001, 0x4002, 0x2001)


def knows(civ, advance):
    return civ['advances'][advance >> 3] >> (advance & 7) & 1


def counters(state, i, seen):
    """What the text calls the city, its civilization and its shared inputs."""
    city = state['cities'][i]
    owner, civ = city['owner'], state['civs'][city['owner']]
    built = sum(v << 8 * k for k, v in city['buildings'].items())
    wonders = state['world']['wonder_city']
    at = [u for u in state['units'] if (u['unit_x'], u['unit_y']) == (city['city_x'], city['city_y'])]
    return {'slot': i, 'size': city['size'], 'government': civ['government'], 'cities': civ['cities_total'],
            'human': state['world']['humans'] >> owner & 1, 'difficulty': state['world']['difficulty'],
            'large_map': state['world']['game_flags'] >> 2 & 1, 'content': state['world']['cosmic'][7],
            'riot': state['world']['cosmic'][8], 'has': lambda b: built >> b & 1, 'knows': lambda a: knows(civ, a),
            'holds': lambda w: int(wonders[w] >= 0 and state['cities'][wonders[w]]['owner'] == owner),
            'here': lambda w: int(wonders[w] == i),
            'garrison': sum(state['types'][u['unit_type']]['type_attack'] != 0 for u in at),
            **{k: seen[k] for k in FEEDS}}


def cut(a, b):
    return abs(a) // b * (1 if a >= 0 else -1)


def specification_stages(v):
    """C04: the normalization and stages 0 to 4."""
    s, free = v['size'], v['unassigned']
    h, u, a, out = 0, 0, 0, []

    def clamp(x, lo, hi):
        return min(max(x, lo), hi)

    def normalize():
        nonlocal h, u, a
        h = clamp(h, 0, s)
        while a and u < a:
            a, u = a - 1, u + 1
        u = clamp(u, 0, s)
        while u + h > clamp(s - free, 0, 99):
            if a == 0:
                h = clamp(h - 1, 0, s)
            else:
                a -= 1
            u = clamp(u - 1, 0, s)
        while a and u + h < s - free:
            a, u = a - 1, u + 1
        out.append((h & 255, u & 255, a & 255))
    g = v['government']
    if v['human']:
        f = v['riot'] - 2 * v['difficulty'] + 2 * v['large_map']
        d = cut(((g >> 1) + 2) * f, 2)
        d = 1 if d < 2 else d
        limit = v['content'] - v['difficulty']
        if limit < 3 and v['has'](1) and v['aggressive'] == 0 and v['home_attack'] == 0:
            limit = 2
        u = (s - 1) - (limit - 2)
        if g != 3:
            u += cut(v['cities'] - d + v['slot'] % d, d)
    else:
        u = (s - 1) - (v['content'] - 5)
    if s < u:
        a, u = u - s, s
    normalize()
    h = v['luxury'] >> 1
    normalize()
    if v['has'](14):
        u -= 3 + v['knows'](24)
    if v['knows'](MONOTHEISM) and (v['has'](11) or v['holds'](10)):
        u -= (0 if v['knows'](15) else 1) + (3 if v['knows'](82) else 2)
    if v['has'](4):
        u -= (v['knows'](56) + v['knows'](9)) * (2 if v['holds'](5) else 1)
    if (v['has'](7) or v['has'](1)) and g == 6:
        h += 1
    normalize()
    if g == 4:
        a = u = 0
    elif g < 5:
        martial = min(v['garrison'] * (2 if g == 3 else 1), 6 if g == 3 else 3)
        u -= clamp(martial, 0, u)
    else:
        m = 0 if v['holds'](21) or v['has'](33) else 1
        m += g == 6
        n = v['aggressive']
        if m:
            u += m * (n - 1 if n and g == 5 else n)
    normalize()
    if v['holds'](1):
        h += 1 + 2 * v['here'](1)
    h += v['holds'](27)
    if v['here'](13):
        u = 0
    u -= 2 * v['holds'](15)
    normalize()
    return dict(zip(STAGES, ([list(x) for x in zip(*out)])), happy=h, unhappy=u, returned=h - u)


def engine_stages(v):
    """happiness.rs `calculate_happiness_stages`, with its own order of operations."""
    size, spare, gov = v['size'], v['unassigned'], v['government']
    has, know, holds, here = v['has'], v['knows'], v['holds'], v['here']
    stages = []

    def normalize(h, u, a):
        def within(x):
            return min(max(x, 0), size)
        h = within(h)
        while a and a > u:
            a, u = a - 1, u + 1
        u = within(u)
        while min(max(size - spare, 0), 99) < h + u:
            if a:
                a -= 1
            else:
                h = within(h - 1)
            u = within(u - 1)
        while a and size - spare > h + u:
            a, u = a - 1, u + 1
        stages.append((h, u, a))
        return h, u, a
    if v['human']:
        factor = max(cut((v['riot'] - 2 * v['difficulty'] + (2 if v['large_map'] else 0)) * ((gov >> 1) + 2), 2), 1)
        initial = v['content'] - v['difficulty']
        if initial <= 2 and has(1) and v['aggressive'] == 0 and v['home_attack'] == 0:
            initial = 2
        u = size + 1 - initial + (0 if gov == 3 else cut(v['cities'] - factor + v['slot'] % factor, factor))
    else:
        u = size + 4 - v['content']
    h, u, a = normalize(0, min(u, size), max(u - size, 0))
    h, u, a = normalize(v['luxury'] >> 1, u, a)
    if has(14):
        u -= 3 + know(24)
    if know(55) and (has(11) or holds(10)):
        u -= 3 - know(15) + know(82)
    if has(4):
        u -= (know(56) + know(9)) * (2 if holds(5) else 1)
    if (has(7) or has(1)) and gov == 6:
        h += 1
    h, u, a = normalize(h, u, a)
    if gov == 4:
        u = a = 0
    elif gov < 5:
        u -= min(max(min(v['garrison'] * (2 if gov == 3 else 1), 6 if gov == 3 else 3), 0), max(u, 0))
    else:
        suppressed = has(33) or holds(21)
        n = max(v['aggressive'] - (gov == 5), 0) if v['aggressive'] else 0
        u += n * ((0 if suppressed else 1) + (gov == 6))
    h, u, a = normalize(h, u, a)
    if holds(1):
        h += 3 if here(1) else 1
    if holds(27):
        h += 1
    if here(13):
        u = 0
    if holds(15):
        u -= 2
    h, u, a = normalize(h, u, a)
    return dict(zip(STAGES, ([list(x) for x in zip(*stages)])), happy=h, unhappy=u, returned=h - u)


def specification_phase(v):
    """C04's city-turn operation, from the captured margin to the end of celebration."""
    size, flags, gold, calls = v['size'], v['flags'], v['gold'], []
    if v['owner'] == 0:
        return {'size': size, 'city_flags': flags, 'gold': gold, 'calls': calls}
    h, u, g = v['happy'], v['unhappy'], v['government']
    if h - u < 0:
        if not flags & 1:
            flags |= 0x4001
            if not v['human']:
                calls.append('choose_production')
        else:
            if not v['human']:
                calls.append('choose_production')
            if flags & 0x2000:
                flags |= 0x100000
            flags |= 0x2000
            if v['human'] and g == 6:
                calls.append('change_government')
    else:
        flags &= ~0x4000
        if h == u and v['net_shields'] > 0 and v['surplus'] >= 0:
            flags |= 0x4000
        if flags & 1:
            flags &= ~0x102001
            if not v['human']:
                calls.append('choose_production')
        if g != 0:
            gold += v['tax']
    if u == 0 and size > 2 and (size + 1) >> 1 <= h and g != 0:
        if not flags & 2:
            flags |= 2
        elif g > 4 and v['eaten'] < v['food'] and not v['facility']:
            size += 1
    else:
        flags &= ~2
    return {'size': size, 'city_flags': flags, 'gold': gold, 'calls': calls}


def engine_phase(v):
    """happiness.rs `transition`; its two requests are the calls."""
    out = {'size': v['size'], 'city_flags': v['flags'], 'income': 0, 'choose_production': 0, 'change_government': 0}
    if v['owner'] != 0:
        if v['happy'] < v['unhappy']:
            out['choose_production'] = 1 - v['human']
            if out['city_flags'] & 1 == 0:
                out['city_flags'] |= 0x4001
            else:
                out['city_flags'] |= (0x100000 if out['city_flags'] & 0x2000 else 0) | 0x2000
                out['change_government'] = int(v['human'] and v['government'] == 6)
        else:
            edge = v['happy'] == v['unhappy'] and v['net_shields'] > 0 and v['surplus'] >= 0
            out['city_flags'] = out['city_flags'] & ~0x4000 | (0x4000 if edge else 0)
            if out['city_flags'] & 1:
                out['city_flags'] &= ~0x102001
                out['choose_production'] = 1 - v['human']
            out['income'] = v['tax'] if v['government'] != 0 else 0
        celebrating = v['unhappy'] == 0 and v['size'] > 2 and v['happy'] >= (v['size'] + 1) // 2 and v['government'] != 0
        if not celebrating:
            out['city_flags'] &= ~2
        elif out['city_flags'] & 2 == 0:
            out['city_flags'] |= 2
        elif v['government'] >= 5 and v['food'] > v['eaten'] and not v['facility']:
            out['size'] += 1
    return {'size': out['size'], 'city_flags': out['city_flags'], 'gold': v['gold'] + out['income'],
            'calls': [name for name in ('choose_production', 'change_government') if out[name]]}


def stage_rows(pair, world, number):
    rng, rows = random.Random('mood %d' % number), []
    state = mood_state(rng)
    for i in range(len(state['cities'])):
        taken = {}

        def run(native):
            world.load(native, state)
            returned = native.run(RECALCULATE[0 if native is pair.tot else 1], (i, 1), count=20_000_000)
            seen = {'returned': returned, 'happy': world.get(native, 'happy_now'),
                    'unhappy': world.get(native, 'unhappy_now'), **{f: world.get(native, f) for f in FEEDS}}
            for field, name in zip(STAGES, ('happy_stage', 'unhappy_stage', 'angry_stage')):
                at = world.address(native, name)
                seen[field] = list(native.uc.mem_read(at, 5))
            taken[native.label] = seen
            return seen
        row = case.paired_row({'case': 'stages: world %d, city %d' % (number, i), 'turn': state['world']['turn'],
                               'phase': 'recalculation', 'actor': i}, {'world': number}, pair, run)
        row['specification'] = specification_stages(counters(state, i, taken['mge']))
        row['engine'] = engine_stages(counters(state, i, taken['tot']))
        rows.append(row)
    return rows


def mood_state(rng):
    state = worlds.random_state(rng, cities=rng.choice((4, 9, 14)) if rng.random() < 0.5 else 6, units=20)
    state['world']['game_flags'] = rng.choice((0, 4))
    for city in state['cities']:
        city['city_flags'] = rng.choice(FLAGS)
        city['size'] = rng.randrange(1, 30)
    for civ in state['civs']:
        civ['cities_total'] = rng.choice((civ['cities_total'], rng.randrange(1, 60)))
    state['world']['wonder_city'] = [rng.choice((-1, rng.randrange(len(state['cities'])))) for _ in range(28)]
    return state


def phase_row(pair, world, number):
    """The phase alone, on supplied shared results, so that every branch is reached."""
    rng = random.Random('phase %d' % number)
    state = worlds.random_state(rng, cities=1, units=0)
    happy = rng.randrange(12)
    v = {'size': rng.randrange(1, 24), 'flags': rng.choice(FLAGS), 'owner': rng.choice((0, 1, 1, 2, 2)),
         'government': rng.choice((0, 1, 2, 3, 4, 5, 5, 6, 6)), 'happy': happy,
         'unhappy': rng.choice((0, 0, happy, rng.randrange(12))), 'food': rng.randrange(60),
         'settlers': rng.randrange(3), 'settler_food': rng.choice((1, 2)), 'net_shields': rng.randrange(-2, 9),
         'surplus': rng.randrange(-3, 4), 'tax': rng.randrange(-5, 80), 'gold': rng.randrange(3000),
         'buildings': rng.choice((0, 0x800200, 0x200, 0x800000))}
    v['human'] = int(v['owner'] == 1)
    v['eaten'] = v['size'] * worlds.COSMIC[2] + v['settlers'] * v['settler_food']
    v['facility'] = int(v['size'] >= 8 and not v['buildings'] >> 9 & 1 or v['size'] >= 12 and not v['buildings'] >> 23 & 1)
    city = state['cities'][0]
    city.update(owner=v['owner'], size=v['size'], city_flags=v['flags'],
                buildings={k: v['buildings'] >> 8 * k & 255 for k in range(5)})
    state['civs'][v['owner']].update(government=v['government'], gold=v['gold'])
    quiet = worlds.presentation(pair)
    child = {name: (a, pair.callee(a)) for name, a in CHILDREN.items()}

    def run(native):
        side = 0 if native is pair.tot else 1
        world.load(native, state)
        for name, value in (('happy_now', v['happy']), ('unhappy_now', v['unhappy']), ('food_now', v['food']),
                            ('settlers', v['settlers']), ('settler_food', v['settler_food']),
                            ('shields_now', v['net_shields'] + 4), ('shield_support', 4),
                            ('food_surplus', v['surplus']), ('tax_total', v['tax']), ('city_turn', 1)):
            world.put(native, name, value)
        calls = []
        replace = {**quiet[native.label],
                   **{a[side]: lambda _n, _a, name=name: calls.append(name) for name, a in child.items()}}
        native.run(PHASE[side], (0,), replace=replace)
        return {'size': world.get(native, 'size', 0), 'city_flags': world.get(native, 'city_flags', 0),
                'gold': world.get(native, 'gold', v['owner']), 'calls': calls}
    return [case.paired_row({'case': 'transition %d' % number, 'turn': state['world']['turn'], 'phase': 'mood',
                             'actor': 0}, v, pair, run, specification=specification_phase(v),
                            engine=engine_phase(v))]


def setup(pair):
    world = worlds.World(pair)
    pair.align(*PHASE)
    return lambda job: (stage_rows if job[0] == 'stages' else phase_row)(pair, world, job[1])


def experiment(pair):
    aligned = {name: pair.align(*entries, name) for name, entries in ROUTINES.items()}
    rows = case.spread(setup, [('stages', n) for n in range(60)] + [('phase', n) for n in range(1500)])
    return case.build({
        'case': 'C04-mood',
        'command': 'python3 tools/edition_mood_check.py --check '
                   'docs/evidence/editions/case-C04-mood.json',
        'rule': {'specification': 'C04, normalization, stages 0 to 4 and the city-turn operation',
                 'engine': 'crates/engine/src/happiness.rs', 'issues': [778, 779]},
        'profile': {'mode': 'single player, no scenario', 'patched': False},
        'executables': case.executables(pair),
        'routines': {k: pairing.summary(v) for k, v in aligned.items()},
        'initial_state': 'authored worlds of tools/edition_world_check.py with 4 to 14 cities of size 1 to 29, armies, '
                         'wonders and advances; one city for the transition contexts',
        'supplied_inputs': 'stages: none; transition: the moods, food, shields and tax the recalculation would leave',
        'substitutions': ['transition: ' + text for text, _v in dict.fromkeys(worlds.PRESENTATION.values())]
        + ['transition: the production choice and the change of government are recorded, not run'],
        'observation_boundary': 'stages: the five stored stages and the final counters. transition: size, flags, treasury '
                                'and calls after the phase. The texts get luxury, unassigned citizens and unit counts from '
                                'the original they are compared with',
        'bounds': 'sizes 1 to 29, governments 0 to 6, up to 59 cities a civ, no scenario rule against revolution, one map',
        'unknown': ['the messages shown', 'the scenario rule that forbids revolution', 'either game in play']},
        rows, FIELDS)


if __name__ == '__main__':
    sys.exit(case.probe_main(experiment, __doc__))
