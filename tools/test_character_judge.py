#!/usr/bin/env python3
"""The judge of characters and the one command for the guide, on games made up here."""
import tempfile
import unittest
from pathlib import Path

import character_judge as judge
import guide_again as again


def game(points, verdict=3, **more):
    return {"end": [0] * 6 + [points, 0], "verdict": [verdict] * 8, "end_cities": [1] * 8, "deadline": 50, **more}


class JudgeTests(unittest.TestCase):
    def test_chance_counts_every_way(self):
        self.assertEqual(judge.chance([1, 1, 1]), 2 / 8)
        self.assertEqual(judge.chance([3, -3]), 1)
        self.assertEqual(judge.chance([0, 0]), 1)
        self.assertEqual(judge.chance([5] * 40), 2 / 2**40)

    def test_won_by_verdict_by_conquest_and_by_the_authors_ending(self):
        self.assertTrue(judge.won(game(1, 1), 6))
        self.assertFalse(judge.won(game(1, 2), 6))
        alone = game(1, None, end_cities=[2, 0, 0, 0, 0, 0, 3, 0])
        self.assertTrue(judge.won(alone, 6))
        self.assertFalse(judge.won(alone, 5))
        self.assertFalse(judge.won(game(1, None), 6))
        taken = game(1, None, event=True, owners=[6, 1, 6])
        self.assertTrue(judge.won(taken, 6, "1,2,3"))
        self.assertFalse(judge.won({**taken, "event": False}, 6, "1,2,3"))
        self.assertFalse(judge.won({**taken, "owners": [6, 6, 1]}, 6, "1,2,3"))

    def test_a_folder_belongs_to_one_commit(self):
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder) / "games"
            judge.belongs(out, "a" * 40)
            judge.belongs(out, "a" * 40)
            with self.assertRaises(SystemExit):
                judge.belongs(out, "b" * 40)

    def test_the_table_and_whose_points_count(self):
        ours, theirs = {1: game(9, 0), 2: game(4), 3: game(8, 1)}, {1: game(5), 2: game(5), 4: game(0)}
        text = "\n".join(judge.report({"character": ours, "original": theirs}, 6))
        self.assertIn("Won of 2 |", text)
        self.assertIn("| the character | 1 | 0 | 6.50 |", text)
        self.assertIn("By points: +1.50 a game, better in 1 and worse in 1 of 2", text)
        self.assertIn("Not won by the character: seeds [2]", text)
        fewer = {side: {1: {**game(0), "end": [n] * 8}} for side, n in (("character", 1), ("original", 4))}
        self.assertIn("By points: +3.00 a game", "\n".join(judge.report(fewer, 6, counts=5)))


class AgainTests(unittest.TestCase):
    def test_two_machines_have_all_scenarios_between_them(self):
        paths = list("abcde")
        halves = [again.part(paths, f"{k}/2") for k in (1, 2)]
        self.assertEqual(halves, [["a", "c", "e"], ["b", "d"]])
        self.assertEqual(again.part(paths, "1/1"), paths)

    def test_the_guides_tool_names_the_commit_it_was_counted_on(self):
        tool = again.Path(again.guide.__file__).read_text()
        new = again.said(tool, "0123456789")
        self.assertIn("they were counted on engine commit `01234567`", new)
        compile(new, "guide", "exec")
        self.assertEqual(again.said(new, "0123456789"), new)
        with self.assertRaises(SystemExit):
            again.said("nothing", "0123456789")

    def test_the_experiments_answer(self):
        rows = [("A", [1, 0, 20]), ("B", [3, 24, 24]), ("C", [6, 15, 5]), ("D", [0, 0, 0])]
        text = again.answer(rows)
        self.assertIn("wins 49 of 96 games, against 10 with the original's AI for all and 39", text)
        self.assertIn("best line-up in 1 of them. Another does as well in: B. Another does better in: C. Nobody wins in: D.", text)

    def test_the_wins_have_their_commands(self):
        data = again.json.loads(again.guide.DATA.read_text())
        text = again.wins(data)
        self.assertIn(data["commit"][:8], text)
        self.assertEqual(text.count("```bash"), sum(len(again.guide.shown(e)) for e in data["scenarios"] if e["results"] and again.guide.shown(e)[0][2]["show"]["verdict"] < 2))
        self.assertIn("- **Hannibal:**", text.partition("## No win")[2])


if __name__ == "__main__":
    unittest.main()
