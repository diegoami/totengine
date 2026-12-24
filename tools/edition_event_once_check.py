#!/usr/bin/env python3
"""S02: a scenario event consumed once, in Test of Time 1.1 and MGE 5.4.0f (#778, #782).

Builds the same event list in memory for both programs and runs their own turn
checkers (Turn, TurnInterval, RandomTurn, ReceivedTechnology), ScenarioLoaded and
UnitKilled checkers, the action dispatcher and the ChangeMoney action. Observed
after every pass: the checker's return, each living civ's treasury, the consumed
mark of each event, the trigger's stored parties, and whether the mark was
already set when ChangeMoney began.

One substitution: the C library's rand() returns supplied draws, which must be
used up exactly. Everything else is the original code. The parser, the file and
save formats, dialogs and every other action are outside this boundary.

  python3 tools/edition_event_once_check.py --out docs/evidence/editions/case-S02-event-once.json
  python3 tools/edition_event_once_check.py --check docs/evidence/editions/case-S02-event-once.json
"""
import random
import sys

import edition_case_check as case
import edition_pair_check as pairing

ROUTINES = {   # entries; ToT's from tools/import_event_state_check.py and its callees, MGE's from the index of names
    'turn': (0x4d2df7, 0x4fba0c), 'interval': (0x4d2efa, 0x4fba9c), 'random': (0x4d2fa6, 0x4fbb2f),
    'technology': (0x4d306f, 0x4fbbdd), 'loaded': (0x4d3285, 0x4fbd2b), 'killed': (0x4d32f7, 0x4fbd9d),
    'dispatch': (0x4d3ae8, 0x4fc3ae), 'money': (0x4d1a81, 0x4fa944), 'knows': (0x49c820, 0x4bd9f0)}
SITES = {      # the instruction whose operand gives a field's offset, and the field's width in each build
    'head': (0x4d2e0d, 0x4fba22, '<I', '<I'), 'next': (0x4d2ed8, 0x4fba7a, '<I', '<I'),
    'turn': (0x4d2e36, 0x4fba4b, '<h', '<i'), 'denominator': (0x4d2fe5, 0x4fbb6e, '<h', '<i'),
    'who': (0x4d1aa3, 0x4fa963, '<i', '<i'), 'whom': (0x4d1ac4, 0x4fa981, '<i', '<i'),
    'technology': (0x4d313a, 0x4fbc63, '<B', '<i'), 'unit': (0x4d3379, 0x4fbddf, '<h', '<i'),
    'receiver': (0x4d1a90, 0x4fa953, '<b', '<i'), 'amount': (0x4d1b55, 0x4faa0f, '<h', '<i')}
CONSUMED = (0x4d3b18, 0x4fc4fe)          # `or [event+4], imm32`: the mark each dispatcher sets
MONEY, ONCE = 8, 0x40
KIND = {'killed': 1, 'turn': 4, 'interval': 8, 'loaded': 0x20, 'random': 0x40, 'technology': 0x100}
ANYBODY, ATTACKER, DEFENDER = -2, -3, -4
EVENT, OBJECT = pairing.SCRATCH + 0x1000, pairing.SCRATCH
FIELDS = ('returned', 'gold', 'consumed', 'parties', 'consumed_when_action_began')
CIVS = range(1, 8)
TOT_ONLY = {'modifier': 8, 'continuous': 0x80, 'and_first': 0x10000000, 'and_second': 0x40000000}


