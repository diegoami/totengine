"""Prince players for Roman Civil Wars, led by the standard AI."""

import os

from fixes.buy_towns import BuyTowns
from standard import Keep, Led, Rates, Tweak


SCENARIO = "Scenario/Roman Civil Wars/RomCivWars.SCN"
CIV = int(os.environ.get("ROMAN_CIVIL_WARS_CIV", "1"))

MARKETS = {
    1: {"tax": 8, "keep": 1400, "start": 95, "rivals": (2, 4, 5)},
    5: {
        "tax": 7, "keep": 900, "start": 28, "rivals": (1, 2, 4),
        "route": ("Artaxata", "Arascia", "Melitene", "Susa", "Antiochus", "Damascus", "Tarsus",
                  "Jerusalem", "Petra", "Tavium", "Alexandria", "Memphis", "Thebes", "Hieraconpolis",
                  "Byzantium", "Heraclea"),
    },
}


class Market(BuyTowns, Tweak):
    reason = "Spies buy point towns that are cheaper to take without an assault."

    def __init__(self, start, rivals, route=()):
        super().__init__(envoys=5, each=1000, days=14, reserve=75, spend=3000)
        self.start, self.rivals = start, rivals
        self.priority = {name: index for index, name in enumerate(route)}

    def goals(self, view):
        now = view.state["turn"]
        war = super().goals(view)
        targets = war
        if now >= self.start:
            extra = [p for p, c in view.away.items() if p in view.points and p not in war
                     and c["owner"] in self.rivals and now - self.asked.get(p, -99) >= 6]
            targets = sorted(war + extra, key=lambda p: (-view.points[p], view.away[p]["size"], p))
        if self.priority:
            targets.sort(key=lambda p: self.priority.get(view.away[p]["name"], len(self.priority)))
        return targets

    def morning(self, player):
        self.paid = 0
        self.apply(player)
        player.mine.update(u["index"] for u in player.units if player.kind(u)["role"] == 6)


class RomanCivilWars(Led):
    SEES = "seat"

    def __init__(self, scenario, civ, seed, **kwargs):
        if civ in MARKETS:
            plan = MARKETS[civ]
            self.TWEAKS = (Rates(plan["tax"], 0), Keep(plan["keep"], but=("Spy", "City Walls")),
                           Market(plan["start"], plan["rivals"], plan.get("route", ())))
        kwargs.setdefault("difficulty", 2)
        super().__init__(scenario, civ, seed, **kwargs)


PLAYER = RomanCivilWars
