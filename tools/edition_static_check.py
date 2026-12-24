#!/usr/bin/env python3
"""How alike the routines behind each rule family are in ToT 1.1 and MGE 5.4.0f: static reading only (#778).

Starts from the routine pairs the cases established and follows their calls: a
callee pair is accepted when the two instruction streams agree in at least half
of their units, and the best partner wins. For each Cleanroom specification, the
MGE routines its text cites are then looked up: how many have a ToT partner, and
what share of their instructions agree once addresses, local slots and record
arithmetic are set aside.

This says that two programs were built from much the same source there. It is no
observation: a family is never "verified shared" or "divergent" because of it.

  python3 tools/edition_static_check.py --out docs/evidence/editions/static-correspondence.json
  python3 tools/edition_static_check.py --check docs/evidence/editions/static-correspondence.json
"""
import argparse
import collections
import difflib
import glob
import json
import os
import re
import sys

import edition_case_check as case
import edition_pair_check as pairing

SCHEMA = 'totengine-edition-static/1'
SEEDS = [(0x47433c, 0x48b340), (0x47e26b, 0x498e8b), (0x4cb01d, 0x4f0a9c), (0x541425, 0x580341), (0x54c69b, 0x59062c),
         (0x4c5268, 0x4eb4ed), (0x4d3ae8, 0x4fc3ae), (0x4d32f7, 0x4fbd9d), (0x4d3285, 0x4fbd2b), (0x46da89, 0x484fec)]
ACCEPT, ALIKE = 0.5, 0.9


def units(native, entry):
    rows = []
    for row in native.places(entry):
        if row[1] != 'index' or not rows or rows[-1][1] != 'index':
            rows.append(row)
    return rows


def compare(pair, tot, mge):
    """(share of units that agree, callee pairs found in the agreeing stretches)."""
    a, b = units(pair.tot, tot), units(pair.mge, mge)
    if not 0.33 <= len(a) / len(b) <= 3:
        return 0.0, []
    matcher = difflib.SequenceMatcher(None, [x[1] for x in a], [y[1] for y in b], autojunk=False)
    same, calls = 0, []
    for tag, i0, i1, j0, _j1 in matcher.get_opcodes():
        if tag == 'equal':
            same += i1 - i0
            calls += [(x[3], y[3]) for x, y in zip(a[i0:i1], b[j0:]) if x[3] and y[3]]
    return 2 * same / (len(a) + len(b)), calls


def _setup(pair):
    def work(job):
        try:
            ratio, calls = compare(pair, *job)
        except (ValueError, StopIteration):        # not code we can follow
            return [(job, 0.0, [])]
        return [(job, ratio, calls)]
    return work


def correspondences():
    """MGE entry -> (ToT entry, share), following calls level by level."""
    seen, best, level = set(), {}, list(SEEDS)
    while level:
        seen |= set(level)
        following = set()
        for (tot, mge), ratio, calls in case.spread(_setup, sorted(level)):
            if ratio < ACCEPT:
                continue
            if ratio > best.get(mge, (0, 0.0))[1]:
                best[mge] = (tot, ratio)
            following |= set(calls)
        level = sorted(following - seen)
    return best


def cited(path):
    """The MGE addresses a specification names."""
    text = open(path, encoding='utf-8').read()
    return sorted({int(m, 16) for m in re.findall(r'\b00([45][0-9a-f]{5})\b', text)})


def entries(native):
    """Addresses that calls in the program go to: what may count as a routine's entry."""
    found = set()
    _n, va, _v, raw, size = native.sections[0]
    code, base = native.data[raw:raw + size], native.base + va
    at = code.find(b'\xe8')
    while 0 <= at < len(code) - 5:
        target = base + at + 5 + int.from_bytes(code[at + 1:at + 5], 'little', signed=True)
        if native.in_code(target):
            found.add(native.thunk(target))
        at = code.find(b'\xe8', at + 1)
    return found


def experiment(pair, specifications):
    best = correspondences()
    starts = entries(pair.mge)
    families = {}
    for path in sorted(glob.glob(os.path.join(specifications, '[A-Z][0-9][0-9]-*.md'))):
        routines = [a for a in cited(path) if a in starts]
        shares = {a: best[a][1] for a in routines if a in best}
        families[os.path.basename(path)[:3]] = {
            'routines_cited': len(routines), 'paired': len(shares),
            'alike': sum(s >= ALIKE for s in shares.values()),
            'least_alike': [[hex(best[a][0]), hex(a), round(s, 3)] for a, s in
                            sorted(shares.items(), key=lambda kv: (kv[1], kv[0]))[:3]]}
    shares = [s for _t, s in best.values()]
    return {'schema': SCHEMA, 'label': 'static-reading', 'executables': case.executables(pair),
            'accepted_from': ACCEPT, 'alike_from': ALIKE,
            'routines_paired': len(best), 'routines_alike': sum(s >= ALIKE for s in shares),
            'distribution': dict(sorted(collections.Counter('%.1f' % (int(s * 10) / 10) for s in shares).items())),
            'families': families}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--specifications', default=os.path.join(os.environ.get('OPENCIV2_CLEANROOM_REFERENCE', ''),
                                                             'docs', 'algorithms'))
    ap.add_argument('--out')
    ap.add_argument('--check')
    args = ap.parse_args(argv)
    if pairing.capstone is None:
        print('unicorn and capstone are needed; see docs/environment.md', file=sys.stderr)
        return 2
    record = experiment(pairing.open_pair(), args.specifications)
    text = json.dumps(record, indent=1, sort_keys=True) + '\n'
    if args.out:
        open(args.out, 'w', encoding='utf-8').write(text)
    if args.check:
        same = open(args.check, encoding='utf-8').read() == text
        print('%s %s' % ('ok   ' if same else 'FAIL', args.check))
        return 0 if same else 1
    print('paired %d, alike %d, %s' % (record['routines_paired'], record['routines_alike'], record['distribution']))
    for name, f in record['families'].items():
        print(name, f)
    return 0


if __name__ == '__main__':
    sys.exit(main())