class Layout:
    """Where one build keeps the fields, from its own instructions."""

    def __init__(self, pair, native):
        side = 0 if native is pair.tot else 1
        self.native, self.entry = native, {k: v[side] for k, v in ROUTINES.items()}
        self.offset = {k: native.displacement(v[side]) for k, v in SITES.items()}
        self.width = {k: v[2 + side] for k, v in SITES.items()}
        self.consumed = native.displacement(CONSUMED[side], 'imm')
        self.alive = 0x60765a if side == 0 else pair.at(0x60765a)
        self.mode = 0x607652 if side == 0 else None     # ToT alone tests the network mode here
        self.rand = 0x5b11d0 if side == 0 else pair.callee(0x5b11d0)
        native.reset()
        native.put(self.alive, 0xff, '<B')
        base = [self._gold_address(civ) for civ in (1, 2)]
        self.stride = base[1] - base[0]
        self.gold = base[0] - self.stride

    def _gold_address(self, civ):
        """The dword the money action reads for `civ`: found by running it, not typed in."""
        self.event(0, {'kind': 'turn', 'receiver': civ, 'amount': 1})
        reads = []
        self.native.run(self.entry['money'], (EVENT,), this=OBJECT, reads=reads)
        found = {a for a, size in reads if size == 4 and self.native.in_image(a)}
        assert len(found) == 1, found
        return found.pop()

    def set(self, event, name, value):
        self.native.put(event + self.offset[name], value, self.width[name])

    def get(self, event, name):
        return self.native.get(event + self.offset[name], self.width[name])

    def event(self, index, spec):
        event = EVENT + 0x400 * index
        self.native.uc.mem_write(event, bytes(0x400))
        self.native.put(event, KIND[spec['kind']])
        self.native.put(event + 4, MONEY | (ONCE if spec.get('once') else 0))
        for name in ('turn', 'denominator', 'who', 'whom', 'technology', 'unit', 'receiver', 'amount'):
            if name in spec:
                self.set(event, name, spec[name])
        if spec.get('modifier'):
            self.native.put(event + TOT_ONLY['modifier'], spec['modifier'], '<I')
        return event

    def knowledge(self, civ, advance):
        """Set the byte in which the native query looks for this civ and advance."""
        reads = []
        self.native.run(self.entry['knows'], (civ, advance), reads=reads)
        byte = [a for a, size in reads if size == 1 and self.gold < a < self.gold + 8 * self.stride]
        assert len(byte) == 1, byte
        self.native.put(byte[0], 0xff, '<B')
        assert self.native.run(self.entry['knows'], (civ, advance)) == 1


def play(layout, events, steps, alive, knowing):
    """Run the steps over one event list and observe after each."""
    n = layout.native
    n.reset()
    n.put(layout.alive, alive, '<B')
    for civ in CIVS:
        n.put(layout.gold + civ * layout.stride, 1000)
    for civ, advance in knowing:
        layout.knowledge(civ, advance)
    places = [layout.event(i, e) for i, e in enumerate(events)]
    for i, place in enumerate(places):
        layout.set(place, 'next', places[i + 1] if i + 1 < len(places) else 0)
        if layout.mode is not None and i:
            n.put(place + layout.offset['next'] + 4, places[i - 1])    # ToT's previous pointer (@AND)
    layout.set(OBJECT, 'head', places[0])
    out = []
    for kind, args, draws in steps:
        supplied, began = case.Supplied('rand', draws), []

        def money(native, argument):
            event = argument(0, '<I')
            began.append([places.index(event), int(bool(native.get(event + 4, '<I') & layout.consumed))])
        returned = n.run(layout.entry[kind], args, this=OBJECT, replace={layout.rand: lambda *_: supplied.take()},
                         watch={layout.entry['money']: money})
        supplied.finish()
        out.append({'returned': returned,
                    'gold': [n.get(layout.gold + civ * layout.stride) for civ in CIVS],
                    'consumed': [int(bool(n.get(p + 4, '<I') & layout.consumed)) for p in places],
                    'parties': [[layout.get(p, 'who'), layout.get(p, 'whom')] for p in places],
                    'consumed_when_action_began': began})
    return out


# --- what the two texts say, for the same inputs ----------------------------
def matches(kind, event, args, draws):
    if event['kind'] != kind:
        return False
    if kind == 'turn':
        return event['turn'] in (-1, args[0])
    if kind == 'interval':
        return event['turn'] == 0 or args[0] % event['turn'] == 0
    if kind == 'random':
        roll = draws.pop(0) % event['denominator'] + 1 if event['denominator'] > 1 else 1
        return roll == event['denominator']
    return True


def pay(gold, alive, civ, amount):
    """ChangeMoney's words: a living civ 1..7, clamped to 0..30000 in the amount's direction."""
    if 1 <= civ < 8 and alive >> civ & 1:
        total = gold[civ - 1] + amount
        gold[civ - 1] = total if 0 <= total <= 30000 else 30000 if amount >= 0 else 0


