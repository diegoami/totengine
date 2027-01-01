"""The standard AI in the American Revolution on Prince."""

import os

from fixes.common import uid
from skills import OCEAN, SEA
from standard import Garrison, Led, Tweak


SCENARIO = "Scenario/INDEPEND/independ.scn"
CIV = int(os.environ.get("AMERICAN_REVOLUTION_CIV", "6"))


class CharlestownLanding(Tweak):
    reason = "Land the southern transport at Charlestown before its garrison grows."

    def __init__(self):
        self.party = set()

    def morning(self, p):
        turn = p.state["turn"]
        if turn > 6:
            return
        target = p.place("Charlestown")
        city = target and p.foreign_city_at(target)
        if not city or city["owner"] in p.peaceful():
            return
        if turn == 1:
            self.land(p, target)
        men = [u for u in p.fighters() if uid(u) in self.party]
        p.mine.update(u["index"] for u in men)
        for u in sorted(men, key=lambda u: (-p.kind(u)["attack"], u["index"])):
            if p.over:
                return
            u = p.unit(u["index"])
            if u and u["moves_left"] and p.apart(p.at(u), target) == 1:
                p.act("move", unit=u["index"], to=list(target))

    def land(self, p, target):
        beaches = [q for q in p.around(target) if p.terrain(q) not in (None, OCEAN)
                   and not p.foreign_city_at(q) and not p.foes_at(q)]
        for ship in p.transports():
            if p.apart(p.at(ship), target) > 4:
                continue
            sea, _ = p.field(SEA, p.at(ship), ship["moves_left"])
            approaches = [(q, water) for q in beaches for water in p.around(q)
                          if water in sea and p.terrain(water) == OCEAN and not p.foes_at(water)]
            if not approaches:
                continue
            beach, water = min(approaches, key=lambda pair: (-p.ground(pair[0])["defense"], sea[pair[1]], pair))
            cargo = p.cargo(ship)
            ship = p.go(ship, water)
            if not ship or p.at(ship) != water:
                continue
            p.mine.add(ship["index"])
            for u in cargo:
                if u["orders"] != -1:
                    p.act("wake", unit=u["index"])
                if p.act("move", unit=u["index"], to=list(beach)).get("ok"):
                    self.party.add(uid(u))
            return


SIDES = {
    6: (lambda: (CharlestownLanding(), Garrison(2, ("Charlestown",))), ()),
    5: (tuple, ()),
    3: (tuple, ()),
    7: (tuple, ()),
}


class AmericanRevolution(Led):
    def __init__(self, scenario, civ, seed, **kwargs):
        make_tweaks, self.USE = SIDES[civ]
        self.TWEAKS = make_tweaks()
        self.SEES = "seat" if self.TWEAKS or self.USE else None
        kwargs.setdefault("difficulty", 2)
        super().__init__(scenario, civ, seed, **kwargs)


PLAYER = AmericanRevolution
