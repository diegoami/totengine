#!/usr/bin/env python3
"""Real battles of the original with each strength modifier, alone and together (#815).

Runs `0x541425(attacker, direction, 1)` of the unpatched `civ2.bak` (Test of Time 1.1) under Unicorn on authored 20 x 20 worlds, one battle a context, from the strengths
through every round and the promotion roll up to the removal of the loser. `tools/ai_odds_check.py` runs the same routine in its odds mode (real = 0), which rolls nothing; its
worlds are used here, with the state of the C runtime's `rand` and the treaty words added.

Every rule callee runs natively: the defender choice `0x53fa30`, both strengths (`0x53f604`, `0x53f67a`), the movement allowance, the hit points, the city, building and
wonder tests, the treaty words and MAKEAGGRESSION `0x53ac50`, the promotion `0x53ff5e`. Replaced: `rand` `0x5b11d0`, by its own recurrence from the context's seed (draws
counted); the plan-note routines `0x4792e5` and `0x479afc` (they answer 0); drawing, sound, messages and the animation's clock, as in `tools/unit_loss_check.py`. The run ends
where the loser is removed: `0x53fd49` (alone) or `0x53fef0` (with its stack).

Observed at `0x54399b`, before the first round: both strengths, both firepowers, the second-roll switch and the improvement the battle names (`[ebp-0xcc]`). At `0x543bb3` and
`0x543c43`: every round. At the end: the defender, the loser, both units' damage and veteran bits, the draws and the state of `rand`.

A context has one modifier alone (with near misses: the same battle without one of its conditions) or, in the kinds `mix-*`, whatever comes together.

  python3 tools/battle_modifiers_check.py             # write the vectors and the report
  python3 tools/battle_modifiers_check.py --check     # run again and compare with the stored files
"""
import argparse
import collections
import hashlib
import json
import multiprocessing
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_odds_check as odds  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_loss_check as ul  # noqa: E402
from ai_odds_check import AEGIS, AIR, CITY_WORDS, FIGHTER, LAND, OCEAN, ONE_SHOT, PIKEMEN, SEA, STRIDE, SUBMARINE, WALLS  # noqa: E402

EVIDENCE = Path(__file__).resolve().parent.parent / 'docs/evidence'
VECTORS, REPORT = EVIDENCE / 'battle-modifiers-vectors.txt', EVIDENCE / 'battle-modifiers.json'
BATTLE, ALONE, STACK = 0x541425, 0x53FD49, 0x53FEF0
ROUNDS, FIRST_ROLL, ROUND_END = 0x54399B, 0x543BB3, 0x543C43
TREATY, GOVERNMENT = 0x5F68C8, 0x5F68BD
SDI, SAM, COASTAL = 0x11, 0x1B, 0x1C
PARTISANS = 9
ALONE_KINDS = ('plain', 'helicopter', 'pikemen', 'aegis', 'coastal', 'sdi', 'sam', 'partisans', 'dropped', 'gunfire', 'submarine', 'port', 'barbarian', 'treaty', 'difficulty')
MIXED_KINDS = tuple('mix-' + k for k in ('any', 'city', 'barbarian', 'air', 'sea', 'missile', 'port'))
SHARE = {**{k: 120 for k in ALONE_KINDS}, 'treaty': 200, **dict(zip(MIXED_KINDS, (300, 420, 220, 220, 160, 300, 180)))}