def specification(events, steps, alive, knowing):
    """S02 §7 and §8: consumed after the actions; a wildcard party stays bound."""
    gold, consumed = [1000] * 7, [0] * len(events)
    parties = [[e.get('who', 0), e.get('whom', 0)] for e in events]
    out = []
    for kind, args, draws in steps:
        draws, returned, began = list(draws), 0, []

        def dispatch(i, e):
            if not (e.get('once') and consumed[i]):
                began.append([i, consumed[i]])
                civ = {ATTACKER: parties[i][0], DEFENDER: parties[i][1]}.get(e['receiver'], e['receiver'])
                pay(gold, alive, civ, e['amount'])
                consumed[i] = int(bool(e.get('once')))
        for i, e in enumerate(events):
            if kind == 'killed' and e['kind'] == kind:
                unit, winner, loser = args
                if e['unit'] == unit and parties[i][1] in (loser, ANYBODY) and parties[i][0] in (winner, ANYBODY):
                    parties[i] = [winner if parties[i][0] == ANYBODY else parties[i][0],
                                  loser if parties[i][1] == ANYBODY else parties[i][1]]
                    returned = 1
                    dispatch(i, e)
            elif kind == 'technology' and e['kind'] == kind:
                civs = range(8) if parties[i][1] == ANYBODY else [parties[i][1]]
                for civ in civs:
                    if alive >> civ & 1 and (civ, e['technology']) in knowing:
                        parties[i][1] = civ
                        returned = 1
                        dispatch(i, e)
            elif matches(kind, e, args, draws):
                returned = 1
                dispatch(i, e)
        out.append({'returned': returned, 'gold': list(gold), 'consumed': list(consumed),
                    'parties': [list(p) for p in parties], 'consumed_when_action_began': began})
    return out


def engine(events, steps, alive, knowing):
    """events.rs `fire_with`, `received_technology` and `turn_fires`: a latch per event, no stored party."""
    gold, fired = [1000] * 7, set()
    out = []
    for kind, args, draws in steps:
        draws = list(draws)
        for i, e in enumerate(events):
            if e['kind'] != kind:
                continue
            if kind == 'killed':
                hits = [(args[1], args[2])] if (e['unit'] == args[0] and e['who'] in (args[1], ANYBODY)
                                                and e['whom'] in (args[2], ANYBODY)) else []
            elif kind == 'technology':
                civs = range(8) if e['whom'] == ANYBODY else [e['whom']]
                hits = [(0, c) for c in civs if alive >> c & 1 and (c, e['technology']) in knowing]
            elif kind == 'turn':
                n, turn = e['turn'], args[0]
                late = n < turn and ((e.get('once') and turn in (22, 42)) or e.get('modifier') == 0x80)
                hits = [(0, 0)] if n in (-1, turn) or late else []
            else:
                hits = [(0, 0)] if matches(kind, e, args, draws) else []
            for who, whom in hits:
                if i in fired:
                    continue
                if e.get('once'):
                    fired.add(i)
                pay(gold, alive, {ATTACKER: who, DEFENDER: whom}.get(e['receiver'], e['receiver']), e['amount'])
        out.append({'gold': list(gold), 'consumed': [int(i in fired) for i in range(len(events))]})
    return out


