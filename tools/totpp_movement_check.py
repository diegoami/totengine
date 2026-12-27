#!/usr/bin/env python3
"""The movement rows of ToTPP's @COSMIC2, played by the original with the installed library's own patches in it.

`tools/totpp_library.py` maps TOTPP.dll (0.18.4) beside the unpatched civ2.bak; the library reads the rows, sets the parts
of a move (byte 0x5f5eb8) and writes its calls into the step 0x54c69b. The contexts are those of
tools/movement_step_check.py that count movement (plain, stack, capture, aboard, board, ship, air), other numbers of
them, under these rows: those of our scenarios, and others at random in both forms. A type's whole movement goes through
the library's own limit (0x1001849c).

Lines keep the form of movement-step-vectors.txt; behind it the first row of @COSMIC, the rows, written
`Name:value:value` with / between them, and the parts of a move the library made of them.

  python3 tools/totpp_movement_check.py [--check]
"""
import argparse
import hashlib
import json
import os
import random
from pathlib import Path

import edition_case_check as case
import movement_step_check as steps
import totpp_library as totpp

EVIDENCE = Path(__file__).resolve().parents[1] / 'docs/evidence'
VECTORS, REPORT = EVIDENCE / 'totpp-movement-vectors.txt', EVIDENCE / 'totpp-movement.json'
KINDS = {'plain': 60, 'stack': 4, 'capture': 8, 'aboard': 4, 'board': 4, 'ship': 4, 'air': 4}
PARTS, LIMIT = 0x5F5EB8, 0x1001849C
RAIL, RIVER, ALPINE, ROAD = ('%sMultiplier' % n for n in ('Railroad', 'River', 'Alpine', 'Road'))
WORD = 'MovementMultipliers'
# First row of @COSMIC and the rows: the Fall of Rome, Ancient Empires, Constantine, Red October, Warring States, Napoleon in
# summer and winter, Caesar's Gallic Wars, Burma, Sea Lion.
ASKED = [
    (3, {ROAD: (1, 3), RAIL: (1, 5), RIVER: (1, 3), ALPINE: (1, 3)}), (4, {WORD: (1,), RAIL: (1,), RIVER: (4,)}),
    (3, {WORD: (1,), RAIL: (6,), RIVER: (3,)}), (4, {RAIL: (1, 6), ROAD: (1, 4), RIVER: (1, 2), ALPINE: (1, 1)}),
    (2, {ROAD: (1, 2), RAIL: (1, 2), RIVER: (1, 1), ALPINE: (1, 1)}), (3, {WORD: (1,), RAIL: (4,), RIVER: (0,), ALPINE: (0,)}),
    (2, {WORD: (1,), RAIL: (3,), RIVER: (0,), ALPINE: (0,)}), (4, {WORD: (1,), RAIL: (8,), RIVER: (0,), ALPINE: (0,)}),
    (2, {WORD: (1,), RAIL: (6,), RIVER: (1,)}), (3, {ROAD: (1, 3)}), (3, {RAIL: (1, 5)}), (3, {RIVER: (1, -1)}), (4, {ALPINE: (1, 0)}),
    (3, {ROAD: (0, 5), RAIL: (6,)}), (3, {}),
]


def at_random(number):
    rng = random.Random('ways %d' % number)
    rows = {WORD: (rng.choice((0, 1, 1)),)} if rng.random() < 0.5 else {}
    for name in rng.sample((RAIL, RIVER, ALPINE, ROAD), rng.randrange(1, 5)):
        value = rng.choice((-1, 0, 1, 2, 3, 4, 5, 6))
        rows[name] = (value,) if rng.random() < 0.4 else (rng.choice((0, 1, 1, 1, 2)), value)
    return rng.choice((1, 2, 3, 4, 5)), rows


RULES = ASKED + [at_random(n) for n in range(25)]


class Machine:
    """The emulator of tools/edition_pair_check.py as totpp_library wants it."""

    def __init__(self, native):
        from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EIP, UC_X86_REG_ESP
        self.cpu, self.ax, self.ip, self.sp = native.uc, UC_X86_REG_EAX, UC_X86_REG_EIP, UC_X86_REG_ESP


def setup(pair):
    world = steps.worlds.World(pair, [(steps.MOVE, 0x59062C, 2)])
    pair.tot.reset()
    library = totpp.Library(Machine(pair.tot), totpp.read(os.environ['CIVTOT_HOME']), [totpp.MOVEMENT])
    pair.tot.freeze()
    plain = steps.position

    def run(job):
        which, kind, number = job
        cosmic, rows = RULES[which]
        pair.tot.put(PARTS, cosmic, '<B')
        library.rules(**rows)
        parts = pair.tot.get(PARTS, '<B')
        whole = lambda moves: library.call(LIMIT, steps.MOVER, moves * parts)       # noqa: E731

        def position(v):
            state = plain(v)
            state['world']['cosmic'] = [parts, *steps.worlds.COSMIC[1:]]
            state['types'][steps.MOVER]['type_moves'] = whole(v['moves'])
            for other, moves in ((steps.OTHER_LAND, 1), (steps.OTHER_SHIP, 3), (steps.OTHER_AIR, 6)):
                state['types'][other]['type_moves'] = whole(moves)
            return state
        v = steps.context(kind, 5000 + number)
        rng = random.Random('ways %d %s %d' % job)
        all_of_it = parts * v['moves']
        v['spent'] = rng.choice((0, rng.randrange(all_of_it), all_of_it - 1))
        steps.position = position
        line = steps.step(pair.tot, world, v)
        steps.position = plain
        written = '/'.join(':'.join(map(str, (name, *values))) for name, values in rows.items()) or '-'
        return [f'{line} {cosmic} {written} {parts}']
    return run


def build():
    jobs = [(which, kind, n) for which in range(len(RULES)) for kind, count in KINDS.items() for n in range(count)]
    lines = case.spread(setup, jobs)
    text = ('# tools/totpp_movement_check.py: a step in the form of movement-step-vectors.txt, the first row of @COSMIC, the rows of\n'
            '# @COSMIC2 about movement (Name:value:value, / between them) and the parts of a move.\n') + '\n'.join(lines) + '\n'
    home = Path(os.environ['CIVTOT_HOME'])
    report = {'source': 'native probe', 'command': 'python3 tools/totpp_movement_check.py --check',
              'binary_sha256': hashlib.sha256((home / 'civ2.bak').read_bytes()).hexdigest(),
              'library': {'name': 'TOTPP.dll 0.18.4, by TheNamelessOne', 'sha256': totpp.SHA256},
              'patches': ['0x54e9e2', '0x54ea0e', '0x54eaf5', '0x54eafb', '0x413611', 'and the signs of bytes read as movement'],
              'steps': len(lines), 'rules': len(RULES), 'vectors_sha256': hashlib.sha256(text.encode()).hexdigest(),
              'scope': __doc__.strip()}
    return text, json.dumps(report, indent=2) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    for path, output in zip((VECTORS, REPORT), build()):
        if not args.check:
            path.write_text(output)
        elif path.read_text() != output:
            raise SystemExit(f'{path.name} differs')
    print('ToTPP movement evidence matches' if args.check else json.loads(REPORT.read_text())['steps'])


if __name__ == '__main__':
    main()
