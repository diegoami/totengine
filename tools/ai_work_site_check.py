"""Exercise the original's land-work search on a constructed surface map."""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import random
import struct

from unicorn import UC_HOOK_CODE
from pathfinder_check import CACHE_X, CACHE_Y, CELLS, COSTS, DEBUG, FLAG_B, LANDING, Original
import sea_transport_check as sea

ENTRY, CIV_TURN, CIV_DATA = 0x4CA873, 0x607655, 3348
WORK_FOUND, WORK_SITE = 0x5D75BC, (0x653860, 0x653868, 0x65386C)
LAND_COUNTS, TECHS, TREATIES = 0x5F6E70, 0x5F6900, 0x5F68C8
WIDTH, HEIGHT = 48, 24
IDENTITY = 'f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14'
CASES = 2000
REPORT, VECTORS = 'ai-work-site.json', 'ai-work-site-vectors.txt'
SCENARIOS = (
    'plain', 'railway', 'river', 'rail-tech', 'one-city', 'own-priority', 'foreign',
    'unfriendly', 'separate-land', 'distance', 'wrap', 'occupied', 'peace-claim',
    'barrier', 'nearby', 'city-on-path',
)


def tile(x, y):
    return y * (WIDTH // 2) + x // 2


def add_city(tiles, cities, x, y, owner, region=1):
    fields = tiles[tile(x, y)]
    fields[1] |= 2
    fields[3] = region
    fields[5] = owner << 4
    cities.append((x, y, owner))


def context(index):
    scenario = SCENARIOS[index % len(SCENARIOS)]
    rng = random.Random(f'E6 work path {index}')
    owner, foreign = rng.sample(range(1, 8), 2)
    x, y = 2 * rng.randrange(3), 2 * rng.randrange(4, 8)
    flat = scenario != 'wrap'
    road = 0x10 if scenario in ('railway', 'rail-tech') else 0
    advances = ([67] if scenario == 'rail-tech' else [7] if scenario == 'river' else [])
    treaty = 0x2001 if scenario in ('unfriendly', 'occupied') else 0x0005
    river = 0x80 if scenario == 'river' else 0
    tiles = [[2 | river, road, 0, 1, 0xff, 0xf0] for _ in range(WIDTH * HEIGHT // 2)]
    for _ in range(8):
        y_extra = rng.choice((2, 4, HEIGHT - 4, HEIGHT - 2))
        cell = tiles[tile(2 * rng.randrange(WIDTH // 2), y_extra)]
        cell[0] = rng.randrange(10) | river
        cell[3] = rng.choice((1, 2))
    cities = []
    add_city(tiles, cities, x, y, owner)
    if scenario == 'wrap':
        add_city(tiles, cities, WIDTH - 6, y, owner)
    elif scenario == 'distance':
        add_city(tiles, cities, WIDTH - 2, y + 6, owner)
    elif scenario in ('own-priority', 'foreign', 'unfriendly'):
        add_city(tiles, cities, x + 8, y, foreign)
        if scenario == 'own-priority':
            add_city(tiles, cities, x + 12, y, owner)
    else:
        add_city(tiles, cities, x + (2 if scenario == 'nearby' else rng.choice([8, 10, 12])), y, owner,
                 2 if scenario == 'separate-land' else 1)
    if scenario == 'city-on-path':
        add_city(tiles, cities, x + 2, y, owner)
    if scenario in ('occupied', 'peace-claim', 'barrier'):
        for yy in range(HEIGHT):
            at = tile(x + 2 + (yy & 1), yy)
            if scenario == 'barrier':
                tiles[at][0] = 10
            elif scenario == 'occupied':
                tiles[at][1] |= 1
                tiles[at][5] = foreign << 4
            else:
                tiles[at][2] = foreign << 5
    count = 1 if scenario == 'one-city' else 2 if scenario in ('foreign', 'unfriendly') else sum(c[2] == owner for c in cities)
    if scenario == 'separate-land':
        count = 2
    return scenario, flat, owner, foreign, treaty, advances, tiles, cities, count


def setup(original, case):
    _, flat, owner, foreign, treaty, advances, tiles, cities, count = case
    original.reset()
    for address, value, fmt in (
        (0x5F5EB8, 3, '<B'), (sea.GAME_FLAGS, 0x8000 if flat else 0, '<H'),
        (sea.MAP_W, WIDTH, '<h'), (sea.MAP_H, HEIGHT, '<h'), (sea.MAP_AREA, HEIGHT * WIDTH // 2, '<h'),
        (sea.CUR_MAP, 0, '<i'), (sea.TILES, sea.TILE_BASE, '<I'), (sea.TURN, 37, '<h'),
        (CIV_TURN, owner, '<B'), (sea.CITY_COUNT, len(cities), '<h'),
        (LAND_COUNTS + owner * CIV_DATA + 1, count, '<B'),
        (TREATIES + owner * CIV_DATA + 4 * foreign, treaty, '<I'),
        (WORK_FOUND, 0, '<i'), (CACHE_X, -1, '<i'), (CACHE_Y, -1, '<i'), (DEBUG, 0, '<i'), (FLAG_B, 0, '<i'),
    ):
        original.w(address, value, fmt)
    original.cpu.mem_write(COSTS, bytes(4 * CELLS))
    original.cpu.mem_write(sea.TILE_BASE, bytes(b for cell in tiles for b in cell))
    for terrain, move in enumerate(sea.MOVE_COST):
        original.w(sea.TERRAIN + 24 * terrain, move, '<B')
        original.w(LANDING + 24 * terrain, -2 if terrain == 10 else 0, '<b')
    for advance in advances:
        address = TECHS + owner * CIV_DATA + advance // 8
        original.w(address, original.r(address, '<B') | (1 << advance % 8), '<B')
    for slot, (x, y, civ) in enumerate(cities):
        record = bytearray(92)
        struct.pack_into('<hhh', record, 0, x, y, 0)
        record[10], record[11] = civ, 4
        struct.pack_into('<I', record, 0x56, slot + 1)
        original.cpu.mem_write(sea.CITIES + 92 * slot, bytes(record))
    unit_type = bytearray(40)
    unit_type[10], unit_type[12], unit_type[13], unit_type[14] = 3, 1, 1, 10
    original.cpu.mem_write(sea.TYPES + 2 * 40, bytes(unit_type))


def encode(index, case, at):
    name, flat, owner, foreign, treaty, advances, tiles, cities, count = case

    def record(values):
        return ','.join(map(str, values))

    def tile_record(cell):
        return record([*cell[:4], cell[5]])

    patches = [tile_record(tiles[0])]
    patches.extend(f'{i},{tile_record(cell)}' for i, cell in enumerate(tiles) if cell != tiles[0])
    return ' '.join((
        str(index), name, record([int(flat), owner, foreign, treaty, count]), record(advances) or '-',
        '+'.join(map(record, cities)), '+'.join(patches), '->', record(at) if at else '-',
    ))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--out', type=Path)
    mode.add_argument('--check', type=Path)
    args = parser.parse_args()
    binary = (Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()
    digest = hashlib.sha256(binary).hexdigest()
    if digest != IDENTITY:
        parser.error('CIVTOT_HOME must contain the pinned ToT 1.1 civ2.bak')
    original = Original(binary)
    successes, totals, path_calls = Counter(), Counter(), Counter()
    calls = []
    original.cpu.hook_add(UC_HOOK_CODE, lambda *_: calls.append(1), begin=0x48C9C5, end=0x48C9C5)
    original.cpu.ctl_flush_tb()
    lines = []
    for index in range(CASES):
        case = context(index)
        name = case[0]
        setup(original, case)
        calls.clear()
        found = original.call(ENTRY, 0)
        assert found == original.r(WORK_FOUND, '<i'), (index, found)
        at = tuple(original.r(address, '<i') for address in WORK_SITE) if found else None
        lines.append(encode(index, case, at))
        totals[name] += 1
        successes[name] += found
        path_calls[name] += len(calls)
    vectors = '\n'.join([
        '# case scenario flat,owner,other,treaty,land_count advance-list cities patches -> work-site',
        '# tiles use the first record as the default. Each patch gives index and bytes 0,1,2,3,5.',
        *lines,
        '',
    ])
    report = json.dumps({
        'source': 'unpatched ToT 1.1 civ2.bak', 'binary_sha256': digest, 'contexts': len(lines),
        'routine': '0x4ca873, with native route search 0x48c9c5',
        'map': [WIDTH, HEIGHT], 'outcomes': {
            name: {'count': totals[name], 'found': successes[name], 'path_calls': path_calls[name]}
            for name in SCENARIOS
        }, 'vectors_sha256': hashlib.sha256(vectors.encode()).hexdigest(),
    }, indent=2) + '\n'
    for filename, body in ((REPORT, report), (VECTORS, vectors)):
        if args.check:
            assert (args.check / filename).read_text() == body, filename
        else:
            args.out.mkdir(parents=True, exist_ok=True)
            (args.out / filename).write_text(body)
    print(f'{len(lines)} searches, {sum(successes.values())} sites, {sum(path_calls.values())} native route calls')


if __name__ == '__main__':
    main()
