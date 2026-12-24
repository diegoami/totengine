#!/usr/bin/env python3
"""The case record of the MGE/ToT comparisons, its first-difference report and an offline check (#779).

One JSON record per case, written by a probe (`edition_*_check.py`) and checked
here without any installation. A case is a rule observed at one boundary over a
list of contexts. Each context has its inputs, what each original did (native
probe) and, where they exist, what the specification's text and the engine's
source say for the same inputs. The four are never merged: three comparisons are
reported apart, each with its first difference.

  mge_vs_tot             the finding; only this one classifies the rule
  specification_vs_mge   the Cleanroom is written for MGE
  engine_vs_tot          the engine follows ToT

Fields are compared exactly. A comparison ends in one of five results:

  pass            every context that both sides have is equal
  mismatch        a reproducible difference, with its first turn, phase, actor and field
  invalid-input   a supplied input was left over or ran out, or a context names an unknown field
  unavailable     no context has both sides: the rule is unknown, not shared
  unstable        a repeated run of the same context gave another value

  python3 tools/edition_case_check.py                 # synthetic cases, then every stored record
  python3 tools/edition_case_check.py FILE...         # those records only
"""
import argparse
import glob
import hashlib
import json
import os
import sys

SCHEMA = 'totengine-edition-case/1'
SOURCES = {'tot': 'native-probe', 'mge': 'native-probe',
           'specification': 'specification-text', 'engine': 'engine-reading'}
COMPARISONS = {'mge_vs_tot': ('tot', 'mge'), 'specification_vs_mge': ('specification', 'mge'),
               'engine_vs_tot': ('engine', 'tot')}          # (expected, actual)
RESULTS = ('pass', 'mismatch', 'invalid-input', 'unavailable', 'unstable')
CLASSES = {'pass': 'verified-shared', 'mismatch': 'divergent'}   # anything else is unknown
REQUIRED = ('schema', 'case', 'rule', 'profile', 'executables', 'routines', 'initial_state', 'supplied_inputs',
            'substitutions', 'observation_boundary', 'fields', 'contexts', 'comparisons', 'classification',
            'bounds', 'unknown')
WHERE = ('turn', 'phase', 'actor')
SAMPLES = 6
EDITIONS = {'tot': 'ToT 1.1 (civ2.bak, unpatched)', 'mge': 'MGE 5.4.0f, Patch 3 (civ2.exe)'}
REFERENCES = {   # what was read, and for what; neither is run
    'cleanroom': 'PeterJohnson/openciv2-cleanroom b7b57c01760528cb86d5df0bd1068bd4d31333c6: the rule in words, MGE entries',
    'reconstruction': 'openciv2/openciv2 8b446f50abdfa7b9e2ec13af3c3176021e896b97: an index of MGE routine names and entries'}
CORRESPONDENCE = 'instruction alignment of both programs (tools/edition_pair_check.py); counts under `routines`'


class InvalidInput(ValueError):
    """A supplied input was missing, left over or not part of the case."""


class Supplied:
    """A scripted list of inputs (random draws, choices) that must be used up exactly."""

    def __init__(self, name, values):
        self.name, self.values, self.used = name, list(values), 0

    def take(self):
        if self.used >= len(self.values):
            raise InvalidInput('%s: ran out after %d' % (self.name, self.used))
        self.used += 1
        return self.values[self.used - 1]

    def finish(self):
        if self.used != len(self.values):
            raise InvalidInput('%s: %d of %d used' % (self.name, self.used, len(self.values)))


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':'))


def compare(rows, expected, actual, fields):
    """Compare two sources over the contexts and describe the first difference."""
    out = {'expected': expected, 'actual': actual, 'compared': 0, 'differing': 0, 'fields_differing': {},
           'first_difference': None}
    for index, row in enumerate(rows):
        for source in (expected, actual):
            if row.get('unstable', {}).get(source):
                return {**out, 'result': 'unstable', 'first_difference': _where(row, index, source, None, None)}
            extra = set(row.get(source) or {}) - set(fields)
            if row.get('invalid') or extra:
                return {**out, 'result': 'invalid-input',
                        'first_difference': _where(row, index, row.get('invalid') or 'unknown field ' + min(extra),
                                                   None, None)}
        want, got = row.get(expected), row.get(actual)
        if want is None or got is None:
            continue
        shared = [f for f in fields if f in want and f in got]
        if not shared:
            continue
        out['compared'] += 1
        wrong = [f for f in shared if want[f] != got[f]]
        out['differing'] += bool(wrong)
        for field in wrong:
            out['fields_differing'][field] = out['fields_differing'].get(field, 0) + 1
        if wrong and out['first_difference'] is None:
            out['first_difference'] = _where(row, index, wrong[0], want[wrong[0]], got[wrong[0]])
    out['result'] = 'unavailable' if not out['compared'] else 'mismatch' if out['differing'] else 'pass'
    return out


