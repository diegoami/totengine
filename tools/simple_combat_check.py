#!/usr/bin/env python3
"""Real battles of the original under Simplified Combat: game flag 0x10 is clear.

The battles of `tools/battle_modifiers_check.py` (0x541425 of the unpatched civ2.bak, 1.1), a part of each kind, with the flag taken away: both units' damage is
forgotten first (0x568d3e), and the routine leaves its rounds after one (0x543e0f, 0x543fef). The rows are that tool's.

  python3 tools/simple_combat_check.py             # write the vectors and the report
  python3 tools/simple_combat_check.py --check     # run again and compare with the stored files
"""
import collections
import hashlib
import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import battle_modifiers_check as battles  # noqa: E402

EVIDENCE = Path(__file__).resolve().parent.parent / 'docs/evidence'
VECTORS, REPORT = EVIDENCE / 'simple-combat-vectors.txt', EVIDENCE / 'simple-combat.json'
OF_EACH = 25


def build():
    binary = (Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()
    lines = []
    for kind in battles.SHARE:
        for number in range(OF_EACH):
            v = battles.context(kind, number)
            v['options'] = 0
            lines.append(battles.run(battles.Original(binary), v))
    text = '# tools/simple_combat_check.py; the columns are those of battle-modifiers-vectors.txt\n' + '\n'.join(lines) + '\n'
    after = [line.split(' -> ')[1].split(' ') for line in lines]
    report = {
        'probe': 'tools/simple_combat_check.py', 'edition': 'ToT 1.1 (civ2.bak, unpatched)', 'source': 'native probe', 'binary_sha256': hashlib.sha256(binary).hexdigest(),
        'routines': {'battle': '0x541425 (real = 1)', 'damage forgotten': '0x568d3e', 'one round': '0x543e0f, 0x543fef'},
        'contexts': len(lines), 'rounds': dict(sorted(collections.Counter(r[9] for r in after).items())), 'attacker won': sum(r[7] != '0' for r in after),
        'vectors_sha256': hashlib.sha256(text.encode()).hexdigest()}
    return text, json.dumps(report, indent=2) + '\n'


def main():
    text, report = build()
    if '--check' in sys.argv[1:]:
        same = VECTORS.read_text() == text and REPORT.read_text() == report
        print('ok' if same else 'FAIL')
        return 0 if same else 1
    VECTORS.write_text(text)
    REPORT.write_text(report)
    print(report)
    return 0


if __name__ == '__main__':
    sys.exit(main())
