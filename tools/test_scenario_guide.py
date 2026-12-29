#!/usr/bin/env python3
"""The scenario guide's counting and its page, on scenarios made up here."""
import copy
import json
import subprocess
import unittest

import arena
import scenario_guide as guide


def fact(protagonist=1, original=None):
    return {
        "objectives": {"protagonist": protagonist, "thresholds": [20, 15, 10, 5], "total": 30},
        "original": original,
        "civs": [{"civ": 1, "name": "Ones"}, {"civ": 4, "name": "Fours"}],
    }


def game(seed, points, verdict, seconds=2.0, gaps=0):
    """`points` and `verdict` of civs 1 and 4."""
    end, ranks = [0] * 8, [4] * 8
    (end[1], end[4]), (ranks[1], ranks[4]) = points, verdict
    return {"seed": seed, "end": end, "verdict": ranks, "seconds": seconds, "gaps": gaps, "deadline": 50, "rounds": 50, "end_cities": [1] * 8}


def entry(results, **more):
    return {
        "age": "Ancient", "name": "A Tale", "edition": guide.MGE, "path": "Scenario/A TALE/tale.scn", "from": "100 B.C.", "to": "50 B.C.",
        "turn": 1, "limit": 50, "objectives": fact()["objectives"], "original": None, "civs": {"1": "Ones", "4": "Fours"},
        "results": results, "faulty": {}, **more,
    }


def result(*shows, games=3):
    return {"games": games, "faulty": 4, "seconds": 7, "civs": {
        civ: {"counts": counts, "show": {"seed": seed, "points": points, "verdict": verdict}}
        for civ, counts, seed, points, verdict in shows
    }}


