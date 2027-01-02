"""Use the Japanese transports to claim island objectives."""

from skills import AMPHIBIOUS, LAND, OCEAN, SEA
from standard import Tweak, led


SCENARIO, CIV = "Scenario/EASTWIND/EASTWIND.SCN", 2


class IslandLandings(Tweak):
    reason = "The loaded transport stays at the front for one island objective"
    targets = (
        "Menado", "Buli", "Makassar", "Kendari", "Tarakan", "Balikpapan",
        "Kuching", "Koepang", "Surabaya", "Hollandia", "Rabaul",
    )

    def marines(self, p, ship):
        return [u for u in p.cargo(ship) if p.flag(u, AMPHIBIOUS) and p.kind(u)["attack"]]

    def morning(self, p):
        quiet = p.peaceful()
        targets = [p.foreign_city_at(p.place(name)) for name in self.targets]
        targets = [p.at(c) for c in targets if c and c["owner"] not in quiet]
        for ship in p.transports():
            if not ship["moves_left"] or len(self.marines(p, ship)) < 2:
                continue
            nearby = [target for target in targets if p.apart(p.at(ship), target) <= 10]
            if not nearby:
                continue
            sea, _ = p.field(SEA, p.at(ship), 2 * p.kind(ship)["move"])
            approaches = [(sea[water], target, water) for target in nearby for water in p.around(target)
                          if water in sea and p.terrain(water) == OCEAN and not p.enemies_at(water)]
            if approaches:
                _, target, water = min(approaches)
                self.land(p, ship, target, water)
                return
        self.reload(p, targets)

    def reload(self, p, targets):
        """Send idle Marines out again while two defenders stay in port."""
        for ship in p.transports(loaded=False):
            port = p.at(ship)
            if not ship["moves_left"] or not p.city_at(port):
                continue
            ready = [u for u in self.marines(p, ship) if u["moves_left"] and 2 * u["hp"] >= u["hp_most"]]
            if len(ready) < 2 or len(p.fighters(port)) < 4:
                continue
            nearby = [target for target in targets if p.apart(port, target) <= 10]
            if not nearby:
                continue
            sea, _ = p.field(SEA, port, ship["moves_left"])
            approaches = [(sea[water], target, water) for target in nearby for water in p.around(target)
                          if water in sea and p.terrain(water) == OCEAN and not p.enemies_at(water)]
            if not approaches:
                continue
            chosen = {u["index"] for u in ready[:2]}
            for u in p.here(port, LAND):
                index = u["index"]
                if index in chosen and u["orders"] != 3:
                    p.act("sentry", unit=index)
                elif index not in chosen and u["orders"] == 3:
                    p.act("wake", unit=index)
            _, target, water = min(approaches)
            self.land(p, ship, target, water)
            return

    def land(self, p, ship, target, water):
        p.mine.add(ship["index"])
        p.mine.update(u["index"] for u in self.marines(p, ship))
        ship = p.sail(ship, water)
        if p.over or not ship or p.at(ship) != water:
            return
        if p.enemies_at(target):
            p.strike(target, least=0.5)
        for u in self.marines(p, ship):
            if p.over:
                return
            u = p.unit(u["index"])
            if not u or u["moves_left"] <= 0:
                continue
            foes = p.enemies_at(target)
            if foes:
                if (p.odds(u, target) or 0) >= 0.4:
                    p.attack(u, target)
            elif not p.city_at(target) or len(p.fighters(target)) < 2:
                p.walk(u, [target])


PLAYER = led([IslandLandings()], use=["guard_objectives", "muster", "sortie"])
