"""Japanese Prince practice. Buy objectives reachable by mainland Diplomats."""

from fixes.buy_towns import BuyTowns
from standard import Tweak, led


SCENARIO, CIV = "Scenario/EASTWIND/EASTWIND.SCN", 2


class MainlandPurchases(BuyTowns):
    route = (
        "Peking", "Shanghai", "Nanking", "Tsingtao", "Nanning", "Kunming",
        "Chankiang", "Hanoi", "Hong Kong", "Vientiane", "Saigon", "Bangkok",
        "Mandalay", "Rangoon", "Singapore",
    )

    def goals(self, view):
        places = {view.away[place]["name"]: place for place in super().goals(view)}
        return [places[name] for name in self.route if name in places]


class MainlandEnvoys(Tweak):
    reason = "Diplomats use the mainland roads to try to buy objectives"

    def morning(self, p):
        campaign = p.known.get("mainland purchases")
        if campaign is None:
            campaign = p.known["mainland purchases"] = MainlandPurchases(
                envoys=8, each=900, days=6, reserve=200, spend=3000,
            )
        campaign.paid = 0
        first_order = len(p.orders)
        campaign.apply(p)
        p.mine.update(order["unit"] for order in p.orders[first_order:] if order.get("action") == "move")


PLAYER = led([MainlandEnvoys()])
