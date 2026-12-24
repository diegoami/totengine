#!/usr/bin/env python3
"""F04: the order of a round and the calendar, in Test of Time 1.1 and MGE 5.4.0f (#778).

Four boundaries. In the first three a routine of each program runs while the
phases it calls are recorded with their first argument, not run:

  round     the single-player loop: global advance, event passes, civilizations,
            the human's moves and the computer's, for one and two rounds and for a
            resumed save
  civ       one civilization's turn: healing, cities, diplomacy, strategy, funds
  cities    the city pass: which slots, in which order
  calendar  the turn-to-year routine, alone and whole, over turn, difficulty, map
            size, first launch and a scenario's own calendar

Calls to windows, menus and texts are answered and not listed. A phase that only
one program has is listed under `only_here`.

  python3 tools/edition_turn_order_check.py --out docs/evidence/editions/case-F04-turn-order.json
"""
import random
import sys

import edition_case_check as case
import edition_pair_check as pairing
import edition_world_check as worlds

ROUND, CIV, CITIES, YEAR = (0x47433c, 0x48b340), (0x4725c8, 0x489553), (0x4709d1, 0x487a41), (0x46da89, 0x484fec)
ROUTINES = {'round': ROUND, 'civ': CIV, 'cities': CITIES, 'calendar': YEAR, 'global_advance': (0x4702fc, 0x487371)}
PHASES = {   # ToT's address, a name, whether its first argument says for whom
    0x473ac9: ('wonder counts of the humans', False), 0x4702fc: ('global advance', False),
    0x473e70: ('retirement check', False), 0x4740f9: ('game over', False),
    0x4d2df7: ('events: Turn', True), 0x4d2efa: ('events: TurnInterval', True), 0x4d2fa6: ('events: RandomTurn', True),
    0x4d306f: ('events: ReceivedTechnology', False), 0x4725c8: ('civilization turn', True),
    0x473bbe: ('human turn notices', False), 0x47355b: ('human moves', False), 0x51b414: ('computer moves', False),
    0x471cdf: ('heal units', True), 0x4709d1: ('cities', True), 0x5292d6: ('diplomacy', True),
    0x505df1: ('strategy', True), 0x472311: ('population and funds', True), 0x471905: ('autosave', False),
    0x4cb01d: ('city', True), 0x46da89: ('year', True)}
ONLY_TOT = {0x575d9a: 'event marks lapse', 0x575e21: 'delayed event actions', 0x574c3e: 'events: CheckFlag',
            0x56e2c3: 'choose a map'}
ANSWERS = {0x47e03e: 1}                          # the password of a hot-seat civ is right
RUN = {0x566a96, 0x566a30}                       # bit count and clamp: plain arithmetic, left to run
FIELDS = ('order', 'only_here', 'year')
EXTRA = {'loop_active': 0x5d156c, 'resume_civ': 0x5d1570, 'events_loaded': 0x5d0a0c, 'reprocess': 0x5d4fa0,
         'game_over': 0x5f46f4, 'increment': 0x5f5ea4, 'start_year': 0x5f5ea6, 'first_launch': 0x60764c}
PROFILES = [[(-4000, 250, 20), (1000, 50, 10), (1500, 50, 5), (1750, 50, 2), (1850, 50, 1), (1900, 100, 1)],
            [(-4000, 60, 50), (-1000, 40, 25), (0, 150, 10), (1500, 50, 5), (1750, 50, 2), (1850, 50, 1)],
            [(-4000, 60, 50), (-1000, 40, 25), (0, 50, 20), (1000, 50, 10), (1500, 50, 5), (1750, 50, 2)],
            [(-4000, 60, 50), (-1000, 40, 25), (0, 75, 20), (1500, 25, 10), (1750, 50, 2), (1850, 50, 1)]]


def purge(native, entry):
    """How many bytes of arguments a routine removes itself, from its last `ret`."""
    last = [i for i in native.function(entry) if i.mnemonic == 'ret'][-1]
    return last.operands[0].imm if last.operands else 0


def recorder(pair, native, routine, log, alone, react):
    """Replace everything `routine` calls: a named phase is logged, the rest is answered."""
    aligned = {m: t for t, m in pair.align(*routine)['callees']}
    replace = {}
    for ins in native.function(routine[0 if native is pair.tot else 1]):
        callee = native.shape(ins)[2]
        if callee is None or callee in replace:
            continue
        common = callee if native is pair.tot else aligned.get(callee)
        if common in RUN:
            continue

        def answer(n, argument, common=common, callee=callee, size=purge(native, callee)):
            if common in PHASES:
                name, with_argument = PHASES[common]
                log.append([name, argument(0)] if with_argument else [name])
            elif n is pair.tot and callee in ONLY_TOT:
                alone.append(ONLY_TOT[callee])
            result = react(common) if react else None
            return (ANSWERS.get(common, 0) if result is None else result), size
        replace[callee] = answer
    return replace


