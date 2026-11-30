#!/usr/bin/env python3
"""Measure civ 5's turn-50 order from the refreshed staged-snapshot state.

The handover boundary after the human's turn 50: civ 5's second recorded order
is `move 19 -> (44,42)`, the fortified slot-19 type-2 unit at (44,40) stepping
south into civ 5's own size-one city 9. On turn 49 native refused this same
order (done flag 0->64, counter bump, no movement spent). This witness asks
what native does from the state the engine's staged route presents at civ 5's
turn-50 pass:

- the staged snapshot's records/tiles (the published reconstruction),
- slot 19 and city 9 at their recorded squares,
- the measured annual round-close reset (spent and counter zeroed; the flag
  word stored back unchanged),
- the measured per-civ turn start for civ 5 (0x4725c8), stopped at its first
  map write as the civ-2 witness does, and
- the recorded southward order (native movement entry, direction 3).

Scope: the staged snapshot is the engine's construction, not a native
pre-order trajectory, and the turn-50 state after civs 2-4 is not witnessed
here. The result describes the native kernel from this refreshed state, which
is the same bounded convention as the published civ-2 turn-50 measurement.
Each case prepares a fresh emulator. Every diff is computed from that case.
"""
import argparse
import json
import os
from pathlib import Path

from unicorn.x86_const import UC_X86_REG_EIP

from import_event_tail_check import digest
from import_opponent_combat_view_check import CRT, TILES, run_attack
from import_opponent_trade_contact_check import CITY9, MOVER5, entry
from import_phase_check import read
from import_round_close_check import ENTRY, prepare_round
from import_turn_start_refresh_check import (
    capture,
    differences,
    run_hooked,
    write_snapshot_state,
)
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules

TURN_START = 0x4725C8
SLOT = 19
FLAG = 6
SPENT = 10
COUNTER = 16