def _where(row, index, field, expected, actual):
    return {'context': index, 'case': row.get('case'), **{k: row.get(k) for k in WHERE},
            'field': field, 'expected': expected, 'actual': actual}


def provenance(command, mode):
    """The part of a record's head that this track's probes share. `build` adds nothing by itself, so that a
    record another track wrote with it stays reproducible."""
    return {'command': command, 'editions': EDITIONS, 'references': REFERENCES, 'correspondence': CORRESPONDENCE,
            'runs_per_context': 2,
            'profile': {'mode': mode, 'patched': {'tot': 'no: unpatched 1.1', 'mge': 'yes: the official Patch 3 (5.4.0f)'}},
            'readings': 'specification and engine are transcriptions of their text into the probe; neither the C# nor '
                        'the Rust program was run',
            'mutation_runs': 'none: no engine code was changed; negative controls are in tools/edition_case_check.py',
            'branches_not_reached': 'coverage was not measured; the branches known to be left out are under bounds and '
                                    'unknown'}


def build(head, rows, fields):
    """The stored record: the head, every comparison, a digest of all contexts and a few of them."""
    record = {'schema': SCHEMA, **head, 'fields': list(fields)}
    record['sources'] = dict(SOURCES)
    record['comparisons'] = {name: compare(rows, a, b, fields) for name, (a, b) in COMPARISONS.items()}
    record['classification'] = CLASSES.get(record['comparisons']['mge_vs_tot']['result'], 'unknown')
    keep, kinds = set(range(min(SAMPLES, len(rows)))), {}
    for index, row in enumerate(rows):                      # and the first two of each kind of difference
        kind = tuple(f for f in fields if row.get('tot') and row.get('mge')
                     and row['tot'].get(f) != row['mge'].get(f))
        if kind and kinds.setdefault(kind, 0) < 2:
            kinds[kind] += 1
            keep.add(index)
    record['contexts'] = {'count': len(rows), 'sha256': hashlib.sha256(canonical(rows).encode()).hexdigest(),
                          'shown': [{'context': i, **rows[i]} for i in sorted(keep)]}
    validate(record)
    return record


def validate(record, executables=None):
    """Refuse a record that is incomplete, contradicts itself or belongs to other executables."""
    missing = [k for k in REQUIRED if k not in record]
    if missing:
        raise ValueError('missing: ' + ', '.join(missing))
    if record['schema'] != SCHEMA:
        raise ValueError('schema %r is not %r' % (record['schema'], SCHEMA))
    for edition in ('tot', 'mge'):
        digest = record['executables'].get(edition, {}).get('sha256', '')
        if len(digest) != 64:
            raise ValueError('no digest for ' + edition)
        if executables and executables[edition] != digest:
            raise ValueError('stale profile: the record is of another %s executable' % edition)
    if record.get('sources') != SOURCES:
        raise ValueError('the sources carry other labels')
    if set(record['comparisons']) != set(COMPARISONS):
        raise ValueError('a comparison is missing')
    for name, c in record['comparisons'].items():
        if c['result'] not in RESULTS:
            raise ValueError('%s: unknown result %r' % (name, c['result']))
        if (c['result'] == 'pass') != (c['compared'] > 0 and c['differing'] == 0
                                       and c['first_difference'] is None):
            raise ValueError('%s: the result contradicts its counts' % name)
        if (c['result'] == 'mismatch') != (c['differing'] > 0):
            raise ValueError('%s: the result contradicts its differences' % name)
        if c['compared'] > record['contexts']['count']:
            raise ValueError('%s: more comparisons than contexts' % name)
    if record['classification'] != CLASSES.get(record['comparisons']['mge_vs_tot']['result'], 'unknown'):
        raise ValueError('only the paired observation may classify the rule')
    for shown in record['contexts']['shown']:
        for name, (a, b) in COMPARISONS.items():
            if shown.get(a) and shown.get(b) and record['comparisons'][name]['result'] == 'pass':
                if any(shown[a][f] != shown[b][f] for f in record['fields'] if f in shown[a] and f in shown[b]):
                    raise ValueError('%s: passes, but context %d differs' % (name, shown['context']))


