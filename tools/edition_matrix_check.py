#!/usr/bin/env python3
"""The MGE/ToT matrix of rule families: built from the evidence files, checked without an installation (#778).

Each family of the Cleanroom's catalogue gets one class, by rules a reader can redo:

  verified-shared  a case record's paired native observation passes, within that record's bounds
  divergent        a case record's paired native observation differs
  likely-shared    no case; static reading alone: at least 4 cited MGE routines, 90 % of them paired with
                   a ToT routine and 90 % of the paired ones alike (static-correspondence.json)
  tot-only         a rule of ToT that MGE has no input for (extra rows, not catalogue families)
  mge-only         the reverse; no row has it
  outside-scope    networking between original peers, and the two method documents
  unknown          everything else: nothing observed in both, and the static reading does not reach the bar

Only the first two rest on an observation of both programs.

  python3 tools/edition_matrix_check.py            # the stored matrix and the table match the evidence
  python3 tools/edition_matrix_check.py --write
"""
import argparse
import collections
import json
import os
import sys

import edition_case_check as case

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
EDITIONS = 'docs/evidence/editions/'
MATRIX, DOCUMENT = EDITIONS + 'editions-matrix.json', 'docs/comparison-method.md'
BEGIN, END = '<!-- matrix: tools/edition_matrix_check.py --write -->', '<!-- end of matrix -->'
CLASSES = ('verified-shared', 'divergent', 'likely-shared', 'tot-only', 'mge-only', 'outside-scope', 'unknown')
OBSERVED = ('verified-shared', 'divergent')
FEWEST, SHARE = 4, 0.9
POLLUTION = 'docs/evidence/pollution-editions-%s.json'        # track O's records
CASES = {'A02': [EDITIONS + 'case-A02-ai-build.json'], 'C03': [EDITIONS + 'case-C03-corruption.json'],
         'C04': [EDITIONS + 'case-C04-mood.json'], 'C05': [EDITIONS + 'case-C05-growth.json'],
         'C06': ['docs/evidence/ai-purchase-editions.json'], 'F04': [EDITIONS + 'case-F04-turn-order.json'],
         'S02': [EDITIONS + 'case-S02-event-once.json'], 'U02': [EDITIONS + 'case-U02-step.json'],
         'U06': [EDITIONS + 'case-U06-combat.json'],
         'W05': [POLLUTION % c for c in ('blast-fallout', 'city', 'intensity', 'pressure', 'pressure-and-terrain', 'tally',
                                         'terrain')]}
WHAT = {   # what the case shows, in one sentence
    'A02': 'The same choice in every context. One recommendation differs, only where the chooser reads a stray byte of '
           'its own stack frame; with that byte supplied nothing differs.',
    'C03': 'Corruption, waste, capital distance and the government scores agree.',
    'C04': 'The five mood stages, disorder, tax, celebration and celebration growth agree.',
    'C05': 'Famine, growth, the food box and its rows agree.',
    'F04': 'The shared phases come in the same order and the calendar agrees. ToT alone adds three event phases to a '
           'round and a choice of map to the city pass.',
    'S02': 'ToT marks a one-shot event before its actions, MGE after them; ToT catches up a missed one-shot at turns 22 '
           'and 42; MGE keeps a wildcard party bound.',
    'U02': 'An airbase counts as a city for the road and railroad discount in MGE and not in ToT; nothing else differs.',
    'C06': 'The switch penalty agrees for every item both games have: the one differing context is number -35, the '
           'Transporter in ToT and the first spaceship part in MGE. The computer purchase phase agrees.',
    'W05': 'Pollution intensity, warming pressure and the terrain pass agree. ToT does not take an airbase-like tile with '
           'the pollution bit for polluted, and pollutes every land tile of a blast where MGE spares some.',
    'U06': 'Strengths, the preview score, the rounds, the draws taken and the promotion agree.'}
OUTSIDE = {**{n: 'original peers and their transport' for n in ('N01', 'N02', 'N03', 'N05')},
           'N04': 'hotseat waits for an owner decision (#610)',
           'X01': 'the compatible target of the other project: a method document',
           'X02': 'conformance tooling: a method document, adapted as the case record (#779)'}
