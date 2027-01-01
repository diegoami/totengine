"""Support the advance from Tobruk while the Scapa Flow fleet takes Oslo."""

from skills import AMPHIBIOUS, LAND, OCEAN, SEA
from standard import Garrison, Only, Targets, Tweak, led


SCENARIO, CIV = "Scenario/WWII/WWII.SCN", 6


class OsloLanding(Tweak):
    reason = "A Marine landing and its naval support are concentrated on Oslo"

    def morning(self, p):
        port, target = p.place("Scapa Flow"), p.place("Oslo")
        city = target and p.foreign_city_at(target)
        if not port or not city or city["owner"] != 3 or p.state["turn"] > 16:
            return

        ship_id = p.known.get("Oslo transport")
        if ship_id is None:
            selection = [u for u in p.transports(loaded=False) if p.at(u) == port]
            if not selection:
                return
            ship_id = p.known["Oslo transport"] = selection[0]["id"]
        ship = next((u for u in p.transports(loaded=False) if u["id"] == ship_id), None)
        if not ship:
            return
        p.mine.add(ship["index"])
        p.mine.update(u["index"] for u in p.escorts(p.at(ship)))

        if p.at(ship) == port:
            if not self.assemble(p, port, target, p.kind(ship)["hold"]):
                return
        else:
            p.mine.update(u["index"] for u in p.cargo(ship))

        sea, _ = p.field(SEA, p.at(ship), 3 * p.kind(ship)["move"])
        waters = [q for q in p.around(target) if p.terrain(q) == OCEAN and q in sea and not p.foes_at(q)]
        if not waters:
            return
        water = min(waters, key=lambda q: (sea[q], q))
        ship = self.sail(p, ship, water)
        if ship and not p.over and p.at(ship) == water:
            self.land(p, ship, target)

    def sail(self, p, ship, water):
        if p.at(ship) == water:
            return ship
        escorts = p.escorts(p.at(ship))
        lead = max(escorts, key=lambda u: p.kind(u)["defense"], default=None)
        if not lead:
            return ship
        speed = min(lead["moves_left"], ship["moves_left"]) // p.parts
        way = (p.way(SEA, p.at(ship), water) or [])[:speed]
        if not way:
            return ship
        lead = p.walk(lead, way)
        if not lead or p.at(lead) != way[-1]:
            return ship
        for escort in escorts:
            if escort["index"] != lead["index"]:
                p.go(escort, way[-1])
        return p.walk(ship, way)

    def assemble(self, p, port, target, capacity):
        country, _ = p.field(LAND, port, 14 * p.parts, through=True)
        crew = [u for u in p.fighters() if p.flag(u, AMPHIBIOUS) and p.at(u) in country]
        need = min(capacity, max(6, len(p.foes_at(target)) + 4))
        crew.sort(key=lambda u: (country[p.at(u)], u["id"]))
        crew = crew[:need]
        for unit in crew:
            p.mine.add(unit["index"])
            if p.at(unit) != port:
                p.go(unit, port)
        if len(crew) < need:
            self.buy_marines(p, port)
        ready = [u for u in p.fighters(port) if any(u["id"] == m["id"] for m in crew)]
        if len(ready) < need:
            return False
        for unit in ready:
            if unit["orders"] != 3:
                p.act("wake", unit=unit["index"])
                p.act("sentry", unit=unit["index"])
        return True

    def buy_marines(self, p, port):
        city = p.city_at(port)
        kind = p.named_kind("Marines")["id"]
        if not city or kind not in city["can_build"]["units"]:
            return
        index = city["index"]
        if (city["building"] or {}).get("unit_type") != kind:
            p.act("build", city=index, unit_type=kind)
        price = p.city_at(port).get("price")
        if price and p.state["civ"]["gold"] - price >= 200:
            p.act("buy", city=index)

    def land(self, p, ship, target):
        escorts = sorted(p.escorts(p.at(ship)), key=lambda u: (-p.kind(u)["attack"], u["id"]))
        for unit in escorts:
            if unit["moves_left"] > 0 and p.enemies_at(target) and (p.odds(unit, target) or 0) >= 0.4:
                p.attack(unit, target)
            if p.over:
                return
        for unit in p.cargo(ship):
            if not p.flag(unit, AMPHIBIOUS) or unit["moves_left"] <= 0:
                continue
            if p.enemies_at(target):
                if (p.odds(unit, target) or 0) >= 0.4:
                    p.attack(unit, target)
            elif not p.city_at(target) or len(p.fighters(target)) < 2:
                p.walk(unit, [target])
            if p.over:
                return


class TripoliAdvance(Targets):
    def morning(self, p):
        if p.city_at(p.place("Tobruk")):
            super().morning(p)

    def march(self, p, army, target, distances):
        if p.enemies_at(target) and any(p.apart(p.at(unit), target) == 1 for unit in army):
            p.strike(target, least=0.45)
        if not p.over:
            super().march(p, army, target, distances)


PLAYER = led([
    OsloLanding(),
    Only(TripoliAdvance(["Tripoli"], reach=12, leave=1), first=5, last=30),
    Garrison(2, ["Oslo", "Tripoli"]),
])
