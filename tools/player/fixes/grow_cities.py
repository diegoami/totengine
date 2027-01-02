import math

from fixes import Fix
from fixes.land import number, player
from skills import LAND, OCEAN

SETTLER = 5
RADIUS = [(dx, dy) for dx in range(-4, 5) for dy in range(-4, 5)
          if (dx + dy) % 2 == 0 and abs(dx) + abs(dy) <= 6 and (abs(dx) + abs(dy)) // 2 <= 2 and abs(dx) < 5 and abs(dy) < 5
          and (dx, dy) not in ((4, 0), (-4, 0), (0, 4), (0, -4))]


def at(u):
    return (u["x"], u["y"])


def settlers(seat):
    return [u for u in seat.state["units"] if seat.kinds[u["type"]]["role"] == SETTLER]


def square_worth(seat, p):
    """Food first, then shields, then trade, as the ground stands and with a special on it or a river."""
    q = seat.squares.get(p)
    if not q:
        return 0.0
    t = seat.ground(p)
    food, shields, trade = number(t, "food"), number(t, "shields"), t["trade"] or 0
    if q[3]:
        food, shields = food + 1.5, shields + 1
    return 2.0 * food + 1.6 * shields + 0.9 * (trade + (q[4] and 1))


class GrowCities(Fix):
    name = "grow_cities"
    symptom = "a new game on an empty land, and four towns after a hundred turns"
    does = ("Settlers go to the best place for a town within `days` and found it there, `apart` squares from the next; while there is such a place they do nothing else. "
            "Who finds none is left to the program. `build_up` has the towns make Settlers as long as there is room.")
    numbers = {"apart": 3, "berth": 3, "days": 14, "least": 14.0, "most": 30}
    costs = "A citizen and the work of a town for each Settlers; towns that stand closer grow less large."
    harm = "A scenario whose land is taken, or that ends before a town pays."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.goals, self.open, self.hope, self.beyond = {}, [], None, 0

    def __deepcopy__(self, memo):
        new = type(self)(**self.set)
        new.kit, new.goals, new.open = self.kit, dict(self.goals), list(self.open)
        return new

    def worth(self, seat, p, taken):
        """What a town there would work, the squares of other towns left out."""
        rows = sorted((square_worth(seat, q) for q in ((p[0] + dx, p[1] + dy) for dx, dy in RADIUS) if q != p and q not in taken), reverse=True)
        sea = any(seat.terrain(q) == OCEAN for q in seat.around(p))
        centre = square_worth(seat, p)
        return sum(w * f for w, f in zip(rows, (1, .9, .8, .7, .6, .5, .4, .3))) + centre + (1.5 if sea else 0) + (1.5 if seat.squares[p][4] else 0)

    def sites(self, seat):
        ours = [at(c) for c in seat.state["cities"]]
        theirs = [at(c) for c in seat.state["seen_cities"]]
        taken = {(c[0] + dx, c[1] + dy) for c in ours + theirs for dx, dy in RADIUS}
        strangers = {at(u) for u in seat.state["seen_units"]}
        out = {}
        for p in seat.squares:
            t = seat.terrain(p)
            if t in (None, OCEAN) or t in (5, 7) or seat.ground(p).get("closed") or p in strangers or seat.squares[p][5] & 0x40 or not 1 < p[1] % 1024 < seat.hello["map"]["height"] - 2:
                continue
            if any(seat.apart(p, c) < self.apart for c in ours) or any(seat.apart(p, c) < self.berth for c in theirs):
                continue
            w = self.worth(seat, p, taken)
            if w >= self.least:
                out[p] = w
        return out

    def chosen(self, seat, u, sites, gone):
        """The best place for this one: what it is worth less the days to get there."""
        if seat.terrain(at(u)) in (None, OCEAN):
            return None
        cost, _ = seat.field(LAND, at(u), self.days * seat.parts)
        best = None
        for p, d in cost.items():
            if p not in sites or any(seat.apart(p, g) < self.apart for g in gone):
                continue
            value = sites[p] * (0.97 if self.goals.get(u["id"]) != p else 1.05) - 1.1 * d / seat.parts
            if best is None or value > best[0]:
                best = (value, p)
        return best and best[1]

    def apply(self, seat):
        seat = player(seat)
        if len(seat.state["cities"]) >= self.most:
            self.open = []
            return
        sites = self.sites(seat)
        gone = []
        for u in sorted(settlers(seat), key=lambda u: u["id"]):
            u = next((v for v in seat.state["units"] if v["index"] == u["index"]), None)
            goal = u and self.chosen(seat, u, sites, gone)
            if not goal:
                self.goals.pop(u and u["id"], None)
                continue
            self.goals[u["id"]] = goal
            gone.append(goal)
            with seat.because("A town is to stand there: the land feeds it."):
                if at(u) != goal and u["moves_left"] > 0:
                    u = seat.go(u, goal)
                if u and at(u) == goal and u["moves_left"] > 0:
                    done = seat.act("found_city", unit=u["index"])
                    seat.look()
                    if not done.get("ok"):
                        sites.pop(goal, None)
            if seat.over:
                return
        # Room that is left, for who decides what the towns build: places so far apart that each can be used.
        left, towns = [], [at(c) for c in seat.state["cities"]]
        for p in sorted(sites, key=lambda p: (-sites[p], p)):
            if all(seat.apart(p, q) >= self.apart for q in (*left, *gone, *towns)):
                left.append(p)
        self.open = self.reached(seat, left)

    def room(self, seat):
        """Places that we know of; and one more while the land by our towns goes on into the unknown."""
        if self.hope != seat.state["turn"]:
            towns = [at(c) for c in seat.state["cities"]]
            edge = any(seat.terrain(p) not in (None, OCEAN, 7) and any(q not in seat.squares for q in seat.around(p))
                       and any(seat.apart(p, c) <= 8 for c in towns) for p in seat.squares)
            self.hope, self.beyond = seat.state["turn"], int(edge and len(towns) < self.most)
        return max(len(self.open), self.beyond)

    def reached(self, seat, places):
        """Those of the places that somebody from one of our towns can walk to."""
        if not places:
            return []
        out = set()
        for c in seat.state["cities"]:
            cost, _ = seat.field(LAND, at(c), self.days * seat.parts, None, True)
            out |= {p for p in places if p in cost}
            if len(out) == len(places):
                break
        return [p for p in places if p in out]

    def before(self, seat, order):
        seat = player(seat)
        u = next((u for u in seat.state["units"] if u["index"] == order.get("unit")), None)
        if u and seat.kinds[u["type"]]["role"] == SETTLER and (u["id"] in self.goals or self.open or seat.state["turn"] < 3):
            return False
        return None


FIX = GrowCities