EXTRA = [
    ('ToT-maps', 'Several maps and moves between them', 'tot-only',
     'ToT\'s records, tile routines and city pass carry a map number that MGE\'s have no field for; the cases ran map 0 only.',
     [EDITIONS + 'case-F04-turn-order.json', EDITIONS + 'case-U02-step.json']),
    ('ToT-events', 'Event language beyond MGE: @AND, Continuous, delays, flags', 'tot-only',
     'Run natively in ToT for @AND and Continuous; delays and flags seen only as calls in a round.',
     [EDITIONS + 'case-S02-event-once.json', EDITIONS + 'case-F04-turn-order.json']),
    ('ToT-items', 'The Transporter and unit types 62 to 79', 'tot-only',
     'Improvement 35 exists in ToT alone, so later item numbers are one higher; the extra unit types were made unbuildable.',
     [EDITIONS + 'item-numbering.json', EDITIONS + 'case-A02-ai-build.json']),
    ('ToT-rules', 'Extended rule tables (@UNITS_ADVANCED, map transport)', 'tot-only',
     'Sections of ToT\'s rules file; what they do was not compared here.', ['docs/evidence/openciv2-crosswalk.json']),
    ('Scenario-overrides', 'A scenario\'s own rules, labels and files', 'unknown',
     'Both games load scenario files; the lookup was not run in either.', []),
    ('ToTPP-Lua', 'The ToTPP runtime and its Lua events', 'unknown',
     'A patched program and always a separate row: every case here is unpatched ToT 1.1.', ['docs/editions.md'])]


def load(path):
    with open(os.path.join(ROOT, path), encoding='utf-8') as f:
        return json.load(f)


def static_text(s):
    if not s['routines_cited']:
        return 'its specification cites no routine'
    return '%d of %d cited routines paired, %d alike' % (s['paired'], s['routines_cited'], s['alike'])


def build():
    static, crosswalk = load(EDITIONS + 'static-correspondence.json'), load('docs/evidence/openciv2-crosswalk.json')
    rows = []
    for spec in sorted(crosswalk['specifications'], key=lambda s: s['id']):
        name, s = spec['id'], static['families'][spec['id']]
        row = {'id': name, 'subject': spec['title'], 'static': {k: s[k] for k in ('routines_cited', 'paired', 'alike')},
               'evidence': []}
        if name in CASES:
            records = [load(path) for path in CASES[name]]
            for record in records:
                case.validate(record)
            classes = {r['classification'] for r in records}
            assert classes <= set(OBSERVED), name

            def result(comparison):
                found = {r['comparisons'][comparison]['result'] for r in records} - {'unavailable'}
                return 'unavailable' if not found else 'pass' if found == {'pass'} else 'mismatch'
            row.update({'class': 'divergent' if 'divergent' in classes else 'verified-shared', 'label': 'native-probe',
                        'contexts': sum(r['comparisons']['mge_vs_tot']['compared'] for r in records),
                        'differing': sum(r['comparisons']['mge_vs_tot']['differing'] for r in records),
                        'note': WHAT[name], 'bounds': [r['bounds'] for r in records],
                        'specification_vs_mge': result('specification_vs_mge'),
                        'engine_vs_tot': result('engine_vs_tot'), 'evidence': list(CASES[name])})
        if name == 'C06':                        # and the first experiment, whose record has its own format
            switch, items = load(EDITIONS + 'production-switch.json'), load(EDITIONS + 'item-numbering.json')
            said = switch['conclusion']
            assert items['items_whose_switch_category_differs_by_name'] == 0 and items['same_order_without_it']
            assert said['run_matches_reading'] and said['mge_matches_c06'] and said['tot_matches_engine']
            row['contexts'] += len(switch['dynamic']['switch'])
            row['differing'] += len(said['tot_differs_from_mge_at'])
            row['bounds'].append('the category, snapshot and switch routines only: no eligibility, completion or city window')
            row.update({'specification_vs_mge': 'pass', 'engine_vs_tot': 'pass'})
            row['evidence'] += [EDITIONS + 'production-switch.json', EDITIONS + 'item-numbering.json']
        elif name in CASES:
            pass
        elif name in OUTSIDE:
            row.update({'class': 'outside-scope', 'label': None, 'note': OUTSIDE[name],
                        'evidence': ['docs/evidence/openciv2-crosswalk.json']})
        else:
            enough = s['routines_cited'] >= FEWEST and s['paired'] >= SHARE * s['routines_cited'] and \
                s['alike'] >= SHARE * s['paired']
            row.update({'class': 'likely-shared' if enough else 'unknown', 'label': 'static-reading',
                        'note': static_text(s), 'evidence': [EDITIONS + 'static-correspondence.json']})
        rows.append(row)
    for name, subject, kind, note, evidence in EXTRA:
        rows.append({'id': name, 'subject': subject, 'class': kind, 'label': None, 'note': note, 'evidence': evidence})
    counts = collections.Counter(r['class'] for r in rows)
    matrix = {'schema': 'totengine-editions-matrix/1',
              'rule': 'only a paired native observation earns verified-shared or divergent, within the bounds of its record; '
                      'likely-shared is static reading; a missing observation is unknown',
              'profiles': {'tot': 'civ2.bak, unpatched 1.1', 'mge': 'civ2.exe 5.4.0f, Patch 3'},
              'counts': {c: counts.get(c, 0) for c in CLASSES}, 'families': rows}
    validate(matrix)
    return matrix


