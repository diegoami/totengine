#!/usr/bin/env python3
"""Replay the original chooser at the entry captured inside its native wrapper."""

import argparse
import hashlib
import json
from pathlib import Path
import tempfile

import original_production_check as production
import original_production_composed_check as chooser
import original_production_wrapper_check as wrapper

VECTORS = 'original-production-chooser-wrapper-vectors.txt'
REPORT = 'original-production-chooser-wrapper.json'
SELECTED = {'ceiling-000', 'early-000', 'effects-000', 'effects-022',
            'fresh-000', 'fresh-005', 'ring-000', 'ring-002'}
QUEUE_UNIT = 27


class WrapperProbe(wrapper.Probe):
    def _at(self, uc, address):
        super()._at(uc, address)
        if self.capture is None:
            return
        if address == production.CHOOSER:
            self.entry = self.memory()
        elif address == wrapper.WORK:
            self.end = self.capture['application']
            self.answer = self.capture['answer']


def cases():
    for name, state, raw, computed, _advice, cache in chooser.cases():
        if name in SELECTED:
            yield name, state, raw, computed, cache, False
    _, state, raw, computed, _advice, cache = next(case for case in chooser.cases() if case[0] == 'fresh-005')
    state['cities'][0]['production'] = QUEUE_UNIT
    state['types'][QUEUE_UNIT]['type_attack'] = 99
    yield 'fresh-005-queue-27', state, raw, computed, cache, True


def evidence(output):
    choose = chooser.Probe()
    world = choose.world
    wrap = WrapperProbe((world.where, world.advanced, world.maps, world.active_map))
    vectors = ['# Paired native production wrapper and chooser observations from each shared context\n']
    calls = []
    for name, state, raw, computed, cache, queue_control in cases():
        label = f'wrapper-{name}'
        choose.build(state, raw)
        choose.helper(production.RECALCULATE, computed, 1)
        for address, fmt, value in cache:
            choose.native.put(address, value, '<' + fmt)
        city = wrapper.city_address(0)
        old = choose.native.get(city + 59, '<b')
        owner = choose.native.get(city + 10, '<B')
        if queue_control:
            choose.native.put(0x5F6980 + 3348 * owner + old, 0, '<B')
            choose.native.put(wrapper.COUNTS + 3348 * owner + old, 1, '<B')
        expected_entry = choose.memory()
        if old >= 0:
            address = wrapper.COUNTS + 3348 * owner + old
            count = choose.native.get(address, '<B')
            choose.native.put(address, (count + 1) & 255, '<B')
        before = choose.memory()
        assert not wrap.space_race(before), label
        wrapper_row, _, refusal, _ = wrap.run_wrapper(label, before, 0, 99, False)
        assert wrapper_row is not None, (label, refusal)
        assert wrap.entry == expected_entry, label
        result, skip = choose.compare_memory(label, wrap.entry, (0, 0, 0), {})
        assert result is not None, (label, skip)
        chooser_row, stats, _ = result
        assert choose.memory() == wrap.end, label
        if queue_control:
            control, skip = choose.compare_memory(label, before, (0, 0, 0), {})
            assert control is not None, (label, skip)
            assert chooser_row.rsplit(' | ', 1)[-1] != control[0].rsplit(' | ', 1)[-1], label
        counts = dict(stats)
        calls.append({'case': label, 'old_production': old, 'choice': wrap.answer,
                      'interception_draws': counts['interceptions'],
                      'irrigation': bool(counts['gift']), 'sale': bool(counts['sale']),
                      'airlift': bool(counts['airlift']), 'queue_control': queue_control})
        vectors += [wrapper_row, chooser_row + '\n']
    assert len(calls) == len(SELECTED) + 1
    payload = ''.join(vectors).encode()
    report = {
        'edition': 'Test of Time 1.1 (civ2.bak, unpatched)',
        'executable_sha256': chooser.IDENTITY,
        'command': 'CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_chooser_wrapper_check.py --check docs/evidence',
        'same_chooser_entry_and_end': len(calls),
        'calls': calls,
        'vectors_sha256': hashlib.sha256(payload).hexdigest(),
    }
    output.mkdir(parents=True, exist_ok=True)
    (output / VECTORS).write_bytes(payload)
    (output / REPORT).write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(report, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--out', type=Path)
    mode.add_argument('--check', type=Path)
    args = parser.parse_args()
    if args.out:
        evidence(args.out)
        return
    with tempfile.TemporaryDirectory() as output:
        at = Path(output)
        evidence(at)
        for name in (VECTORS, REPORT):
            if (at / name).read_bytes() != (args.check / name).read_bytes():
                raise SystemExit(f'changed {name}')
            print(f'ok {name}')


if __name__ == '__main__':
    main()
