"""docs/scenarios.md is what the measured data gives."""

import unittest

import scenario_reference as reference


class Page(unittest.TestCase):
    def test_the_page_is_up_to_date(self):
        self.assertEqual(reference.PAGE.read_text(encoding="utf-8"), reference.page())

    def test_every_measured_file_is_named_once(self):
        own, older, fans = reference.installed()
        wiki, missing = reference.league()
        lines = [l for l in reference.INSTALLED.read_text(encoding="utf-8").splitlines() if l and not l.startswith("#")]
        self.assertEqual(len(own) + len(older) + len(fans), len(lines))
        others = [l for l in reference.LEAGUE.read_text(encoding="utf-8").splitlines()[1:] if not l.startswith("Multiplayer Gold")]
        self.assertEqual(len(wiki) + len(missing), len(others))


if __name__ == "__main__":
    unittest.main()
