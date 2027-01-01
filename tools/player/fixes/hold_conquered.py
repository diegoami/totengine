from city_care import infantry
from fixes import Fix
from fixes.common import board, call_up, floors_of, garrisoned, healthy, left, spare_guards
from skills import LAND
from tactics import at


class HoldConquered(Fix):
    name = "hold_conquered"
    symptom = "a town is taken and lost again within a few turns, with one unit or none in it"
    does = ("For `turns` turns after a conquest the last `guards` healthy defenders may not march on, the wounded stay inside until they are "
            "well, and men from towns near by, then a bought guard or walls, fill what is missing.")
    numbers = {"guards": 2, "turns": 6, "well": 0.5, "days": 3, "spend": 150, "reserve": 50, "walls": True}
    costs = "The army is smaller by `guards` for each conquest and waits for the wounded; up to `spend` gold a turn."
    harm = "A war that is won by speed, or an army of few: then one guard, or none for towns without points."

    def recent(self, seat, place):
        since = self.kit.memory.since(seat, place)
        return since is not None and since <= self.turns

    def before(self, seat, order):
        if order["action"] not in ("move", "goto", "paradrop", "airlift", "disband") or "unit" not in order:
            return None
        u = next((u for u in seat.state["units"] if u["index"] == order["unit"]), None)
        if not u or not any(at(c) == at(u) for c in seat.state["cities"]) or not self.recent(seat, at(u)):
            return None
        view = board(seat)
        k = view.kind(u)
        if k["domain"] != LAND or k["role"] >= 5:
            return None
        if order["action"] == "move" and tuple(order["to"]) in view.theirs:
            return None     # a blow out of the town is part of holding it
        if not healthy(u, self.well):
            return False
        men = sorted((m for m in infantry(view, at(u)) if healthy(m)), key=view.shield, reverse=True)
        return False if u["index"] in [m["index"] for m in men[: self.guards]] else None

    def apply(self, seat):
        view = board(seat)
        places = [p for p in view.home if self.recent(seat, p)]
        if not places:
            return
        floors = floors_of(seat, view)
        places.sort(key=lambda p: (-view.points.get(p, 0), self.kit.memory.won.get(p, 0)))
        for p in places:
            floors[p] = max(floors[p], self.guards)
        for p in places:
            garrisoned(seat, self, p, self.guards, floors, self.walls and left(seat) > 3)
        view = board(seat)
        needs = {p: self.guards - len(infantry(view, p)) for p in places if p in view.home}
        call_up(seat, self, {p: n for p, n in needs.items() if n > 0}, spare_guards(view, floors, self.kit.memory), self.days)


FIX = HoldConquered
