"""No game files. Exercise the same dispatch used by the socket prompt."""
import copy
import json
import random
import unittest

import advisor
from hand import Prompt
from test_tactics import board


class Advice(unittest.TestCase):
    def setUp(self):
        p = self.p = Prompt.__new__(Prompt)
        p.__dict__.update(vars(board()))
        p.out, p.orders, p.messages, p.civ = [], [], [], 1
        p.state['civ'] = dict(gold=80)
        p.state['cities'][0].update(price=60, tax=10, upkeep=3)
        p.hello['scenario']['thresholds'] = dict(marginal_victory=3, protagonist=1)
        p.memory = advisor.Memory()
        p.memory.observe(advisor.View(p))
        p.write = lambda *_: self.fail('unexpected order')

    def test_combat_difficulty_steps(self):
        for level, incoming, attack in [(0, 0.5, 32), (1, 0.5, 16), (2, 1, 16)]:
            self.p.hello['difficulty'] = level
            conditions = self.data('conditions')
            self.assertEqual(conditions['incoming_attack_factor'], incoming)
            self.assertEqual(self.data('odds 4 Other')['attack'], attack)

    def test_pure_queries(self):
        p = self.p
        snapshot = copy.deepcopy(vars(p))
        rng = random.getstate()
        for name in sorted(advisor.COMMANDS - advisor.tactics.COMMANDS):
            a = p.run('json ' + name)
            self.assertEqual(a, p.run('json ' + name))
            self.assertEqual(json.loads(a)['command'], name)
        self.assertIn('hold through deadline', p.line('report'))
        self.assertEqual(random.getstate(), rng)
        self.assertEqual(vars(p.memory), vars(snapshot.pop('memory')))
        self.assertEqual({k:v for k,v in vars(p).items() if k != 'memory'}, snapshot)
        p.hidden = [dict(index=90, name='private')]
        a = p.run('json report')
        p.hidden.clear()
        self.assertEqual(a, p.run('json report'))

    def test_lost_razed_and_protagonist(self):
        p = self.p
        self.assertEqual(self.data('objectives')[0]['score_if_lost'], 0)
        p.state['cities'].clear()
        p.state['turn'] += 1
        p.memory.observe(p)
        self.assertEqual(self.data('objectives')[0]['status'], 'lost')
        self.assertEqual(self.data('victory')['required'], 3)
        p.memory.observe(p, 'move', dict(to=[0,0]), dict(outcome='occupied 1 1'))
        self.assertEqual(self.data('victory')['available_upper_bound'], 0)
        p.hello['scenario']['thresholds']['protagonist'] = 3
        self.assertIsNone(self.data('victory')['required'])

    def data(self, cmd):
        return json.loads(self.p.line('json ' + cmd))['data']

    def test_last_seen_and_load_reset(self):
        p = self.p
        p.state['seen_units'].clear()
        p.state['turn'] = 3
        p.memory.observe(p)
        self.assertEqual(self.data('enemies')[0]['seen_turn'], 1)
        self.assertEqual(self.data('enemies')[0]['status'], 'last seen')
        self.assertEqual(self.data('threats'), [])
        self.assertEqual(len(self.data('history')['turns']), 2)
        self.assertTrue(self.data('report')['last_seen_risk'])
        restored = advisor.Memory()
        restored.restore(p, json.loads(json.dumps(p.memory.snapshot())))
        p.memory = restored
        self.assertEqual(self.data('enemies')[0]['seen_turn'], 1)
        p.state['turn'] = 5
        p.memory.observe(p)
        self.assertFalse(self.data('report')['last_seen_risk'])

    def test_city_specific_road_threat(self):
        p = self.p
        for square in p.squares.values():
            square[5] = 0x10
        row, = self.data('threats Home')[0]['estimates']
        self.assertEqual(row['full_moves_plain_estimate'], 4)
        self.assertEqual(row['known_land_moves_estimate'], 2)
        self.assertIn('error', json.loads(p.run('json incite 2 3')))
        self.assertIn('error', json.loads(p.run('json route 999 Home')))

    def test_budget_and_quotes(self):
        p = self.p
        self.assertEqual(self.data('economy')['projected_5_turns'], 115)
        self.assertIsNone(self.data('incite-info Other')['cities'][0]['last_quote'])
        o = dict(action='price', city=2, unit=2)
        r = dict(ok=True, price=45)
        p.apply(o, r)
        p.memory.observe(p, 'price', o, r)
        self.assertEqual(self.data('diplomats')[0]['index'], 2)
        self.assertEqual(self.data('missions')['cities'][0]['after_quote_and_reserve'], -25)

    def test_fresh_loss_sites(self):
        p = self.p
        p.memory.observe(p, 'move', dict(to=[4,0]), dict(won=False))
        self.assertEqual(self.data('losses'), [])
        p.memory.observe(p, messages=[dict(section='ATTACKED', x=4, y=0, lost=['Guard'])])
        self.assertEqual(self.data('report')['repeated_losses'][0]['losses'], 2)
        p.state['turn'] += 10
        self.assertEqual(self.data('losses'), [])

    def test_stalled(self):
        p = self.p
        for _ in range(2):
            p.memory.observe(p, 'goto', dict(unit=2,to=[2,0]), dict(ok=True))
        self.assertEqual(self.data('checklist')['repeated_no_progress'], [2])
        p.state['units'][1]['x'] += 2
        p.memory.observe(p)
        self.assertEqual(self.data('checklist')['repeated_no_progress'], [])
