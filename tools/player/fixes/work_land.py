from fixes import Fix
from fixes.land import number, player
from fixes.grow_cities import at, settlers
from skills import LAND, OCEAN

IRRIGATION, MINE, ROAD, RAIL, POLLUTED = 4, 8, 0x10, 0x20, 0x80
CITY = 0x02
JOBS = range(4, 11)     # a unit's `orders` while it works the land
DESERT, PLAINS, GRASS, FOREST, HILLS = range(5)
RAILROAD = 67


class WorkLand(Fix):
    name = "work_land"
    symptom = "the towns work squares without a road: no trade, and so no science"
    does = ("Settlers who found no town build roads on the squares that the towns work, then water them or dig, whatever brings most for the days it takes, near the town first; later rails. "
            "`build_up` keeps `each` of them for a town.")
    numbers = {"each": 0.6, "trade": 1.6, "food": 1.5, "shields": 1.2, "reach": 8}
    costs = "A citizen, and a food or two a turn, for each."
    harm = "A scenario whose land is worked already; Settlers in the open while the enemy is near."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.never, self.goals = {}, {}

    def worked(self, seat):
        """The squares that the towns work now, and those round a town that it will work next."""
        offsets, out = seat.hello["city_squares"], {}
        for c in seat.state["cities"]:
            rows = set(c["worked"])
            for i, (dx, dy) in enumerate(offsets):
                p = (c["x"] + dx if seat.flat else (c["x"] + dx) % seat.width, c["y"] + dy)
                if (dx, dy) == (0, 0) or p not in seat.squares or seat.terrain(p) == OCEAN:
                    continue
                out[p] = max(out.get(p, 0), 1.0 if i in rows else 0.22)
        return out

    def jobs(self, seat, p, share):
        """What is worth doing there: (worth, days, action)."""
        q, t, despot = seat.squares[p], seat.terrain(p), seat.state["civ"]["government"] <= 1
        bits, ground, out = q[5], seat.ground(p), []
        if bits & CITY and not bits & 0xC0 & bits or seat.city_at(p):
            return []
        day = ground["move_cost"] or 1
        if bits & POLLUTED and bits & 0xC2 == POLLUTED:
            out.append((6.0, 4, "pollution"))
        if not bits & ROAD:
            pays = t in (DESERT, PLAINS, GRASS)
            out.append(((self.trade if pays else 0.15) * share, 2 * day, "road"))
        elif not bits & RAIL and RAILROAD in (seat.state["civ"].get("advances") or []):
            out.append((0.5 * share * max(1, number(ground, "shields")), 3 * day, "road"))
        if not bits & (IRRIGATION | MINE):
            food = number(ground, "food")
            if t in (DESERT, PLAINS) or t == GRASS and not (despot and food >= 2):
                out.append((self.food * share, 5, "irrigation"))
            if t == HILLS and not despot:
                out.append((3 * self.shields * share * 0.6, 10, "mine"))
        return out

    def apply(self, seat):
        seat = player(seat)
        grow = next((f for f in self.kit.fixes if f.name == "grow_cities"), None)
        free = [u for u in settlers(seat) if not (grow and u["id"] in grow.goals) and u["orders"] not in JOBS and u["moves_left"] > 0]
        if not free:
            return
        now = {at(u) for u in settlers(seat) if u["orders"] in JOBS}
        squares, turn = self.worked(seat), seat.state["turn"]
        danger = {q for u in seat.enemies() if seat.kind(u)["attack"] for q in (at(u), *seat.around(at(u)))}
        todo = {p: [j for j in self.jobs(seat, p, share) if self.never.get((p, j[2]), 0) < turn] for p, share in squares.items()
                if p not in now and p not in danger and not seat.foreign_city_at(p)}
        todo = {p: j for p, j in todo.items() if j}
        for u in sorted(free, key=lambda u: u["id"]):
            for _ in range(3):
                u = next((v for v in seat.state["units"] if v["index"] == u["index"] and v["id"] == u["id"]), None)
                if not u or u["moves_left"] <= 0 or seat.over:
                    break
                cost, _ = seat.field(LAND, at(u), self.reach * seat.parts)
                best = max(((w / (d + 1.0 + cost[p] / seat.parts), p, a) for p, jobs in todo.items() if p in cost for w, d, a in jobs), default=None)
                if not best:
                    break
                _, p, action = best
                with seat.because("The land that a town works is to bring more."):
                    if at(u) != p:
                        u = seat.go(u, p)
                    if not u or at(u) != p:
                        todo.pop(p, None)
                        break
                    if u["moves_left"] <= 0:
                        todo.pop(p, None)
                        break
                    if seat.act(action, unit=u["index"]).get("ok"):
                        todo.pop(p, None)
                        break
                self.never[p, action] = turn + 25   # no water near, or whatever it is: not soon again
                todo[p] = [j for j in todo[p] if j[2] != action]
                if not todo[p]:
                    del todo[p]

    def before(self, seat, order):
        seat = player(seat)
        u = next((u for u in seat.state["units"] if u["index"] == order.get("unit")), None)
        return False if u and seat.kinds[u["type"]]["role"] == 5 else None


FIX = WorkLand
