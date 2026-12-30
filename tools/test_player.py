"""The plain functions of tools/player/skills.py, on a small board made by hand: no engine and no game files."""
import importlib
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "player"))
# Keep the fixture-free advisor and campaign tests in the existing player gate.
from test_advisor import Advice  # noqa: E402,F401
from test_tactics import Tactics  # noqa: E402,F401
from test_trace import Diagnostics  # noqa: E402,F401
from test_army import ArmyTest  # noqa: E402,F401
from hand import Prompt  # noqa: E402
from seat import Seat  # noqa: E402
from skills import LAND, OCEAN, SEA, Player, battle, round_chance  # noqa: E402

GRASS, HILLS = 2, 4


def board(rows):
    """A Player who sees this land: `g` grass, `h` hills, `~` water; two letters a row are two columns apart."""
    p = Player.__new__(Player)
    p.parts, p.blocked, p.flat, p.width = 3, set(), True, 2 * len(rows[0]) + 1
    costs = {GRASS: 1, HILLS: 2, OCEAN: 1}
    p.hello = {"map": {"height": len(rows)}, "terrain": [{"move_cost": costs.get(i, 1), "defense": 2} for i in range(11)]}
    kinds = {"g": GRASS, "h": HILLS, "~": OCEAN}
    p.squares = {(2 * i + y % 2, y): (2 * i + y % 2, y, kinds[c], 0, 0, 0) for y, row in enumerate(rows) for i, c in enumerate(row)}
    p.state = {"units": [], "cities": [], "seen_units": [], "seen_cities": [], "others": []}
    return p


class Odds(unittest.TestCase):
    def test_a_round_between_equals_is_nearly_even_and_strength_helps(self):
        self.assertAlmostEqual(round_chance(24, 24), 0.5, delta=0.05)
        self.assertGreater(round_chance(48, 8), 0.85)
        self.assertLess(round_chance(8, 48), 0.15)

    def test_a_battle_sharpens_the_odds_of_a_round(self):
        self.assertGreater(battle(36, 24, 10, 10), round_chance(36, 24))
        self.assertLess(battle(24, 36, 10, 10), round_chance(24, 36))

    def test_who_needs_fewer_rounds_wins_more_often(self):
        self.assertGreater(battle(24, 24, 5, 10), battle(24, 24, 10, 10))
        for a, d, wins, losses in ((8, 8, 10, 10), (48, 12, 5, 20), (12, 48, 20, 5)):
            self.assertTrue(0 <= battle(a, d, wins, losses) <= 1)


class Ways(unittest.TestCase):
    def test_the_way_goes_round_the_hills(self):
        p = board(["ggggg", "ghhgg", "ggggg"])
        way = p.way(LAND, (0, 0), (8, 0))
        self.assertEqual(way[-1], (8, 0))
        self.assertTrue(all(p.terrain(q) == GRASS for q in way))

    def test_soldiers_do_not_walk_on_water_nor_ships_on_land(self):
        p = board(["g~g", "g~g", "g~g"])
        self.assertIsNone(p.way(LAND, (0, 0), (4, 0)))
        self.assertIsNone(p.way(SEA, (2, 0), (4, 2)))

    def test_the_scenario_says_what_roads_and_railroads_cost(self):
        p = board(["ggg"])
        for x, works in ((0, 0x10), (2, 0x30), (4, 0x30)):
            p.squares[x, 0] = (x, 0, GRASS, 0, 0, works)
        self.assertEqual((p.cost(LAND, (0, 0), (2, 0)), p.cost(LAND, (2, 0), (4, 0))), (1, 0))
        p.parts, p.hello["ways"] = 15, {"road": 5, "rail": 3, "river": None}
        self.assertEqual((p.cost(LAND, (0, 0), (2, 0)), p.cost(LAND, (2, 0), (4, 0))), (5, 3))

    def test_nobody_enters_ground_that_is_closed(self):
        p = board(["ghg"])
        self.assertIsNotNone(p.way(LAND, (0, 0), (4, 0)))
        p.hello["terrain"][HILLS]["closed"] = True
        self.assertIsNone(p.way(LAND, (0, 0), (4, 0)))

    def test_another_map_has_its_own_ground_by_the_same_numbers(self):
        p = board(["ggg"])
        closed = [dict(row, closed=True, move_cost=5) if i == GRASS else row for i, row in enumerate(p.hello["terrain"])]
        p.squares |= {(x, 1024): (x, 1024, GRASS, 0, 0, 0) for x in (0, 2, 4)}
        p.hello["terrain_of_maps"] = [p.hello["terrain"], closed]
        self.assertEqual(p.way(LAND, (0, 0), (4, 0)), [(2, 0), (4, 0)])
        self.assertIsNone(p.way(LAND, (0, 1024), (4, 1024)))
        self.assertEqual(p.cost(LAND, (0, 1024), (2, 1024)), 5 * p.parts)

    def test_a_foreigner_in_the_pass_closes_it_unless_one_looks_far_ahead(self):
        p = board(["ggg"])
        p.state["seen_units"] = [{"x": 2, "y": 0}]
        self.assertNotIn((4, 0), p.field(LAND, (0, 0))[0])
        self.assertIn((4, 0), p.field(LAND, (0, 0), through=True)[0])

    def test_no_program_hides_the_table_of_the_ground(self):
        """`Seat.ground` gives the rules' row of a terrain; a number under the same name once broke every program of the war on land."""
        for name in ("ae3500", "alexander", "falklands", "fleet", "hannibal", "hannibal_road", "independence", "landwar", "purse", "rome"):
            for thing in vars(importlib.import_module(name)).values():
                if isinstance(thing, type) and issubclass(thing, Seat):
                    self.assertIs(thing.ground, Seat.ground, f"{name}.{thing.__name__}")