def validate(matrix):
    for row in matrix['families']:
        assert row['class'] in CLASSES, row
        assert row['class'] not in OBSERVED or row['label'] == 'native-probe' and row['evidence'], row['id']
        assert row['class'] != 'likely-shared' or row['label'] == 'static-reading', row['id']
        for path in row['evidence']:
            assert os.path.exists(os.path.join(ROOT, path)), path
    assert len({r['id'] for r in matrix['families']}) == len(matrix['families'])


def table(matrix):
    """The Markdown table: observed families in full, the others in groups."""
    rows, out = matrix['families'], []

    def link(path):
        name = os.path.basename(path)
        return '[%s](%s)' % (name, os.path.relpath(path, 'docs'))
    out += ['| Class | Rows |', '| --- | --- |']
    out += ['| %s | %d |' % (c, matrix['counts'][c]) for c in CLASSES]
    out += ['', '| Family | Class | Contexts (differing) | What the paired observation shows | Specification against MGE | '
            'Engine reading against ToT | Evidence |', '| --- | --- | --- | --- | --- | --- | --- |']
    for r in rows:
        if r['class'] in OBSERVED:
            out.append('| %s %s | **%s** | %d (%d) | %s | %s | %s | %s |' % (
                r['id'], r['subject'], r['class'], r['contexts'], r['differing'], r['note'],
                r['specification_vs_mge'], r['engine_vs_tot'],
                ', '.join(link(p) for p in r['evidence'])))
    out += ['', 'Not observed in both programs (static reading of [the routines each specification cites]'
            '(evidence/editions/static-correspondence.json)):', '',
            '| Family | Class | Basis |', '| --- | --- | --- |']
    order = {c: i for i, c in enumerate(CLASSES)}
    for r in sorted((r for r in rows if r['class'] not in OBSERVED), key=lambda r: (order[r['class']], r['id'])):
        out.append('| %s: %s | %s | %s |' % (r['id'], r['subject'], r['class'], r['note']))
    return '\n'.join(out)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--write', action='store_true')
    args = ap.parse_args(argv)
    matrix = build()
    text = json.dumps(matrix, indent=1, sort_keys=True) + '\n'
    document = open(os.path.join(ROOT, DOCUMENT), encoding='utf-8').read()
    head, rest = document.split(BEGIN)
    whole = head + BEGIN + '\n\n' + table(matrix) + '\n\n' + END + rest.split(END)[1]
    if args.write:
        open(os.path.join(ROOT, MATRIX), 'w', encoding='utf-8').write(text)
        open(os.path.join(ROOT, DOCUMENT), 'w', encoding='utf-8').write(whole)
    same = open(os.path.join(ROOT, MATRIX), encoding='utf-8').read() == text and \
        open(os.path.join(ROOT, DOCUMENT), encoding='utf-8').read() == whole
    print('%s editions matrix: %s' % ('ok   ' if same else 'FAIL', matrix['counts']))
    return 0 if same else 1


if __name__ == '__main__':
    sys.exit(main())
