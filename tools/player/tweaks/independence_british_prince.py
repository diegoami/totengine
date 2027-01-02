"""Give the southern landing party its own orders in the opening."""

from skills import LAND, OCEAN, SEA
from standard import Tweak, led


SCENARIO, CIV = "Scenario/INDEPEND/independ.scn", 6


class CharlestownLanding(Tweak):
    reason = "Land the southern guns before attacking Charlestown"
    last = 6

    def judge(self, p, order, part):
        if p.state["turn"] > self.last or order["action"] != "move":
            return None
        unit = p.unit(order["unit"])
        if unit and p.kind(unit)["domain"] == SEA and tuple(order["to"]) == p.place("Charlestown"):
            if not p.city_at(p.place("Charlestown")):
                return False
        return None

    def morning(self, p):
        target = p.place("Charlestown")
        city = p.foreign_city_at(target)
        if p.state["turn"] > self.last or not city or city["owner"] in p.peaceful():
            return
        party = p.known.get("charlestown_party")
        if party is None:
            self.land(p, target)
            return
        men = [u for u in p.fighters() if u["id"] in party and p.terrain(p.at(u)) != OCEAN]
        for u in sorted(men, key=lambda u: -p.kind(u)["attack"]):
            if p.over or p.city_at(target):
                return
            p.mine.add(u["index"])
            if not u["moves_left"] or p.apart(p.at(u), target) != 1:
                continue
            if not p.foes_at(target):
                p.walk(u, [target])
            elif (p.odds(u, target) or 0) >= 0.3:
                p.attack(u, target)

    def land(self, p, target):
        for ship in p.transports():
            if not ship["moves_left"] or p.apart(p.at(ship), target) > 5:
                continue
            sea, _ = p.field(SEA, p.at(ship), ship["moves_left"])
            spot = p.landing(target, sea)
            if not spot:
                continue
            water, shore = spot
            p.mine.add(ship["index"])
            ship = p.go(ship, water)
            if not ship or p.at(ship) != water:
                return
            party = set()
            for u in sorted(p.here(water, LAND), key=lambda u: -p.kind(u)["defense"]):
                p.mine.add(u["index"])
                came = p.walk(u, [shore])
                if came and p.at(came) == shore:
                    party.add(came["id"])
            if party:
                p.known["charlestown_party"] = party
            return


PLAYER = led([CharlestownLanding()])