ENGINE = """#!{python}
import json, sys
say = lambda **m: print(json.dumps(m), flush=True)
hear = lambda: json.loads(sys.stdin.readline() or sys.exit())
board = dict(squares=[], units=[], cities=[], civ={{}})
say(type="hello", unit_types=[], move_fragments=3, map=dict(width=8, height=8, flat=True))
say(type="turn", turn=1, **board)
turn = 1
for line in sys.stdin:
    action = json.loads(line)["action"]
    if action == "end_turn":
        while True:
            say(type="question", kind="research", default=7, messages=[dict(text="found")])
            if hear().get("answer") in (7, 9):
                break
            say(type="error", error="no such advance")
        turn += 1
        say(type="result", action=action, ok=True, turn=turn)
        say(type="turn", turn=turn, **board)
    elif action == "state":
        say(type="state", turn=turn, **board)
    else:
        say(type="result", action=action, ok=True, turn=turn)
"""


class Refused(unittest.TestCase):
    """The game refuses an answer and asks again (issue 983)."""

    def seat(self, kind):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        path = os.path.join(self.folder.name, "engine")
        with open(path, "w") as f:
            f.write(ENGINE.format(python=sys.executable))
        os.chmod(path, 0o700)
        seat = kind("a scenario", 1, 1, program=path)
        self.addCleanup(seat.close)
        return seat

    def test_the_prompt_stays_in_step_and_the_record_true(self):
        class Person(Seat):
            on_question, on_refused, stubborn = Prompt.on_question, Prompt.on_refused, False
            out, replies = [], [{"answer": 11}, {"answer": 9}]
        p = self.seat(Person)
        self.assertEqual(p.act("end_turn")["turn"], 2)
        self.assertEqual(p.state["turn"], 2)
        self.assertIn("REFUSED no such advance", p.out[-1])
        # The next question has the next reply, and each order its own result.
        self.assertEqual([p.act("end_turn")["turn"], p.act("fortify")["action"]], [3, "fortify"])
        self.assertEqual([o for o in p.orders if "answer" in o], [{"answer": 7}, {"answer": 9}])

    def test_a_program_hears_of_its_wrong_answer(self):
        class Wrong(Seat):
            def on_question(self, q):
                return {"answer": 11}
        p = self.seat(Wrong)
        with self.assertRaisesRegex(ValueError, "no such advance"):
            p.act("end_turn")
        self.assertEqual(p.orders, [])


class AncientEmpiresTests(unittest.TestCase):
    def test_siege_routes_around_seen_water_and_into_unknown_land(self):
        from ae3500 import Assyria
        p = board(["g~g", "ggg"])
        p.goal = (4, 0)
        del p.squares[p.goal]
        distance = Assyria.distances(p, {(0, 0)})
        self.assertNotIn((2, 0), distance)
        self.assertEqual(distance[(0, 0)], 3 * p.parts)

    def test_early_siege_and_later_ram(self):
        from ae3500 import Assyria
        p = Assyria.__new__(Assyria)
        for choices, expected in [([41, 87], 87), ([91, 30], 91), ([91, 54], 54)]:
            q = {"ask": "research", "options": [{"id": i} for i in choices]}
            self.assertEqual(p.on_question(q), {"answer": expected})


if __name__ == "__main__":
    unittest.main()