def order_state(rng):
    state = worlds.random_state(rng, cities=8, units=0)
    state['world'].update(living=rng.choice((0xff, 0x0f, 0x2b, 0xfe)), humans=rng.choice((2, 2, 4, 0x20)), options=0,
                          turn=rng.randrange(1, 300))
    state['world']['player'] = {2: 1, 4: 2, 0x20: 5}[state['world']['humans']]
    state['world']['living'] |= state['world']['humans']
    for city in state['cities']:
        city['owner'] = rng.randrange(1, 4)
        city['city_id'] = rng.choice((1, 1, 1, 0)) * 7
    return state


def round_row(pair, world, number):
    rng = random.Random('round %d' % number)
    state = order_state(rng)
    v = {'rounds': rng.choice((1, 2)), 'events': rng.randint(0, 1), 'resume': rng.choice((0, 0, 0, 1, 3)),
         'reprocess': rng.randint(0, 1), 'living': state['world']['living'], 'humans': state['world']['humans'],
         'turn': state['world']['turn']}

    def run(native):
        world.load(native, state)
        for name, value in (('loop_active', 1), ('resume_civ', v['resume']), ('events_loaded', v['events']),
                            ('reprocess', v['reprocess']), ('game_over', 0)):
            world.put(native, name, value)
        native.put(native.local_player, state['world']['player'])
        log, alone, seen = [], [], [0]

        def react(common):
            if common == 0x4702fc:
                world.put(native, 'turn', world.get(native, 'turn') + 1)
            if common == 0x473ac9:                       # the first call of every round
                seen[0] += 1
                if seen[0] > v['rounds']:
                    world.put(native, 'loop_active', 0)
        side = 0 if native is pair.tot else 1
        native.run(ROUND[side], replace=recorder(pair, native, ROUND, log, alone, react), count=2_000_000)
        return {'order': log, 'only_here': alone}
    return [case.paired_row({'case': 'round %d' % number, 'turn': v['turn'], 'phase': 'round', 'actor': None}, v, pair,
                            run, specification=specification_round(v))]


def specification_round(v):
    """F04, "Single-player session loop": what is listed here of it, for one active round after another."""
    order, turn, resume, reprocess = [], v['turn'], v['resume'], v['reprocess']
    for number in range(1, v['rounds'] + 2):
        order.append(['wonder counts of the humans'])
        if resume == 0:
            order.append(['global advance'])
            turn += 1
        order.append(['retirement check'])
        if v['events'] and (resume == 0 or reprocess):
            order += [['events: Turn', turn], ['events: TurnInterval', turn], ['events: RandomTurn', turn],
                      ['events: ReceivedTechnology']]
        if number > v['rounds']:                         # the probe ended the session: no civilization is reached,
            order.append(['human moves'])                # so no human moved, and the fallback phase runs
            break
        human_moved = False
        for civ in range(resume, 8):
            if not v['living'] >> civ & 1:
                continue
            human_moved |= bool(v['humans'] >> civ & 1)
            if resume == 0 or reprocess:
                order.append(['civilization turn', civ])
            order += [['human turn notices'], ['human moves']] if v['humans'] >> civ & 1 else [['computer moves']]
            resume = reprocess = 0
        if not human_moved:
            order.append(['human moves'])
    return {'order': order}


def simple_row(pair, world, kind, number):
    """One civilization's turn, or its city pass."""
    rng = random.Random('%s %d' % (kind, number))
    state, civ = order_state(rng), rng.randrange(1, 4)
    routine = CIV if kind == 'civ' else CITIES
    v = {'civ': civ, 'humans': state['world']['humans'],
         'cities': [[c['owner'], int(c['city_id'] != 0)] for c in state['cities']]}

    def run(native):
        world.load(native, state)
        native.put(native.local_player, state['world']['player'])
        log, alone = [], []
        native.run(routine[0 if native is pair.tot else 1], (civ,),
                   replace=recorder(pair, native, routine, log, alone, None), count=2_000_000)
        return {'order': log, 'only_here': alone}
    said = None
    if kind == 'cities':                                 # F04, "City pass": from the last slot down to 0
        said = {'order': [['city', i] for i in reversed(range(len(v['cities']))) if v['cities'][i] == [civ, 1]]}
    return [case.paired_row({'case': '%s %d' % (kind, number), 'turn': state['world']['turn'], 'phase': kind, 'actor': civ},
                            v, pair, run, specification=said, engine=said and engine_cities(v))]


def engine_cities(v):
    """turn.rs lets each civilization's cities run in descending slots."""
    slots = [i for i, (owner, live) in enumerate(v['cities']) if live and owner == v['civ']]
    return {'order': [['city', i] for i in sorted(slots, reverse=True)]}


