from city_care import infantry
from fixes.common import board, left, steps_to, uid
from fixes.finish_wonders import CODES, FIRST, TRADER, FinishWonders
from skills import LAND, OCEAN
from tactics import at


class LateWonders(FinishWonders):
    name = "late_wonders"
    symptom = "the nine points are there on turn 200, and then everybody breaks his treaty with us and takes them"
    does = ("After turn 200 all the computer's sides turn against a person who leads and has more than four towns, and where towns with points and wonders decide, they are what leads. So until `release` turns before the "
            "end no wonder is begun that would bring us to the strongest rival's points, as far as we know them. Meanwhile `carts` towns make caravans, which cost no upkeep, and they wait in the safest town. Then they become one wonder a turn, in "
            "`projects` towns.")
    numbers = {**FinishWonders.numbers, "release": 15, "carts": 2, "projects": 2, "stock": 60, "days": 12, "gate": True}
    costs = "What the wonders would have given us by themselves before."
    harm = "A game that ends before turn 200, or one in which nobody minds who leads: there `finish_wonders` is better. Whoever takes the store takes the plan."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.store = None

    def standing(self, seat):
        """(our points, the most that we know another to have): towns and wonders."""
        view, me = board(seat), seat.hello["civ"]
        points, held = {me: sum(n for p, n in view.points.items() if p in view.home)}, {at(c): c["owner"] for c in seat.state["seen_cities"]}
        for p in {(o["x"], o["y"]) for o in seat.hello["scenario"]["objectives"]} & held.keys():
            points[held[p]] = points.get(held[p], 0) + next(o["points"] for o in seat.hello["scenario"]["objectives"] if (o["x"], o["y"]) == p)
        for w in seat.state["wonders"]:
            owner = (w["in"] or {}).get("owner")
            if owner not in (None, me):
                points[owner] = points.get(owner, 0) + 1
        # Of two with the same number the one with the lower number of his side is called the first.
        rival = max((n - (me < o) for o, n in points.items() if o != me), default=0)
        return points[me], rival

    def hidden(self, seat):
        """Is it still too early for one more?"""
        mine, rival = self.standing(seat)
        return left(seat) > self.release and mine + 1 > rival

    def days_for(self, seat, c, wonder):
        """With the shields that wait in the store: a caravan brings what it cost."""
        days, stored = super().days_for(seat, c, wonder), 0
        if left(seat) <= self.release:
            stored = sum((seat.kinds[u["type"]]["cost"] or 0) * 10 for u in seat.state["units"] if seat.kinds[u["type"]]["role"] == TRADER)
        return max(days - stored / c["shields"], 0) + (at(c) != self.store)

    def before(self, seat, order):
        if order["action"] == "build" and self.count(seat) and order.get("improvement", 0) >= FIRST and self.hidden(seat):
            return False
        return super().before(seat, order)

    def apply(self, seat):
        if not self.count(seat):
            return
        if not self.hidden(seat):
            super().apply(seat)
            return
        trade = CODES.index("Tra")
        if trade not in seat.state["civ"]["advances"]:
            if self.goal != trade and seat.act("research_goal", advance=trade).get("ok"):
                self.goal = trade
        elif self.research:
            self.aim(seat)
        self.sites, self.suppliers = {}, set()
        for i in [i for i, who in self.kit.memory.armies.items() if who == self.name]:
            del self.kit.memory.armies[i]
        view = board(seat)
        if self.store not in view.home:
            self.store = max(view.home, key=lambda p: (any(b["id"] == 1 for b in view.home[p]["improvements"]), view.points.get(p, 0), len(infantry(view, p)), p), default=None)
        if self.store is None:
            return
        carts = [u for u in view.units if view.kind(u)["role"] == TRADER and view.terrain(at(u)) != OCEAN]
        for u in carts:
            self.kit.memory.armies[uid(u)] = self.name
            if at(u) != self.store and u["moves_left"] > 0:
                self.bring(seat, u)
                if seat.over:
                    return
            elif u["moves_left"] > 0 and u["orders"] not in (1, 2, 3):
                seat.act("fortify", unit=u["index"])
        if len(carts) < self.stock:
            self.make(seat)

    def bring(self, seat, u):
        view = board(seat)
        cost, via = view.field(LAND, self.store, (view.kind(u)["flags"] or 0) & 0x202, reverse=True)
        if at(u) not in cost:
            return
        with seat.because("It waits with the others until nobody can take the wonders away any more."):
            for p in steps_to(via, at(u), self.store):
                now = next((m for m in seat.state["units"] if uid(m) == uid(u)), None)
                if not now or now["moves_left"] <= 0 or not seat.act("move", unit=u["index"], to=list(p), **({"plain": True} if p in view.home else {})).get("ok"):
                    return

    def make(self, seat):
        """The strongest calm towns with guards, from which a caravan can come."""
        view, rows = board(seat), []
        road = view.field(LAND, self.store, reverse=True)[0]
        for c in seat.state["cities"]:
            kinds = [k for k in c["can_build"]["units"] if seat.kinds[k]["role"] == TRADER]
            if kinds and at(c) in road and self.fit(seat, view, c):
                rows.append((-c["shields"], c["index"], min(kinds, key=lambda k: (seat.kinds[k]["cost"], k)), c))
        for _, index, kind, c in sorted(rows, key=lambda r: r[:3])[: self.carts]:
            if (c["building"] or {}).get("unit_type") == kind or seat.act("build", city=index, unit_type=kind).get("ok"):
                self.suppliers.add(index)


FIX = LateWonders
