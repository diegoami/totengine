from city_care import approached, infantry
from fixes import Fix
from fixes.common import board, call_up, floors_of, garrisoned, healthy, left, spare_guards
from skills import LAND
from tactics import at


class GuardObjectives(Fix):
    name = "guard_objectives"
    symptom = "towns with points fall with one land unit or none in them"
    does = ("A town that counts for the victory keeps `guards` defenders, `front` when an enemy can be there tomorrow: the base may not take them "
            "away, spare men come from up to `days` turns' march, and where an enemy is near a guard or walls are bought. `everywhere`: every town so. `others`: so many men in each town without "
            "points, sent and not bought. `give_up`: as long as a town with points lacks men, towns without points near an enemy send theirs, and may fall. `prize`: a town with so many points, its wonders counted, keeps `hoard` of the "
            "best defenders and walls in the last `late` turns, and gets them before an enemy is there (0: none).")
    numbers = {"guards": 2, "front": 3, "days": 6, "spend": 150, "reserve": 50, "walls": True, "everywhere": False, "others": 0, "give_up": False, "prize": 0, "hoard": 4, "late": 60}
    costs = "Men who do not attack: `guards` for each point town. Up to `spend` gold a turn, only for towns in danger."
    harm = "An army that is already too small to take what is missing."

    def prized(self, seat, view, place):
        return bool(self.prize) and view.points.get(place, 0) >= self.prize and left(seat) <= self.late

    def busy_with_a_wonder(self, seat, c):
        work = (c["building"] or {}).get("improvement")
        return bool(c["shield_box"]) and any(i["wonder"] for i in seat.hello["improvements"] if i["id"] == work)

    def want(self, view, place):
        return self.front if approached(view, place) else self.guards

    def before(self, seat, order):
        if order["action"] not in ("move", "goto", "paradrop", "airlift", "disband") or "unit" not in order:
            return None
        u = next((u for u in seat.state["units"] if u["index"] == order["unit"]), None)
        if not u:
            return None
        view = board(seat)
        place = at(u)
        if place not in view.points and not self.everywhere or place not in view.home or view.kind(u)["domain"] != LAND or not view.defender(view.kind(u)):
            return None
        if order["action"] == "move" and tuple(order["to"]) in view.theirs:
            return None
        men = sorted(infantry(view, place), key=view.shield, reverse=True)
        return False if u["index"] in [m["index"] for m in men[: self.hoard if self.prized(seat, view, place) else self.guards]] else None

    def apply(self, seat):
        view = board(seat)
        places = [p for p in view.home if p in view.points or self.everywhere]
        prizes = {p for p in places if self.prized(seat, view, p)}
        want = {p: max(self.want(view, p), self.hoard if p in prizes else 0) for p in places}
        floors = {**floors_of(seat, view), **want}
        danger = [p for p in places if p in prizes or want[p] == self.front]
        if self.others and not self.everywhere:
            more = [p for p in view.home if p not in want]
            want.update({p: self.others for p in more})
            places += more
        for p in sorted(danger, key=lambda p: (-view.points.get(p, 0), len(infantry(view, p)), p)):
            if p in prizes and want[p] > self.want(view, p) and self.busy_with_a_wonder(seat, view.home[p]) and not approached(view, p):
                continue        # a change of work would cost it half its shields: as long as nobody comes, the men come from elsewhere
            garrisoned(seat, self, p, want[p], floors, self.walls and left(seat) > 1, best=p in prizes)
        view = board(seat)
        needs = {p: want[p] - len(infantry(view, p)) for p in places if p in view.home}
        needs = dict(sorted(((p, n) for p, n in needs.items() if n > 0), key=lambda x: (x[0] not in danger, -view.points.get(x[0], 0), x[0])))
        if self.give_up and needs:
            floors.update({p: 0 for p in view.home if p not in view.points and approached(view, p)})
        call_up(seat, self, needs, spare_guards(view, floors, self.kit.memory), self.days)


FIX = GuardObjectives
