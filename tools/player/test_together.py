"""Run with python3 -m unittest discover -s tools/player -p 'test_together.py'."""
import json
import os
import subprocess
import sys
import tempfile
import unittest

import seat
from together import Fates, Names, instead, report

ORDERS = [
    {"action": "move", "unit": 4, "to": [6, 2], "by": "program", "proposal": 1},
    {"action": "fortify", "unit": 4, "by": "person", "instead_of": 2},
    {"action": "buy", "city": 1, "by": "person"},
    {"action": "end_turn", "by": "program", "proposal": 3},
    {"answer": 1, "by": "program", "proposal": 4},
    {"action": "end_turn", "by": "person", "instead_of": 5},
]
REFUSED = [
    {"turn": 0, "unit": 4, "unit_type": 9, "place": [6, 2], "proposal": 2, "order": {"action": "move", "unit": 4, "to": [7, 3]}, "answer": "no", "after_order": 1},
    {"turn": 1, "proposal": 5, "order": {"action": "end_turn"}, "answer": "by hand", "after_order": 5},
]
GAME = {
    "scenario": "A/a.scn", "civ": 1, "seed": 7, "policy": "original-units-1", "difficulty": 5, "barbarian_level": 3, "commit": "abcdef0",
    "orders": ORDERS, "position": "00", "unfinished": True,
    "together": {"version": 1, "turn": 2, "programs": [{"name": "rome", "from_turn": 0, "from_order": 0}], "refused": REFUSED, "proposals": 5,
                 "remarks": [{"turn": 0, "text": "never leave it empty", "place": [6, 2], "unit": 4, "unit_type": 9, "after_order": 1}],
                 "turns": [{"turn": 0, "gold": 100, "points": 35, "cities": 43, "units": [[9, 3]], "after_order": 0},
                           {"turn": 1, "gold": 90, "points": 34, "cities": 42, "units": [[9, 2]], "after_order": 5}], "marks": []},
}


def said(game, **k):
    with tempfile.NamedTemporaryFile("w", suffix=".orders", delete=False) as f:
        json.dump(game, f)
    lines = []
    try:
        report(f.name, quick=True, out=lines.append, **k)
    finally:
        os.unlink(f.name)
    return lines


# Stands for the engine: its game has one turn, refuses `dig`, and has the edition of the environment's EDITION.
STANDS_FOR_THE_ENGINE = """#!/usr/bin/env python3
import json, os, sys
say = lambda **m: print(json.dumps(m), flush=True)
here = json.loads(os.environ["EDITION"])
named = next((json.loads(a[8:]) for a in sys.argv if a.startswith("edition=")), None)
other = {"said": "Its rules differ.", "cause": "That is the likely cause."} if named and named != here else None
say(type="hello", edition=here, unit_types=[], move_fragments=1, map={"width": 4, "flat": True}, corrections=0, commit="abcdef0",
    difficulty=2, barbarian_level=1, **({"other_edition": other} if other else {}))
turn = dict(type="turn", squares=[], units=[], cities=[], seen_cities=[], seen_units=[], civ={"gold": 1}, turn=1)
say(**turn)
for line in sys.stdin:
    action = json.loads(line)["action"]
    if action == "dig":
        say(type="result", action=action, ok=False, error="130 is not there")
    elif action == "board":
        say(type="result", action=action, ok=True, board="00")
    elif action == "state":
        say(**{**turn, "type": "state"})
    elif action == "save":
        say(type="result", action=action, ok=True)
    else:
        say(type="result", action=action, ok=True)
        say(**turn)
"""
HERE = {"scenario": "0" * 16, "rules": "1" * 16}


