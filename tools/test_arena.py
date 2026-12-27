#!/usr/bin/env python3
"""The arena's counting, on games made up here."""
import argparse
import contextlib
import io
import json
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

import arena


def game(seed, one, two, lineup="original-units-1", verdict=4, protagonist=0):
    end = [0, one, two, 0, 0, 0, 0, 0]
    return {
        "lineup": lineup, "seed": seed, "protagonist": protagonist, "rounds": 20, "deadline": 20, "start": [0, 10, 5, 0, 0, 0, 0, 0],
        "start_cities": [0, 8, 4, 0, 0, 0, 0, 0], "end": end, "end_cities": [0, one, two, 0, 0, 0, 0, 0],
        "verdict": [None, verdict, 4 - verdict] + [None] * 5, "last_living": [0, 20, 20, 0, 0, 0, 0, 0],
        "way": [[0, 14, 5, 0, 0, 0, 0, 0]], "gaps": 0, "seconds": 1.0,
    }


class Arena(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)

    def file(self, name, games):
        path = self.folder / name
        path.write_text("".join(json.dumps(g) + "\n" for g in games))
        return str(path)

    def said(self, what, **args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            what(SimpleNamespace(names="1=Reds,2=Blues", **args))
        return out.getvalue()

    def test_seeds(self):
        self.assertEqual(arena.seeds_of("1-3,7"), [1, 2, 3, 7])

    def test_a_table_counts_a_civs_games(self):
        path = self.file("a", [game(1, 4, 9, verdict=0), game(2, 8, 0, verdict=2), game(3, 12, 1)])
        text = self.said(arena.table, files=[path])
        self.assertIn("| Reds | 10 | 8 | 6 to 10 | 4 to 12 | 8 to 8 | 0 | 1, 1, 1 |", text)
        self.assertIn("| Blues | 5 | 1 | 0.5 to 5 | 0 to 9 | 4 to 1 | 1 | 1, 1, 1 |", text)
        self.assertNotIn("civ 3", text)
        self.assertIn("No reads of anything unwritten", text)

    def test_a_protagonists_verdict_is_its_own(self):
        text = self.said(arena.table, files=[self.file("a", [game(1, 4, 9, protagonist=1)])])
        self.assertIn("| 0 | 0, 0, 1 |", text)
        self.assertIn("| Blues | 5 | 9 | 9 to 9 | 9 to 9 | 4 to 9 | 0 |  |", text)

    def test_the_same_games_differ_in_nothing(self):
        games = {s: game(s, s, 5) for s in range(1, 9)}
        c = arena.compared(games, games, 1)
        self.assertEqual((c["mean"], c["better"], c["worse"], c["p"]), (0, 0, 0, 1))
        self.assertEqual(arena.sure(c["p"]), "not shown")

    def test_a_steady_difference_is_sure_and_goes_by_pairs(self):
        a = {s: game(s, 10 * s, 5) for s in range(1, 11)}
        b = {s: game(s, 10 * s + 3, 5) for s in range(1, 13)}
        c = arena.compared(a, b, 1)
        # Ten pairs, all one way: 2 of the 1024 ways to turn them are as far.
        self.assertEqual((c["pairs"], c["mean"], c["better"]), (10, 3, 10))
        self.assertAlmostEqual(c["p"], 2 / 1024)
        self.assertEqual((c["interval"], arena.sure(c["p"])), ((3, 3), "sure"))

    def test_chance_is_exact_for_few_pairs(self):
        self.assertAlmostEqual(arena.flips([1, 2, -1]), 0.75)
        self.assertLess(abs(arena.flips([1] * 5 + [-1] * 13) - 0.096), 0.01)

    def test_a_comparison_wants_games_in_common(self):
        a, b = self.file("a", [game(1, 1, 1)]), self.file("b", [game(2, 1, 1)])
        with self.assertRaises(SystemExit):
            self.said(arena.compare, a=a, b=b)

    def test_games_worth_watching(self):
        games = [game(1, 9, 2), game(2, 8, 7), game(3, 10, 1), game(4, 9, 12)]
        text = self.said(arena.watch, file=self.file("a", games), seat=1)
        self.assertIn("| 4 | Blues (not the usual one) | 3 |", text)
        self.assertIn("Closest: 2, 4, 1.", text)
        # 10 to 14 to 9: up and down by eight more than the one it lost.
        self.assertIn("| 1 | Reds | 7 | +0 | 8 |", text)

    def test_the_report_of_a_bench(self):
        (self.folder / "engine").write_text("tree 0123456789abcdef")
        for name, points in (("original", 20), ("odd-own-7", 10)):
            games = [game(s, s, points + s) for s in range(1, 9)]
            for g in games:
                g["protagonist"], g["end"][7], g["start_cities"][7] = 7, points + g["seed"], 3
                g["verdict"][7] = 1
            self.file(f"fall-7.{name}.jsonl", games)
        text = self.said(arena.report, out=self.folder)
        self.assertIn("Engine commit `0123456789ab`; 16 games, at least 8", text)
        self.assertIn("| Huns | 0 | 24.5 |", text)
        self.assertIn("| 8, 0, 0 |", text)
        self.assertIn("| Huns | 24.5 | 14.5 | -10.0 | -10.0 to -10.0 | 0, 8 | 0.008 | sure |", text)
        self.assertIn("`FallRome/SCN/ROMFALL_HUN.scn`, Huns", text)
        self.assertNotIn("Bronze", text)

    def test_the_bench_has_every_odd_seat(self):
        seats = [s for key, _, _, s in arena.BENCH if key.startswith("fall-")]
        self.assertEqual(seats, [[c] for c in range(1, 8)])
        names = dict(arena.line_ups([3]))
        self.assertEqual(names["odd-original-3"], "builtin-1,3=original-units-1")
        self.assertEqual(sum(1 for _, _, _, s in arena.BENCH for _ in arena.line_ups(s)), 50)

    def test_the_first_pass_is_the_core_and_nothing_is_left_out(self):
        jobs = list(arena.passes(list(range(1, 13))))
        games = [(key, name, seed) for key, _, name, _, seeds in jobs for seed in seeds]
        self.assertEqual((len(games), len(set(games))), (600, 600))
        first = {(key, name) for key, name, _ in games[:180]}
        self.assertEqual(len(first), 30)
        self.assertEqual({s for *_, s in games[:180]}, set(range(1, 7)))
        self.assertIn(("bronze", "own"), first)
        self.assertIn(("fall-7", "odd-original-7"), first)
        self.assertEqual(len(list(arena.passes([1], "fall-7"))), 4)

    def test_a_file_holds_one_line_up_and_a_seed_once(self):
        for games in ([game(1, 1, 1), game(1, 1, 1)], [game(1, 1, 1), game(2, 1, 1, "builtin-1")]):
            with self.assertRaises(SystemExit):
                arena.load(self.file("a", games))

    def test_a_small_chance_is_not_shown_as_nothing(self):
        self.assertEqual([arena.chance(p) for p in (1.0, 0.001, 2 / 4096, 0.0)], ["1.000", "0.001", "under 0.001", "under 0.001"])

    def test_a_sheet_comes_after_the_jobs(self):
        words = dict(binary="arena", scenario="x.scn", lineup="character-1")
        plain = arena.command(argparse.Namespace(**words, jobs=None), [1, 3])
        self.assertEqual(plain, ["arena", "x.scn", "character-1", "1,3"])
        self.assertEqual(arena.command(argparse.Namespace(**words, jobs=2, characters=None), [1])[4:], ["2"])
        both = arena.command(argparse.Namespace(**words, jobs=None, characters="s.txt"), [1])
        self.assertEqual((both[4].isdigit(), both[5:]), (True, ["s.txt"]))


if __name__ == "__main__":
    unittest.main()
