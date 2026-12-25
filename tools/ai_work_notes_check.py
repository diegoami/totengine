#!/usr/bin/env python3
"""Run the original city work request and its AI-note writer in sequence."""

import argparse
from collections import Counter
import hashlib
import json
import multiprocessing
import os
from pathlib import Path
import random
import struct

from ai_notes_check import ACTIVE, AI_TABLE, PLAN_TABLE, random_slots
from ai_ring_common import STRIDE
import original_production_state_check as state


REPORT = 'ai-work-notes.json'
VECTORS = 'ai-work-notes-vectors.txt'
IDENTITY = 'f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14'
COUNT = 2000
NOTE = struct.Struct('<hhhbb')
AI_BYTES, PLAN_BYTES = 48 * NOTE.size, 16 * NOTE.size


def start_worker():
    state.MACHINE = state.StateProbe(execute_work_notes=True)


def table_bytes(slots):
    return b''.join(NOTE.pack(*slot) for slot in slots)


def fixture_table(machine, index, rng, pollution):
    # Cover the ordinary empty table, a hole in a held run, a full table,
    # and equal, stronger and weaker entries at a potential request site.
    targets = [tuple(pollution[i:i + 3]) for i in range(0, len(pollution), 3)]
    targets.extend(site for site in (machine.work_site(), machine.action['answer']) if site is not None)
    if not targets:
        targets.append((6, 6, 0))
    pattern = index % 8
    quiet = (7, 7, 0, 4, 0)
    empty = (7, 7, 5, -1, 0)
    if pattern == 0:
        return [empty] * 48
    if pattern == 1:
        return [quiet] * 4 + [empty] + [quiet] * 43
    if pattern == 2:
        return [(7, 7, 0, 4, 60 - slot) for slot in range(48)]
    if pattern < 7:
        table = [quiet] * 48
        x, y, map_id = targets[0]
        value = (6, 127, -128, 6)[pattern - 3]
        table[32] = (x, y, map_id + int(pattern == 6), 0x15, value)
        return table
    return random_slots(rng, 48, [(x, y) for x, y, _ in targets], (-1, 1, 2, 3, 0x15))


def note_tables(machine):
    return [bytes(machine.uc.mem_read(AI_TABLE + STRIDE * civ, AI_BYTES + PLAN_BYTES)) for civ in range(8)]


def work_case(index):
    machine = state.MACHINE
    rng = random.Random(f'E6 work notes {index}')
    try:
        inputs, pollution = state.prepare_work_case(machine, index, rng)
        case = machine.action
        owner = case['owner']
        active = owner if index % 2 == 0 else (owner + 1) % 8
        machine.put(ACTIVE, 'b', active)
        for civ in range(8):
            # Distinct table contents make even a wrong-owner write visible.
            ai = fixture_table(machine, index, rng, pollution) if civ == owner else [(6, 6, 0, 0x15, civ)] * 48
            plan = [(10, 10, 0, 0x15, civ)] * 16
            machine.uc.mem_write(AI_TABLE + STRIDE * civ, table_bytes(ai))
            machine.uc.mem_write(PLAN_TABLE + STRIDE * civ, table_bytes(plan))
        before = note_tables(machine)
        units = bytes(machine.uc.mem_read(state.UNIT_TABLE, 40 * 2048))
        machine.invoke(state.WORK, (0,))
        after = note_tables(machine)
        assert all(before[civ] == after[civ] for civ in range(8) if civ != owner), 'wrong civilization changed'
        assert before[owner][AI_BYTES:] == after[owner][AI_BYTES:], 'plan notes changed'
        assert units == bytes(machine.uc.mem_read(state.UNIT_TABLE, len(units))), 'units changed'

        ai_before, ai_after = before[owner][:AI_BYTES], after[owner][:AI_BYTES]
        end_site = machine.work_site()
        flags = machine.native.get(state.CITIES + 6, '<I')
        weight = machine.native.get(state.WORK_VALUE)
        searches = [value for result in case['searches'] for value in (result or (-1, 0, 0))]
        requests = [value for note in case['notes'] for value in note]
        line = state.row('work-notes', index, [owner, active, *inputs], pollution, searches,
                         [flags, weight, *(end_site or ())], requests, [ai_before.hex()], [ai_after.hex()])
        counts = Counter({
            'no request': int(not case['notes']),
            'pollution request': int(bool(pollution)),
            'multiple requests': int(len(case['notes']) > 1),
            'requests': len(case['notes']),
            'table changed': int(ai_before != ai_after),
            'request without table change': int(bool(case['notes']) and ai_before == ai_after),
            'native site-search cases': int(bool(searches) and not case['control']),
            'supplied site-search cases': int(bool(searches) and case['control']),
            'first-site found': int(bool(searches) and searches[0] >= 0),
            'out-of-byte-range note values': sum(not -128 <= note[3] <= 127 for note in case['notes']),
        })
        return line, counts
    finally:
        machine.action = None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--out', type=Path)
    mode.add_argument('--check', type=Path)
    parser.add_argument('--jobs', type=int, default=2)
    args = parser.parse_args()
    home = os.environ.get('CIVTOT_HOME')
    if not home:
        parser.error('CIVTOT_HOME must name the private ToT installation')
    binary = Path(home) / 'civ2.bak'
    if not binary.is_file() or hashlib.sha256(binary.read_bytes()).hexdigest() != IDENTITY:
        parser.error('CIVTOT_HOME/civ2.bak must be the pinned unpatched ToT 1.1 executable')

    counts = Counter()
    lines = ['# ToT 1.1 city work requests with the original AI-note writer.']
    with multiprocessing.Pool(args.jobs, initializer=start_worker) as pool:
        for line, case_counts in pool.imap(work_case, range(COUNT), chunksize=8):
            lines.append(line)
            counts.update(case_counts)
    vectors = '\n'.join(lines) + '\n'
    report = {
        'edition': 'Test of Time 1.1 (civ2.bak, unpatched)',
        'executable_sha256': IDENTITY,
        'command': 'CIVTOT_HOME=/path/to/CIVTOT python3 tools/ai_work_notes_check.py --check docs/evidence',
        'contexts': COUNT,
        'coverage': dict(sorted(counts.items())),
        'boundaries': {
            'native': 'City work request 0x4cad56 through its return, including 0x4796d0 and its AI-table shift.',
            'site search': '0x4ca873 ran natively or returned the supplied new site, preserving any previous site on failure. '
                           'The replay consumes the observed search results in order.',
            'checks': 'Ordered note arguments, work flags, weight, coordinates when a site is found, and every owning AI slot. '
                      'Other civilizations’ notes, all plan tables and the unit slots must remain byte-identical.',
            'scope': 'Synthetic surface maps, city records and note tables. Individual E6 call sites outside 0x4cad56 '
                     'have separate evidence. Original-executable verification used the synthetic contexts in this report.',
        },
        'vectors_sha256': hashlib.sha256(vectors.encode()).hexdigest(),
    }
    success = True
    for name, result in ((REPORT, json.dumps(report, indent=2) + '\n'), (VECTORS, vectors)):
        if args.out:
            (args.out / name).write_text(result, encoding='utf-8')
        else:
            same = (args.check / name).read_bytes() == result.encode()
            print(f'{"ok" if same else "FAIL"} {name}')
            success &= same
    print(json.dumps(report, indent=2))
    return int(not success)


if __name__ == '__main__':
    raise SystemExit(main())
