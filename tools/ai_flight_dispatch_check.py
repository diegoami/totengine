#!/usr/bin/env python3
"""Probe the exits of the original unit AI's aircraft and missile dispatch."""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import random

import sea_transport_check as sea
import unit_ai_prologue_b_check as part

AIR, MISSILE = 0x50D562, 0x50CDF5
COUNT = 2000
IDENTITY = 'f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14'


class Original(part.Original):
    ENTRY = 0x50FD77
    STOPS = {at: f'{at:x}' for at in (0x51B26F, 0x51B26A, 0x51B265, 0x51B260, 0x50FE86)}
    STUB_GOTO = False

    def __init__(self, binary):
        from unicorn import UC_HOOK_CODE
        super().__init__(binary)
        self.cpu.hook_add(UC_HOOK_CODE, self.air, begin=AIR, end=AIR)
        self.cpu.hook_add(UC_HOOK_CODE, self.missile, begin=MISSILE, end=MISSILE)

    def air(self, cpu, _address, _size, _):
        args = [self._arg(cpu, n) for n in range(1, 10)]
        for index, value in zip((2, 3, 5), self.written):
            self.w(args[index], value, '<i')
            args[index] = part.EBP - args[index]
        self.calls.append('air:' + ','.join(map(str, args)))
        self._return(cpu, self.air_answer)

    def missile(self, cpu, _address, _size, _):
        slot = self._arg(cpu, 1)
        self.calls.append(f'missile:{slot}')
        self.w(sea.UNITS + 40 * slot, self.launch[0], '<h')
        self.w(sea.UNITS + 40 * slot + 2, self.launch[1], '<h')
        self._return(cpu, self.missile_answer)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--out', type=Path)
    mode.add_argument('--check', type=Path)
    args = parser.parse_args()
    binary = (Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()
    assert hashlib.sha256(binary).hexdigest() == IDENTITY
    original = Original(binary)
    rng = random.Random(0x50FD77)
    totals = Counter()
    lines = ['# domain attack air-answer missile-answer air-writes launch frame -> exit calls frame-writes']
    for _ in range(COUNT):
        domain = rng.choice((0, 1, 1, 1, 2))
        attack = rng.choice((-1, 4, 97, 98, 99, 99, 100, 127))
        original.air_answer = rng.choice((-99, -3, -2, -2, -1, -1, rng.randrange(9)))
        original.missile_answer = rng.randrange(9)
        original.written = (rng.randrange(20), rng.randrange(20), rng.randrange(7))
        original.launch = (rng.randrange(20), rng.randrange(20))
        slot = rng.randrange(16)
        typ = rng.randrange(20, 35)
        locals_ = {
            0x144: domain, 0x168: slot, 0x104: typ, 0xe0: rng.choice((0, 3, 4)),
            0xd0: rng.randrange(20), 0xe4: rng.randrange(20), 0x38: rng.choice((0, 1, 9999)),
            0xfc: rng.randrange(255), 0x158: rng.randrange(2), 0xa0: rng.randrange(7),
        }
        original.w(sea.TYPES + 40 * typ + 0x0C, attack, '<b')
        stop = original.run_part(locals_)
        written = '+'.join(f'{key:x}={value:x}' for key, value in sorted(original.writes.items()))
        frame = ','.join(f'{key:x}:{value}' for key, value in sorted(locals_.items()))
        fields = (
            domain, attack, original.air_answer, original.missile_answer,
            ','.join(map(str, original.written)), ','.join(map(str, original.launch)),
            frame, '->', stop, '+'.join(original.calls) or '-', written or '-',
        )
        lines.append(' '.join(map(str, fields)))
        totals[stop] += 1
        for call in original.calls:
            totals[call.split(':', 1)[0]] += 1
    vectors = '\n'.join(lines) + '\n'
    report = json.dumps({
        'entry': '0x50fd77', 'binary_sha256': IDENTITY, 'contexts': COUNT,
        'scope': 'Runs the original dispatch and records its calls, pointer writes and exits. '
                 'The aircraft and missile routines have separately probed native replays.',
        'coverage': dict(sorted(totals.items())), 'vectors_sha256': hashlib.sha256(vectors.encode()).hexdigest(),
    }, indent=2) + '\n'
    for name, body in (('ai-flight-dispatch-vectors.txt', vectors), ('ai-flight-dispatch.json', report)):
        if args.check:
            assert (args.check / name).read_text(encoding='utf-8') == body, name
        else:
            args.out.mkdir(parents=True, exist_ok=True)
            (args.out / name).write_text(body, encoding='utf-8')
    print(json.dumps(totals, sort_keys=True))


if __name__ == '__main__':
    main()