class Original(ul.Original):
    """The battle, seen from its frame."""

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_EBP
        self.bp = UC_X86_REG_EBP
        for address in (odds.CLEAR, odds.NOTE):
            self.cpu.hook_add(UC_HOOK_CODE, self._value(0), begin=address, end=address)
        for address, hook in ((ALONE, self._removed), (STACK, self._removed), (ROUNDS, self._start), (FIRST_ROLL, self._first), (ROUND_END, self._round)):
            self.cpu.hook_add(UC_HOOK_CODE, hook, begin=address, end=address)
        self.cpu.ctl_flush_tb()             # code translated before a hook was added would not call it

    def local(self, cpu, offset):
        return struct.unpack('<i', cpu.mem_read(cpu.reg_read(self.bp) - offset, 4))[0]

    def _start(self, cpu, *_):
        self.start = [self.local(cpu, o) for o in (0xB0, 0x60, 0x7C, 0x30, 0xC8, 0xCC, 0x08)]

    def _first(self, cpu, *_):
        self.overturned += self.local(cpu, 0xD4)

    def _round(self, cpu, *_):
        won = self.local(cpu, 0xD4)
        self.won.append(won)
        self.overturned -= won

    def _removed(self, cpu, address, _size, _):
        self.loser = struct.unpack('<i', cpu.mem_read(cpu.reg_read(self.sp) + 4, 4))[0]
        self.removal = 'stack' if address == STACK else 'alone'
        cpu.reg_write(self.ip, sea.SENTINEL)
        cpu.emu_stop()

    def battle(self, direction, seed):
        self.start, self.loser, self.removal, self.won, self.overturned, self.seed = None, None, None, [], 0, seed
        self.call(BATTLE, 0, direction, 1)
        assert self.loser is not None and self.start, 'no battle'


def quiet(rng, domain, **more):
    """A unit without any special rule."""
    hits = rng.choice((1, 2, 3))
    return {'owner': 1, 'domain': domain, 'moves': 3, 'range': 1 if domain == AIR else 0, 'attack': rng.randrange(1, 13), 'defense': rng.randrange(1, 9), 'hits': hits,
            'fire': rng.choice((1, 1, 2, 3)), 'role': 0, 'flags': 0, 'veteran': rng.random() < 0.25, 'dropped': False, 'damage': rng.choice((0, 0, 3)), 'spent': 0,
            'orders': rng.choice((0xFF, 2)), 'type': 20, **more}


