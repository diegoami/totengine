"""Standard-AI corrections for World War II, Europe on Prince."""

import os

from standard import Led, Only, Targets


SCENARIO = "Scenario/WWII/WWII.SCN"
# The client supplies civ when it starts the player. judge.py uses this default.
CIV = int(os.environ.get("WW2_EUROPE_CIV", "1"))


class PortOffensive(Targets):
    def __init__(self, targets, ports):
        super().__init__(targets, reach=11, leave=0, force=0.5)
        self.ports = ports
        self.reason = "The armor goes east while infantry guards hold the ports."

    def morning(self, p):
        for port in self.ports:
            place = p.place(port)
            if not place or not p.city_at(place):
                continue
            infantry = (u for u in p.fighters(place) if p.kind(u)["role"] == 1)
            guard = max(infantry, key=lambda u: (p.kind(u)["defense"] * u["hp"], -u["index"]), default=None)
            if guard:
                p.mine.add(guard["index"])
        super().morning(p)


# Each row gives the seat's tweaks and then its common fixes.
PLANS = {
    1: ((), ("guard_objectives",)),
    6: ((), ()),
    3: ((Only(PortOffensive(("Alexandria", "Suez"), ("Tripoli", "Tobruk", "Alexandria")), last=15),), ()),
}


class WorldWarIIEurope(Led):
    def __init__(self, scenario, civ, seed, **kwargs):
        self.TWEAKS, self.USE = PLANS[civ]
        if self.TWEAKS or self.USE:
            self.SEES = "seat"
        kwargs.setdefault("difficulty", 2)
        super().__init__(scenario, civ, seed, **kwargs)


PLAYER = WorldWarIIEurope