def observe(native, run, repeat=True):
    """Run one context in one executable, twice; the second run must say the same."""
    first = run(native)
    return first, repeat and canonical(run(native)) != canonical(first)


def paired_row(where, inputs, pair, run, **readings):
    """One context observed in both originals. `run(native)` returns the field values."""
    row = {**where, 'inputs': inputs}
    for native in (pair.tot, pair.mge):
        try:
            row[native.label], again = observe(native, run)
            if again:
                row.setdefault('unstable', {})[native.label] = True
        except InvalidInput as error:
            row['invalid'] = '%s: %s' % (native.label, error)
    row.update({k: v for k, v in readings.items() if v is not None})
    return row


def sequence_rows(name, steps, pair, run, **readings):
    """One state carried through several steps: `run(native)` returns one observation per step.

    `steps` are (turn, phase, actor, inputs); a reading is a list of the same length.
    """
    rows = [{'case': name, 'turn': t, 'phase': p, 'actor': a, 'inputs': i} for t, p, a, i in steps]
    for native in (pair.tot, pair.mge):
        try:
            seen, again = observe(native, run)
        except InvalidInput as error:
            for row in rows:
                row['invalid'] = '%s: %s' % (native.label, error)
            continue
        if seen is None:                       # the edition has no such input
            continue
        assert len(seen) == len(rows)
        for row, observed in zip(rows, seen):
            row[native.label] = observed
            if again:
                row.setdefault('unstable', {})[native.label] = True
    for source, values in readings.items():
        for row, value in zip(rows, values or []):
            row[source] = value
    return rows


_WORK = None


def _start(setup):
    global _WORK
    import edition_pair_check as pairing
    _WORK = setup(pairing.open_pair(*_PATHS))


def _call(job):
    return _WORK(job)


