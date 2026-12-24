#!/usr/bin/env python3
"""U06: a battle with fixed draws, in Test of Time 1.1 and MGE 5.4.0f (#778).

Runs each program's own attack routine twice on one authored position: as the
preview (its odds score) and as a real attack, up to the call that removes the
losing unit. The C library's rand() returns the same supplied sequence to both,
and how many values each took is observed. Messages, drawing and sound are
replaced; every rule routine runs: defender choice, strengths, walls, movement,
the damage rounds and the promotion.

  python3 tools/edition_combat_check.py --out docs/evidence/editions/case-U06-combat.json
"""
import random
import sys

import edition_case_check as case
import edition_pair_check as pairing
import edition_world_check as worlds

ATTACK, REMOVE, REMOVE_STACK = (0x541425, 0x580341), (0x53fd49, 0x57e9f9), (0x53fef0, 0x57eb94)
ROUTINES = {'attack': ATTACK, 'attack_strength': (0x53f604, 0x57e2c3), 'defense_strength': (0x53f67a, 0x57e33a),
            'best_defender': (0x53fa30, 0x57e6e2), 'promotion': (0x53ff5e, 0x57ebfd),
            'allowance': (0x568da2, 0x5b2a39)}
RAND = 0x5b11d0
ANIMATION = {0x40d510: 0, 0x40d0ed: 0, 0x4029f0: 0, 0x40d00e: -1}    # ToT alone: the unit's fighting picture
CLOCK_CALL, STUB = 0x54446b, pairing.SCRATCH + 0x3f000               # and the system clock it waits on
FIELDS = ('score', 'loser', 'damage', 'veteran', 'draws')
VETERAN, FORTIFIED, FORTRESS, RIVER = 0x2000, 2, 0x40, 0x80
LAND, AIR, SEA = 0, 1, 2
IGNORES_WALLS, ANTI_MOUNTED, SUBMARINE, ONE_USE = 1 << 6, 1 << 10, 1 << 3, 1 << 12
FLAGS = (0, 0, 0, IGNORES_WALLS, ANTI_MOUNTED, 1 << 4, SUBMARINE, 1 << 13)
AT = (10, 12)


def draws(seed):
    """The supplied sequence: any 15-bit values will do, as long as both programs get the same."""
    while True:
        seed = seed * 1103515245 + 12345 & 0x7fffffff
        yield seed >> 8 & 0x7fff


def context(number):
    """Plain land battles on open ground first (the texts are evaluated for these), then every kind."""
    rng = random.Random('battle %d' % number)
    plain = number % 2 == 0

    def side(attacker):
        domain = LAND if plain else rng.choice((LAND, LAND, LAND, SEA, AIR))
        return {'owner': rng.choice((1, 2, 3) if plain else (0, 1, 2, 3)), 'domain': domain,
                'attack': rng.randrange(1, 13), 'defense': rng.randrange(1, 10), 'hits': rng.choice((10, 10, 20, 30)),
                'fire': rng.choice((1, 1, 2)), 'moves': rng.choice((1, 2, 3)),
                'flags': rng.choice(FLAGS[:5]) if plain else rng.choice(FLAGS), 'veteran': rng.randint(0, 1),
                'damage': rng.choice((0, 0, 3, 7)), 'moved': rng.choice((0, 0, 1, 2)) if attacker else 0,
                'order': rng.choice((FORTIFIED, 0xff))}
    v = {'attacker': side(True), 'defender': side(False), 'direction': rng.randrange(8),
         'terrain': rng.randrange(10), 'river': rng.randint(0, 1), 'fortress': rng.choice((0, 0, 1)),
         'difficulty': rng.randrange(6), 'normal_combat': int(plain or rng.random() < 0.85),
         'city': None, 'seed': rng.randrange(1 << 30), 'plain': plain}
    while v['defender']['owner'] == v['attacker']['owner']:
        v['defender']['owner'] = rng.choice((0, 1, 2, 3)[plain:])
    if not plain:
        if rng.random() < 0.6 and v['defender']['owner']:
            v['city'] = {'slot': rng.randint(0, 1), 'buildings': sum((rng.random() < 0.4) << b for b in (1, 8, 27, 28, 17))}
            v['fortress'] = 0
        elif SEA in (v['defender']['domain'],):
            v['terrain'] = 10
    return v


