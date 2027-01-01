"""The standard AI in the American Revolution on Prince."""

import os

from standard import Led


SCENARIO = "Scenario/INDEPEND/independ.scn"
CIV = int(os.environ.get("AMERICAN_REVOLUTION_CIV", "6"))

# The clients pass the seat to PLAYER. The module-level CIV is for judge.py.
# Each row gives the common fixes in the order they run.
SIDES = {
    6: (),
    5: (),
    3: (),
    7: (),
}


class AmericanRevolution(Led):
    GOVERNS = False  # judged without

    def __init__(self, scenario, civ, seed, **kwargs):
        self.USE = SIDES[civ]
        self.SEES = "seat" if self.USE else None
        kwargs.setdefault("difficulty", 2)
        super().__init__(scenario, civ, seed, **kwargs)


PLAYER = AmericanRevolution
