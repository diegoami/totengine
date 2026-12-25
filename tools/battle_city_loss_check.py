#!/usr/bin/env python3
"""Probe the population change after defeating a city defender in unpatched ToT."""

import argparse
import collections
import hashlib
import itertools
import json
import os
from pathlib import Path

import ai_odds_check as odds
import battle_modifiers_check as battle
import sea_transport_check as sea

EVIDENCE = Path(__file__).resolve().parents[1] / 'docs/evidence'
VECTORS = EVIDENCE / 'battle-city-loss-vectors.txt'
REPORT = EVIDENCE / 'battle-city-loss.json'
CITY_SLOT = 1
CITY = sea.CITIES + 92 * CITY_SLOT
GREAT_WALL = 6
EXPIRY = 0x5F5C18
ADVANCE = 12
END = 0x5449C3
DESTROY_CITY = 0x43456D
PROTECTIONS = ('none', 'walls', 'great-wall', 'expired', 'attacker-wall', 'walls-bypassed')
CONTEXTS = ((0, 0x02), (0, 0x06), (1, 0x06), (5, 0))
STUBBED = (0x467D19, 0x467D9D, 0x4357EC, 0x50CB6D, 0x48BB52)


class Original(battle.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._stop, begin=END, end=END)
        self.cpu.hook_add(UC_HOOK_CODE, self._destroyed, begin=DESTROY_CITY, end=DESTROY_CITY)
        for address in STUBBED:
            self.cpu.hook_add(UC_HOOK_CODE, self._value(0), begin=address, end=address)
        self.cpu.ctl_flush_tb()

    def _removed(self, cpu, address, _size, _context):
        # Record the loser and let the native unit removal run.
        self.loser = self.r(cpu.reg_read(self.sp) + 4, '<i')

    def _destroyed(self, cpu, _address, _size, _context):
        self.destroyed.append(self.r(cpu.reg_read(self.sp) + 4, '<i'))

    def _stop(self, cpu, _address, _size, _context):
        cpu.reg_write(self.ip, sea.SENTINEL)
        cpu.emu_stop()


def unit(type_id, owner, domain, attack, defense, hits, fire, damage):
    return dict(type=type_id, owner=owner, domain=domain, attack=attack, defense=defense,
                hits=hits, fire=fire, damage=damage, range=int(domain == odds.AIR),
                moves=3, role=4, flags=0, veteran=False, dropped=False, spent=0, orders=255)


