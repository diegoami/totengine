#!/usr/bin/env python3
"""Rows of ToTPP's @COSMIC2 about battles, played by the original with the installed library's own patches in it.

`tools/totpp_library.py` maps TOTPP.dll (0.18.4) beside the unpatched civ2.bak and lets the library write its calls into
it: NoStackKills over the stack kill at 0x544700, CityPopulationLossAttack over 0x5447dd and CityPopulationLossCapture
over 0x53dc0e; the defence rows go into the strengths of a battle, 0x53f6ea to 0x5419eb. Then the contexts of four
older probes run again:

* loss    - tools/unit_loss_check.py's battles at sea, on shore and on land, with NoStackKills, from another seed; the
            carrier kind is the sea kind with aeroplanes on the defender's square;
* city    - tools/battle_city_loss_check.py's cities whose defender was attacked, sizes 1, 2 and 4;
* defence - tools/battle_modifiers_check.py's battles, other numbers of them, each with three or four of the ten defence
            rows at random; the row values stand in the order of DEFENCES;
* capture - the population part 0x53da34..0x53dc1f of a capture, as in tools/capture_check.py.

A line starts with its part and the value of the row, 0 included: there the library does what the original does.
"""

import argparse
import collections
import hashlib
import itertools
import json
import os
import random
import struct
from pathlib import Path

import ai_odds_check as odds
import battle_city_loss_check as city
import battle_modifiers_check as modifiers
import sea_transport_check as sea
import totpp_library as totpp
import unit_loss_check as loss
from yields_check import OriginalCity

EVIDENCE = Path(__file__).resolve().parents[1] / 'docs/evidence'
VECTORS = EVIDENCE / 'totpp-battle-vectors.txt'
REPORT = EVIDENCE / 'totpp-battle.json'
PLANE = 26
# The defence rows with the values the library has without them.
DEFENCES = {'FortifyDefense': 3, 'FortressDefense': 4, 'CityWallsDefense': 6, 'CoastalFortressDefense': 4,
            'AegisVSAirDefense': 6, 'AegisVSMissileDefense': 10, 'SAMDefense': 4, 'SDIDefense': 4,
            'TerrainDefenseForAir': 1, 'TerrainDefenseForSea': 1}
BATTLES = ('plain', 'aegis', 'coastal', 'sdi', 'sam', 'mix-any', 'mix-city', 'mix-air', 'mix-sea', 'mix-missile')


def losses(binary, library, each=150):
    # An aeroplane as the probe's types are given: domain, moves, attack, defence, hits, firepower, hold, flags.
    loss.UNIT_TYPES[PLANE] = (1, 4, 2, 1, 1, 1, 0, 0)
    o = loss.Original(binary)
    patched = totpp.Library(o, library, [totpp.STACK_KILLS])
    o.pristine = bytes(o.cpu.mem_read(0x400000, 0x400000))
    rng = random.Random(20480)
    for number in range(4 * each):
        kind = ('sea', 'shore', 'land', 'carrier')[number % 4]
        case = loss.random_case(rng, 'sea' if kind == 'carrier' else kind)
        case['kind'] = kind
        if kind == 'carrier':
            mover = case['units'][0]
            at = (mover['at'][0] + sea.DX[case['direction']], mover['at'][1] + sea.DY[case['direction']])
            ships = [u['slot'] for u in case['units'] if u['at'] == at and loss.UNIT_TYPES[u['type']][0] == 2]
            free = [s for s in range(loss.SLOTS) if s not in case['placement']]
            for slot in free[:rng.choice((1, 2))]:
                case['units'].append({'slot': slot, 'type': PLANE, 'owner': loss.ENEMY, 'at': at, 'orders': 0xFF,
                                      'word14': -1, 'spent': 0, 'veteran': 0})
                case['placement'].append(slot)
            assert ships
        row = 0 if number % 40 < 4 else 1
        patched.rules(NoStackKills=row)
        yield f'loss {row} ' + loss.run_case(o, case)


def cities(binary, library):
    o = city.Original(binary)
    patched = totpp.Library(o, library, [totpp.CITY_POPULATION])
    o.pristine = bytes(o.cpu.mem_read(0x400000, 0x400000))
    cases = itertools.product((0, 1, 2), (False, True), ('none', 'walls', 'great-wall'), city.CONTEXTS, (1, 2, 4),
                              (True, False))
    for number, (row, ocean, protection, context, size, strong) in enumerate(cases):
        patched.rules(CityPopulationLossAttack=row, CityPopulationLossCapture=9)
        line = city.run_case(o, number, odds.LAND, ocean, protection, context, size, strong)[0]
        yield f'city {row} {line}'


