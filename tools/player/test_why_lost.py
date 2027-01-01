"""The page of facts, on a made-up game of four turns."""
import unittest

import why_lost

KINDS = [{"name": "Settlers", "attack": 0, "defense": 1, "domain": 0, "role": 5}, {"name": "Legion", "attack": 4, "defense": 2, "domain": 0, "role": 0}]


def board(turn, owners, points, units, **more):
    cities = [[slot, owner, 10 * slot, 10, 3, 1] for slot, owner in enumerate(owners)]
    return {"turn": turn, "points": points, "gold": [0, 50, 70] + [0] * 5, "cities": cities, "units": units, "taken": [], "fights": [], "pacts": [], **more}


def game():
    legion, guard = [7, 1, 1, 0, 10, 0], [8, 1, 1, 10, 10, 1]
    at = lambda *units: [list(u) for u in units]
    head = {"lineup": "original-units-1", "seed": 5, "width": 60, "flat": True, "civs": [[1, "Reds"], [2, "Blues"]], "kinds": KINDS,
            "cities": [[0, "Home"], [1, "Gate"], [2, "Far"], [3, "Port"]], "objectives": [[1, 3], [2, 1], [3, 1]], "difficulty": 3, "barbarian_level": 0,
            "thresholds": {"decisive_victory": 9, "marginal_victory": 4, "marginal_defeat": 2, "decisive_defeat": 1, "protagonist": None},
            "bonds": [[None] * 8, [None, None, "Peace"] + [None] * 5] + [[None] * 8] * 6, "begins": board(1, [1, 1, 2, 2], [0, 3, 2] + [0] * 5, at(legion, guard))}
    return [head,
            board(2, [1, 1, 2, 2], [0, 3, 2] + [0] * 5, at(legion, guard), pacts=[[2, 1, "War"]]),
            board(3, [1, 2, 2, 2], [0, 0, 5] + [0] * 5, at(legion), fights=[[2, 1, 1, 1, 10, 10, True, 1], [1, 1, 2, 1, 20, 10, False, 0]]),
            {"deadline": 3, "verdicts": [None, [0, "Decisive Defeat"], [5, "Marginal Victory"]] + [None] * 5}]


class WhyLost(unittest.TestCase):
    def test_what_was_lost_and_what_was_never_tried(self):
        g = why_lost.Game(game(), 1)
        self.assertEqual(list(g.losses()), [(1, 3, 2, 1)])
        self.assertEqual((g.attacks(2), g.attacks(3)), ([(3, False)], []))
        self.assertEqual(g.war()[2], [(1, "Peace"), (2, "War")])
        page = "\n".join(why_lost.page([g]))
        self.assertIn("0 points, Decisive Defeat, 4 short of a victory; at best 3 on turn 1", page)
        self.assertIn("3 (Blues, 1); 0 of 1", page)
        self.assertIn("Lost with one land unit or none in it: Gate.", page)
        self.assertIn("Never attacked and never ours: Port (1 point, 10 from ours, Blues).", page)

    def test_it_says_whose_objectives_decide_and_what_then_is_a_win(self):
        lines = game()
        lines[0]["thresholds"]["protagonist"] = 2
        page = "\n".join(why_lost.page([why_lost.Game(lines, 1)]))
        self.assertIn("Reds is not the side whose objectives decide. Those of Blues (civ 2) decide for everybody", page)
        self.assertIn("Blues must have 2 points or fewer (a marginal victory for Reds), or 1 or fewer", page)
        self.assertIn("they begin with 2 and had 5 at the end", page)
        self.assertIn("For Blues a marginal victory needs 4 points", page)

    def test_wonders_that_count_are_told(self):
        lines = game()
        self.assertNotIn("WONDERS", "\n".join(why_lost.page([why_lost.Game(lines, 1)])))
        lines[0].update(wonders_count=True, wonders=[[0, 2], [2, 1]])
        self.assertIn("3 stand as it begins, 2 of them ours", "\n".join(why_lost.page([why_lost.Game(lines, 1)])))

    def test_trouble_at_home_names_its_fixes(self):
        """Form 2: a town in disorder, one that starves, a legion gone with its home town, one disbanded, and a blow at bad odds."""
        lines = game()
        for k in lines[0]["kinds"]:
            k.update(hp=1, firepower=1)
        strong = {"name": "Phalanx", "attack": 1, "defense": 9, "domain": 0, "role": 1, "hp": 1, "firepower": 1}
        lines[0]["kinds"] = lines[0]["kinds"] + [strong]
        lines[0]["begins"]["units"] = [[2, 1, 1, 4, 10, 0, 1], [2, 1, 1, 0, 10, 1, 0], [2, 1, 1, 2, 10, 2, 0]]
        for b in [lines[0]["begins"], *lines[1:3]]:
            b["cities"] = [[*c, 1, -3, -1] for c in b["cities"]]
            b.setdefault("gone", [])
        lines[1].update(units=[[2, 1, 1, 4, 10, 0, 1], [2, 1, 1, 2, 10, 2, 0]], gone=[[1, 1, 0, 10, None]], fights=[])
        lines[2].update(units=[], gone=[[1, 1, 4, 10, None], [1, 1, 2, 10, None]], fights=[[1, 1, 2, 2, 20, 10, False, 0]])
        g = why_lost.Game(lines, 1)
        self.assertEqual(g.troubled(), [(2, 2, 2), (2, 2, 2), (1, 1, 1)])
        self.assertEqual(g.blows(), [1, 1, 1, 1])
        self.assertEqual(g.vanished(), (1, 1, 0))     # the third fell in the blow
        page = "\n".join(why_lost.page([g]))
        self.assertIn("Towns in disorder: 1.7 each turn", page)
        self.assertRegex(page, "try: guard_objectives, .*calm_cities, brake_growth")

    def test_a_soldier_is_idle_after_ten_turns_and_a_settler_never(self):
        g = why_lost.Game(game(), 1)
        g.boards = [{**g.boards[0], "units": [[7, 1, 1, 0, 10, 0], [7, 1, 0, 0, 10, 1]]}] * 12
        self.assertEqual([sum(c.values()) for c, _ in g.idle()], [0] * 10 + [1, 1])
        self.assertEqual(g.idle()[0][1], 1)

    def test_the_way_round_the_world_counts_where_there_is_one(self):
        g = why_lost.Game(game(), 1)
        self.assertEqual(g.apart((0, 0), (50, 0)), 25)
        g.head["flat"] = False
        self.assertEqual(g.apart((0, 0), (50, 0)), 5)


if __name__ == "__main__":
    unittest.main()
