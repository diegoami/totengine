from fixes import Fix
from fixes.common import at_war, board, day_of, left, steps_to, uid
from skills import LAND, OCEAN
from tactics import at

ENVOY = 6


class BuyTowns(Fix):
    name = "buy_towns"
    symptom = "the army cannot take what is missing, but there is gold; or a point town was lost and nobody can win it back"
    does = ("Keeps `envoys` Diplomats, sends each to a point town of an enemy within `days` turns, those that were ours first, and there incites a revolt if "
            "the price is at most `each` gold a point. The town comes with its garrison.")
    numbers = {"envoys": 2, "each": 500, "days": 8, "reserve": 50, "spend": 3000}
    costs = "The price: (gold of its owner + 1000) / (distance to his capital + 3) x size, half if it was ours once; 30 shields an envoy."
    harm = "No gold, no use. Capitals cannot be bought, nor towns with a Courthouse under Democracy; spend_gold takes the money away from it."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.once, self.asked = set(), {}

    def goals(self, view):
        """What is worth an envoy, the best first; not a town that has just asked too much."""
        now = view.state["turn"]
        rows = [(p not in self.once, -view.points[p], p) for p in view.away if p in view.points and at_war(view, p)
                and now - self.asked.get(p, -99) >= 6]
        return [p for _, _, p in sorted(rows)]

    def apply(self, seat):
        view = board(seat)
        self.once |= set(view.home)
        goals, free = self.goals(view)[:8], [uid(u) for u in view.units if view.kind(u)["role"] == ENVOY and view.terrain(at(u)) != OCEAN]
        for goal in goals:
            if not free or seat.over:
                break
            view = board(seat)
            fields = {}
            rows = []
            for u in view.units:
                if uid(u) not in free:
                    continue
                flags = (view.kind(u)["flags"] or 0) & 0x202
                if flags not in fields:
                    fields[flags] = view.field(LAND, goal, flags, reverse=True)
                cost = fields[flags][0].get(at(u))
                if cost is not None and cost <= self.days * (view.kind(u)["move"] or 1):
                    rows.append((cost, uid(u), flags))
            if rows:
                _, ident, flags = min(rows)
                free.remove(ident)
                self.go(seat, ident, goal, fields[flags][1])
        if left(seat) > self.days // 2 and goals:
            self.hire(seat, goals[0])

    def go(self, seat, ident, goal, via):
        view = board(seat)
        u = next(u for u in view.units if uid(u) == ident)
        way = steps_to(via, at(u), goal)
        if way is None or u["moves_left"] <= 0:
            return
        with seat.because("An envoy goes to a town that can be bought."):
            for step in day_of(view, {**u}, way[:-1]):
                if not seat.act("move", unit=u["index"], to=list(step)).get("ok"):
                    break
        u = next((u for u in seat.state["units"] if uid(u) == ident), None)
        view = board(seat)
        if not u or u["moves_left"] <= 0 or goal not in view.around(at(u)) or goal not in view.away:
            return
        city = view.away[goal]
        price = seat.act("price", unit=u["index"], city=city["index"]).get("price")
        if not price or price > self.purse(seat) or price > self.each * view.points[goal]:
            self.asked[goal] = seat.state["turn"]
            return
        gold = seat.state["civ"]["gold"]
        with seat.because(f"{city['name']} is for sale at {price}."):
            seat.act("incite", unit=u["index"], city=city["index"])
        self.paid += max(0, gold - seat.state["civ"]["gold"])
        if not seat.over:
            seat.look()

    def hire(self, seat, goal):
        """The quiet town nearest to the goal builds the envoy that is missing."""
        view = board(seat)
        envoy = {i for i, k in seat.kinds.items() if k["role"] == ENVOY}
        have = sum(u["type"] in envoy for u in view.units) + sum((c.get("building") or {}).get("unit_type") in envoy for c in seat.state["cities"])
        if have >= self.envoys:
            return
        able = [c for c in seat.state["cities"] if envoy & set(c["can_build"]["units"]) and ("unit_type" in (c["building"] or {}) or not c["shield_box"])
                and at(c) not in view.risk]
        if able:
            c = min(able, key=lambda c: (view.apart(at(c), goal), c["index"]))
            kind = min(envoy & set(c["can_build"]["units"]), key=lambda i: seat.kinds[i]["cost"])
            with seat.because("Somebody must ask the price of the town that is missing."):
                if seat.act("build", city=c["index"], unit_type=kind).get("ok"):
                    self.buy(seat, c["index"], "The envoy is wanted soon.")


FIX = BuyTowns
