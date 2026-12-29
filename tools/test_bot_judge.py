import json
import tempfile
import unittest
from pathlib import Path

import bot_judge


class Judge(unittest.TestCase):
    def test_chance_counts_every_way_to_swap(self):
        self.assertEqual(bot_judge.chance([1, 1, 1]), 2 / 8)
        self.assertEqual(bot_judge.chance([1, -1]), 1)
        self.assertEqual(bot_judge.chance([3] * 10), 2 / 1024)

    def test_of_many_games_a_sample_of_the_ways_does(self):
        few = [2, -1, 1, 0, 3, -2, 1, 1, 2, -1, 0, 1]
        exact, many = bot_judge.chance(few), bot_judge.chance(few + [0] * 13)
        self.assertAlmostEqual(exact, many, delta=0.01)
        self.assertEqual(many, bot_judge.chance(few + [0] * 13), "the same each time")
        self.assertLess(bot_judge.chance([1] * 48), 0.001)

    def test_a_seat_is_held_against_its_own_file_or_the_game_of_all(self):
        with tempfile.TemporaryDirectory() as d:
            a, b = Path(d, "a"), Path(d, "b")
            a.mkdir(), b.mkdir()
            game = lambda n: json.dumps({"seed": 5, "end": [0, n, 2 * n]})
            (a / "x.jsonl").write_text(game(1))
            (b / "x.s2.jsonl").write_text(game(4))
            self.assertEqual(bot_judge.seats(a, b), {("x", 2): {5: (2, 8)}})
            (a / "x.s2.jsonl").write_text(game(3))
            self.assertEqual(bot_judge.seats(a, b), {("x", 2): {5: (6, 8)}})

    def test_one_file_for_all_games_is_the_same(self):
        with tempfile.TemporaryDirectory() as d:
            for name, game, n in ("a", "x", 1), ("b", "x.s2", 4):
                Path(d, name).write_text(json.dumps({"game": game, "seed": 5, "end": [0, n, 2 * n]}))
            self.assertEqual(bot_judge.seats(Path(d, "a"), Path(d, "b")), {("x", 2): {5: (2, 8)}})


if __name__ == "__main__":
    unittest.main()