def spread(setup, jobs):
    """The rows of `jobs`, in order, over the machine's processors.

    `setup(pair)` returns the function that makes the rows of one job. Every
    process maps its own two executables and every context starts from a fresh
    image, so how the jobs are shared out cannot change a row.
    """
    import multiprocessing
    jobs = list(jobs)
    with multiprocessing.get_context('spawn').Pool(min(4, os.cpu_count() or 1), _begin, (setup, _PATHS)) as pool:
        out = pool.map(_call, jobs, chunksize=max(1, len(jobs) // 64))
    return [row for rows in out for row in rows]


_PATHS = (None, None)


def _begin(setup, paths):
    global _PATHS
    _PATHS = paths
    _start(setup)


def executables(pair):
    import install_inventory as inv
    return {n.label: {'file': os.path.basename(n.path), 'sha256': inv._sha256(n.data), 'pe_linked': n.pe['linked'],
                      'version': [v['string'] for v in inv.embedded_versions(n.data, n.sections)]}
            for n in (pair.tot, pair.mge)}


def probe_main(experiment, doc, argv=None):
    """The command line shared by the probes: run, --out FILE, or --check FILE."""
    import edition_pair_check as pairing
    ap = argparse.ArgumentParser(description=doc, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--tot', help='civ2.bak (default: in CIVTOT_HOME)')
    ap.add_argument('--mge', help='civ2.exe (default: in CIVMGE_HOME)')
    ap.add_argument('--out')
    ap.add_argument('--check', help='compare a stored record with a new run')
    args = ap.parse_args(argv)
    if pairing.capstone is None:
        print('unicorn and capstone are needed; see docs/environment.md', file=sys.stderr)
        return 2
    global _PATHS
    _PATHS = (args.tot, args.mge)
    if __name__ != 'edition_case_check':
        raise SystemExit('import this module, do not run a probe from it')
    record = experiment(pairing.open_pair(args.tot, args.mge))
    text = json.dumps(record, indent=1, sort_keys=True) + '\n'
    if args.out:
        with open(args.out, 'w', encoding='utf-8') as f:
            f.write(text)
    if args.check:
        same = open(args.check, encoding='utf-8').read() == text
        print('%s %s' % ('ok   ' if same else 'FAIL', args.check))
        return 0 if same else 1
    report(record)
    return 0


def report(record):
    print('%s: %s, %d contexts' % (record['case'], record['classification'], record['contexts']['count']))
    for name, c in sorted(record['comparisons'].items()):
        print('  %-21s %-13s %d compared, %d differ %s' % (name, c['result'], c['compared'], c['differing'],
                                                           c['fields_differing'] or ''))
        if c['first_difference']:
            print('      first: ' + canonical(c['first_difference']))


def synthetic():
    """Authored cases for each result, a repeated baseline and deliberate damage."""
    def head():
        return {'case': 'synthetic', 'rule': {}, 'profile': {}, 'routines': {}, 'initial_state': '',
                'supplied_inputs': '', 'substitutions': [], 'observation_boundary': '', 'bounds': '', 'unknown': [],
                'executables': {'tot': {'sha256': 'a' * 64}, 'mge': {'sha256': 'b' * 64}}}

    def rows():
        return [{'turn': t, 'phase': 'city', 'actor': 1, 'inputs': {'food': t}, 'tot': {'box': t, 'size': 1},
                 'mge': {'box': t, 'size': 1}, 'engine': {'box': t}} for t in range(4)]
    fields = ('box', 'size')
    base = build(head(), rows(), fields)
    assert base['classification'] == 'verified-shared' and canonical(build(head(), rows(), fields)) == canonical(base)
    assert base['comparisons']['specification_vs_mge']['result'] == 'unavailable'

    changed = rows()
    changed[2]['mge']['size'] = 2
    changed[3]['mge']['box'] = 9
    first = build(head(), changed, fields)['comparisons']['mge_vs_tot']
    assert (first['result'], first['differing']) == ('mismatch', 2)
    assert first['first_difference'] == {'context': 2, 'case': None, 'turn': 2, 'phase': 'city', 'actor': 1,
                                         'field': 'size', 'expected': 1, 'actual': 2}, first
    alone = rows()
    for row in alone:
        del row['mge']
    assert build(head(), alone, fields)['classification'] == 'unknown'     # one side is never enough
    shaky = rows()
    shaky[1]['unstable'] = {'tot': True}
    assert build(head(), shaky, fields)['comparisons']['mge_vs_tot']['result'] == 'unstable'
    unknown = rows()
    unknown[0]['mge']['extra'] = 1
    assert build(head(), unknown, fields)['comparisons']['mge_vs_tot']['result'] == 'invalid-input'

    draws = Supplied('draws', [1, 2])
    draws.take()
    for wrong in (draws.finish, lambda: (draws.take(), draws.take())):
        try:
            wrong()
        except InvalidInput:
            continue
        raise AssertionError('an unused or missing input must be refused')

    def damaged(change):
        record = json.loads(canonical(base))
        change(record)
        try:
            validate(record, {'tot': 'a' * 64, 'mge': 'b' * 64})
        except ValueError:
            return
        raise AssertionError('damage was not noticed')
    damaged(lambda r: r['executables']['mge'].update(sha256='c' * 64))                  # stale profile
    damaged(lambda r: r.pop('observation_boundary'))
    damaged(lambda r: r.update(classification='divergent'))
    damaged(lambda r: r['comparisons']['mge_vs_tot'].update(differing=1))
    damaged(lambda r: r['contexts']['shown'][0]['mge'].update(box=5))
    damaged(lambda r: r['comparisons']['specification_vs_mge'].update(result='pass'))
    return 13


def stored():
    """Every record of this format under docs/evidence, whichever track wrote it."""
    root = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'docs', 'evidence')
    found = []
    for path in sorted(glob.glob(os.path.join(root, '**', '*edition*.json'), recursive=True)
                       + glob.glob(os.path.join(root, 'editions', 'case-*.json'))):
        with open(path, encoding='utf-8') as f:
            if '"%s"' % SCHEMA in f.read():
                found.append(path)
    return sorted(set(found))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('records', nargs='*')
    args = ap.parse_args(argv)
    print('ok    synthetic cases: %d checks' % synthetic())
    failed = 0
    for path in args.records or stored():
        try:
            with open(path, encoding='utf-8') as f:
                record = json.load(f)
            validate(record)
            print('ok    %s: %s' % (os.path.basename(path), record['classification']))
        except (ValueError, KeyError) as error:
            failed += 1
            print('FAIL  %s: %s' % (os.path.basename(path), error))
    return 1 if failed else 0


if __name__ == '__main__':
    sys.exit(main())
