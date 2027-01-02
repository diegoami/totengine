"""Save gold to buy back the objectives that have fallen to the Vandals."""

from fixes.buy_towns import BuyTowns, ENVOY
from standard import Garrison, Keep, Only, Peace, Tweak, Use, led


SCENARIO, CIV = "FallRome/SCN/ROMFALL_VAN.scn", 1
VANDALS = 4


class VandalTowns(BuyTowns):
    def goals(self, view):
        return [place for place in super().goals(view) if view.away[place]["owner"] == VANDALS]


class BuyBack(Tweak):
    reason = "Diplomats can buy back what the Vandals took"

    def judge(self, player, order, part):
        if order["action"] in ("move", "goto", "disband"):
            unit = player.unit(order["unit"])
            if unit and player.kind(unit)["role"] == ENVOY:
                return False
        return None

    def evening(self, player):
        if "vandal_buyer" not in player.known:
            player.known["vandal_buyer"] = VandalTowns(envoys=4, each=800, days=12, reserve=200)
        buyer = player.known["vandal_buyer"]
        buyer.paid = 0
        player.look()
        buyer.apply(player)


PLAYER = led(
    [
        Peace(3, 5, 7, every=4),
        Only(Garrison(4, ((38, 96),), reach=12, give_every=2), first=50),
        Keep(3000, but=("Diplomat", "Spy")),
        Use([{"sell_buildings": {"floor": 3000}}]),
        BuyBack(),
    ],
    use=["good_odds", "hold_conquered"],
)
