"""Install-free tests for coverage_matrix_check.py (#559).

The menu fixture is authored here; it is not the original Menu.txt.
"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import coverage_matrix_check as cm  # noqa: E402

MENU = """;
; authored fixture
;
@ORDERS
&Orders
&Build New City|b
Build &Road|r

@WORLD
&World
&Demographics|F11
"""

MATRIX = """
| Key | Shortcut | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- | --- |
| `ORDERS/Build New City` | b | done | x | U16 | v0.12 | |
| `ORDERS/Build Road` | r | missing | — | Menu only | — | [#560](u) |
| `WORLD/Demographics` | F11 | done | x | U23 | open | |

| Key | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- |
| `MECH/Map wrap east-west` | missing | — | — | — | [#565](u) |
"""


class ParseTests(unittest.TestCase):
    def test_menu_labels_drop_accelerators_shortcuts_and_titles(self):
        self.assertEqual(
            cm.parse_menu(MENU),
            {"ORDERS": ["Build New City", "Build Road"], "WORLD": ["Demographics"]},
        )

    def test_matrix_rows_read_status_from_either_table_shape(self):
        rows = {(r["section"], r["label"]): r["status"] for r in cm.parse_matrix(MATRIX)}
        self.assertEqual(rows[("ORDERS", "Build Road")], "missing")
        self.assertEqual(rows[("MECH", "Map wrap east-west")], "missing")


class CheckTests(unittest.TestCase):
    def test_consistent_matrix_passes(self):
        self.assertEqual(cm.check(MATRIX, MENU), [])

    def test_new_menu_entry_without_row_fails(self):
        errors = cm.check(MATRIX, MENU.replace("Build &Road|r", "Build &Road|r\n&Fortify|f"))
        self.assertEqual(errors, ["Menu.txt entry `ORDERS/Fortify` has no matrix row"])

    def test_stale_menu_row_fails_but_non_menu_rows_are_free(self):
        errors = cm.check(MATRIX, MENU.replace("&Demographics|F11", ""))
        self.assertEqual(errors, ["matrix row `WORLD/Demographics` is not in the installed Menu.txt"])

    def test_missing_row_without_issue_fails(self):
        errors = cm.check(MATRIX.replace("[#560](u)", ""), None)
        self.assertEqual(len(errors), 1)
        self.assertIn("missing row links no issue", errors[0])

    def test_unknown_status_and_duplicates_fail(self):
        bad = MATRIX.replace("| r | missing |", "| r | maybe |") + MATRIX.splitlines()[3] + "\n"
        errors = cm.check(bad, None)
        self.assertTrue(any("no status" in e for e in errors))
        self.assertTrue(any("duplicate row" in e for e in errors))


class CommittedMatrixTests(unittest.TestCase):
    def test_committed_matrix_is_well_formed(self):
        text = cm.DEFAULT_MATRIX.read_text(encoding="utf-8")
        self.assertEqual(cm.check(text, None), [])
        sections = {r["section"] for r in cm.parse_matrix(text)}
        self.assertTrue(cm.MENU_SECTIONS <= sections)


if __name__ == "__main__":
    unittest.main()
