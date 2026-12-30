"""Run with python3 -m unittest discover -s tools/player -p test_army.py."""
from collections import Counter
import unittest

from ae_babylon import CHARIOT, HATTUSAS, NINEVEH, ROUTES
from ae_babylon_dev import Expedition
from army import Checkpoint, Column
from seat import Seat


def soldier(i, pos=(0, 0)):
    return dict(id=100 + i, index=i, x=pos[0], y=pos[1], type=CHARIOT, veteran=False,
                hp=10, hp_most=10, moves_left=3)


class ArmyTest(unittest.TestCase):
    def setUp(self):
        p = Seat.__new__(Seat)
        p.flat = True
        self.distance = p.apart
        self.column = Column([Checkpoint((0, 0), muster=2, wait=3), Checkpoint((10, 0), radius=1)])

    def test_only_ready_members_count(self):
        members = [soldier(1), soldier(2)]
        self.assertEqual(self.column.observe(1, members, self.distance, lambda u: u["index"] == 2), {})
        self.assertEqual(self.column.observe(2, members, self.distance), {1: (10, 0), 2: (10, 0)})
        self.assertEqual(self.column.observe(3, [soldier(1, (8, 0))], self.distance), {})
        self.assertIn([3, "departed", 101, 0], self.column.events)
        self.assertNotIn([3, "departed", 102, 0], self.column.events)
        self.assertIn([3, "left_roster", 102, 1], self.column.events)
        self.assertIn([3, "in_radius", 101, 1], self.column.events)

    def test_wrapped_convoy_and_changed_cargo(self):
        p = Seat.__new__(Seat)
        p.width, p.flat = 20, False
        convoy = Column([Checkpoint((0, 0), radius=1, muster=2, wait=4), Checkpoint((10, 0))])
        ships = [soldier(4, (18, 0)), soldier(5)]
        loaded = {5}
        self.assertEqual(convoy.observe(1, ships, p.apart, lambda u: u["index"] in loaded), {})
        loaded.add(4)
        self.assertEqual(convoy.observe(2, ships, p.apart, lambda u: u["index"] in loaded),
                         {4: (10, 0), 5: (10, 0)})
        self.assertFalse(any(row[1] == "departed" for row in convoy.events))

    def test_wait_and_stall(self):
        for t in range(1, 8):
            goals = self.column.observe(t, [soldier(1)], self.distance)
            self.assertEqual(goals, {1: (10, 0)} if t >= 4 else {})
        self.assertTrue(self.column.members[101].stalled)
        self.column.observe(8, [soldier(1, (2, 0))], self.distance)
        self.assertFalse(self.column.members[101].stalled)
        with self.assertRaises(ValueError):
            self.column.observe(8, [], self.distance)

    def test_reused_slot_and_changed_assignment(self):
        self.column.observe(1, [soldier(1), soldier(2)], self.distance)
        replacement = dict(soldier(1, (6, 0)), id=500)
        self.assertEqual(self.column.observe(2, [replacement], self.distance), {1: (0, 0)})
        self.assertEqual(set(self.column.members), {500})

    def test_nineveh_reserve_and_frozen_route(self):
        p = Expedition.__new__(Expedition)
        p.prepare()
        p.state = {"units": [soldier(i, NINEVEH) for i in range(9)],
                   "cities": [{"x": NINEVEH[0], "y": NINEVEH[1]}], "others": [], "seen_units": []}
        p.parts, p.flat, p.blocked = 3, True, set()
        p.kinds = {CHARIOT: dict(domain=0, role=0, attack=3, defense=2)}
        p.rule, p.began, p.sent, p.missions = {"stay": 0.6}, {}, Counter(), {}
        p.assign(290)
        self.assertEqual(len(p.goals), 6)
        self.assertEqual(set(p.goals.values()), {(103, 35)})
        self.assertEqual(ROUTES[HATTUSAS][1], (93, 25))
        p.state["units"].pop()
        p.state["units"].pop()
        p.assign(291)
        self.assertEqual(len(p.goals), 4)
