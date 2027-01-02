"""Use the Japanese transports already at sea to claim island objectives."""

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


class SeekRobotics(Tweak):
    reason = "Another American town may have Robotics for the guns"
    towns = ("Seattle", "Portland", "Spokane", "Sacramento", "San Francisco", "Los Angeles")

    def morning(self, p):
        if p.state["turn"] < 3:
            return
        robotics = next(a["id"] for a in p.hello["advances"] if a["name"] == "Robotics")
        if robotics in p.state["civ"]["advances"]:
            return
        tried = p.known.setdefault("robotics_towns", set())
        targets = [p.foreign_city_at(p.place(name)) for name in self.towns]
        targets = [c for c in targets if c and c["name"] not in tried and c["owner"] not in p.peaceful()]
        for u in p.units:
            if p.kind(u)["name"] != "Diplomat" or not u["moves_left"]:
                continue
            start = p.at(u)
            nearby = [c for c in targets if p.apart(start, p.at(c)) <= 10]
            if not nearby:
                continue
            near, _ = p.field(LAND, start, 3 * p.kind(u)["move"])
            choices = [(near[pos], c["name"], pos, c) for c in nearby for pos in p.around(p.at(c))
                       if pos in near and not p.enemies_at(pos) and not p.foreign_city_at(pos)]
            if not choices:
                continue
            _, name, pos, city = min(choices)
            p.mine.add(u["index"])
            u = p.go(u, pos)
            if u and p.at(u) == pos and u["moves_left"] and not p.over:
                tried.add(name)
                p.act("mission", mission=2, unit=u["index"], city=city["index"])
            return


PLAYER = led([SeekRobotics(), IslandLandings()], use=["guard_objectives", "muster", "sortie"])
