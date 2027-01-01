from fixes import Fix
from fixes.common import board, unit_of, uid
from skills import OCEAN, SEA
from tactics import at


class EscortedShips(Fix):
    name = "escorted_ships"
    symptom = "loaded transports are sunk with all aboard"
    does = ("A loaded transport does not end a step beside an enemy warship unless it is going ashore. In the evening one that lies in danger goes into a "
            "port of ours in reach, or a warship near by joins it.")
    numbers = {"reach": 6}
    costs = "A day's voyage now and then; warships that do not hunt."
    harm = "A landing that must be forced under the guns of a fleet. Submarines and ships beyond sight are not known to it."

    def sharks(self, view):
        ships = [u for u in view.hostiles if view.kind(u)["domain"] == SEA]
        return {q for u in ships for q in [at(u), *view.around(at(u))]}

    def loaded(self, view, u):
        k = view.kind(u)
        return k["domain"] == SEA and k["hold"] and view.terrain(at(u)) == OCEAN and any(view.kind(v)["domain"] != SEA for v in view.ours[at(u)])

    def before(self, seat, order):
        if order["action"] != "move":
            return None
        view = board(seat)
        u = next((u for u in view.units if u["index"] == order["unit"]), None)
        if not u or not view.kind(u)["hold"] or view.kind(u)["domain"] != SEA:
            return None
        to = tuple(order["to"])
        sharks = self.sharks(view)
        if to in view.home or to in view.theirs or to not in sharks or at(u) in sharks or not self.loaded(view, u):
            return None
        return None if any(p in view.away or p in view.ours and p not in view.home for p in view.around(to)) else False

    def apply(self, seat):
        view = board(seat)
        for ship in [u for u in view.units if self.loaded(view, u)]:
            view, u = board(seat), unit_of(seat, uid(ship))
            if not u or at(u) not in self.sharks(view):
                continue
            if u["moves_left"] > 0:
                best, via = view.field(SEA, at(u), budget=u["moves_left"])
                ports = [p for p in best if p in view.home]
                if ports:
                    self.sail(seat, u, via, min(ports, key=best.get), "Enemy warships are beside it: into port.")
                    continue
            if any(view.kind(s)["domain"] == SEA and not view.kind(s)["hold"] and view.kind(s)["defense"] for s in view.ours[at(u)]):
                continue
            for s in sorted(view.units, key=lambda s: -(view.kind(s)["defense"] or 0)):
                k = view.kind(s)
                if k["domain"] != SEA or k["hold"] or s["moves_left"] <= 0 or view.apart(at(s), at(u)) > self.reach or k["defense"] <= view.kind(u)["defense"]:
                    continue
                best, via = view.field(SEA, at(s), goal=at(u), budget=s["moves_left"])
                if at(u) in best:
                    self.sail(seat, s, via, at(u), "It covers the transport.")
                    break

    def sail(self, seat, u, via, goal, why):
        steps = [goal]
        while steps[-1] != at(u):
            steps.append(via[steps[-1]])
        with seat.because(why):
            for p in steps[-2::-1]:
                if not seat.act("move", unit=u["index"], to=list(p)).get("ok"):
                    break
        seat.look()


FIX = EscortedShips
