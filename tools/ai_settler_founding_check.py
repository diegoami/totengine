#!/usr/bin/env python3
"""Run the original's AI founding callback beside an existing city."""

import argparse
import json
import os
from pathlib import Path

from import_opponent_founding_check import CASES, TILES, digest, measure, parse_rules, prepare_round, read


DIRECTIONS = ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2))


def beside_city(original, viewer, cities, rules, names, dx, dy):
    owner = 5
    x, y = CASES[owner]['location']
    neighbour = x + dx, y + dy
    width = read(original, 0x6705A0, '<h')

    def tile(a, b):
        return TILES + 6 * (b * (width // 2) + a // 2)

    # Relocate the first live city. The founding slot and settler are staged by measure.
    record = cities[0]
    assert read(original, record + 86) != 0
    old = read(original, record, '<h'), read(original, record + 2, '<h')
    old_flag = tile(*old) + 1
    original.write(old_flag, read(original, old_flag, '<B') & ~2, '<B')
    original.write(record, neighbour[0], '<h')
    original.write(record + 2, neighbour[1], '<h')
    boundary = tile(*neighbour)
    original.write(boundary, 2, '<B')
    original.write(boundary + 1, (read(original, boundary + 1, '<B') & 0x3f) | 2, '<B')
    city_owner = read(original, record + 10, '<B')
    original.write(boundary + 5, (city_owner << 4) | 9, '<B')
    result = measure(original, viewer, cities, rules, names, owner)
    assert (read(original, record, '<h'), read(original, record + 2, '<h')) == neighbour
    assert read(original, record + 86) != 0
    assert result['location'] == (x, y) and result['city_owner'] == owner and result['city_size'] == 1
    keys = ('location', 'city_slot', 'city_owner', 'city_size', 'founder_deleted_coordinates')
    return {'neighbour': neighbour, **{key: result[key] for key in keys}}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--out', type=Path)
    mode.add_argument('--check', type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent / 'docs/evidence'
    reference = json.loads((root / 'import-round-close.json').read_text())
    home = Path(os.environ['CIVTOT_HOME'])
    binary = (home / 'civ2.bak').read_bytes()
    assert digest(binary) == reference['binary_sha256']
    for key in ('rules', 'source'):
        item = reference[key]
        assert digest((home / item['path']).read_bytes()) == item['sha256']
    rules = parse_rules(home / reference['rules']['path'])
    names = (home / 'Original/City.txt').read_bytes()
    result = []
    for dx, dy in DIRECTIONS:
        _, case = prepare_round(
            home, binary, reference['source']['path'], rules,
            lambda original, viewer, cities: beside_city(original, viewer, cities, rules, names.splitlines(), dx, dy),
        )
        result.append(case)
    report = {
        'binary_sha256': reference['binary_sha256'], 'source': reference['source'], 'rules': reference['rules'],
        'city_names_sha256': digest(names), 'routines': ['0x4a3201', '0x432810'],
        'scope': 'Prepared opponent founding with one existing city moved to each of the eight adjacent tiles. '
                 'The original callback runs through return using the existing founding harness for display and name I/O.',
        'cases': result,
    }
    body = json.dumps(report, indent=2) + '\n'
    if args.check:
        assert args.check.read_text() == body
    else:
        args.out.write_text(body)
    print(f'{len(result)} original foundings beside an existing city')


if __name__ == '__main__':
    main()
