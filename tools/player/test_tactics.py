"""Small seat projections only. Run python3 -m unittest discover -s tools/player -p test_tactics.py."""
import copy
import json
import random
import unittest
from types import SimpleNamespace

from tactics import COMMANDS, query


def board():
    kind = dict(attack=2, defense=2, flags=0, role=1, domain=0, move=3, hold=0, firepower=1, name="Guard")
    kinds = {1: kind, 2: dict(kind, role=6, attack=0), 3: dict(kind, domain=2, hold=3)}
    squares = {(2*i+y%2, y): [2*i+y%2, y, 10 if y == 2 else 0, 0, 0, 0]
               for y in range(3) for i in range(5)}
    hello = dict(map=dict(height=3), terrain=[dict(defense=2, move_cost=1) for _ in range(11)],
                 scenario=dict(objectives=[dict(x=0, y=0, points=3)], last_turn=40))
    u = dict(x=0, y=0, index=1, moves_left=3, type=1, hp=10, hp_most=10, veteran=False)
    state = dict(turn=1, others=[], cities=[dict(name="Home", index=1, x=0, y=0)],
                 seen_cities=[dict(name="Other", index=2, x=8, y=0, owner=3, walled=True)],
                 units=[u, dict(u, type=2, index=2), dict(u, type=3, index=3, y=2),
                        dict(u, index=4, x=6)],
                 seen_units=[dict(u, index=5, x=8, owner=3)])
    return SimpleNamespace(hello=hello, state=state, width=10, flat=True, parts=3, squares=squares, kinds=kinds)


class Tactics(unittest.TestCase):
    def setUp(self):
        self.p = board()

    def ask(self, line):
        command, *args = line.split()
        return query(self.p, command, args)

    def test_pure(self):
        old = copy.deepcopy(self.p)
        rng = random.getstate()
        for cmd in sorted(COMMANDS):
            args = {"distance": "1 2", "reach": "4", "route": "1 2", "eta": "1 2",
                    "combat": "4 2", "odds": "4 2"}
            own = ("defence", "reinforce", "counterattack")
            line = cmd + " " + args.get(cmd, "Home" if cmd in own else "Other")
            self.assertEqual(json.dumps(self.ask(line)), json.dumps(self.ask(line)))
        self.assertEqual(random.getstate(), rng)
        self.assertEqual(old, self.p)

    def test_observed_only(self):
        self.p.state["seen_units"].clear()
        self.assertIsNone(self.ask("combat 4 Other")["win_estimate"])
        self.assertIsNone(self.ask("assault Other")["clear_visible_estimate"])
        self.assertEqual(self.ask("garrisons")[0]["threats"], [])
        del self.p.squares[8, 0]
        self.assertIsNone(self.ask("route 4 Other")["route"])

    def test_garrisons(self):
        self.p.state["units"][2]["y"] = 0
        g = self.ask("defence Home")
        self.assertEqual(g["defenders"], [1])
        self.assertEqual(g["other"], [2, 3])
        self.assertEqual(g["short"], 2)
        self.assertNotIn(1, [r["unit"] for r in self.ask("reinforce Home")])
        self.assertEqual(self.ask("reinforce Home")[0]["turns_estimate"], 2)

    def test_one_round(self):
        # 16 x 16 rolls, strictly greater wins. 120 pairs favour attacker.
        self.p.state["seen_cities"].clear()
        self.p.state["seen_units"][0]["hp"] = self.p.state["units"][3]["hp"] = 1
        duel = self.ask("odds 4 8,0")
        self.assertAlmostEqual(duel["win_estimate"], 120/256, delta=0.00005)
        self.assertEqual(duel["mean_hp_if_won"], 1)
        self.assertEqual(duel["mean_hp_lost"], 0.53)

    def test_walls_veterans_and_partial_movement(self):
        baseline = self.ask("odds 4 Other")
        self.p.state["seen_cities"][0]["walled"] = False
        self.assertGreater(self.ask("odds 4 Other")["win_estimate"], baseline["win_estimate"])
        self.p.state["units"][3].update(veteran=True, moves_left=1)
        self.assertEqual(self.ask("odds 4 Other")["attack"], 8)

    def test_rail_road_and_domain(self):
        self.p.squares[0, 0][5] = self.p.squares[2, 0][5] = 0x30
        self.p.squares[4, 0][5] = 0x10
        self.assertEqual(self.ask("route 1 4,0")["route"]["fragments"], 1)
        self.assertIsNone(self.ask("route 3 2,0")["route"])
        self.assertIsNone(self.ask("route 1 2,2")["route"])
        self.assertEqual(self.ask("landing Other")["ships"][0]["capacity"], 3)
        self.p.flat = False
        self.assertEqual(self.ask("distance 1 Other")["straight_steps"], 1)

    def test_zones_respect_allies_and_exempt_units(self):
        self.p.state["seen_units"][0].update(x=3, y=1)
        self.p.state["units"][0].update(x=2)
        self.assertNotIn((4, 0), self.ask("reach 1")["tiles"])
        self.p.kinds[1]["flags"] = 2
        self.assertIn((4, 0), self.ask("reach 1")["tiles"])
        self.p.kinds[1]["flags"] = 0
        self.p.state["others"].append(dict(civ=3, relation="Alliance"))
        self.assertIn((4, 0), self.ask("reach 1")["tiles"])


class Wonders(unittest.TestCase):
    def test_a_town_is_worth_its_wonders_where_they_count(self):
        from tactics import View
        from test_fixes import Board
        b = Board()
        b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=12, y=4, size=3, walled=False)]
        plain = dict(View(b).points)
        b.state["wonders"] = [dict(wonder=39, **{"in": dict(index=7, city="Far", owner=2)}), dict(wonder=40, **{"in": dict(index=2, city="Kish", owner=1)}),
                              dict(wonder=41, **{"in": None}), dict(wonder=42, **{"in": dict(index=99, city="Unseen", owner=3)})]
        self.assertEqual(View(b).points, {**plain, (12, 4): 1, (8, 4): plain[8, 4] + 1})