def scenarios():
    """(name, events, steps, living civs, known advances, exists in MGE)."""
    everyone = 0xfe

    def turns(kind, values):
        return [(kind, (t,), ()) for t in values]
    yield ('one-shot at its turn, and the turns around it',
           [{'kind': 'turn', 'turn': 5, 'once': 1, 'receiver': 1, 'amount': 50}], turns('turn', (4, 5, 5, 6)))
    yield ('every turn: one-shot beside repeating',
           [{'kind': 'turn', 'turn': -1, 'once': 1, 'receiver': 1, 'amount': 50},
            {'kind': 'turn', 'turn': -1, 'receiver': 2, 'amount': 7}], turns('turn', (1, 2, 3)))
    yield ('a one-shot whose turn has passed, at turns 21, 22, 23',
           [{'kind': 'turn', 'turn': 5, 'once': 1, 'receiver': 1, 'amount': 50}], turns('turn', (21, 22, 23)))
    yield ('a one-shot whose turn has passed, at turns 41, 42, 43',
           [{'kind': 'turn', 'turn': 5, 'once': 1, 'receiver': 1, 'amount': 50}], turns('turn', (41, 42, 43)))
    yield ('a repeating event whose turn has passed, at turns 22 and 42',
           [{'kind': 'turn', 'turn': 5, 'receiver': 1, 'amount': 50}], turns('turn', (22, 42)))
    yield ('interval 3 and interval 0, one-shot',
           [{'kind': 'interval', 'turn': 3, 'once': 1, 'receiver': 1, 'amount': 50},
            {'kind': 'interval', 'turn': 0, 'once': 1, 'receiver': 2, 'amount': 60}], turns('interval', (1, 3, 6)))
    yield ('a consumed random event still draws',
           [{'kind': 'random', 'denominator': 4, 'once': 1, 'receiver': 1, 'amount': 50}],
           [('random', (t,), (d,)) for t, d in ((1, 2), (2, 3), (3, 7), (4, 0))])
    yield ('scenario loaded twice',
           [{'kind': 'loaded', 'once': 1, 'receiver': 1, 'amount': 50},
            {'kind': 'loaded', 'receiver': 2, 'amount': 5}], [('loaded', (), ()), ('loaded', (), ())])
    for once in (0, 1):
        word = 'one-shot' if once else 'repeating'
        yield ('a unit killed, anybody by anybody, paid to the attacker: ' + word,
               [{'kind': 'killed', 'unit': 4, 'who': ANYBODY, 'whom': ANYBODY, 'once': once, 'receiver': ATTACKER,
                 'amount': 100}],
               [('killed', args, ()) for args in ((4, 1, 2), (4, 1, 2), (4, 3, 2), (4, 1, 5), (5, 1, 2))])
        yield ('a technology received by anybody, paid to the receiver: ' + word,
               [{'kind': 'technology', 'technology': 10, 'whom': ANYBODY, 'once': once, 'receiver': DEFENDER,
                 'amount': 100}], [('technology', (), ())] * 3, everyone, ((2, 10), (4, 10)))
    yield ('the treasury at its limit',
           [{'kind': 'turn', 'turn': -1, 'receiver': 1, 'amount': 20000},
            {'kind': 'turn', 'turn': -1, 'receiver': 2, 'amount': -700},
            {'kind': 'turn', 'turn': -1, 'receiver': 3, 'amount': 50}], turns('turn', (1, 2)), 0xf6, ())
    rng = random.Random(778)
    for number in range(400):
        events = []
        for _ in range(rng.randint(1, 4)):
            kind = rng.choice(list(KIND))
            events.append({'kind': kind, 'once': rng.randint(0, 1), 'receiver': rng.choice((1, 2, 3, 7)),
                           'amount': rng.randint(-600, 900), 'turn': rng.choice((-1, 1, 2, 3, 5))
                           if kind == 'turn' else rng.choice((0, 1, 2, 3)),
                           'denominator': rng.choice((1, 2, 3)), 'unit': rng.choice((3, 4)),
                           'technology': rng.choice((10, 20)), 'who': rng.choice((ANYBODY, 1, 2)),
                           'whom': rng.choice((ANYBODY, 1, 2, 3))})
            if kind in ('killed', 'technology'):
                events[-1]['receiver'] = rng.choice((ATTACKER, DEFENDER, 1)) if kind == 'killed' else DEFENDER
        steps = []
        for turn in range(1, 5):
            for kind in KIND:
                drawing = sum(e['kind'] == 'random' and e['denominator'] > 1 for e in events)
                args = (rng.choice((3, 4)), rng.choice((1, 2, 3)), rng.choice((1, 2, 3))) if kind == 'killed' else \
                    () if kind in ('loaded', 'technology') else (turn,)
                if any(e['kind'] == kind for e in events):
                    steps.append((kind, args, tuple(rng.randrange(32768) for _ in range(drawing))
                                  if kind == 'random' else ()))
        alive = rng.choice((0xfe, 0x0e, 0x06))
        yield ('generated %d' % number, events, steps, alive,
               tuple((c, t) for c in (1, 2, 3) for t in (10, 20) if rng.randint(0, 1)))


