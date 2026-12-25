#!/usr/bin/env python3
"""The battle routine's odds mode, `0x541425(attacker, direction, 0)`, which the original's unit AI asks before it attacks (#117, decision 0010, slice E1).

Runs the whole routine of the unpatched `civ2.bak` in its odds mode on authored 20 x 20 worlds, one attack a context, and the defender choice `0x53fa30` it starts with.
Every rule callee runs natively: the defender choice, both strengths (`0x53f604`, `0x53f67a`), the movement allowance, the hit points, the city and wonder tests and
the placement of the units (`0x569856`), so stacks are the original's. Replaced, and recorded: the plan-note clear `0x4792e5` and writer `0x479afc`, which a Submarine-flagged
attacker reaches. The C runtime's `rand` is counted and must stay unused.

What the mode does (static, `0x541425..0x541e2a`): an empty tile answers 999. Else it takes the attack strength A and the defence strength D with the battle's modifiers
(a fighter against a helicopter, pikemen, AEGIS, Coastal Fortress, SAM Battery, SDI Defense, Partisans against a type without attack, barbarians on either side, the Great
Wall). With option bit `0x10` of `0x607638` each is multiplied by its side's hit points left plus eight times its firepower. Both are halved until A is below 4000; the
answer is `min(8 A / (D + 1), 0x400)`. The movement left and the difficulty adjustment of a real battle do not count.

  python3 tools/ai_odds_check.py             # write the vectors and the report
  python3 tools/ai_odds_check.py --check     # run again and compare with the stored files
  python3 tools/ai_odds_check.py --check-battle-note-prefix  # compare recorded note calls in both modes
"""
import argparse
import collections
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sea_transport_check as sea  # noqa: E402
import unit_loss_check as ul  # noqa: E402

EVIDENCE = Path(__file__).resolve().parent.parent / 'docs/evidence'
VECTORS, REPORT = EVIDENCE / 'ai-odds-vectors.txt', EVIDENCE / 'ai-odds.json'
ODDS, DEFENDER, CLEAR, NOTE = 0x541425, 0x53FA30, 0x4792E5, 0x479AFC
WONDER_CITY, CITY_WORDS, STRIDE, KNOWERS = 0x607736, 0x5F6910, 3348, 0x6076D2
LAND, AIR, SEA = 0, 1, 2
FIGHTER, WALLS, SUBMARINE, PIKEMEN, ONE_SHOT, AEGIS = 1 << 4, 1 << 6, 1 << 3, 1 << 10, 1 << 12, 1 << 13
RIVER, CITY, FORTRESS, OCEAN = 0x80, 0x02, 0x40, 10
AT = (10, 10)
KINDS = ('land', 'any', 'city', 'barbarian', 'air', 'sea', 'missile', 'port', 'empty')
SHARE = (560, 260, 340, 280, 160, 100, 150, 120, 30)


