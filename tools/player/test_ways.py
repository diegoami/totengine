"""Run with python3 -m unittest discover -s tools/player -p 'test_ways.py'.

The search for ways remembers what a step costs. It must answer as the plain one does, whatever changes in between.
"""
import copy
import random
import unittest

from skills import AIR, LAND, OCEAN, SEA, Player

WIDTH, HEIGHT = 24, 14


class Paper(Player):
    """A player on a map of paper."""

    def __init__(self, dice, flat):
        from skills import Roads
        self.dice, self.flat, self.width, self.parts = dice, flat, WIDTH, 3
        self.roads, self.blocked, self.squares = Roads(), set(), {}
        ground = lambda i: {"move_cost": 1 + i % 3, "defense": 2, "closed": i == 9}
        self.hello = {"map": {"height": HEIGHT}, "terrain": [ground(i) for i in range(16)], "ways": {"road": 1, "rail": 0, "river": 1}}
        for y in range(HEIGHT):
            for x in range(y % 2, WIDTH, 2):
                if dice.random() < 0.95:  # the others nobody has seen
                    self.squares[x, y] = self.row((x, y))
        places = list(self.squares)
        some = lambda n: [{"index": i, "id": i, "x": p[0], "y": p[1], "type": 0} for i, p in enumerate(dice.sample(places, n))]
        self.state = {"turn": 1, "cities": some(6), "seen_cities": some(5), "seen_units": some(9), "units": some(8)}
        self.kinds = {0: {"domain": LAND, "flags": 0}}

    def row(self, p):
        t = self.dice.choice((OCEAN, OCEAN, 1, 2, 3, 4, 9))
        return [p[0], p[1], t, 0, self.dice.random() < 0.2, self.dice.choice((0, 0, 0, 0x10, 0x10, 0x30, 0x42))]


class Ways(unittest.TestCase):
    def ask(self, p, dice):
        places = list(p.squares)
        for _ in range(12):
            domain, start = dice.choice((LAND, LAND, SEA, SEA, AIR)), dice.choice(places)
            most = dice.choice((10 ** 6, 10 ** 6, 0, 1, 2, 3, 7, 12))
            goal = dice.choice((None, None, dice.choice(places), dice.choice(p.around(start))))
            foes = {p.at(u) for u in p.state["seen_units"] + p.state["seen_cities"]}
            through = dice.random() < 0.3
            if through:
                foes = {p.at(c) for c in p.state["seen_cities"]}
            quick = p.field(domain, start, most, goal, through)
            plain = p.plain_field(domain, start, most, goal, foes)
            self.assertEqual(quick, plain, (domain, start, most, goal))

    def test_it_answers_as_the_plain_search(self):
        for seed in range(60):
            dice = random.Random(seed)
            p = Paper(dice, flat=seed % 2 == 0)
            self.ask(p, dice)
            # An order has changed some squares in place.
            rows = [p.row(q) for q in dice.sample(list(p.squares), 5)]
            p.apply({"action": "sentry"}, {"squares": rows})
            self.ask(p, dice)
            # A whole new board, some of it other.
            p.squares = {q: p.row(q) if dice.random() < 0.05 else list(s) for q, s in p.squares.items()}
            p.blocked = set(dice.sample(list(p.squares), 6))
            self.ask(p, dice)
            # A square is seen for the first time.
            p.squares = {**p.squares, **{q: p.row(q) for q in ((0, 0), (2, 0), (3, 1)) if q not in p.squares}}
            self.ask(p, dice)
            # A board on which some are missing.
            gone = set(dice.sample(list(p.squares), 4))
            p.squares = {q: s for q, s in p.squares.items() if q not in gone}
            self.ask(p, dice)
            # Other rules.
            p.hello["ways"] = {"road": 2, "rail": None, "river": None}
            p.hello["move_fragments"], p.hello["unit_types"] = 3, [{"id": 0, "domain": LAND, "flags": 0}]
            p.learn()
            self.ask(p, dice)

    def test_a_copy_of_the_programs_memory_leaves_it_out(self):
        p = Paper(random.Random(1), flat=True)
        p.field(LAND, next(iter(p.squares)))
        self.assertTrue(p.roads.squares)
        self.assertIsNone(copy.deepcopy(p.roads).squares)


if __name__ == "__main__":
    unittest.main()
