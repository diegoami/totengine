"""Standard-AI corrections for World War II, Europe on Prince."""

import os

from standard import Led


SCENARIO = "Scenario/WWII/WWII.SCN"
# The client supplies civ when it starts the player. judge.py uses this default.
CIV = int(os.environ.get("WW2_EUROPE_CIV", "1"))


# Each row gives the seat's tweaks and then its common fixes.
PLANS = {
    1: ((), ("guard_objectives",)),
    6: ((), ()),
    3: ((), ()),
}


class WorldWarIIEurope(Led):
    def __init__(self, scenario, civ, seed, **kwargs):
        self.TWEAKS, self.USE = PLANS[civ]
        self.SEES = "seat" if self.TWEAKS or self.USE else None
        kwargs.setdefault("difficulty", 2)
        super().__init__(scenario, civ, seed, **kwargs)


PLAYER = WorldWarIIEurope