class EditionTest(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.engine = os.path.join(self.folder.name, "engine")
        with open(self.engine, "w") as f:
            f.write(STANDS_FOR_THE_ENGINE)
        os.chmod(self.engine, 0o755)
        self.before = dict(os.environ)
        os.environ.update(SEAT=self.engine, EDITION=json.dumps(HERE))

    def tearDown(self):
        os.environ.clear()
        os.environ.update(self.before)
        self.folder.cleanup()

    def record(self, edition=None, orders=("end_turn",), **more):
        game = {"scenario": "A/a.scn", "civ": 1, "seed": 7, "policy": "builtin-1", "position": "00", "together": {},
                "orders": [{"action": a} for a in orders], **more}
        if edition:
            game["edition"] = edition
        path = os.path.join(self.folder.name, "game.orders")
        with open(path, "w") as f:
            json.dump(game, f)
        return path

    def test_the_same_edition_says_nothing(self):
        seat.replay(self.record(HERE)).close()
        with self.assertRaises(ValueError) as no:
            seat.replay(self.record(HERE, ("dig",)))
        self.assertEqual(str(no.exception), "refused on replay: 130 is not there")

    def test_another_edition_stops_before_the_first_order(self):
        path = self.record({**HERE, "rules": "2" * 16})
        with self.assertRaises(seat.OtherEdition) as no:
            seat.replay(path)
        self.assertEqual(str(no.exception), "Its rules differ. To play it all the same: --anyway")
        seat.replay(path, anyway=True).close()

    def test_at_the_prompt_the_sentence_stands_alone(self):
        path = self.record({**HERE, "rules": "2" * 16})
        run = lambda *more: subprocess.run([sys.executable, seat.__file__, "replay", path, *more], capture_output=True, text=True)
        no = run()
        self.assertEqual((no.returncode, no.stdout, no.stderr), (1, "", "Its rules differ. To play it all the same: --anyway\n"))
        self.assertEqual(run("--anyway").returncode, 0)

    def test_what_breaks_then_names_the_cause(self):
        with self.assertRaises(ValueError) as no:
            seat.replay(self.record({**HERE, "rules": "2" * 16}, ("dig",)), anyway=True)
        self.assertEqual(str(no.exception), "refused on replay: 130 is not there. That is the likely cause.")

    def test_an_older_record_plays_as_before_and_its_failing_says_what_it_lacks(self):
        seat.replay(self.record()).close()
        for path in (self.record(orders=("dig",)), self.record(position="11")):
            with self.assertRaises(ValueError) as no:
                seat.replay(path)
            self.assertNotIsInstance(no.exception, seat.OtherEdition)
            self.assertIn("The record does not name the edition of the scenario", str(no.exception))

    def test_every_record_names_the_edition_it_was_played_with(self):
        save = os.path.join(self.folder.name, "save")
        seat.resume(self.record(HERE), save).close()
        with open(save + ".orders") as f:
            self.assertEqual(json.load(f)["edition"], HERE)

    def test_the_report_of_another_edition_has_numbers_only(self):
        game = {**GAME, "edition": {**HERE, "rules": "2" * 16}}
        os.environ["CIVTOT_HOME"] = self.folder.name
        lines = []
        report(self.record(game["edition"], **{k: v for k, v in GAME.items() if k not in ("orders", "position")}), out=lines.append)
        self.assertIn("ANOTHER EDITION: Its rules differ.", lines[0])


class TogetherTest(unittest.TestCase):
    def test_what_was_done_instead_ends_where_the_program_goes_on(self):
        same, n = instead(ORDERS, REFUSED[0])
        self.assertEqual(([o["action"] for o in same], n), (["fortify"], 2))
        same, n = instead(ORDERS, REFUSED[1])
        self.assertEqual((same, n), ([], 1))

    def test_the_report_has_the_remarks_the_disagreements_and_the_turns(self):
        lines = said(GAME)
        text = "\n".join(lines)
        self.assertIn("never leave it empty", text)
        self.assertIn("3 of the program's taken, 3 by the person; 5 proposals, 1 refused, 1 left for an order by hand", text)
        one = next(line for line in lines if "#2" in line)
        self.assertIn("move to 7,3 -> no; instead: fortify (2 orders by hand in all)", one)
        first = next(line for line in lines if line.startswith("   0 "))
        self.assertEqual(first.split()[:8], ["0", "35", "100", "43", "3", "3", "/", "2"])

    def test_a_programs_own_record_says_so(self):
        game = {k: v for k, v in GAME.items() if k != "together"}
        self.assertIn("no notes of a person", said(game)[0])

    def test_how_a_unit_and_a_city_have_fared(self):
        fates = Fates(GAME, Names())
        fates.turns = [0, 1, 2]
        fates.met = {0: {4: (70, (6, 2), 10)}, 1: {4: (70, (7, 3), 6)}, 2: {4: (71, (0, 0), 10)}}
        fates.owners = {0: {(6, 2)}, 1: {(6, 2)}, 2: set()}
        self.assertEqual(fates.of(REFUSED[0]), "the unit is gone on turn 2", "another unit has its place in the list")
        self.assertEqual(fates.of({"turn": 0, "city": 1, "place": [6, 2]}), "the city is lost by turn 2")
        fates.owners[2] = {(6, 2)}
        self.assertEqual(fates.of({"turn": 0, "city": 1, "place": [6, 2]}), "on turn 2 the city is still held")
        self.assertEqual(fates.of({"turn": 2, "unit": 4}), "the record ends that turn")


if __name__ == "__main__":
    unittest.main()
