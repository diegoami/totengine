from city_care import food_box
from fixes import Fix


class NoStarving(Fix):
    name = "no_starving"
    symptom = "towns starve: they lose citizens and the Settlers or units that eat there"
    does = ("A town whose food box runs out within `turns` turns works the best free square for food in place of its poorest one, as long as that "
            "brings food and no disorder.")
    numbers = {"turns": 3, "changes": 3}
    costs = "Shields and trade of the squares it leaves."
    harm = "Hardly any. A town that builds the decisive unit may rather lose a citizen."

    def food(self, seat, c, k):
        dx, dy = seat.hello["city_squares"][k]
        x = c["x"] + dx
        q = seat.squares.get((x if seat.flat else x % seat.width, c["y"] + dy))
        return -1 if not q else (seat.ground((q[0], q[1]))["food"] or 0) + bool(q[3])

    def apply(self, seat):
        for index in [c["index"] for c in seat.state["cities"]]:
            for _ in range(self.changes):
                c = next((c for c in seat.state["cities"] if c["index"] == index), None)
                if not c or (c["food"] or 0) >= 0 or (food_box(c) or 0) + self.turns * c["food"] >= 0:
                    break
                free = [k for k in range(20) if k not in c["worked"]]
                poor = min((k for k in c["worked"] if k != 20), key=lambda k: self.food(seat, c, k), default=None)
                if not free or poor is None:
                    break
                best = sorted(free, key=lambda k: -self.food(seat, c, k))[:3]
                if self.food(seat, c, best[0]) <= self.food(seat, c, poor) or not self.swap(seat, c, poor, best):
                    break

    def swap(self, seat, c, poor, best):
        with seat.because(f"{c['name']} starves: it works another square."):
            if not seat.act("work", city=c["index"], square=poor).get("ok"):
                return False
            for k in best:      # another town may work there, or an enemy stand there
                r = seat.act("work", city=c["index"], square=k)
                now = r.get("city") if r.get("ok") else None
                if now and k in now["worked"]:
                    if now["food"] > c["food"] and (c["disorder"] or not now["disorder"]):
                        return True
                    seat.act("work", city=c["index"], square=k)
            seat.act("work", city=c["index"], square=poor)
        return False


FIX = NoStarving