def record(original, slot):
    return bytes(original.cpu.mem_read(UNIT_RECORDS + 40 * slot, 40))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent / 'docs/evidence'
    contact = json.loads((root / 'import-opponent-contact.json').read_text())
    annual = json.loads((root / 'import-round-close.json').read_text())
    refresh = json.loads((root / 'import-turn-start-refresh.json').read_text())
    home = Path(os.environ['CIVTOT_HOME'])
    binary = (home / 'civ2.bak').read_bytes()
    assert digest(binary) == contact['binary_sha256'] == annual['binary_sha256'] == refresh['binary_sha256']
    for role in ('source', 'rules'):
        item = contact[role]
        assert item == annual[role] and digest((home / item['path']).read_bytes()) == item['sha256']
    rules = parse_rules(home / contact['rules']['path'])
    city_lines = (home / 'Original/City.txt').read_bytes().splitlines()

    def measure(original, viewer, city_region, name, refresh_mode):
        cpu = original.cpu
        width = read(original, 0x6705A0, '<h')
        area = read(original, 0x6705A4, '<h')

        def tile(x, y):
            return TILES + 6 * (y * (width // 2) + x // 2)

        initial = entry(original, viewer, city_region, rules, city_lines)
        assert initial['explored_tiles'] == 59
        caches = [read(original, 0x5DEAD0 + 4 * civ, '<I') for civ in range(1, 8)]
        write_snapshot_state(original, cpu, tile)
        cpu.mem_write(UNIT_RECORDS + 40 * SLOT, MOVER5)
        cpu.mem_write(city_region[0] + 92 * 9, CITY9)

        annual_record = None
        if refresh_mode != 'none':
            # Start with the measured effects of the preceding refusal.
            original.write(UNIT_RECORDS + 40 * SLOT + FLAG, 64, '<B')
            original.write(UNIT_RECORDS + 40 * SLOT + COUNTER, 1, '<B')
            before_annual = record(original, SLOT)
            crt_before_annual = read(original, CRT, '<I')
            _, draws, _, completed = run_hooked(
                original, cpu, ENTRY, 0xffffffff, area, viewer, stop_on_tiles=False)
            assert completed, hex(cpu.reg_read(UC_X86_REG_EIP))
            annual_mover = record(original, SLOT)
            annual_changes = differences(before_annual, annual_mover)
            assert annual_changes == [[SPENT, 3, 0], [COUNTER, 1, 0]], annual_changes
            assert annual_mover[FLAG] == 64
            annual_record = {
                'mover_raw_changes': annual_changes, 'draws': len(draws),
                'crt_before': f'{crt_before_annual:08x}',
                'crt_after': f'{read(original, CRT, "<I"):08x}',
            }

        start_writes, start_draws, start_stopped = [], [], []
        if refresh_mode == 'turn start':
            start_writes, start_draws, start_stopped, completed = run_hooked(
                original, cpu, TURN_START, 5, area, viewer)
            assert not completed and start_stopped
        elif refresh_mode == 'manual clear':
            original.write(UNIT_RECORDS + 40 * SLOT + FLAG, 0, '<B')

        before = record(original, SLOT)
        assert before[FLAG] == (64 if refresh_mode == 'annual only' else 0)
        before_view = capture(original, caches, area)
        result, _, _, observations = run_attack(original, (SLOT, 3, 3), memory_rects=True)
        after = record(original, SLOT)
        after_view = capture(original, caches, area)
        changes = differences(before, after)
        tile_changes = differences(before_view['tiles'], after_view['tiles'])
        cache_changes = [(seat, *change) for seat, (old, new) in enumerate(
            zip(before_view['caches'], after_view['caches'], strict=True), 1)
            for change in differences(old, new)]
        visible = sum(bool(b & (1 << viewer)) for b in after_view['tiles'][4::6])
        assert visible == 59
        assert before_view['crt'] == after_view['crt']
        if refresh_mode == 'none':
            assert result == 0 and changes == [[FLAG, 0, 64], [COUNTER, 0, 1]]
            assert not (tile_changes or cache_changes or observations)
        else:
            assert result == 1 and after[:4] == bytes([44, 0, 42, 0])
            assert before[SPENT] == 0 and after[SPENT] == 3
            assert after[FLAG] == 64 and observations == [[SLOT, 1]]

        return annual_record, {
            'case': name, 'turn_start': refresh_mode == 'turn start',
            'annual_draws': annual_record['draws'] if annual_record else 0,
            'turn_start_draws': len(start_draws),
            'turn_start_stopped_at': start_stopped,
            'turn_start_writes_on_slot': [w for w in start_writes if w[1] == SLOT],
            'before': list(before), 'return': result,
            'mover_raw_changes': changes,
            'tile_changes': tile_changes, 'cache_changes': cache_changes,
            'crt_before': f"{before_view['crt']:08x}", 'crt_after': f"{after_view['crt']:08x}",
            'observation_calls': observations, 'explored_tiles': visible,
        }

    cases = []
    annual_runs = []
    for name, mode in [
        ('turn-49 pre-order snapshot (no refresh)', 'none'),
        ('refreshed (annual + civ 5 turn start)', 'turn start'),
        ('annual only (done flag stays set)', 'annual only'),
        ('annual + cleared flag (no turn start)', 'manual clear'),
    ]:
        prepared, (annual_record, case) = prepare_round(
            home, binary, contact['source']['path'], rules,
            lambda original, viewer, city_region: measure(original, viewer, city_region, name, mode),
        )
        assert prepared['annual_update'] == annual['annual_update']
        if annual_record is not None:
            annual_runs.append(annual_record)
        cases.append(case)
    annual_record, *other_annual_runs = annual_runs
    assert all(run == annual_record for run in other_annual_runs)

    report = {
        'schema': 1,
        'source': contact['source'], 'rules': contact['rules'],
        'binary_sha256': contact['binary_sha256'],
        'refresh_evidence': refresh['binary_sha256'],
        'annual': annual_record,
        'cases': cases,
        'scope': __doc__.strip(),
    }
    with args.out.open('x') as output:
        output.write(json.dumps(report, indent=2) + '\n')
    print(json.dumps({'annual': report['annual'],
                      'cases': [{key: c.get(key) for key in
                                 ('case', 'return', 'mover_raw_changes',
                                  'tile_changes', 'observation_calls')}
                                for c in report['cases']]}, indent=2))


if __name__ == '__main__':
    main()
