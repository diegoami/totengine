"""Standard-AI corrections for World War II, Europe on Prince."""

import os

from fleet import Fleet
from standard import Led, Only, Tweak


SCENARIO = "Scenario/WWII/WWII.SCN"
# The client supplies civ when it starts the player. judge.py uses this default.
CIV = int(os.environ.get("WW2_EUROPE_CIV", "1"))


class ChannelLanding(Tweak):
    reason = "The English fleet lands an army to take Axis points on the Continent."

    def __init__(self, port, coast, inland):
        self.port, self.coast, self.inland = port, coast, inland

    def morning(self, p):
        port, targets = p.place(self.port), []
        if not port or not p.city_at(port):
            return
        front = "channel landing"
        expedition = p.fronts.setdefault(front, {})
        ashore = expedition.get("phase") == "ashore"
        for name in (*self.inland, *self.coast) if ashore else self.coast:
            place = p.place(name)
            city = place and p.foreign_city_at(place)
            if city and city["owner"] == 3:
                targets.append(place)
        if not targets:
            return
        landing = expedition.get("landing")
        if ashore and landing in targets:
            targets.remove(landing)
            targets.insert(0, landing)
        if not ashore:
            expedition["landing"] = targets[0]

        previous_quarry = p.quarry
        p.quarry = previous_quarry | {3}
        try:
            if ashore:
                # The first capture gives the land campaign a place to rally.
                p.storm(targets[0])
            if not p.over:
                p.invade(port, targets, ships=1, front=front)
        finally:
            p.quarry = previous_quarry
        p.mine.update(expedition.get("army", ()))
        p.mine.update(expedition.get("hulls", ()))


# Each row gives the seat's tweaks and then its common fixes.
PLANS = {
    1: ((), ("guard_objectives",)),
    6: ((Only(ChannelLanding("London", ("Amsterdam", "Oslo"), ("Paris", "St. Nazaire")), first=5, last=25),),
        ("escorted_ships",)),
}


class WorldWarIIEurope(Led, Fleet):
    SEES = "seat"

    def __init__(self, scenario, civ, seed, **kwargs):
        self.TWEAKS, self.USE = PLANS[civ]
        self.sea_ways = {}
        kwargs.setdefault("difficulty", 2)
        super().__init__(scenario, civ, seed, **kwargs)


PLAYER = WorldWarIIEurope
