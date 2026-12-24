#!/usr/bin/env python3
"""A02: what a computer city builds next, among controlled candidates, in ToT 1.1 and MGE 5.4.0f (#778).

Runs each program's whole production chooser with all its callees: the city
recalculation, the surveys of tiles, cities and units, sales, airlift, scores and
the final choice. No call is replaced. The candidates are controlled through the
advance each unit type, improvement and wonder needs: a known one, or one that
no civilization can have. Verification only: nothing here is wired into the
engine, whose computer player does not use this rule.

Item numbers are compared in MGE's numbering: ToT has one more improvement, the
Transporter (35), so its spaceship parts, Capitalization and wonders are one
higher. ToT's unit types 62 to 79 and the Transporter are made unbuildable.

One read of the originals lies outside its table: scoring a wonder looks up the
wonder rivalry of the city's current item, and for a unit or an improvement that
byte is whatever the chooser's own stack frame holds there (the Cleanroom's A02,
"Non-wonder rivalry"). The two frames differ, so every context is run twice: as
the programs stand, and with that one read answered 0 in both.

  python3 tools/edition_ai_build_check.py --out docs/evidence/editions/case-A02-ai-build.json
"""
import random
import sys

from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EBP, UC_X86_REG_EDX, UC_X86_REG_EIP

import edition_case_check as case
import edition_combat_check as combat
import edition_pair_check as pairing
import edition_world_check as worlds

CHOOSE, RAND = (0x47e26b, 0x498e8b), 0x5b11d0
ROUTINES = {'choose': CHOOSE, 'can_build_unit': (0x49ed55, 0x4bfe5a), 'can_build_improvement': (0x49f381, 0x4c03ae),
            'can_build_wonder': (0x49f2ab, 0x4c02d8), 'stack_sum': (0x56b64b, 0x5b50ad),
            'spaceship_part': (0x55281f, 0x597d6f)}
FIELDS = ('choice', 'best_improvement', 'best_unit', 'gold', 'buildings', 'units_at', 'tiles', 'next_random', 'draws')
IMPROVEMENTS, WONDERS, ITEMS = range(1, 39), range(39, 67), 67
OUT_UNIT, OUT_BUILDING = pairing.SCRATCH + 0x100, pairing.SCRATCH + 0x104
NEVER, FREE = -2, -1
RIVALRY = (0x483acf, 0x49db10)                   # mov dl,[ebp+eax-table]; eax is minus the current production
AS_BUILT, SUPPLIED = 'as built', 'rivalry byte supplied'


def built_state(number):
    rng = random.Random('build %d' % number)
    state = worlds.random_state(rng, cities=rng.choice((4, 6, 8)), units=rng.choice((4, 12, 24)))
    many = rng.random() < 0.5                    # a wide or a narrow set of candidates
    for kind, record in enumerate(state['types']):
        record['type_advance'] = FREE if rng.random() < (0.5 if many else 0.08) else NEVER
        record['type_obsolete'] = rng.choice((-1, -1, -1, rng.randrange(80)))
    state['improvements'] = [{'improvement_cost': 4 + rng.randrange(20), 'improvement_upkeep': rng.randrange(5),
                              'improvement_advance': FREE if rng.random() < (0.5 if many else 0.1) else NEVER}
                             for _ in range(ITEMS)]
    state['leaders'] = [{'trait_aggression': rng.choice((-1, 0, 1)), 'trait_expansion': rng.choice((-1, 0, 1)),
                         'trait_civilization': rng.choice((-1, 0, 1))} for _ in worlds.CIVS]
    for civ in state['civs']:
        civ.update(region_policy={1: rng.randrange(6), 2: rng.randrange(6)}, region_flags={1: rng.choice((0, 1, 4))},
                   region_cities={1: rng.randrange(8)}, region_size={1: rng.randrange(40)},
                   region_trade={1: rng.randrange(40)}, region_military={1: rng.randrange(60)},
                   region_attack={1: rng.randrange(60)}, military=rng.randrange(80), military_strength=rng.randrange(200),
                   goal_kind={g: 0xff for g in range(16)},
                   types_active={t: rng.choice((0, 0, 1, 3)) for t in range(62)},
                   types_queued={t: rng.choice((0, 0, 1)) for t in range(62)},
                   treaty={o: rng.choice((0, 1, 0x2001, 0x5)) for o in worlds.CIVS}, cities_total=civ['cities_total'])
    for city in state['cities']:
        city['production'] = rng.choice((0, 2, 5, 9, -1, -3))
        city['city_flags'] = rng.choice((0, 0, 1, 0x80))
        city['buildings'] = {b: v & 0xff for b, v in city['buildings'].items()}
    state['world'].update(autoplay=1, best_human_rank=1, worst_human_rank=1, top_rank=rng.randrange(1, 4),
                          civ_by_rank=[0, 1, 2, 3, 4, 5, 6, 7], ai_random=rng.randrange(1, 1 << 31),
                          wonder_city=[rng.choice((-1, -1, rng.randrange(len(state['cities'])))) for _ in range(28)])
    return state


