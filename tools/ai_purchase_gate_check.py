#!/usr/bin/env python3
"""Probe the original funded-unit branch before the city purchase phase."""

import argparse
import hashlib
import json
import os
from pathlib import Path

import unicorn
from unicorn.x86_const import UC_X86_REG_EBP

from research_check import OriginalCost


IDENTITY = 'f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14'
ENTRY = 0x4C6538
STOPS = {0x4C65E2: 'unit completion', 0x4C7586: 'underfunded', 0x4C8BA0: 'return'}


def evidence(binary):
    world = OriginalCost(binary)
    frame = 0x108100
    outcomes = []
    stop = None

    def record(cpu, address, _length, _user):
        nonlocal stop
        stop = address
        cpu.emu_stop()

    for address in STOPS:
        world.cpu.hook_add(unicorn.UC_HOOK_CODE, record, None, address, address)
    world.cpu.ctl_flush_tb()

    cases = (
        (5, 1, 0, 60),
        (5, 1, 0, 55),
        (5, 1, 1, 60),
        (5, 2, 0, 60),
        (1, 1, 0, 60),
    )
    for role, size, difficulty, stock in cases:
        stop = None
        # City and unit type 0, four rows of fourteen shields, no UI.
        for address, value, fmt in (
            (frame + 8, 0, '<i'), (frame - 0x60, 0, '<i'),
            (0x5F4710, 4, '<b'), (0x6537FC, 14, '<i'),
            (0x5FD15B, size, '<b'), (0x5FD16E, stock, '<h'),
            (0x5FD156, 0x120, '<I'),
            (0x5D75B0, 0, '<i'), (0x5F4712, role, '<b'),
            (0x607658, difficulty, '<B'),
        ):
            world.write(address, value, fmt)
        world.cpu.reg_write(UC_X86_REG_EBP, frame)
        world.cpu.reg_write(world.sp, frame - 0x100)
        world.cpu.reg_write(world.ax, 0)
        world.cpu.emu_start(ENTRY, 0x4C8BA1, count=100)
        assert stop in STOPS, f'Unexpected stop for role {role}, size {size}, difficulty {difficulty}'
        flags = int.from_bytes(world.cpu.mem_read(0x5FD156, 4), 'little')
        outcomes.append({
            'role': role, 'size': size, 'difficulty': difficulty, 'shields': stock,
            'cost': 56, 'stop': hex(stop), 'exit': STOPS[stop], 'city_flags': hex(flags),
        })
    return {
        'edition': 'Test of Time 1.1 (civ2.bak, unpatched)',
        'executable_sha256': IDENTITY,
        'command': 'CIVTOT_HOME=/path/to/CIVTOT python3 tools/ai_purchase_gate_check.py --check docs/evidence/ai-purchase-gate.json',
        'boundary': 'Enter the funded-unit comparison at 0x4c6538 on a synthetic city record. '
                    'Stop before the selected continuation executes. The frame, cost and city fields are supplied.',
        'contexts': outcomes,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--check', type=Path)
    mode.add_argument('--out', type=Path)
    args = parser.parse_args()
    home = os.environ.get('CIVTOT_HOME')
    if not home:
        parser.error('CIVTOT_HOME must name the private ToT installation')
    binary = (Path(home) / 'civ2.bak').read_bytes()
    if hashlib.sha256(binary).hexdigest() != IDENTITY:
        parser.error('civ2.bak must be the pinned unpatched ToT 1.1 executable')
    report = json.dumps(evidence(binary), indent=2) + '\n'
    if args.out:
        args.out.write_text(report, encoding='utf-8')
        return 0
    matched = args.check.read_bytes() == report.encode()
    print(f'{"ok" if matched else "FAIL"} {args.check.name}')
    return int(not matched)


if __name__ == '__main__':
    raise SystemExit(main())
