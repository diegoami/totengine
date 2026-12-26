#!/usr/bin/env python3
"""Who may step onto terrain the rules close (`0x54cc29` in the move routine 0x54c69b), and what a refusal leaves.

Runs 0x54c69b(unit, direction, 3) of the unpatched civ2.bak under Unicorn on the world of tools/movement_step_check.py,
with some terrains closed (-2 in the landing byte 0x66f8c6, the last column of @TERRAIN) and types that stand anywhere
(flag 0x10 of the advanced flags, type byte +0x20). The mover is civ 1, the person at the screen, or civ 2, a computer
player. Kinds:

  land      empty land to empty land, with other units near by in some: `plain`, `zone` and `stack` of that probe
  aboard    a land unit steps ashore from its ship
  capture   onto an undefended foreign city; the mover is a fighter, a Diplomat or a Caravan
  attack    onto foreign units in the open
  landfall  a ship onto land, with a land unit aboard
  ship, air a ship on the ocean, an aircraft over any ground

A context the test lets pass ends at 0x54ccc6, the first instruction after it: what the step then does is other probes'
work. A refused one runs to its return.

The paradrop 0x4a9014(unit, x, y) runs on the harness of tools/airlift_paradrop_check.py, each `drop` context with
the target's terrain open and closed: the routine never asks, and both runs must end the same.

  python3 tools/closed_terrain_check.py --write     # vectors and report under docs/evidence
  python3 tools/closed_terrain_check.py --check     # run again and compare with the stored files
"""
import argparse
import collections
import hashlib
import json
import os
import random
import sys

import airlift_paradrop_check as drops
import edition_case_check as case
import edition_pair_check as pairing
import movement_step_check as steps

VECTORS, REPORT = (os.path.join(steps.ROOT, 'closed-terrain' + end) for end in ('-vectors.txt', '.json'))
LANDING, ADVANCED, PASSED = 0x66f8c6, 0x20, 0x54ccc6
COUNTS = {'land': 700, 'aboard': 100, 'capture': 250, 'attack': 250, 'landfall': 150, 'ship': 100, 'air': 150}
DROPS = 400
AUTOMATED = 0x8000


def context(kind, number):
    rng = random.Random('closed %s %d' % (kind, number))
    base = {'land': ('plain', 'zone', 'stack')[number % 3], 'attack': 'plain', 'landfall': 'aboard'}.get(kind, kind)
    v = steps.context(base, 100_000 + number)
    v['kind'] = kind
    v['closed'] = sum(1 << t for t in range(11) if rng.random() < 0.3)
    v['anywhere'], v['automated'] = rng.random() < 0.15, rng.random() < 0.2
    terrain, river, ground = v['tiles'][v['there']]
    if rng.random() < 0.5:
        v['closed'] |= 1 << terrain
    if kind == 'capture':
        v['role'] = rng.choice((1, 1, 6, 7))
    if kind == 'attack':
        v['tiles'][v['there']] = (terrain, river, ground & ~steps.AIRBASE)
        v['cities'] = [c for c in v['cities'] if c[:2] != v['there']]
        v['units'] = [u for u in v['units'] if u[:2] != v['there']]
        v['units'].append((*v['there'], rng.choice((steps.ENEMY, steps.ENEMY, steps.PEACE, steps.ALLY, steps.BARBARIAN)),
                           steps.OTHER_LAND))
    if kind == 'landfall':
        v['domain'], v['role'], v['moves'] = 2, 4, 5
        v['units'] = [u for u in v['units'] if u[:2] != v['at']] + [(*v['at'], v['civ'], steps.OTHER_LAND)]
    return v


def step(tot, world, v):
    world.load(tot, steps.position(v))
    tot.put(steps.LOCAL, steps.PERSON)
    tot.put(steps.KEY_STATE, steps.KEYS, '<I')
    tot.put(steps.TUTORIAL, 0, '<B')
    tot.put(steps.REFUSALS, v['refusals'], '<B')
    if 'goto' in v:
        tot.put(world.address(tot, 'unit_x', 0) + 0x14, v['goto'][0], '<h')
        tot.put(world.address(tot, 'unit_x', 0) + 0x16, v['goto'][1], '<h')
    for terrain in range(11):
        tot.put(LANDING + 24 * terrain, -2 if v['closed'] >> terrain & 1 else -1, '<b')
    tot.put(world.address(tot, 'type_flags', steps.MOVER) + ADVANCED, 0x10 if v['anywhere'] else 0, '<B')
    if v['automated']:
        world_flags = world.address(tot, 'unit_x', 0) + 6
        tot.put(world_flags, AUTOMATED, '<H')
    refused, used, heard = [], [0], []

    def draw(*_):
        used[0] += 1
        return 0

    replace = {address: (lambda _n, _a, value=value: value) for address, value in steps.QUIET.items()}
    unexpected = lambda name: lambda *_: (_ for _ in ()).throw(AssertionError(name))           # noqa: E731
    replace.update({steps.RAND: draw, steps.POPUP: unexpected('box'), steps.CHOOSE: unexpected('question'),
                    steps.SOUND: lambda _n, argument: heard.append('%x' % argument(0)) or 0, steps.KEYS: lambda *_: (0, 4)})
    result = tot.run(steps.MOVE, (0, v['direction'], 3), replace=replace, count=5_000_000, stops=(PASSED,),
                     watch={0x54ccbc: lambda *_: refused.append(1)})
    at = (world.get(tot, 'unit_x', 0), world.get(tot, 'unit_y', 0))
    assert at == v['at'] and used[0] == 0
    after = '-'
    if refused:
        assert result == 0
        after = '%d,%x,%x,%d,%s' % (world.get(tot, 'unit_moved', 0, signed=False), world.get(tot, 'unit_order', 0, signed=False),
                                 world.get(tot, 'unit_flags', 0, signed=False), tot.get(steps.REFUSALS, '<B'),
                                    '/'.join(heard) or '-')
    return ' '.join(map(str, [
        v['kind'], v['civ'], int(v['flat']), ','.join(str(v[k]) for k in ('domain', 'moves', 'hits', 'flags', 'range', 'role')),
        v['damage'], v['spent'], '%x' % v['order'], '%d,%d,%d' % (*v['at'], v['direction']),
        steps.joined((*p, t, int(r), g) for p, (t, r, g) in sorted(v['tiles'].items())), steps.joined(v['units']),
        steps.joined(v['cities']), '%x,%d,%d,%d' % (v['closed'], v['anywhere'], v['automated'], v['refusals']),
        'refused' if refused else 'passes', after]))


