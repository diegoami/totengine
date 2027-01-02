"""Use the Japanese transports already at sea to claim island objectives."""

from fixes.muster import Muster
from skills import AMPHIBIOUS, LAND, OCEAN, SEA
from standard import Led, Tweak, Use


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


class MainlandMuster(Muster):
    def heart(self, view):
        strongest = super().heart(view)
        if self.goals(view, among=strongest):
            return strongest
        mainland = ("Harbin", "Fushun", "Seoul", "Pusan", "Tsingtao", "Shanghai")
        for place, city in view.home.items():
            if city["name"] in mainland:
                strongest.update(view.home.keys() & view.field(LAND, place)[0].keys())
        return strongest


class EastWindPlayer(Led):
    def __init__(self, *args, **kwargs):
        fixes = Use(["guard_objectives", "muster", "sortie"])
        muster = MainlandMuster()
        muster.kit = fixes.kit
        fixes.kit.fixes[1] = muster
        self.TWEAKS = (IslandLandings(), fixes)
        super().__init__(*args, **kwargs)


PLAYER = EastWindPlayer