class GuideTests(unittest.TestCase):
    def test_line_ups_go_by_who_decides_and_who_can_play(self):
        alone = [guide.ORIGINAL, guide.OWN]
        self.assertEqual(guide.line_ups(fact()), [*alone, "builtin-1,1=original-units-1"])
        self.assertEqual(guide.line_ups(fact(None)), [*alone, "builtin-1,1=original-units-1", "builtin-1,4=original-units-1"])
        self.assertEqual(guide.line_ups(fact(original="why not")), [guide.OWN])
        self.assertEqual(guide.line_ups({**fact(), "objectives": None}), [])
        self.assertEqual(guide.line_ups({**fact(), "objectives": {"protagonist": None, "thresholds": [0] * 4, "total": 9}}), [])
        self.assertEqual(guide.line_ups({**fact(), "objectives": {**fact()["objectives"], "total": 0}}), [])

    def test_the_game_shown_is_the_first_of_the_best_kind(self):
        games = {g["seed"]: g for g in (
            game(1, (16, 3), (1, 4)), game(2, (21, 9), (0, 3)), game(3, (29, 8), (0, 3), 4.0), game(4, (9, 12), (3, 2)))}
        row = guide.counted(games, fact(None))
        self.assertEqual((row["games"], row["seconds"]), (4, 2))
        self.assertEqual(row["civs"]["1"], {"counts": [2, 1, 0, 1, 0], "show": {"seed": 2, "points": 21, "verdict": 0}, "conquests": 0})
        self.assertEqual(row["civs"]["4"]["show"], {"seed": 4, "points": 12, "verdict": 2})
        # Without a win the most points count, not the seed.
        lost = {g["seed"]: g for g in (game(1, (6, 0), (3, 4)), game(2, (9, 0), (3, 4)))}
        self.assertEqual(guide.counted(lost, fact())["civs"], {"1": {"counts": [0, 0, 0, 2, 0], "show": {"seed": 2, "points": 9, "verdict": 3}, "conquests": 0}})

    def test_a_conquest_is_a_decisive_victory(self):
        early = {**game(3, (30, 0), (None, None)), "verdict": [None] * 8, "deadline": None, "rounds": 41}
        alone = {**early, "end_cities": [3, 9, 0, 0, 0, 0, 0, 0]}
        row = guide.counted({2: game(2, (29, 0), (0, 4)), 3: {**alone, "seed": 1}}, fact(None))["civs"]
        self.assertEqual(row["1"], {"counts": [2, 0, 0, 0, 0], "show": {"seed": 1, "points": 30, "verdict": 0, "conquest": 41}, "conquests": 1})
        self.assertEqual((row["4"]["counts"], row["4"]["conquests"]), ([0, 0, 0, 0, 2], 0))
        with self.assertRaises(SystemExit):
            guide.counted({3: early}, fact())
        text = "\n".join(guide.section(entry({guide.OWN: {"games": 2, "faulty": 0, "seconds": 1, "civs": {"1": row["1"]}}})))
        self.assertIn("**Ones: conquest of everybody after 41 turns,** with 30 points", text)
        self.assertIn("They win 2 of 2 games so, 1 of them by conquest.", text)

    def test_an_event_that_removes_everybody_has_no_winner(self):
        gone = {**game(1, (0, 0), (None, None)), "verdict": [None] * 8, "deadline": None, "rounds": 36, "end_cities": [0] * 8}
        row = guide.counted({1: gone, 2: game(2, (16, 0), (1, 4))}, fact())
        self.assertEqual((row["nobody"], row["civs"]["1"]["counts"]), (1, [0, 1, 0, 0, 1]))
        text = "\n".join(guide.section(entry({guide.OWN: row})))
        self.assertIn("count as lost for all: 1 of 2 with ToTEngine's own for all.", text)

    def test_a_game_the_author_ends_early_is_lost_where_it_is_known_to_be(self):
        path = "Scenario/Hannibal/Hannibal.scn"
        fallen = {**game(1, (17, 28), (None, None)), "verdict": [None] * 8, "deadline": None, "rounds": 80}
        games = {1: fallen, 2: game(2, (16, 0), (1, 4))}
        row = guide.counted(games, fact(), path)
        self.assertEqual((row["ended"], row["civs"]["1"]["counts"]), (1, [0, 1, 0, 0, 1]))
        with self.assertRaises(SystemExit):
            guide.counted(games, fact(), "Scenario/A TALE/tale.scn")
        # Who is left alone has won all the same.
        alone = {**fallen, "end_cities": [0, 9, 0, 0, 0, 0, 0, 0]}
        self.assertNotIn("ended", guide.counted({1: alone}, fact(), path))
        page = "\n".join(guide.section(entry({guide.OWN: row}, path=path)))
        self.assertIn("In some games Hannibal falls, and an event of the author ends the game as lost for the Ones before the last date: "
                      "1 of 2 with ToTEngine's own for all.", page)

    def test_a_scenario_that_asks_for_the_patch_is_marked(self):
        won = entry({guide.OWN: result(("1", [0, 2, 0, 1, 0], 2, 16, 1))}, name="Asks", path="FallRome/ROMFALL.scn")
        page = guide.render({"commit": None, "scenarios": [won, entry(won["results"])]})
        self.assertIn("[Asks](#asks) † | Ones |", page)
        self.assertIn("[A Tale](#a-tale) | Ones |", page)
        self.assertEqual(page.count("with `--totpp=off`"), 1)

    def test_only_sound_games_count(self):
        games = {1: game(1, (29, 3), (0, 4), gaps=7), 2: game(2, (16, 3), (1, 4)), 3: game(3, (4, 3), (4, 4))}
        row = guide.counted(games, fact())
        self.assertEqual((row["games"], row["faulty"]), (2, 1))
        self.assertEqual(row["civs"]["1"], {"counts": [0, 1, 0, 0, 1], "show": {"seed": 2, "points": 16, "verdict": 1}, "conquests": 0})

    def test_the_page_names_every_win_with_its_commands(self):
        wins = entry({guide.ORIGINAL: result(("1", [0, 0, 0, 3, 0], 2, 9, 3)),
                      "builtin-1,1=original-units-1": result(("1", [1, 1, 1, 0, 0], 5, 22, 0))})
        self.assertEqual([(line, civ) for line, civ, _ in guide.shown(wins)], [("builtin-1,1=original-units-1", "1")])
        text = "\n".join(guide.section(wins))
        for part in (
            "The objectives of the Ones decide: 15 of 30 points are a marginal victory, 20 a decisive one; 10 or fewer a marginal defeat, 5 or",
            "| the original's for the Ones, ToTEngine's own for the others | Ones | 2 | 1 | 1 | 0 | 3 | 4 | 7 s |",
            "**Ones: decisive victory** with 22 points",
            '--bin totplay -- "--watch=Scenario/A TALE/tale.scn" --seed=5 --bots=builtin-1,1=original-units-1 --follow=1',
            '--bin totdesktop -- "--watch=Scenario/A TALE/tale.scn" --seed=5',
            "100 B.C. to 50 B.C. Multiplayer Gold Edition. It goes into `Scenario/A TALE` of your Test of Time installation; [where to get it]",
        ):
            self.assertIn(part, text)
        self.assertNotIn("Nobody wins", text)

    def test_the_likeliest_win_comes_first_and_then_the_closest_contest(self):
        won = entry({guide.ORIGINAL: result(("1", [0, 1, 0, 2, 0], 2, 16, 1), ("4", [0, 0, 1, 2, 0], 1, 9, 2)),
                     guide.OWN: result(("1", [0, 3, 0, 9, 0], 3, 17, 1), ("4", [1, 0, 0, 2, 0], 8, 25, 0)),
                     "builtin-1,1=original-units-1": result(("1", [3, 0, 0, 0, 0], 1, 21, 0), ("4", [0, 2, 0, 1, 0], 6, 15, 1))},
                    objectives=fact(None)["objectives"])
        self.assertEqual([(civ, line, row["show"]["seed"]) for line, civ, row in guide.shown(won)],
                         [("1", "builtin-1,1=original-units-1", 1), ("1", guide.ORIGINAL, 2),
                          ("4", "builtin-1,1=original-units-1", 6), ("4", guide.OWN, 8)])
        page = "\n".join(guide.section(won))
        self.assertIn("**Ones: decisive victory** with 21 points, the original's for the Ones, ToTEngine's own for the others, seed 1. They win 3 of 3 games so.", page)
        self.assertIn("**Ones, the closest contest: marginal victory** with 16 points", page)
        text = "\n".join(guide.section(won))
        # The table leaves out whoever neither won nor has a bot of its own.
        self.assertEqual(text.count("| Fours |"), 2)
        self.assertEqual(text.count("| Ones |"), 3)
        self.assertNotIn("No civilization won", text)
        none = {civ: {**row, "counts": [0, 0, 3, 0, 0]} for civ, row in won["results"][guide.ORIGINAL]["civs"].items()}
        won["results"][guide.ORIGINAL] = {"games": 3, "faulty": 0, "seconds": 1, "civs": none}
        self.assertIn("No civilization won with the original's AI for all, 3 games each.", "\n".join(guide.section(won)))

    def test_without_a_win_the_best_game_is_named(self):
        lost = entry({guide.ORIGINAL: result(("1", [0, 0, 0, 3, 0], 2, 9, 3)), guide.OWN: result(("1", [0, 0, 1, 2, 0], 7, 11, 2))})
        text = "\n".join(guide.section(lost))
        self.assertIn("Nobody wins. The best game: the Ones, stalemate with 11 points, ToTEngine's own for all, seed 7.", text)
        self.assertEqual(text.count("cargo run"), 2)

    def test_a_line_up_with_faulty_games_is_named_and_not_counted(self):
        text = "\n".join(guide.section(entry({guide.OWN: result(("1", [0, 1, 0, 2, 0], 2, 16, 1))}, faulty={guide.ORIGINAL: 24})))
        self.assertIn("Not counted: the original's AI for all. All 24 games were faulty.", text)
        self.assertNotIn("| the original's AI for all |", text)

    def test_a_file_without_objectives_and_one_that_waits(self):
        plain = "\n".join(guide.section(entry({}, objectives=None)))
        self.assertIn("nobody wins: the game goes to its last date", plain)
        self.assertIn("--bots=original-units-1", plain)
        blocked = "\n".join(guide.section(entry({guide.OWN: result(("1", [0, 0, 0, 3, 0], 2, 9, 3))}, original="it waits")))
        self.assertIn("The original's AI cannot play it yet: it waits.", blocked)

    def test_the_page_says_what_it_was_replayed_on(self):
        data = {"commit": None, "scenarios": [entry({}, objectives=None)]}
        self.assertIn("**Not replayed yet**", guide.render(data))
        done = guide.render({**copy.deepcopy(data), "commit": "0123456789abcdef"})
        self.assertIn("replayed on engine commit `01234567`", done)
        self.assertIn("## Ancient\n\n### A Tale", done)
        self.assertNotIn("## Medieval", done)

    def test_between_equals_the_more_decisive_line_up_is_shown(self):
        alone = f"{guide.OWN},1={guide.ORIGINAL}"
        both = entry({guide.OWN: result(("1", [0, 3, 0, 0, 0], 1, 16, 1)), alone: result(("1", [2, 1, 0, 0, 0], 1, 30, 0))})
        self.assertEqual(guide.shown(both)[0][0], alone)

    def test_a_third_player_is_taken_up_when_played(self):
        self.assertEqual(guide.later(fact(original="refused")), [guide.SECOND])
        self.assertEqual(guide.later({**fact(), "objectives": None}), [])
        first = {guide.OWN: result(("1", [0, 1, 0, 2, 0], 2, 16, 1))}
        both = entry({**first, guide.SECOND: result(("1", [0, 3, 0, 0, 0], 5, 17, 1))})
        page = guide.render({"commit": None, "scenarios": [both]})
        self.assertIn("--seed=5 --bots=builtin-2 --follow=1", page)
        self.assertIn("ToTEngine's second for all", page)
        self.assertIn("`builtin-2` in the commands", page)
        self.assertNotIn(guide.SECOND, guide.render({"commit": None, "scenarios": [entry(first)]}))
        self.assertEqual(guide.bots("builtin-2,1=original-units-1", both), "the original's for the Ones, ToTEngine's second for the others")

    def test_a_scenario_half_searched_is_still_to_be_played(self):
        whole = entry({guide.OWN: {"games": 23, "faulty": 1}, guide.ORIGINAL: {"games": 24, "faulty": 0}})
        self.assertTrue(guide.finished(whole, 2, 24))
        self.assertFalse(guide.finished(whole, 3, 24))
        self.assertFalse(guide.finished(entry({guide.OWN: {"games": 9, "faulty": 0}}), 1, 24))
        self.assertTrue(guide.finished({**entry({}), "faulty": {guide.ORIGINAL: 24}}, 1, 24))

    def test_the_page_is_its_data(self):
        data = json.loads(guide.DATA.read_text())
        self.assertEqual(guide.PAGE.read_text(), guide.render(data))
        self.assertTrue(data["commit"], "replay the games before the page is committed")

    def test_a_page_whose_play_has_changed_says_so(self):
        data = {"commit": "0123456789", "scenarios": [entry({}, objectives=None)]}
        self.assertNotIn("git checkout", guide.render(data))
        self.assertIn("another game. To see the games of this page, `git checkout 01234567` first.", guide.render({**data, "superseded": True}))
        told = guide.render({**data, "superseded": "the great change"})
        self.assertIn("**These games were counted before the great change.**", told)
        self.assertLess(told.index("guide_again.py"), told.index("git checkout"))
        self.assertNotIn("guide_again.py", guide.render({**data, "superseded": True}))

    def test_recorded_games_name_commits_that_exist(self):
        git = lambda *words: subprocess.run(["git", *words], cwd=guide.ROOT, capture_output=True, text=True)
        there = lambda name: git("cat-file", "-e", f"{name}^{{commit}}").returncode == 0
        whole = git("rev-parse", "--is-shallow-repository").stdout.strip() == "false"
        files = sorted((guide.ROOT / "docs/play").glob("*/*.orders"))
        self.assertTrue(files)
        for file in files:
            commit = json.loads(file.read_text()).get("commit")
            if commit and not there(commit):
                # A clone without all its history can lack it, but then it lacks the shorter name too.
                self.assertFalse(whole or there(commit[:7]), f"{file.name} names {commit}, which is no commit")

    def test_the_table_at_the_top(self):
        won = entry({guide.OWN: result(("1", [0, 2, 0, 1, 0], 2, 16, 1))})
        data = {"commit": None, "scenarios": [won, {**won, "name": "To, Come", "results": {}}, entry({}, name="Plain", objectives=None),
                                              entry({guide.OWN: result(("1", [0, 0, 1, 2, 0], 2, 9, 2))}, name="Lost")]}
        page = guide.render(data)
        self.assertIn("| Ancient | [A Tale](#a-tale) | Ones | ToTEngine's own for all | 2 of 3 |", page)
        self.assertIn("| Ancient | [Lost](#lost) | nobody |", page)
        self.assertIn("they can be watched all the same: [Plain](#plain).", page)
        self.assertIn("computer players among themselves", page)
        self.assertIn("**Not played enough to say**: To, Come.", page)
        self.assertNotIn("### To, Come", page)
        self.assertEqual(guide.anchor("The Fall of Rome, the Huns' version"), "#the-fall-of-rome-the-huns-version")

    def test_the_catalogue_is_in_order_and_names_each_file_once(self):
        ages = [age for age, *_ in guide.CATALOGUE]
        self.assertEqual(ages, sorted(ages))
        for at in (1, 3):
            self.assertEqual(len({row[at] for row in guide.CATALOGUE}), len(guide.CATALOGUE))
        self.assertEqual(len({guide.key_of(row[3]) for row in guide.CATALOGUE}), len(guide.CATALOGUE))
        self.assertIs(guide.ORIGINAL, arena.ORIGINAL)


if __name__ == "__main__":
    unittest.main()
