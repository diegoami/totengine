from fixes import Fix
from fixes.common import left

SCIENCE, TRADE, BARE = (6, 12, 26), (5, 10, 22), (3, 9, 13, 15, 16, 18, 19, 20, 21, 23, 24, 25, 30, 31)      # Library, University, Research Lab; Marketplace, Bank, Stock Exchange; what only builds or feeds
KEPT = (1, 2, 4, 8, 11, 14, 27, 28)     # Palace, Barracks, Temple, City Walls, Cathedral, Colosseum, SAM battery, Coastal Fortress


class SellBuildings(Fix):
    name = "sell_buildings"
    symptom = "a rich and old empire without money, in a scenario with an end"
    does = ("Each town sells one building a turn that does not earn its upkeep: libraries and universities, markets and banks where taxes are small, and in the last "
            "`end` turns all that neither guards nor calms. The gold is for the other fixes.")
    numbers = {"end": 10, "within": 120, "floor": 1000}
    costs = "Research, and growth in the end. It stops while there are `floor` gold, except in the last turns."
    harm = "An invention that the plan waits for; a long game; gold that nobody spends (use it with spend_gold or buy_towns)."

    def apply(self, seat):
        turns = left(seat)
        if turns > self.within or turns < 1:
            return
        upkeep = {i["id"]: i.get("upkeep") or 0 for i in seat.hello["improvements"]}
        for c in list(seat.state["cities"]):
            if seat.state["civ"]["gold"] >= self.floor and turns > self.end:
                return
            have = {b["id"] for b in c["improvements"] if not b.get("wonder")} - set(KEPT)
            idle = [i for i in SCIENCE if i in have]
            idle += [i for i in TRADE if i in have and (c.get("tax") or 0) / 4 < upkeep.get(i, 0)]
            if turns <= self.end:
                idle += [i for i in (*BARE, *TRADE) if i in have and i not in idle]
            for i in idle:
                with seat.because(f"{c['name']} keeps only what earns its upkeep or guards it."):
                    if seat.act("sell", city=c["index"], improvement=i).get("ok"):
                        break


FIX = SellBuildings