def tot_only():
    """Inputs MGE has no field for: the row carries ToT's observation alone."""
    yield ('@AND of two turn events consumes both halves',
           [{'kind': 'turn', 'turn': -1, 'once': 1, 'receiver': 1, 'amount': 50, 'modifier': TOT_ONLY['and_first']},
            {'kind': 'turn', 'turn': 5, 'once': 1, 'receiver': 1, 'amount': 50, 'modifier': TOT_ONLY['and_second']}],
           [('turn', (4,), ()), ('turn', (5,), ()), ('turn', (5,), ())])
    yield ('Continuous fires after its turn, once',
           [{'kind': 'turn', 'turn': 5, 'once': 1, 'receiver': 1, 'amount': 50, 'modifier': TOT_ONLY['continuous']},
            {'kind': 'turn', 'turn': 5, 'receiver': 2, 'amount': 7, 'modifier': TOT_ONLY['continuous']}],
           [('turn', (t,), ()) for t in (4, 7, 8)])


def experiment(pair):
    aligned = {name: pair.align(*entries, name) for name, entries in ROUTINES.items()}
    layouts = {n.label: Layout(pair, n) for n in (pair.tot, pair.mge)}
    rows = []

    def add(name, events, steps, alive=0xfe, knowing=(), both=True):
        shown = [(args[0] if kind in ('turn', 'interval', 'random') else None, kind,
                  args[1] if kind == 'killed' else None,
                  {'arguments': list(args), 'draws': list(draws),
                   **({'events': events, 'living': alive, 'knowing': [list(k) for k in knowing]} if i == 0 else {})})
                 for i, (kind, args, draws) in enumerate(steps)]
        rows.extend(case.sequence_rows(
            name, shown, pair,
            lambda n: play(layouts[n.label], events, steps, alive, knowing) if both or n is pair.tot else None,
            specification=specification(events, steps, alive, knowing) if both else None,
            engine=engine(events, steps, alive, knowing) if both or 'Continuous' in name else None))
    for one in scenarios():
        add(*one)
    for name, events, steps in tot_only():
        add(name, events, steps, both=False)
    head = {
        'case': 'S02-event-once',
        'command': 'python3 tools/edition_event_once_check.py --check '
                   'docs/evidence/editions/case-S02-event-once.json',
        'rule': {'specification': 'S02 §7, §8', 'engine': 'crates/engine/src/events.rs',
                 'issues': [778, 779, 782]},
        'profile': {'mode': 'single player', 'patched': False},
        'executables': case.executables(pair),
        'routines': {**{k: pairing.summary(v) for k, v in aligned.items()},
                     'layout': {label: {'offsets': {k: hex(v) for k, v in lay.offset.items()},
                                        'consumed_mark': hex(lay.consumed), 'civ_stride': lay.stride}
                                for label, lay in layouts.items()}},
        'initial_state': 'the mapped executable, an event list built in memory, seven treasuries of 1,000, '
                         'the living civs and the advances each context names',
        'supplied_inputs': 'the events, the checker arguments and the values rand() returns',
        'substitutions': ['rand() returns the supplied draws; a draw left over or missing refuses the context'],
        'observation_boundary': 'the return of one checker call; consumed_when_action_began is read as ChangeMoney starts',
        'bounds': 'six triggers and the ChangeMoney action with whole-number inputs both records can hold; no parser, '
                  'file, dialog, network, delay or other action',
        'unknown': ['the order of the passes in a real turn of MGE (read, not run)',
                    'whether MGE keeps the consumed mark over save and load (ToT: docs/evidence/import-event-state.json)',
                    'an action that fires the same event again before it returns',
                    'either game observed in play']}
    return case.build(head, rows, FIELDS)


if __name__ == '__main__':
    sys.exit(case.probe_main(experiment, __doc__))