def drop_twice(binary):
    """Every `drop` context of the paradrop probe twice; the outcomes and how many were landings."""
    original, rng = drops.Original(binary), random.Random('closed drops')
    landed = same = 0
    for _ in range(DROPS):
        c = drops.random_case(rng, 'drop')
        ends = []
        for closed in (False, True):
            drops.setup(original, c)
            for terrain in range(11):
                original.w(LANDING + 24 * terrain, -2 if closed else -1, '<b')
            original.call(drops.EXECUTOR, c['units'][0]['slot'], *c['target'])
            units = {u['slot']: drops.unit_state(original, u['slot']) for u in c['units']}
            ends.append((original.popups, original.draws, original.seed, units))
        same += ends[0] == ends[1]
        landed += ends[1][3][c['units'][0]['slot']][1:3] == tuple(c['target'])
    return {'contexts': DROPS, 'the same with every terrain closed': same, 'landings on closed terrain': landed}


HEADER = '''# tools/closed_terrain_check.py: the test 0x54cc29 of 0x54c69b(unit, direction, 3) in civ2.bak, one step a line.
# kind civ(1 person, 2 computer) flat type(domain,moves,hits,flags,range,role) damage spent orders x,y,direction
# tiles(x,y,terrain,river,improvements; elsewhere bare grassland) other_units(x,y,owner,type) cities(x,y,owner)
# closed(terrains as bits, hex),the type stands anywhere,automated,refusals in a row
# -> refused or passes; after a refusal: spent,orders,flags,refusals,sound. The rest as in movement-step-vectors.txt.
'''


def setup(pair):
    world = steps.worlds.World(pair, [(steps.MOVE, 0x59062c, 2)])
    return lambda job: [step(pair.tot, world, context(*job))]


def build():
    pair = pairing.open_pair()
    lines = case.spread(setup, [(kind, i) for kind, count in COUNTS.items() for i in range(count)])
    text = HEADER + '\n'.join(lines) + '\n'
    kinds, after = collections.defaultdict(collections.Counter), collections.Counter()
    for line in lines:
        f = line.split()
        kinds[f[0]][f[12]] += 1
        if f[13] != '-':
            spent, orders, _flags, refusals, sound = f[13].split(',')
            automated = f[11].split(',')[2] == '1'
            after['%s%s: spent %s, orders %s, refusals %s, sound %s' % (
                'person' if f[1] == '1' else 'computer', ', automated' if automated else '',
                'kept' if spent == f[5] else 'all', orders, int(refusals) - int(f[11].split(',')[3]), sound)] += 1
    report = {
        'command': 'python3 tools/closed_terrain_check.py --check', 'source': 'native probe',
        'edition': 'ToT 1.1 (civ2.bak, unpatched)', 'binary_sha256': hashlib.sha256(pair.tot.data).hexdigest(),
        'routines': {'move': '0x54c69b', 'the test': '0x54cc29..0x54ccc6', 'closed': '0x5706e4', 'paradrop': '0x4a9014'},
        'contexts': len(lines), 'by_kind': {k: dict(sorted(c.items())) for k, c in kinds.items()},
        'after_a_refusal': dict(sorted(after.items())), 'paradrop': drop_twice(pair.tot.data),
        'vectors_sha256': hashlib.sha256(text.encode()).hexdigest(), 'scope': __doc__.strip()}
    return text, json.dumps(report, indent=1, sort_keys=True) + '\n'


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--write', action='store_true')
    ap.add_argument('--check', action='store_true')
    args = ap.parse_args()
    text, report = build()
    print(json.dumps({k: v for k, v in json.loads(report).items() if k in ('by_kind', 'after_a_refusal', 'paradrop')}, indent=1))
    if args.write:
        for path, content in ((VECTORS, text), (REPORT, report)):
            with open(path, 'w', encoding='utf-8') as f:
                f.write(content)
    if args.check:
        same = [open(p, encoding='utf-8').read() == c for p, c in ((VECTORS, text), (REPORT, report))]
        print('ok' if all(same) else 'FAIL', same)
        return 0 if all(same) else 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
