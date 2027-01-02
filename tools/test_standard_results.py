"""How the counts of the standard AI are put together, on made-up games."""
import json
import unittest

import standard_results as r


def game(seed, **sides):
    rows = [{"civ": int(k[1:]), "points": p, "verdict": v, "cities": [2, c], "alive": c > 0, "score": s} for k, (p, v, c, s) in sides.items()]
    return {"seed": seed, "rounds": 50, "ended": "deadline", "needed": 5, "decides": None, "barbarians": 1, "build": "x", "sides": rows}


class Counting(unittest.TestCase):
    def test_a_side_over_its_games(self):
        games = [game(1, c1=(6, 1, 9, 70), c2=(1, 0, 0, 0)), game(2, c1=(3, 2, 4, 30), c2=(4, 3, 6, 50))]
        one, two = r.side(1, games), r.side(2, games)
        self.assertEqual((one["won"], one["drawn"], one["of"], one["points"]), (1, 1, 2, [4.5, 3, 6]))
        self.assertEqual((one["cities"], one["place"], one["gone"]), ([2, 6.5], 1.5, 0))
        # Who is gone has lost, even where the verdict would say that another's defeat is theirs.
        self.assertEqual((two["won"], two["gone"]), (0, 1))

    def test_without_points_nobody_wins(self):
        s = r.side(1, [game(1, c1=(None, None, 9, 70), c2=(None, None, 3, 90))])
        self.assertEqual((s["won"], s["place"], "points" in s), (0, 2, False))

    def test_the_count_with_more_games_stays(self):
        same = lambda e: e["scenario"]
        old = [{"scenario": "a", "sides": [{"civ": 1, "of": 8}, {"civ": 2, "of": 4}]}, {"scenario": "b", "sides": [{"civ": 1, "of": 1}]}]
        new = [{"scenario": "a", "sides": [{"civ": 1, "of": 4}, {"civ": 2, "of": 4, "new": 1}, {"civ": 3, "of": 4}]}]
        got = r.merged(old, new, same)
        self.assertEqual([(e["scenario"], [s["civ"] for s in e["sides"]]) for e in got], [("a", [1]), ("b", [1]), ("a", [2, 3])])
        self.assertEqual(r.merged(got, new, same), got)

    def test_a_count_of_the_older_player_goes(self):
        same = lambda e: e["scenario"]
        old = [{"scenario": "a", "sides": [{"civ": 1, "of": 8}, {"civ": 2, "of": 8}]}]
        new = [{"scenario": "a", "governs": True, "sides": [{"civ": 1, "of": 4}]}]
        got = r.merged(old, new, same)
        self.assertEqual([[(s["civ"], s["of"]) for s in e["sides"]] for e in got], [[(2, 8)], [(1, 4)]])
        # And one of the same player with more games stays.
        old[0]["governs"] = True
        self.assertEqual(r.merged(old, new, same), old)

    def test_sides_played_apart_come_together(self):
        entry = lambda civ, of: {"scenario": "a", "sides": [{"civ": civ, "of": of}]}
        self.assertEqual([s["civ"] for s in r.together([entry(4, 4), None, entry(2, 4), entry(4, 1)])["sides"]], [4, 2])

    def test_who_is_near(self):
        near = [r.is_near({"won": won}, share) for won, share in ((1, None), (0, 0.6), (0, 0.59), (0, None))]
        self.assertEqual(near, [True, True, False, False])

    def test_the_author_ends_a_game(self):
        """The Confederates have too few points, and the author says that they have won; with other words, or another box, the points count."""
        g = game(1, c1=(2, 2, 3, 0), c5=(9, 0, 3, 0), c6=(9, 0, 3, 0))
        g["scenario"] = "x/AHD1861.scn"
        won = lambda told: [r.side(c, [{**g, "told": told}])["won"] for c in (1, 5, 6)]
        over = "Game over: scenario ENDGAME."
        self.assertEqual(won(["THE SOUTH\n^HAS WON ITS", over]), [1, 0, 1])
        self.assertEqual(won(["THE SOUTH HAS WON ITS"]), [0, 1, 1])
        self.assertEqual(won(["a raid", over, "THE SOUTH HAS WON"]), [0, 1, 1])
        self.assertEqual(won(None), [0, 1, 1])

    def test_the_page_allows_a_partner_without_a_scenario(self):
        """players.json has programs for new games too; they belong to no row here."""
        self.assertIn("# How the standard AI fares in every scenario", r.page([], {}))

    def test_a_line_for_each_side(self):
        text = r.written({"about": "x", "scenarios": [{"scenario": "é", "sides": [{"civ": 1}, {"civ": 2}]}, {"scenario": "b", "sides": []}]})
        self.assertEqual(json.loads(text)["scenarios"][0]["sides"], [{"civ": 1}, {"civ": 2}])
        self.assertEqual(len(text.splitlines()), 9)


if __name__ == "__main__":
    unittest.main()
