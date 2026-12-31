"""Run with python3 -m unittest discover -s tools/player -p 'test_together.py'."""
import json
import os
import tempfile
import unittest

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
