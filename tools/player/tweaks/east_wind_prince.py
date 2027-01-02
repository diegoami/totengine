"""Use the Japanese transports already at sea to claim island objectives."""

from skills import AMPHIBIOUS, OCEAN, SEA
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
        used = set()
        for index in [ship["index"] for ship in p.transports()]:
            ship = p.unit(index)
            if not ship or not ship["moves_left"] or len(self.marines(p, ship)) < 2:
                continue
            nearby = [target for target in targets if target not in used and not p.city_at(target)
                      and p.apart(p.at(ship), target) <= 10]
            if not nearby:
                continue
            sea, _ = p.field(SEA, p.at(ship), 2 * p.kind(ship)["move"])
            approaches = [(sea[water], target, water) for target in nearby for water in p.around(target)
                          if water in sea and p.terrain(water) == OCEAN and not p.enemies_at(water)]
            if approaches:
                _, target, water = min(approaches)
                used.add(target)
                self.land(p, ship, target, water)
                if p.over:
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