def run_case(o, number, domain, ocean, protection, context, size, strong):
    difficulty, humans = context
    if strong:
        units = [unit(20, 1, domain, 87, 1, 4, 12, 0), unit(21, 2, odds.LAND, 1, 1, 1, 4, 0)]
    else:
        units = [unit(20, 1, domain, 1, 1, 1, 1, 9), unit(21, 2, odds.LAND, 1, 60, 1, 4, 0)]
    if protection == 'walls-bypassed':
        units[0]['flags'] = odds.WALLS
    wall_owner = {'great-wall': 2, 'expired': 2, 'attacker-wall': 1}.get(protection, 0)
    buildings = [8] if protection in ('walls', 'walls-bypassed') else []
    opts = dict(attacker=units[0], units=units[1:], direction=number % 8,
                options=0x10, terrain=2, river=False, fortress=False, difficulty=difficulty,
                humans=humans, iron=0, wall=wall_owner, cities=1,
                city={'slot': CITY_SLOT, 'built': buildings} if size else None)
    odds.load(o, opts)
    o.w(sea.TILE_BASE + sea.stored(*odds.AT) * 6, odds.OCEAN if ocean else 2, '<B')
    o.cpu.mem_write(EXPIRY, b'\xff' * 28)
    if protection == 'expired':
        o.w(EXPIRY + GREAT_WALL, ADVANCE, '<b')
        o.w(0x60765A, 0x0E, '<B')
        o.w(0x5F68A0 + 3 * odds.STRIDE + 0x60 + ADVANCE // 8, 1 << (ADVANCE % 8), '<B')
    if size:
        o.w(CITY + 0x0B, size, '<B')
        o.w(CITY + 0x0E, 1 << 2, '<B')
        o.w(CITY + 0x10, 7, '<B')
    seed = 0x824000 + number
    o.destroyed = []
    o.battle(opts['direction'], seed)
    city_alive = size > 0 and o.r(CITY + 0x56, '<I') != 0
    assert o.destroyed == ([CITY_SLOT] if size and not city_alive else []), o.destroyed
    state = (
        o.loser, int(city_alive), o.r(CITY + 0x0B, '<B') if city_alive else 0,
        o.r(CITY + 6, '<I') if city_alive else 0, o.r(CITY + 0x0E, '<B') if city_alive else 0,
        o.r(CITY + 0x10, '<B') if city_alive else 0, o.r(odds.CITY_WORDS + 2 * odds.STRIDE, '<h'),
        o.r(sea.TILE_BASE + sea.stored(*odds.there(opts)) * 6 + 1, '<B') & 3,
        o.seed, o.draws,
    )
    towns = '+'.join('%d,%d,%d,%d,%s' % (s, x, y, w, '/'.join(map(str, b)) or '-')
                     for s, (x, y, w, b) in sorted(odds.cities(opts).items()))
    specs = '+'.join(','.join(str(int(u[f])) for f in odds.FIELDS) + ',0' for u in units)
    inputs = (opts['direction'], int(ocean), difficulty, f'{humans:x}', odds.wall_slot(opts),
              int(protection == 'expired'), size, seed, towns, specs)
    line = ' '.join(map(str, (*inputs, '->', *state)))
    return line, ('attacker lost' if o.loser == 0 else 'razed' if o.destroyed else
                  'shrank' if state[2] < size else 'held' if size else 'no city'), protection


def build(binary):
    native = Original(binary)
    cases = list(itertools.product((odds.LAND, odds.AIR, odds.SEA), (False, True), PROTECTIONS,
                                   CONTEXTS, (1, 4), (True, False)))
    cases += [(odds.LAND, False, 'none', c, 0, strong) for c in CONTEXTS for strong in (True, False)]
    rows = [run_case(native, number, *case) for number, case in enumerate(cases)]
    header = ('# ToT 1.1 battle from 0x541425 to 0x5449c3, after defender removal and city update.\n'
              '# direction ocean-source difficulty humans(hex) great-wall-slot expired size seed cities units\n'
              '# -> loser live-city size flags knowledge remembered-size-by-attacker defender-city-count tile-city/unit crt-state crt-draws\n')
    vectors = header + '\n'.join(row[0] for row in rows) + '\n'
    counts = collections.Counter(row[1] for row in rows)
    report = {
        'binary_sha256': hashlib.sha256(binary).hexdigest(),
        'vectors_sha256': hashlib.sha256(vectors.encode()).hexdigest(),
        'contexts': len(rows),
        'outcomes': dict(sorted(counts.items())),
        'witnesses_by_protection': {kind: dict(sorted(collections.Counter(
            row[1] for row in rows if row[2] == kind).items())) for kind in PROTECTIONS},
        'scope': ('Synthetic surface battles. Native battle, City Walls, Great Wall, defender removal and '
                  'city deletion run. The city knowledge write runs when the city survives. '
                  'Direct battle input, not a movement admission test. The spare city keeps the defender in play.'),
        'stop': '0x5449c3 at the end of the population branch, before the remainder of battle',
        'additional_stubs': {'0x467d19/0x467d9d': 'presentation',
                             '0x4357ec/0x50cb6d': 'post-battle computer city notices and planning',
                             '0x48bb52': 'civilization elimination/restart, outside this probe'},
    }
    return vectors, json.dumps(report, indent=2) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    binary = (Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()
    vectors, report = build(binary)
    for path, output in ((VECTORS, vectors), (REPORT, report)):
        if args.check:
            if path.read_text() != output:
                raise SystemExit(f'{path.name} differs')
        else:
            path.write_text(output)
    print('Battle city loss evidence matches' if args.check else report, end='\n' if args.check else '')


if __name__ == '__main__':
    main()
