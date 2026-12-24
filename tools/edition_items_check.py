#!/usr/bin/env python3
"""Which item is number 35: the improvement lists of ToT 1.1 and MGE 5.4.0f side by side (#778, #792).

Reads the @IMPROVE list of each installation's own rules file and compares it by
position, then asks what the switch categories recorded in production-switch.json
mean once an item is identified by its name instead of its number. The record
keeps counts, positions and the one name that only ToT has; no list is copied.

  python3 tools/edition_items_check.py --out docs/evidence/editions/item-numbering.json
  python3 tools/edition_items_check.py --check docs/evidence/editions/item-numbering.json
"""
import argparse
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SWITCH = os.path.join(HERE, '..', 'docs', 'evidence', 'editions', 'production-switch.json')


def find(root, *parts):
    """A path below `root`, whatever the case of its names."""
    for part in parts:
        root = os.path.join(root, next(n for n in sorted(os.listdir(root)) if n.lower() == part.lower()))
    return root


def improvements(path):
    data = open(path, 'rb').read()
    rows, reading = [], False
    for line in data.decode('latin-1').splitlines():
        if reading and (not line.strip() or line.startswith('@')):
            break
        if reading:
            rows.append([field.strip() for field in line.split(';')[0].split(',')][:4])
        reading = reading or line.strip() == '@IMPROVE'
    return rows, hashlib.sha256(data).hexdigest()


def category(ranges, production):
    return next(c for lo, hi, c in ranges if lo <= production <= hi)


def experiment(tot_root, mge_root):
    tot, tot_digest = improvements(find(tot_root, 'Original', 'Rules.txt'))
    mge, mge_digest = improvements(find(mge_root, 'RULES.TXT'))
    names = [row[0] for row in mge]
    extra = [i for i, row in enumerate(tot) if row[0] not in names]
    without = [row for i, row in enumerate(tot) if i not in extra]
    runs = json.load(open(SWITCH, encoding='utf-8'))['dynamic']['category']
    number = {'tot': {row[0]: i for i, row in enumerate(tot)}, 'mge': {row[0]: i for i, row in enumerate(mge)}}
    differing = [n for n in names if number['mge'][n] and
                 category(runs['tot'], -number['tot'][n]) != category(runs['mge'], -number['mge'][n])]
    return {'schema': 'totengine-edition-items/1', 'label': 'static-reading of rules files; categories from the native '
            'probe in production-switch.json',
            'files': {'tot': {'file': 'Original/Rules.txt', 'sha256': tot_digest},
                      'mge': {'file': 'RULES.TXT', 'sha256': mge_digest}},
            'items': {'tot': len(tot), 'mge': len(mge)},
            'only_in_tot': [{'number': i, 'name': tot[i][0], 'cost': tot[i][1], 'advance': tot[i][3]} for i in extra],
            'same_order_without_it': [r[0] for r in without] == names,
            'rows_with_another_cost_upkeep_or_advance': sum(a[1:] != b[1:] for a, b in zip(without, mge)),
            'mge_number_35_is_tot_number': number['tot'][names[35]],
            'items_whose_switch_category_differs_by_name': len(differing)}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--tot', default=os.environ.get('CIVTOT_HOME'))
    ap.add_argument('--mge', default=os.environ.get('CIVMGE_HOME'))
    ap.add_argument('--out')
    ap.add_argument('--check')
    args = ap.parse_args(argv)
    text = json.dumps(experiment(args.tot, args.mge), indent=1, sort_keys=True) + '\n'
    if args.out:
        open(args.out, 'w', encoding='utf-8').write(text)
    if args.check:
        same = open(args.check, encoding='utf-8').read() == text
        print('%s %s' % ('ok   ' if same else 'FAIL', args.check))
        return 0 if same else 1
    print(text, end='')
    return 0


if __name__ == '__main__':
    sys.exit(main())
