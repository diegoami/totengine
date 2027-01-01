"""A standard-AI tweak for scenarios that score one point per completed wonder."""

from skills import LAND, OCEAN
from standard import Tweak


class WonderPoints(Tweak):
    """Use caravans and production to finish one defensible wonder at a time."""

    reason = "Each finished wonder counts as one point."
    reserve = 150

    def safe(self, player, city):
        return (not city["disorder"] and (city["shields"] or 0) > 0
                and len(player.fighters(player.at(city))) >= 2)

    def project(self, player, cities):
        wonders = {item["id"]: item["cost"] * 10 for item in player.hello["improvements"]
                   if item["wonder"] and item["cost"]}
        projects = []
        for city in cities:
            building = (city["building"] or {}).get("improvement")
            for wonder in city["can_build"]["improvements"]:
                if wonder not in wonders:
                    continue
                progress = city["shield_box"] if building == wonder else 0
                remaining = max(0, wonders[wonder] - progress)
                projects.append((remaining / city["shields"], -progress, city["index"], wonder))
        return min(projects, default=None)

    def morning(self, player):
        plan = player.known["wonder_production"] = set()
        scenario = player.hello["scenario"]
        victory = (scenario.get("thresholds") or {}).get("marginal_victory")
        if victory is None:
            return
        points = player.objectives()
        held = sum(points.get(player.at(city), 0) + sum(item["wonder"] for item in city["improvements"])
                   for city in player.cities)
        if held > victory:
            return
        cities = [city for city in player.cities if self.safe(player, city)]
        project = self.project(player, cities)
        if project is None:
            return
        _, _, index, wonder = project
        city = next(c for c in cities if c["index"] == index)
        if (city["building"] or {}).get("improvement") != wonder:
            if not player.act("build", city=index, improvement=wonder).get("ok"):
                return
        plan.add(index)
        place = player.at(city)
        self.deliver(player, place, index)
        if player.over:
            return
        city = player.city_at(place)
        price = city.get("price") if city else None
        if price and city["shield_box"] and price <= player.state["civ"]["gold"] - self.reserve:
            player.act("buy", city=index)
        if city:
            self.supply(player, cities, place, plan)

    def deliver(self, player, place, city):
        road, _ = player.field(LAND, place, 10 * player.parts, through=True)
        traders = [u for u in player.units if player.kind(u)["role"] == 7
                   and player.at(u) in road and player.terrain(player.at(u)) != OCEAN]
        for unit in sorted(traders, key=lambda u: (road[player.at(u)], u["index"])):
            target = player.city_at(place)
            if player.over or not target or not target["required"] or target["shield_box"] >= target["required"]:
                return
            player.mine.add(unit["index"])
            unit = player.go(unit, place)
            if unit and player.at(unit) == place:
                player.act("help_wonder", unit=unit["index"], city=city)

    def supply(self, player, cities, place, plan):
        deadline = player.hello["scenario"]["last_turn"]
        if deadline is not None and deadline - player.state["turn"] < 12:
            return
        road, _ = player.field(LAND, place, 8 * player.parts, through=True)
        suppliers = []
        for city in cities:
            at = player.at(city)
            if at == place or at not in road:
                continue
            goods = [i for i in city["can_build"]["units"] if player.kinds[i]["role"] == 7]
            if goods:
                kind = min(goods, key=lambda i: player.kinds[i]["cost"])
                days = player.kinds[kind]["cost"] * 10 / city["shields"] + road[at] / player.parts
                suppliers.append((days, city["index"], kind, city))
        if suppliers:
            _, index, kind, city = min(suppliers)
            if (city["building"] or {}).get("unit_type") == kind or player.act("build", city=index, unit_type=kind).get("ok"):
                plan.add(index)

    def judge(self, player, order, part):
        if order["action"] == "build" and order["city"] in player.known.get("wonder_production", {}):
            return False