def alone(kind, number):
    """One modifier, or a near miss (`number` odd, mostly)."""
    rng = random.Random('battle %s %d' % (kind, number))
    miss = rng.randrange(4) if number % 2 else None
    v = {'kind': kind, 'direction': rng.randrange(8), 'terrain': rng.choice((1, 2, 2, 4)), 'river': False, 'fortress': False, 'options': 0x10, 'difficulty': rng.choice((2, 3, 5)),
         'humans': rng.choice((0, 2, 4)), 'iron': 0, 'city': None, 'cities': 0, 'wall': 0}
    a, d = quiet(rng, LAND), quiet(rng, LAND, owner=2, type=21)
    town = {'slot': rng.choice((1, 2)), 'built': []}
    if kind == 'helicopter':
        a.update(domain=AIR, range=1, role=3, flags=FIGHTER)
        d.update(domain=AIR, range=0)
        [lambda: a.update(role=4), lambda: d.update(range=1), lambda: d.update(domain=LAND), lambda: a.update(domain=LAND, range=0)][miss]() if miss is not None else None
    elif kind == 'pikemen':
        a.update(moves=2, hits=1, damage=0)
        d.update(flags=PIKEMEN)
        [lambda: a.update(moves=1), lambda: a.update(hits=2), lambda: d.update(flags=0), lambda: a.update(moves=3, damage=5)][miss]() if miss is not None else None
    elif kind == 'aegis':
        a.update(domain=AIR, flags=ONE_SHOT * rng.randrange(2))
        d.update(domain=SEA, flags=AEGIS)
        v['terrain'] = OCEAN
        [lambda: a.update(domain=SEA, range=0, flags=0), lambda: d.update(flags=0), lambda: a.update(flags=FIGHTER), lambda: d.update(flags=AEGIS | FIGHTER)][miss]() if miss is not None else None
    elif kind == 'coastal':
        v['city'] = town
        town['built'] = [COASTAL]
        a.update(domain=SEA)
        [lambda: a.update(domain=rng.choice((LAND, AIR))), lambda: d.update(domain=SEA), lambda: town.update(built=rng.choice(([], [SDI, SAM]))),
         lambda: town.update(slot=0)][miss]() if miss is not None else None
    elif kind in ('sdi', 'sam'):
        v['city'] = town
        town['built'] = [SDI if kind == 'sdi' else SAM]
        a.update(domain=AIR, flags=ONE_SHOT if kind == 'sdi' or rng.random() < 0.3 else 0)
        d.update(domain=rng.choice((LAND, LAND, SEA, AIR)), flags=FIGHTER * (rng.random() < 0.3))
        [lambda: a.update(flags=a['flags'] ^ ONE_SHOT), lambda: a.update(domain=rng.choice((LAND, SEA)), range=0), lambda: town.update(built=rng.choice(([], [COASTAL]))),
         lambda: town.update(slot=0)][miss]() if miss is not None else None
    elif kind == 'partisans':
        a.update(type=PARTISANS)
        d.update(attack=0, domain=rng.choice((LAND, LAND, SEA, AIR)))
        [lambda: a.update(type=20), lambda: d.update(attack=1), lambda: d.update(attack=5), lambda: a.update(attack=1)][miss]() if miss is not None else None
    elif kind == 'dropped':
        a.update(dropped=miss is None, damage=0, spent=rng.choice((0, 7, 8)))
    elif kind == 'gunfire':
        a.update(domain=SEA)
        d.update(domain=LAND)
        [lambda: d.update(domain=AIR), lambda: a.update(domain=AIR, range=1), lambda: None, lambda: d.update(fire=3)][miss]() if miss is not None else None
    elif kind == 'submarine':
        a.update(domain=rng.choice((SEA, AIR)))
        d.update(domain=SEA, flags=SUBMARINE, fire=rng.choice((2, 3)))
        v['terrain'] = OCEAN
        [lambda: d.update(flags=0), lambda: a.update(flags=SUBMARINE), lambda: None, lambda: a.update(flags=SUBMARINE) or d.update(flags=0)][miss]() if miss is not None else None
    elif kind == 'port':
        v['city'] = town
        a.update(domain=rng.choice((LAND, AIR)))
        d.update(domain=SEA)
        [lambda: a.update(domain=SEA), lambda: d.update(domain=AIR, range=1), lambda: d.update(flags=SUBMARINE), lambda: None][miss]() if miss is not None else None
    elif kind == 'barbarian':
        a.update(owner=rng.choice((0, 1)))
        d.update(owner=2 if a['owner'] == 0 else 0, type=rng.choice((4, 5, 21)))
        v.update(humans=rng.choice((0, 2, 4)), cities=rng.choice((0, 1, 7, 8)), wall=rng.choice((0, 0, 1, 2)), iron=rng.choice((0, 2, 4)))
        if a['owner'] == 0 and rng.random() < 0.5:
            v['city'] = {'slot': rng.choice((0, 1)), 'built': rng.choice(([], [1], [8]))}
    elif kind == 'treaty':
        v['humans'] = 4 if miss is None or miss else rng.choice((0, 2))
        v['words'] = rng.choice(((0x1, 0x1), (0x3, 0x3), (0x5, 0x5), (0x2001, 0x2001), (0x2005, 0x2005), (0x2003, 0x2003), (0, 0x40), (0x40, 0), (0x2000, 0x41), (0, 0x41), (0, 0x1), (0x1, 0), (0, 0)))
        v['government'] = rng.choice((0, 1, 2, 3, 4, 5, 5, 6, 6))
        v['difficulty'] = rng.choice((0, 1, 1, 2, 5))
        a.update(damage=0, spent=rng.choice((0, 7, 8)))
    elif kind == 'difficulty':
        v.update(difficulty=rng.choice((0, 0, 1)), humans=rng.choice((2, 4, 6, 0)))
    v['attacker'], v['units'] = a, [d]
    if d['domain'] == SEA and not v['city']:
        v['terrain'] = OCEAN
    return v