def rows_of(pair, world, number):
    state, rows = built_state(number), []
    rand = (RAND, max(pair.call_votes[RAND], key=pair.call_votes[RAND].get))
    advice = number % 2                          # with the two recommendations asked for, and without
    for i, city in enumerate(state['cities']):
        for phase in (AS_BUILT, SUPPLIED):
            outside = {'tot': [], 'mge': []}

            def run(native, phase=phase, outside=outside):
                side = 0 if native is pair.tot else 1
                world.load(native, state)
                sequence, used, bytes_read = combat.draws(number), [0], []
                table = native.displacement(RIVALRY[side])

                def draw(*_):
                    used[0] += 1
                    return next(sequence)

                def rivalry(n, _argument):
                    item = n.uc.reg_read(UC_X86_REG_EAX)
                    first = worlds.item_number(n, WONDERS[0])
                    if first <= item < first + len(WONDERS):
                        return
                    if phase == SUPPLIED:
                        n.uc.reg_write(UC_X86_REG_EDX, 0)
                        n.uc.reg_write(UC_X86_REG_EIP, RIVALRY[side] + 7)
                    else:
                        bytes_read.append(n.get(n.uc.reg_read(UC_X86_REG_EBP) + item + table & 0xffffffff, '<B'))
                before = bytes(native.uc.mem_read(worlds.TILES, len(state['tiles'])))
                choice = native.run(CHOOSE[side], (i, OUT_UNIT, OUT_BUILDING) if advice else (i, 0, 0),
                                    replace={rand[side]: draw}, watch={RIVALRY[side]: rivalry}, count=20_000_000)
                outside[native.label][:] = [b >> city['owner'] & 1 for b in bytes_read]
                after = bytes(native.uc.mem_read(worlds.TILES, len(state['tiles'])))
                units = [j for j in range(len(state['units'])) if world.get(native, 'unit_id', j)]
                return {'choice': worlds.common_item(native, choice),
                        'best_unit': native.get(OUT_UNIT) if advice else None,
                        'best_improvement': worlds.common_item(native, native.get(OUT_BUILDING)) if advice else None,
                        'gold': world.get(native, 'gold', city['owner']),
                        'buildings': [world.get(native, 'buildings', i, b, signed=False) for b in range(5)],
                        'units_at': [[j, world.get(native, 'unit_x', j), world.get(native, 'unit_y', j)] for j in units],
                        'tiles': [[k, a, b] for k, (a, b) in enumerate(zip(before, after)) if a != b],
                        'next_random': world.get(native, 'ai_random', signed=False), 'draws': used[0]}
            row = case.paired_row(
                {'case': 'world %d, city %d' % (number, i), 'turn': state['world']['turn'], 'phase': phase,
                 'actor': city['owner']},
                {'world': number, 'city': i, 'advice': advice, 'human': int(city['owner'] == 1),
                 'production': city['production'],
                 'units': [t for t, r in enumerate(state['types']) if r['type_advance'] == FREE],
                 'items': [n for n, r in enumerate(state['improvements']) if n and r['improvement_advance'] == FREE]},
                pair, run)
            row['inputs']['rivalry_bits_read_outside'] = outside
            rows.append(row)
    return rows


def setup(pair):
    world = worlds.World(pair, [(*CHOOSE, 3)])
    return lambda job: rows_of(pair, world, job)


def kinds(rows):
    """How often each kind of item was chosen, so that a record shows what its contexts reach."""
    out = {}
    for row in rows:
        c = row['tot']['choice']
        kind = c if c == 'transporter' else 'unit' if 0 <= c < 62 else 'none' if c > 0 else \
            'improvement' if c > -35 else 'spaceship part' if c > -38 else 'capitalization' if c == -38 else 'wonder'
        out[kind] = out.get(kind, 0) + 1
    return out


def causes(rows):
    """Where the originals differ, and whether the stray byte they read differed there."""
    out = {'contexts_reading_outside_the_table': 0, 'of_these_with_another_bit': 0, 'differing': {}}
    for row in rows:
        outside = row['inputs']['rivalry_bits_read_outside']
        out['contexts_reading_outside_the_table'] += bool(outside['tot'] or outside['mge'])
        out['of_these_with_another_bit'] += outside['tot'] != outside['mge']
        if row['tot'] != row['mge']:
            key = '%s, %s bit' % (row['phase'], 'another' if outside['tot'] != outside['mge'] else 'the same')
            out['differing'][key] = out['differing'].get(key, 0) + 1
    return out


def experiment(pair):
    aligned = {name: pair.align(*entries, name) for name, entries in ROUTINES.items()}
    rows = case.spread(setup, range(240))
    return case.build({
        'case': 'A02-ai-build',
        'command': 'python3 tools/edition_ai_build_check.py --check '
                   'docs/evidence/editions/case-A02-ai-build.json',
        'rule': {'specification': 'A02 (not evaluated)', 'engine': 'none: the built-in computer player has its own '
                 'policy (crates/engine/src/ai.rs)', 'issues': [778, 779, 119]},
        'profile': {'mode': 'single player, autoplay (no message)', 'patched': False},
        'executables': case.executables(pair), 'choices': kinds(rows), 'causes': causes(rows),
        'routines': {k: pairing.summary(v) for k, v in aligned.items()},
        'initial_state': 'authored worlds of tools/edition_world_check.py with 4 to 8 cities, up to 24 units, random '
                         'leaders, treaties, regional policy and counts, and a controlled set of buildable items',
        'supplied_inputs': 'the sequence rand() returns and the state of the computer player\'s own generator',
        'substitutions': ['in the contexts named "rivalry byte supplied", the one read outside the wonder rivalry table '
                          'returns 0 in both programs; nothing else is replaced'],
        'observation_boundary': 'the return of the chooser, its two recommendations, and what it changes on the way: '
                                'treasury, buildings, units, tiles, the generator',
        'bounds': 'unit types 0 to 61 and MGE\'s 66 items, one map, one land and one sea region, no goals, no spaceship '
                  'in flight, no scenario',
        'unknown': ['the scores behind a choice, compared one by one', 'ToT\'s unit types 62 to 79 and its Transporter as '
                    'candidates', 'the original rule tables of either game', 'the Cleanroom\'s A02 text against MGE',
                    'either game in play']},
        rows, FIELDS)


if __name__ == '__main__':
    sys.exit(case.probe_main(experiment, __doc__))