def specification_year(v):
    """F04 §5."""
    level = v['difficulty'] - (v['flags'] >> 2 & 1) + (v['flags'] >> 3 & 1)
    t, extra = v['turn'], 0
    if v['first_launch'] >= 0:
        extra = max(v['turn'] - v['first_launch'], 0)
        t -= extra
    if v['flags'] & 0x80 and v['increment'] and v['start_year']:
        return {'year': v['start_year'] + t * abs(v['increment']) - 1 + extra}
    periods, p = PROFILES[min(max(level - 1, 0), 3)], 0
    if t != 0:
        t -= 1
    while p < 6 and t > periods[p][1]:
        t -= periods[p][1]
        p += 1
    base = periods[p][0] + periods[p][2] * t if p < 6 else periods[5][0] + periods[5][2] * periods[5][1] + t
    return {'year': (base or 1) + extra}


def engine_year(v):
    """calendar.rs `year`."""
    turn, elapsed = v['turn'], 0
    if v['first_launch'] >= 0:
        elapsed = max(turn - v['first_launch'], 0)
        turn -= elapsed
    if v['flags'] & 128 and v['increment'] != 0 and v['start_year'] != 0:
        return {'year': turn * abs(v['increment']) + v['start_year'] - 1 + elapsed}
    row = PROFILES[max(0, min(3, v['difficulty'] - bool(v['flags'] & 4) + bool(v['flags'] & 8) - 1))]
    turn -= turn != 0
    for base, span, step in row:
        if turn <= span:
            return {'year': (base + step * turn or 1) + elapsed}
        turn -= span
    base, span, step = row[5]
    return {'year': (base + step * span + turn or 1) + elapsed}


def year_row(pair, world, number):
    rng = random.Random('year %d' % number)
    state = worlds.random_state(random.Random(0), cities=1, units=0)
    v = {'turn': rng.choice((0, 1, 2, 60, 61, 62, 250, 251, 252, 300, rng.randrange(700))),
         'difficulty': rng.randrange(6), 'flags': rng.choice((0, 0, 4, 8, 12, 0x80, 0x80)),
         'first_launch': rng.choice((-1, -1, -1, 0, 50, rng.randrange(500))),
         'increment': rng.choice((0, 1, 5, -1, -3)), 'start_year': rng.choice((0, 1, 500, -300))}
    state['world'].update(game_flags=v['flags'], difficulty=v['difficulty'])

    def run(native):
        world.load(native, state)
        for name in ('increment', 'start_year', 'first_launch'):
            world.put(native, name, v[name])
        return {'year': native.run(YEAR[0 if native is pair.tot else 1], (v['turn'],))}
    return [case.paired_row({'case': 'year %d' % number, 'turn': v['turn'], 'phase': 'calendar', 'actor': None}, v, pair,
                            run, specification=specification_year(v), engine=engine_year(v))]


def setup(pair):
    worlds.FIELDS.update(EXTRA)
    world = worlds.World(pair, [(*r, 0) for r in (ROUND, CIV, CITIES, YEAR)])
    for native in (pair.tot, pair.mge):                  # which civ sits at this screen
        native.local_player = pair.place(0x67a6e0)[0 if native is pair.tot else 1][0]
    makers = {'round': round_row, 'year': year_row}
    return lambda job: makers[job[0]](pair, world, job[1]) if job[0] in makers else simple_row(pair, world, *job)


def experiment(pair):
    aligned = {name: pair.align(*entries, name) for name, entries in ROUTINES.items()}
    jobs = [('round', n) for n in range(300)] + [('civ', n) for n in range(150)] + [('cities', n) for n in range(200)]
    rows = case.spread(setup, jobs + [('year', n) for n in range(1500)])
    return case.build({
        'case': 'F04-turn-order',
        'command': 'python3 tools/edition_turn_order_check.py --check '
                   'docs/evidence/editions/case-F04-turn-order.json',
        'rule': {'specification': 'F04, session loop, city pass, turn-to-calendar conversion',
                 'engine': 'crates/engine/src/calendar.rs, turn.rs (city order)', 'issues': [778, 779]},
        'profile': {'mode': 'single player, one human', 'patched': False},
        'executables': case.executables(pair),
        'routines': {k: pairing.summary(v) for k, v in aligned.items()},
        'initial_state': 'authored worlds of tools/edition_world_check.py with eight city slots, living civs and one human',
        'supplied_inputs': 'whether events are loaded, the resumed civilization and its reprocess mark',
        'substitutions': ['round, civ, cities: every routine the observed one calls is recorded or answered, not run; the '
                          'global advance adds one to the turn; the probe ends the loop after one or two rounds'],
        'observation_boundary': 'the sequence of named calls with their first argument; the year returned',
        'bounds': 'no network or hot-seat game, no game over, no retirement; the phases\' own work is not run',
        'unknown': ['the order of the steps inside the global advance and inside one city\'s turn (aligned, not run here)',
                    'hot-seat and network turns', 'a scheduled retirement', 'either game in play']},
        rows, FIELDS)


if __name__ == '__main__':
    sys.exit(case.probe_main(experiment, __doc__))