def defences(binary, library, each=100):
    o = modifiers.Original(binary)
    patched = totpp.Library(o, library, [totpp.DEFENCE])
    o.pristine = bytes(o.cpu.mem_read(0x400000, 0x400000))
    for kind, number in itertools.product(BATTLES, range(each)):
        rng = random.Random('defence %s %d' % (kind, number))
        rows = dict(DEFENCES)
        for name in rng.sample(sorted(rows), rng.choice((3, 4, 10))) if number % 10 else ():
            rows[name] = rng.randrange(2) if name.startswith('Terrain') else rng.randrange(1, 13)
        patched.rules(**rows)
        # Past the numbers the older probe has used, so that these are other battles.
        yield 'defence ' + ','.join(map(str, rows.values())) + ' ' + modifiers.run(o, modifiers.context(kind, 9000 + number))


def captures(binary, library):
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_EBP
    o = OriginalCity(binary)
    patched = totpp.Library(o, library, [totpp.CITY_POPULATION])

    def stop(cpu, address, _size, _context):
        if address == 0x53DC51:
            cpu.reg_write(o.ip, 0x53DC1F)
            cpu.emu_stop()
    o.cpu.hook_add(UC_HOOK_CODE, stop)
    for row, size, again, humans, rank, seed in itertools.product((0, 1, 2), (1, 2, 12), (0, 1), (0, 32, 64), (1, 4, 7),
                                                                  (1, 2, 7, 106)):
        patched.rules(CityPopulationLossCapture=row, CityPopulationLossAttack=9)
        frame = 0x108000
        for address, value, kind in ((frame + 8, 0, '<I'), (frame + 12, 6, '<I'), (frame + 16, 0, '<I'),
                                     (frame - 0x78, again, '<I'), (frame - 0x80, 5, '<I'), (0x5FD15B, size, '<B'),
                                     (0x5FD15E, 0, '<B'), (0x60765B, humans, '<B'), (0x607771, 2, '<B'),
                                     (0x607774, 3, '<B'), (0x607778, rank, '<B'), (0x5E2590, seed, '<I')):
            o.write(address, value, kind)
        o.cpu.reg_write(UC_X86_REG_EBP, frame)
        o.cpu.reg_write(o.sp, frame - 0x900)
        o.cpu.emu_start(0x53DA34, 0x53DC1F, count=10000)
        assert o.cpu.reg_read(o.ip) == 0x53DC1F, hex(o.cpu.reg_read(o.ip))
        after, state = o.cpu.mem_read(0x5FD15B, 1)[0], struct.unpack('<I', o.cpu.mem_read(0x5E2590, 4))[0]
        yield f'capture {row} {size} {again} {humans} 0 {rank} {seed} {after} {state}'


def build(home):
    binary, library = (Path(home) / 'civ2.bak').read_bytes(), totpp.read(home)
    lines = [*losses(binary, library), *cities(binary, library), *defences(binary, library),
             *captures(binary, library)]
    text = ('# part row-value, then the line of the older probe: tools/unit_loss_check.py, '
            'tools/battle_city_loss_check.py, tools/battle_modifiers_check.py, tools/capture_check.py (population)\n') + '\n'.join(lines) + '\n'
    parts = collections.Counter(' '.join(line.split()[:3 if line.startswith('loss') else 2]) if line[0] != 'd' else
                                'defence ' + line.split()[2] for line in lines)
    report = {'binary_sha256': hashlib.sha256(binary).hexdigest(),
              'library': {'name': 'TOTPP.dll 0.18.4, by TheNamelessOne', 'sha256': totpp.SHA256},
              'patches': {'NoStackKills': '0x544700', 'CityPopulationLossAttack': '0x5447dd',
                          'CityPopulationLossCapture': '0x53dc0e',
                          'the defence rows': ['0x53f6ea', '0x53f78c', '0x53f7c0', '0x53f80c', '0x53f943', '0x53f9ab', '0x54181f',
                                               '0x54182d', '0x54189b', '0x5419b4', '0x5419eb']},
              'answered_by_the_probe': 'the look-up of @COSMIC2 rows, the log, memmove, memset and VirtualProtect',
              'contexts': dict(sorted(parts.items())),
              'vectors_sha256': hashlib.sha256(text.encode()).hexdigest(), 'scope': __doc__.strip()}
    return text, json.dumps(report, indent=2) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    for path, output in zip((VECTORS, REPORT), build(os.environ['CIVTOT_HOME'])):
        if not args.check:
            path.write_text(output)
        elif path.read_text() != output:
            raise SystemExit(f'{path.name} differs')
    print('ToTPP battle evidence matches' if args.check else json.loads(REPORT.read_text())['contexts'])


if __name__ == '__main__':
    main()
