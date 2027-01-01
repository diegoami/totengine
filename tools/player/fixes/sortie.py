from city_care import approached, infantry
from fixes import Fix
from fixes.common import beside, board, left, soldier, today, town, uid, unit_of, walk
from skills import OCEAN
from tactics import at


class Sortie(Fix):
    name = "sortie"
    symptom = "enemies stand before a town for days and choose their hour, and where attack is stronger than defence the town falls, guards or no"
    does = ("Every enemy in the open within `near` squares of a town of ours is struck today by whoever wins `odds` of the time, the largest stack first, and the striker goes back behind walls if he can. "
            "Attackers stay in a town as long as an enemy is near it, and nobody is disbanded there; until turn `keep` no attacker is, anywhere. A town with a guard and an enemy near builds and buys the unit that strikes hardest for its shields.")
    numbers = {"near": 3, "odds": 0.6, "strikes": 30, "spend": 300, "reserve": 20, "build": True, "keep": 30}
    costs = "Work and gold of the towns at the front; now and then the striker."
    harm = "Where defence is stronger than attack, and for a side that has no land front."

    def strong(self, seat, t):
        k = seat.kinds[t]
        return k["attack"] * k["hp"] * k["firepower"]

    def striker(self, view, u):
        k = view.kind(u)
        return soldier(view, u) and k["attack"] > k["defense"]

    def threatened(self, view):
        """Places in the open with enemies near our towns: {place: how many}."""
        out = {}
        for u in view.hostiles:
            p = at(u)
            if p not in out and p not in view.away and view.terrain(p) != OCEAN and any(view.apart(p, h) <= self.near for h in view.home):
                out[p] = len(view.foes_at(p))
        return out

    def before(self, seat, order):
        if order["action"] not in ("move", "goto", "disband") or "unit" not in order:
            return None
        u = next((u for u in seat.state["units"] if u["index"] == order["unit"]), None)
        if not u:
            return None
        view, here = board(seat), at(u)
        if order["action"] == "disband" and self.striker(view, u) and seat.state["turn"] <= self.keep:
            return False
        if here not in view.home or not soldier(view, u) or not any(view.apart(here, p) <= self.near for p in self.threatened(view)):
            return None
        if order["action"] == "disband":
            return False
        to = tuple(order["to"])
        if not self.striker(view, u) or to in view.home or to in view.away:
            return None
        if view.foes_at(to) and to in view.around(here):
            odds = view.duel(u, to)["win_estimate"]
            return None if odds is not None and odds >= self.odds else False
        return False

    def apply(self, seat):
        tired = set()
        for _ in range(self.strikes):
            view, best = board(seat), None
            for p, n in self.threatened(view).items():
                close = any(view.apart(p, h) <= 1 for h in view.home)
                for u in view.units:
                    if u["moves_left"] <= 0 or not view.kind(u)["attack"] or not soldier(view, u) or (uid(u), p) in tired or view.apart(at(u), p) > 12:
                        continue
                    spot = beside(view, u, p)
                    if not spot:
                        continue
                    if spot[0] != at(u) and at(u) in view.home and len(infantry(view, at(u))) <= (u in infantry(view, at(u))):
                        continue        # nobody would be left in the town
                    odds = view.duel(u, p)["win_estimate"]
                    if odds is None or odds < self.odds:
                        continue
                    row = (close, n, spot[0] in view.home, round(odds, 1), -(view.kind(u)["cost"] or 0), -u["index"])
                    if best is None or row > best[0]:
                        best = row, u, p, spot
            if best is None:
                break
            _, u, p, (spot, via) = best
            tired.add((uid(u), p))
            with seat.because("It stands before our town: whoever strikes first wins here."):
                if spot != at(u) and not walk(seat, uid(u), via, spot):
                    if seat.over:
                        return
                    continue
                if seat.over or not unit_of(seat, uid(u)):
                    return
                seat.act("move", unit=u["index"], to=list(p))
            if seat.over:
                return
            self.home(seat, uid(u))
            if seat.over:
                return
        if self.build and left(seat) > 3:
            self.arm(seat)

    def home(self, seat, i):
        u, view = unit_of(seat, i), board(seat)
        if not u or u["moves_left"] <= 0 or at(u) in view.home:
            return
        best, via = today(view, u)
        towns = [p for p in best if p in view.home]
        if towns:
            with seat.because("Back behind the walls."):
                walk(seat, i, via, min(towns, key=lambda p: (len(infantry(view, p)) > 1, best[p], p)))

    def arm(self, seat):
        view = board(seat)
        for p in sorted((p for p in view.home if approached(view, p) and infantry(view, p)), key=lambda p: (-view.points.get(p, 0), p)):
            c = town(seat, p)
            kinds = [t for t in c["can_build"]["units"] if seat.kinds[t]["domain"] == 0 and seat.kinds[t]["role"] < 5 and seat.kinds[t]["attack"] > seat.kinds[t]["defense"]]
            if not kinds or c["disorder"]:
                continue
            kind = max(kinds, key=lambda t: (self.strong(seat, t) / seat.kinds[t]["cost"], self.strong(seat, t), -t))
            if (c["building"] or {}).get("unit_type") != kind:
                with seat.because(f"An enemy is near {c['name']}: it needs men who strike."):
                    if not seat.act("build", city=c["index"], unit_type=kind).get("ok"):
                        continue
            self.buy(seat, c["index"], "He is needed tomorrow.")


FIX = Sortie
