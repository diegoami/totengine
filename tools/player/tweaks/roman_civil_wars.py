"""Prince players for Roman Civil Wars, led by the standard AI."""

import os

from standard import Led, Targets


SCENARIO = "Scenario/Roman Civil Wars/RomCivWars.SCN"
CIV = int(os.environ.get("ROMAN_CIVIL_WARS_CIV", "1"))

# Each row gives the seat's tweaks and its common fixes, in order.
PLANS = {
    1: (
        (Targets(("Alexandria", "Memphis", "Thebes", "Hieraconpolis", "Petra", "Jerusalem",
                  "Tavium", "Byzantium", "Hippo Regius", "Artaxata"),
                 reach=22, leave=2, treaties=False),),
        (),
    ),
}


class RomanCivilWars(Led):
    SEES = "seat"

    def __init__(self, scenario, civ, seed, **kwargs):
        self.TWEAKS, self.USE = PLANS.get(civ, ((), ()))
        kwargs.setdefault("difficulty", 2)
        super().__init__(scenario, civ, seed, **kwargs)


PLAYER = RomanCivilWars
