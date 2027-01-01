"""Federal practice on Prince. Use infantry where the AI orders field guns."""

from standard import Tweak, led


SCENARIO, CIV = "Scenario/CIVILWAR/civilwar.SCN", 5


class InfantryForFieldArtillery(Tweak):
    reason = "Union infantry can attack the towns that field artillery cannot take"

    def morning(self, p):
        infantry = p.named_kind("U Infantry")["id"]
        for city in p.cities:
            if (city["building"] or {}).get("name") == "Field Artillery" and infantry in city["can_build"]["units"]:
                p.act("build", city=city["index"], unit_type=infantry)

    def judge(self, p, order, part):
        if order["action"] != "build" or order.get("unit_type") != p.named_kind("Field Artillery")["id"]:
            return None
        infantry = p.named_kind("U Infantry")["id"]
        city = next(c for c in p.cities if c["index"] == order["city"])
        if infantry in city["can_build"]["units"]:
            return False if (city["building"] or {}).get("unit_type") == infantry else {**order, "unit_type": infantry}


PLAYER = led([InfantryForFieldArtillery()])