def position(v):
    state = worlds.random_state(random.Random(4), cities=2, units=0)
    x, y = AT
    dx, dy = worlds.RING[v['direction']]
    there = (x + dx, y + dy)
    for place, side in ((AT, v['attacker']), (there, v['defender'])):
        at = worlds.tile_index(*place)
        ground = 10 if side is v['attacker'] and side['domain'] == SEA else 2
        state['tiles'][at:at + 6] = bytes([ground, 1, 0, 1, 0, side['owner'] << 4 | 8])
    at = worlds.tile_index(*there)
    state['tiles'][at] = v['terrain'] | (RIVER if v['river'] else 0)
    state['tiles'][at + 1] |= FORTRESS if v['fortress'] else 0
    state['cities'] = [{**c, 'city_x': 30, 'city_y': 4 + 6 * i, 'owner': 3 - i} for i, c in enumerate(state['cities'])]
    if v['city']:
        city = state['cities'][v['city']['slot']]
        city.update(city_x=there[0], city_y=there[1], owner=v['defender']['owner'],
                    buildings={b: v['city']['buildings'] >> 8 * b & 255 for b in range(5)})
        state['tiles'][at + 1] |= 2
    state['units'] = []
    for i, (place, s) in enumerate(((AT, v['attacker']), (there, v['defender']))):
        kind = 20 + i
        state['types'][kind] = {
            'type_flags': s['flags'] & 255, 'type_flags_high': s['flags'] >> 8, 'type_obsolete': -1,
            'type_domain': s['domain'], 'type_moves': 3 * s['moves'], 'type_range': 1 if s['domain'] == AIR else 0,
            'type_attack': s['attack'], 'type_defense': s['defense'], 'type_hits': s['hits'], 'type_fire': s['fire'],
            'type_cost': 4, 'type_hold': 0, 'type_role': 0 if s['domain'] != AIR else 3, 'type_advance': -1}
        state['units'].append({
            'unit_x': place[0], 'unit_y': place[1], 'unit_flags': VETERAN if s['veteran'] else 0, 'unit_type': kind,
            'unit_owner': s['owner'], 'unit_moved': s['moved'], 'unit_damage': s['damage'], 'unit_order': s['order'],
            'unit_home': 0xff, 'unit_previous': -1, 'unit_next': -1, 'unit_id': i + 1})
    for civ in state['civs']:                       # everyone has met and is at war
        civ['treaty'] = {o: 0x2001 for o in worlds.CIVS}
    state['world'].update(options=0x10 * v['normal_combat'], difficulty=v['difficulty'], living=0xff, humans=2, wonder_city=[-1] * 28, player=1)
    return state


def plain_strengths(v):
    """U06, "Strength primitives" and the steps that apply to land units on open ground: preview A, B, FA, FD."""
    a, d = v['attacker'], v['defender']
    strength = 8 * a['attack']
    strength += strength >> 1 if a['veteran'] else 0
    ground = worlds.grounds()[v['terrain']]['ground_defense'] + v['river']
    defence, factor = 4 * d['defense'] * ground, 2
    if d['order'] == FORTIFIED:
        factor = 3
    if v['fortress'] and not a['flags'] & IGNORES_WALLS:
        factor = 4
    if factor != 2:
        defence = defence * factor >> 1
    defence += defence >> 1 if d['veteran'] else 0
    if d['flags'] & ANTI_MOUNTED and a['hits'] == 10 and allowance(a) == 2 * worlds.COSMIC[0]:
        defence += defence >> 1
    return strength, defence, a['fire'], d['fire']


def allowance(side):
    """U02, "Allowance": a damaged land unit keeps a share of its moves, rounded up to a whole move."""
    whole, r = 3 * side['moves'], worlds.COSMIC[0]
    left = side['hits'] - side['damage']
    if side['damage'] <= 0:
        return whole
    kept = whole * left // side['hits']
    kept += -kept % r
    return max(kept, r) if side['domain'] != SEA else max(kept, 2 * r)


