from city_care import approached, infantry
from fixes import Fix
from fixes.common import board, floors_of, garrisoned, left
from tactics import at


class SpendGold(Fix):
    name = "spend_gold"
    symptom = "hundreds or thousands of gold lie unused"
    does = ("What is above `reserve` is spent, at most `share` of it a turn: first guards for towns in danger, then whatever attackers the towns "
            "nearest to the enemy are building. In the last `end` turns the reserve is spent as well, on guards and attackers that still come in time.")
    numbers = {"reserve": 200, "share": 0.5, "spend": 2000, "end": 8, "dear": 4.0}
    costs = "The gold, and the upkeep in shields of what it buys; nothing above `dear` gold a shield."
    harm = "A plan that saves for something: buying towns with Diplomats, a government, tribute."

    def purse(self, seat):
        gold = seat.state["civ"]["gold"]
        if left(seat) <= self.end:
            return max(0, gold)
        return max(0, int(min(self.spend, (gold + self.paid - self.reserve) * self.share) - self.paid))

    def apply(self, seat):
        if left(seat) < 1:
            return      # what is bought today stands there tomorrow
        view = board(seat)
        floors = floors_of(seat, view)
        danger = sorted((p for p in view.home if approached(view, p) and len(infantry(view, p)) < 3), key=lambda p: (-view.points.get(p, 0), p))
        for p in danger:
            if self.purse(seat) > 20:
                garrisoned(seat, self, p, max(floors[p], 2), {**floors, p: 2})
        foes = [p for p, c in view.away.items() if view.ties.get(c["owner"], "War") == "War"]
        if not foes:
            return
        rows = []
        for c in seat.state["cities"]:
            kind = (c.get("building") or {}).get("unit_type")
            missing = (c.get("required") or 0) - (c.get("shield_box") or 0)
            if kind is None or not c.get("price") or missing <= 0 or c["price"] > self.dear * missing or not seat.kinds[kind]["attack"] or seat.kinds[kind]["role"] >= 5:
                continue
            far = min((view.apart(at(c), f) for f in foes if f[1] // 1024 == at(c)[1] // 1024), default=99)
            if far <= 3 * max(left(seat), 1):
                rows.append((far, c["price"], c["index"]))
        for _, price, index in sorted(rows):
            if price <= self.purse(seat):
                self.buy(seat, index, "Gold that lies still wins nothing: an attacker near the enemy.")


FIX = SpendGold