def mixed(kind, number):
    v = odds.context(kind[4:], number + 5000)
    rng = random.Random('battle %s %d' % (kind, number))
    v['kind'], v['options'] = kind, 0x10                # damage lasts, as in every game; without the bit the routine stops after a round
    a = v['attacker']
    a['spent'] = rng.choice((0, 0, 0, 1, 2))            # some movement is left: the move routine refuses otherwise
    a['attack'] = min(a['attack'], 18) if a['attack'] < 0x63 else rng.choice((20, 0x62))        # from 0x63 on: a nuclear blast, no battle
    a['type'] = PARTISANS if a['type'] != PARTISANS and rng.random() < 0.15 else a['type']
    if rng.random() < 0.1:
        a['fire'] = 0
        for u in v['units']:
            u['fire'] = rng.choice((0, 1))              # nobody can hurt: the routine asks no round
    if a['owner'] and v['units'] and v['units'][0]['owner'] and rng.random() < 0.3:
        v['words'] = rng.choice(((0x1, 0x1), (0x5, 0x5), (0x2001, 0x2001), (0, 0x40)))
        if v['humans'] >> a['owner'] & 1:
            v['words'] = (0x2001, 0x2001)               # a person's attack under a treaty is asked first (0x541e86)
    return v


def context(kind, number):
    v = alone(kind, number) if kind in ALONE_KINDS else mixed(kind, number)
    v['seed'] = random.Random('rand %s %d' % (kind, number)).getrandbits(32)
    v.setdefault('words', (0, 0))
    v.setdefault('government', 1)
    return v


FIELDS = odds.FIELDS


def run(o, v):
    odds.load(o, v)
    a, d = v['attacker']['owner'], v['units'][0]['owner']
    for civ, other, word in ((a, d, v['words'][0]), (d, a, v['words'][1])):
        o.w(TREATY + STRIDE * civ + 4 * other, word, '<I')
    o.w(GOVERNMENT + STRIDE * a, v['government'], '<B')
    base = sea.UNITS + 40
    links = [o.r(base + 40 * i + 0x1A, '<h') for i in range(len(v['units']))]
    place = []
    for i in range(len(links)):                         # each unit's place in its stack, head 0
        n, at = 0, links[i]
        while at >= 0:
            n, at = n + 1, links[at - 1]
        place.append(n)
    o.battle(v['direction'], v['seed'])
    strength_a, strength_d, fire_a, fire_d, second, named, defender = o.start
    units = '+'.join(','.join(str(int(u[f])) for f in FIELDS) + ',%d' % p for u, p in zip([v['attacker']] + v['units'], [0] + place))
    towns = '+'.join('%d,%d,%d,%d,%s' % (s, x, y, w, '/'.join(map(str, b)) or '-') for s, (x, y, w, b) in sorted(odds.cities(v).items())) or '-'
    state = lambda slot: (o.r(sea.UNITS + 40 * slot + 0x0C, '<B'), o.r(sea.UNITS + 40 * slot + 6, '<H') >> 13 & 1)
    row = [v['kind'], v['direction'], v['terrain'], int(v['river']), int(v['fortress']), v['difficulty'], '%x' % v['humans'], '%x' % v['iron'], odds.wall_slot(v),
           '%x,%x' % v['words'], v['government'], v['seed'], towns, units, '->', strength_a, strength_d, fire_a, fire_d, second, named, defender, o.loser, o.removal,
           len(o.won), sum(o.won), o.overturned, o.draws, o.seed, '%d,%d' % state(0), '%d,%d' % state(defender)]
    return ' '.join(map(str, row))