def specification(v):
    if not v['plain']:
        return None
    a, d = v['attacker'], v['defender']
    strength, defence, fa, fd = plain_strengths(v)
    pa, pb = (a['hits'] - a['damage'] + 8 * fa) * strength, (d['hits'] - d['damage'] + 8 * fd) * defence
    while pa > 3999:
        pa, pb = pa >> 1, pb >> 1
    r = worlds.COSMIC[0]
    strength = strength * min(max(allowance(a) - a['moved'], 0), r) // r
    if v['difficulty'] < 2 and d['owner'] == 1:
        strength >>= 1
    if v['difficulty'] == 0 and a['owner'] == 1:
        strength *= 2
    sequence, used, damage = draws(v['seed']), 0, [a['damage'], d['damage']]

    def below(s):
        nonlocal used
        if s - 1 <= 0:
            return 0
        used += 1
        return next(sequence) % s
    while damage[0] < a['hits'] and damage[1] < d['hits']:
        ra = below(strength)
        if ra > below(defence):
            damage[1] += fa
        else:
            damage[0] += fd
    won = damage[1] >= d['hits']
    promoted = below(strength + defence) <= (defence if won else strength)
    veteran = [a['veteran'], d['veteran']]
    if promoted and not (a if won else d)['flags'] & ONE_USE:
        veteran[0 if won else 1] = 1
    return {'score': min(pa * 8 // (pb + 1), 1024), 'loser': int(won), 'damage': damage, 'veteran': veteran,
            'draws': used}


def engine(v):
    """combat.rs `attack_strength`, `attack_in_context`, `defense_strength`, `land_defense_bonus`, `resolve`."""
    if not v['plain']:
        return None
    att, dfn = v['attacker'], v['defender']
    a = att['attack'] * 8
    a += (a >> 1) * att['veteran']
    unit = worlds.COSMIC[0]
    a = a * min(max(allowance(att) - att['moved'], 0), unit) // unit
    if v['difficulty'] <= 1 and dfn['owner'] == 1:
        a >>= 1
    if v['difficulty'] == 0 and att['owner'] == 1:
        a <<= 1
    mult = 3 if dfn['order'] == FORTIFIED else 2
    if v['fortress'] and att['flags'] & IGNORES_WALLS == 0:
        mult = 4
    d = dfn['defense'] * (worlds.grounds()[v['terrain']]['ground_defense'] + v['river']) * 4
    d = d * mult >> 1 if mult != 2 else d
    d += (d >> 1) * dfn['veteran']
    if dfn['flags'] & ANTI_MOUNTED and allowance(att) == 2 * unit and att['hits'] == 10:
        d += d >> 1
    stream, count = draws(v['seed']), [0]

    def roll(n):
        if n - 1 > 0:
            count[0] += 1
            return next(stream) % n
        return 0
    hurt_a, hurt_d = att['damage'], dfn['damage']
    while att['hits'] - hurt_a > 0 and dfn['hits'] - hurt_d > 0:
        first, second = roll(a), roll(d)
        if first > second:
            hurt_d += att['fire']
        else:
            hurt_a += dfn['fire']
    won = hurt_d >= dfn['hits']
    lucky = roll(a + d) <= (d if won else a)
    return {'loser': int(won), 'damage': [hurt_a, hurt_d], 'draws': count[0],
            'veteran': [int(att['veteran'] or won and lucky), int(dfn['veteran'] or not won and lucky)]}


def battle_row(pair, world, number):
    v = context(number)
    state, quiet = position(v), worlds.presentation(pair)
    rand = (RAND, pair.callee(RAND))

    def run(native):
        side = 0 if native is pair.tot else 1
        world.load(native, state)
        score = native.run(ATTACK[side], (0, v['direction'], 0), replace=quiet[native.label], count=2_000_000)
        world.load(native, state)
        replace = {**quiet[native.label]}
        if native is pair.tot:
            tick = (STUB + 16).to_bytes(4, 'little')              # add [tick],256; mov eax,[tick]; ret
            native.uc.mem_write(STUB, b'\x81\x05' + tick + b'\0\1\0\0\xa1' + tick + b'\xc3')
            native.put(native.displacement(CLOCK_CALL), STUB, '<I')
            replace.update({a: lambda _n, _a, value=value: value for a, value in ANIMATION.items()})
        sequence, used = draws(v['seed']), [0]

        def draw(*_):
            used[0] += 1
            return next(sequence)
        native.run(ATTACK[side], (0, v['direction'], 1), replace={**replace, rand[side]: draw},
                   stops=(REMOVE[side], REMOVE_STACK[side]), count=5_000_000)
        out = {'score': score, 'loser': None, 'draws': used[0],
               'damage': [world.get(native, 'unit_damage', i, signed=False) for i in (0, 1)],
               'veteran': [world.get(native, 'unit_flags', i) >> 13 & 1 for i in (0, 1)]}
        if native.stopped is not None:
            out['loser'] = native.argument(0)
        return out
    return [case.paired_row({'case': 'battle %d' % number, 'turn': state['world']['turn'], 'phase': 'attack', 'actor': 0},
                            v, pair, run, specification=specification(v), engine=engine(v))]


def setup(pair):
    world = worlds.World(pair, [(*ATTACK, 2)])
    pair.align(*ATTACK)
    return lambda job: battle_row(pair, world, job)


def experiment(pair):
    aligned = {name: pair.align(*entries, name) for name, entries in ROUTINES.items()}
    rows = case.spread(setup, range(1600))
    return case.build({
        'case': 'U06-combat',
        'command': 'python3 tools/edition_combat_check.py --check '
                   'docs/evidence/editions/case-U06-combat.json',
        'rule': {'specification': 'U06, strength primitives, preparation, damage rounds and promotion',
                 'engine': 'crates/engine/src/combat.rs', 'issues': [778, 779]},
        'profile': {'mode': 'single player, every civ at war', 'patched': False},
        'executables': case.executables(pair),
        'routines': {k: pairing.summary(v) for k, v in aligned.items()},
        'initial_state': 'one attacker and one defender on neighbouring tiles of an authored map, with authored types, '
                         'terrain, river, fortress, orders, damage and moves; half the contexts add cities and their '
                         'defences, ships, aircraft and barbarians',
        'supplied_inputs': 'the sequence rand() returns; how many values were taken is observed',
        'substitutions': [text for text, _v in dict.fromkeys(worlds.PRESENTATION.values())]
        + ['ToT alone: the animated fighting picture and the clock it waits on; MGE has no such calls here'],
        'observation_boundary': 'the preview\'s return; then, in a real attack, the call that removes the loser',
        'bounds': 'one unit a side, no wonders, no missile or nuclear attack; the texts are evaluated for '
                  'land units on open ground without barbarians (half of the contexts), the engine without the preview score',
        'unknown': ['stacks and the choice among several defenders', 'what follows the loser\'s removal: city, treaties and '
                    'allies', 'the messages and animation', 'either game in play']},
        rows, FIELDS)


if __name__ == '__main__':
    sys.exit(case.probe_main(experiment, __doc__))