class Original(sea.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.notes = []
        for address, count in ((CLEAR, 5), (NOTE, 6)):
            self.cpu.hook_add(UC_HOOK_CODE, self._record(address, count), begin=address, end=address)
        self.cpu.ctl_flush_tb()             # code translated before a hook was added would not call it

    def _record(self, address, count):
        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            self.notes.append((address,) + struct.unpack('<%di' % count, cpu.mem_read(esp + 4, 4 * count)))
            self._return(cpu, 0)
        return hook


def context(kind, number):
    rng = random.Random('%s %d' % (kind, number))
    v = {'kind': kind, 'direction': rng.randrange(8), 'terrain': rng.randrange(10), 'river': rng.random() < 0.3,
         'fortress': rng.random() < 0.2, 'options': 0x10 * (rng.random() < 0.75), 'difficulty': rng.randrange(6),
         'humans': rng.choice((0, 2, 4, 6, 0xAA)), 'iron': rng.choice((0, 0, 2, 4)), 'city': None, 'cities': 0, 'wall': 0}

    def unit(domain, attacker, owner):
        flags = 0
        for bit, chance in ((WALLS, 0.15), (PIKEMEN, 0.25), (SUBMARINE, 0.1), (FIGHTER, 0.2), (ONE_SHOT, 0.15), (AEGIS, 0.15)):
            flags |= bit * (rng.random() < chance)
        role = 3 if domain == AIR and rng.random() < 0.6 else rng.choice((0, 1, 2, 4))
        attack = rng.choice((0, 0, 1, 2, 4, 8, 12, 0x62, 0x63)) if not attacker else rng.choice((1, 2, 4, 6, 8, 12, 18, 0x62, 0x63))
        hits = rng.choice((1, 1, 2, 3))
        return {'owner': owner, 'domain': domain, 'moves': rng.choice((1, 2, 2, 3)), 'range': rng.choice((0, 1, 2)) if domain == AIR else 0,
                'attack': attack, 'defense': rng.randrange(0, 9), 'hits': hits, 'fire': rng.choice((1, 1, 2, 3)), 'role': role,
                'flags': flags, 'veteran': rng.random() < 0.3, 'dropped': attacker and rng.random() < 0.1,
                'damage': rng.choice((0, 0, 3, 9, 10 * hits - 1, 10 * hits - 1, 10 * hits + 4 * attacker - 1)), 'spent': rng.choice((0, 0, 1, 3)) if attacker else 0,
                'orders': rng.choice((0xFF, 2, 2)), 'type': 20}
    domains = {'air': (AIR,), 'missile': (AIR,), 'port': (LAND, AIR, AIR), 'sea': (SEA,), 'any': (LAND, LAND, AIR, SEA), 'city': (LAND, LAND, AIR, SEA)}.get(kind, (LAND,))
    a_owner = rng.randrange(1, 8)
    d_owner = rng.choice([c for c in range(1, 8) if c != a_owner])
    if kind == 'barbarian':
        a_owner, d_owner = rng.choice(((0, d_owner), (a_owner, 0)))
        civ = a_owner or d_owner                        # the barbarians are never a person
        v['humans'] = rng.choice((0, 1 << civ, 1 << civ, 1 << civ % 7 + 1))
        v['iron'] = rng.choice((0, v['humans'], v['humans'], 0xFE & ~v['humans']))
    v['attacker'] = unit(rng.choice(domains), True, a_owner)
    if rng.random() < 0.15:
        v['attacker']['type'] = 9                       # Partisans
    if kind == 'missile':                               # destroyed by its attack, against cities with interceptors
        v['attacker']['flags'] |= ONE_SHOT * (rng.random() < 0.8)
        v['attacker']['attack'] = rng.choice((8, 0x62, 0x63, 0x63))
    if kind in ('sea', 'port') and rng.random() < 0.5 or v['attacker']['domain'] == SEA and rng.random() < 0.3:
        v['terrain'] = OCEAN
    v['units'] = []
    water = v['terrain'] == OCEAN
    for i in range(0 if kind == 'empty' else rng.choice((1, 1, 2, 3))):
        choices = (SEA, SEA, AIR, LAND) if water else (LAND, LAND, LAND, AIR, SEA) if kind not in ('land', 'barbarian') else (LAND,)
        u = unit(rng.choice(choices), False, d_owner)
        u['type'] = 21 + i
        v['units'].append(u)
    if water and v['units']:
        v['units'][0]['domain'] = SEA                   # someone can defend
        v['fortress'] = v['river'] = False
    if kind == 'port':
        v['units'][0]['domain'] = SEA
    if kind == 'missile' and rng.random() < 0.6:
        v['units'][0]['flags'] |= FIGHTER
    if kind == 'barbarian' and d_owner == 0 and rng.random() < 0.7 or v['units'] and rng.random() < 0.08:
        v['units'][0]['type'] = rng.choice((4, 5, 5))   # Archers and Legion
        if rng.random() < 0.3:
            v['units'], v['units'][0]['defense'] = v['units'][:1], 0
    if not water and v['units'] and d_owner and (kind in ('city', 'missile') or kind in ('barbarian', 'air', 'port') and rng.random() < 0.5):
        built = [b for b in (1, 8, 0x11, 0x1B, 0x1C) if rng.random() < 0.4]
        v['city'], v['fortress'] = {'slot': rng.choice((0, 1, 1, 2)), 'built': built}, False
    v['cities'] = rng.choice((0, 0, 1, 6, 7, 8))        # other cities of the defender's civ
    if rng.random() < 0.25:
        v['wall'] = rng.choice((a_owner, d_owner))      # the Great Wall's owner (0: no one)
    return v


def there(v):
    return AT[0] + sea.DX[v['direction']], AT[1] + sea.DY[v['direction']]


def cities(v):
    """`slot: (x, y, owner, buildings)`: the tile's city, others of its civ, and the Great Wall's."""
    out = {}
    d_owner = v['units'][0]['owner'] if v['units'] else 0
    if v['city']:
        out[v['city']['slot']] = (*there(v), d_owner, v['city']['built'])
    free = [s for s in range(3, 16)]
    if d_owner:
        for i in range(v['cities']):
            out[free.pop(0)] = (2 * i, 18, d_owner, [])
    if v['wall']:
        out[free.pop(0)] = (0, 0, v['wall'], [])
    return out


def wall_slot(v):
    return max(cities(v)) if v['wall'] else -1


def load(o, v):
    o.reset()
    for address, value, fmt in ((0x5F5EB8, 3, '<B'), (sea.GAME_FLAGS, v['options'], '<H'), (0x607658, v['difficulty'], '<B'), (sea.MAP_W, 20, '<h'),
                                (sea.MAP_H, 20, '<h'), (sea.MAP_AREA, 200, '<h'), (sea.CUR_MAP, 0, '<i'), (sea.TILES, sea.TILE_BASE, '<I'), (sea.TURN, 37, '<h'),
                                (sea.HUMAN_MASK, v['humans'], '<B'), (KNOWERS + 39, v['iron'], '<B'), (0x607660, 16, '<h'), (0x607666, 16, '<h'),
                                (sea.CITY_COUNT, 16, '<h'), (0x607655, v['attacker']['owner'], '<B')):
        o.w(address, value, fmt)
    o.cpu.mem_write(WONDER_CITY, b'\xff\xff' * 28)
    for terrain, cost in enumerate(sea.MOVE_COST):
        o.w(sea.TERRAIN + 24 * terrain, cost, '<B')
        o.w(sea.TERRAIN + 24 * terrain + 1, ul.DEFENSE[terrain], '<B')
    for civ in range(8):
        o.w(0x5DEAD0 + 4 * civ, sea.HEAP + 0x400 * civ, '<I')
    tiles = bytearray(b'\x02\x00\x00\x01\xff\xf0' * 200)
    if v['attacker']['domain'] == SEA:
        tiles[sea.stored(*AT) * 6] = OCEAN
    at = sea.stored(*there(v)) * 6
    tiles[at] = v['terrain'] | RIVER * v['river']
    tiles[at + 1] = FORTRESS * v['fortress'] | CITY * bool(v['city'])
    o.cpu.mem_write(sea.TILE_BASE, bytes(tiles))
    o.cpu.mem_write(sea.CITIES, bytes(92 * 16))
    count = collections.Counter()
    for slot, (x, y, owner, built) in cities(v).items():
        rec = bytearray(92)
        struct.pack_into('<hhh', rec, 0, x, y, 0)
        rec[0x0A], rec[0x0B] = owner, 3
        for b in built:
            rec[0x36 + b // 8] |= 1 << b % 8
        struct.pack_into('<I', rec, 0x56, 900 + slot)
        o.cpu.mem_write(sea.CITIES + 92 * slot, bytes(rec))
        count[owner] += 1
    for civ in range(8):
        o.w(CITY_WORDS + STRIDE * civ, count[civ], '<h')
    if v['wall']:
        o.w(WONDER_CITY + 12, wall_slot(v), '<h')
    o.cpu.mem_write(sea.UNITS, bytes(40 * 16))
    for slot, (u, place) in enumerate([(v['attacker'], AT)] + [(u, there(v)) for u in v['units']]):
        rec = bytearray(40)
        struct.pack_into('<I', rec, 4, u['flags'])
        rec[9], rec[0x0A], rec[0x0B] = u['domain'], 3 * u['moves'], u['range']
        rec[0x0C], rec[0x0D], rec[0x0E], rec[0x0F], rec[0x10], rec[0x12] = u['attack'], u['defense'], 10 * u['hits'], u['fire'], 4, u['role']
        o.cpu.mem_write(sea.TYPES + 40 * u['type'], bytes(rec))
        rec = bytearray(40)
        struct.pack_into('<hh', rec, 0, -1, -1)
        rec[8], rec[9], rec[0x0D], rec[0x12] = u['type'], u['owner'], 0xFF, 0xFF
        struct.pack_into('<hhhhh', rec, 0x14, -1, -1, 0, -1, -1)
        struct.pack_into('<I', rec, 0x1E, 100 + slot)
        o.cpu.mem_write(sea.UNITS + 40 * slot, bytes(rec))
        o.call(sea.PLACE, slot, *place, 0, 0)
        base = sea.UNITS + 40 * slot
        o.w(base + 6, 0x2000 * u['veteran'] | 0x10 * u['dropped'], '<H')
        o.w(base + 0x0A, u['spent'], '<B')
        o.w(base + 0x0C, u['damage'], '<B')
        o.w(base + 0x11, u['orders'], '<B')


FIELDS = ('type', 'owner', 'domain', 'moves', 'range', 'attack', 'defense', 'hits', 'fire', 'role', 'flags', 'veteran', 'dropped', 'damage', 'spent', 'orders')


def run(o, v):
    load(o, v)
    head = 1 if v['units'] else -1
    while head > 0 and o.r(sea.UNITS + 40 * head + 0x1A, '<h') >= 0:
        head = o.r(sea.UNITS + 40 * head + 0x1A, '<h')
    links = [o.r(sea.UNITS + 40 * (i + 1) + 0x1A, '<h') for i in range(len(v['units']))]
    place = []
    for i in range(len(links)):                         # each unit's place in its stack, head 0
        n, at = 0, links[i]
        while at >= 0:
            n, at = n + 1, links[at - 1]
        place.append(n)
    defender = o.call(DEFENDER, head, 0) if head > 0 else -1
    o.notes = []
    value = o.call(ODDS, 0, v['direction'], 0)
    assert o.draws == 0, 'the odds mode drew'
    notes = '+'.join('%x:%s' % (n[0], ':'.join(map(str, n[1:]))) for n in o.notes) or '-'
    units = '+'.join(','.join(str(int(u[f])) for f in FIELDS) + ',%d' % p for u, p in zip([v['attacker']] + v['units'], [0] + place))
    towns = '+'.join('%d,%d,%d,%d,%s' % (s, x, y, w, '/'.join(map(str, b)) or '-') for s, (x, y, w, b) in sorted(cities(v).items())) or '-'
    return ' '.join(map(str, [v['kind'], v['direction'], v['terrain'], int(v['river']), int(v['fortress']), '%x' % v['options'], v['difficulty'], '%x' % v['humans'],
                              '%x' % v['iron'], wall_slot(v), towns, units, '->', value, defender, notes]))


HEADER = '''# tools/ai_odds_check.py: 0x541425(0, direction, 0) in civ2.bak a line, unit 0 at (10, 10) attacks its neighbour.
# kind direction terrain river fortress options difficulty humans iron(who knows Iron Working) wall(the Great Wall's city slot)
# cities(slot,x,y,owner,improvements) units(%s,place in the stack; the attacker first; damage in hit points)
# -> odds defender(0x53fa30: its unit slot, -1 none) notes(the plan-note calls)
''' % ','.join(FIELDS)


def build():
    binary = (Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()
    o = Original(binary)
    lines = [run(o, context(kind, n)) for kind, share in zip(KINDS, SHARE) for n in range(share)]
    text = HEADER + '\n'.join(lines) + '\n'
    answers = [int(line.split(' -> ')[1].split()[0]) for line in lines]
    report = {
        'probe': 'tools/ai_odds_check.py', 'command': 'python3 tools/ai_odds_check.py --check', 'edition': 'ToT 1.1 (civ2.bak, unpatched)', 'source': 'native probe',
        'binary_sha256': hashlib.sha256(binary).hexdigest(), 'routines': {'odds': '0x541425 (real = 0)', 'defender': '0x53fa30'},
        'contexts': len(lines), 'counts': dict(zip(KINDS, SHARE)), 'vectors_sha256': hashlib.sha256(text.encode()).hexdigest(),
        'replaced': {'0x4792e5': 'the plan-note clear, recorded', '0x479afc': 'the plan-note writer, recorded', '0x5b11d0': 'rand, counted: never drawn',
                     'presentation': sorted(hex(a) for a in sea.STUBS)},
        'answers': {'0': answers.count(0), '1..5': sum(0 < a < 6 for a in answers), '6..1023': sum(5 < a < 1024 and a != 999 for a in answers),
                    '999': answers.count(999), '1024': answers.count(1024)},
        'with_notes': sum(not line.endswith(' -') for line in lines),
        'not_reached': ['a stack that cannot defend (land units at sea)', 'the word 0x6031be (0 here)', 'obsolete wonders', 'other maps']}
    return text, json.dumps(report, indent=2) + '\n'


def check_battle_note_prefix():
    """Stop real combat after the note calls, before resolution or presentation."""
    from unicorn import UC_HOOK_CODE

    binary = (Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()
    odds, battle = Original(binary), Original(binary)
    stop = 0x541B3C
    battle.cpu.hook_add(UC_HOOK_CODE, lambda cpu, *_: cpu.emu_stop(), begin=stop, end=stop)
    battle.cpu.ctl_flush_tb()
    at_stop = early_returns = note_cases = 0
    for kind, share in zip(KINDS, SHARE):
        for number in range(share):
            v = context(kind, number)
            load(odds, v)
            odds.notes = []
            odds.call(ODDS, 0, v['direction'], 0)

            load(battle, v)
            battle.notes = []
            frame = struct.pack('<Iiii', sea.SENTINEL, 0, v['direction'], 1)
            battle.cpu.mem_write(0x10F000, frame)
            battle.cpu.reg_write(battle.sp, 0x10F000)
            battle.cpu.emu_start(ODDS, sea.SENTINEL, count=200_000)
            ip = battle.cpu.reg_read(battle.ip)
            assert ip in (stop, sea.SENTINEL), (kind, number, hex(ip))
            assert battle.notes == odds.notes, (kind, number, battle.notes, odds.notes)
            at_stop += ip == stop
            early_returns += ip == sea.SENTINEL
            note_cases += bool(battle.notes)
    assert (at_stop, early_returns, note_cases) == (1970, 30, 166)
    print(f'{at_stop + early_returns} battle contexts, {note_cases} with matching note pairs')
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    mode = ap.add_mutually_exclusive_group()
    mode.add_argument('--check', action='store_true')
    mode.add_argument('--check-battle-note-prefix', action='store_true')
    args = ap.parse_args()
    if args.check_battle_note_prefix:
        return check_battle_note_prefix()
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