HEADER = '''# tools/battle_modifiers_check.py: 0x541425(0, direction, 1) in civ2.bak a line, unit 0 at (10, 10) attacks its neighbour; game flag 0x10 (damage lasts) is set.
# kind direction terrain river fortress difficulty humans iron(who knows Iron Working) wall(the Great Wall's city slot)
# treaty(attacker's word of the defender, defender's of the attacker) government(the attacker's) seed(of rand)
# cities(slot,x,y,owner,improvements) units(%s,place in the stack; the attacker first; damage in hit points)
# -> attack defence attacker's-firepower defender's-firepower second-roll named-improvement defender loser removal(alone, or stack: with its stack)
#    rounds rounds-the-attacker-won rounds-the-second-roll-turned draws rand-state attacker(damage,veteran) defender(damage,veteran)
''' % ','.join(FIELDS)

WORKER = None


def start(binary):
    global WORKER
    WORKER = Original(binary)


def job(item):
    return run(WORKER, context(*item))


def build():
    binary = (Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()
    jobs = [(kind, n) for kind, share in SHARE.items() for n in range(share)]
    with multiprocessing.Pool(min(4, os.cpu_count() or 1), start, (binary,)) as pool:
        lines = pool.map(job, jobs, chunksize=40)
    text = HEADER + '\n'.join(lines) + '\n'
    after = [line.split(' -> ')[1].split() for line in lines]
    count = collections.Counter
    report = {
        'probe': 'tools/battle_modifiers_check.py', 'command': 'python3 tools/battle_modifiers_check.py --check', 'edition': 'ToT 1.1 (civ2.bak, unpatched)', 'source': 'native probe',
        'binary_sha256': hashlib.sha256(binary).hexdigest(),
        'routines': {'battle': '0x541425 (real = 1)', 'strengths': '0x541425..0x541d82, shared with the odds mode but for the movement left (0x54159a)',
                     'treaties': '0x541f00..0x5424c4', 'difficulty': '0x5424da..0x542543', 'rounds': '0x543b06..0x54400a', 'promotion': '0x544554, 0x5445dc'},
        'contexts': len(lines), 'counts': SHARE, 'vectors_sha256': hashlib.sha256(text.encode()).hexdigest(),
        'outcomes': {'attacker won': sum(r[7] != '0' for r in after), 'attacker lost': sum(r[7] == '0' for r in after), 'removal': dict(sorted(count(r[8] for r in after).items())),
                     'rounds': sum(int(r[9]) for r in after), 'draws': sum(int(r[12]) for r in after), 'without a round': sum(r[9] == '0' for r in after),
                     'with the second roll': sum(r[4] == '1' for r in after), 'rounds turned by it': sum(int(r[11]) for r in after),
                     'improvement named': dict(sorted(count(r[5] for r in after).items()))},
        'replaced': {'0x5b11d0': 'rand: its own recurrence from the seed of the context, draws counted', '0x4792e5': 'the plan-note clear', '0x479afc': 'the plan-note writer',
                     'presentation': sorted(hex(a) for a in {**sea.STUBS, **ul.EXTRA_STUBS}), 'messages': ['0x40cf90', '0x435fd0', '0x436000']},
        'not_reached': ['what follows the removal of the loser', 'game flag 0x10 clear (the routine then stops after one round)', 'an attack of 0x63 or more (0x54382c: a nuclear blast)',
                        'the word 0x6031be (0 here)', 'obsolete wonders', 'other maps', 'a person who attacks under a treaty (0x53aede asks first)', 'the messages of a battle a person watches']}
    return text, json.dumps(report, indent=2) + '\n'


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--check', action='store_true')
    args = ap.parse_args()
    text, report = build()
    if args.check:
        same = VECTORS.read_text() == text and REPORT.read_text() == report
        print('ok' if same else 'FAIL')
        return 0 if same else 1
    VECTORS.write_text(text)
    REPORT.write_text(report)
    print(report)
    return 0


if __name__ == '__main__':
    sys.exit(main())
