"""Prince players for Roman Civil Wars, led by the standard AI."""

import os

from fixes.buy_towns import BuyTowns
from standard import Keep, Led, Rates, Tweak


SCENARIO = "Scenario/Roman Civil Wars/RomCivWars.SCN"
CIV = int(os.environ.get("ROMAN_CIVIL_WARS_CIV", "1"))

# Turn to start offering gold for other sides' point towns, and which sides.
MARKETS = {
    1: (95, (2, 4, 5)),
}


class Market(BuyTowns, Tweak):
    reason = "Spies buy point towns that are cheaper to take without an assault."

    def __init__(self, start, rivals):
        super().__init__(envoys=5, each=1000, days=14, reserve=75, spend=3000)
        self.start, self.rivals = start, rivals

    def goals(self, view):
        now = view.state["turn"]
        war = super().goals(view)
        if now < self.start:
            return war
        extra = [p for p, c in view.away.items() if p in view.points and p not in war
                 and c["owner"] in self.rivals and now - self.asked.get(p, -99) >= 6]
        return sorted(war + extra, key=lambda p: (-view.points[p], view.away[p]["size"], p))

    def morning(self, player):
        self.paid = 0
        self.apply(player)
        player.mine.update(u["index"] for u in player.units if player.kind(u)["role"] == 6)


class RomanCivilWars(Led):
    SEES = "seat"

    def __init__(self, scenario, civ, seed, **kwargs):
        if civ in MARKETS:
            self.TWEAKS = (Rates(8, 0), Keep(1400, but=("Spy", "City Walls")), Market(*MARKETS[civ]))
        kwargs.setdefault("difficulty", 2)
        super().__init__(scenario, civ, seed, **kwargs)


PLAYER = RomanCivilWars
