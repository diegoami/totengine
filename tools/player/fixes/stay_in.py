from fixes.common import board, soldier, today, uid, unit_of
from fixes.muster import Muster
from skills import LAND, OCEAN
from tactics import at


class StayIn(Muster):
    name = "stay_in"
    symptom = "the men a side begins with are disbanded, or march out in the first turns and are killed in the open, and their towns fall behind them"
    does = ("Until turn `until` no soldier is disbanded, and none leaves his town, but to another of ours that he reaches the same day; who is outside goes in. Those made for attack go to the towns with points, where an "
            "enemy is near first, up to `days` turns away. From within they strike at enemies beside them where they win `odds` of the time.")
    numbers = {"until": 20, "odds": 0.7, "days": 3, "hoard": 5}
    days = 3
    costs = "No conquest in the first turns; shields for the upkeep of all the men."
    harm = "A side whose start is an attack, by the author's plan."

    def quiet(self, seat):
        return seat.state["turn"] > self.until

    def before(self, seat, order):
        if self.quiet(seat) or order["action"] not in ("move", "goto", "disband") or "unit" not in order:
            return None
        u = next((u for u in seat.state["units"] if u["index"] == order["unit"]), None)
        if not u:
            return None
        view = board(seat)
        if not soldier(view, u) or view.terrain(at(u)) == OCEAN:
            return None
        if order["action"] == "disband":
            return False
        to = tuple(order["to"])
        if view.foes_at(to) and to in view.around(at(u)):
            odds = view.duel(u, to)["win_estimate"]
            return None if odds is not None and odds >= self.odds else False
        if to in view.away or to in view.home:
            return None
        return False

    def apply(self, seat):
        if self.quiet(seat):
            return
        view = board(seat)
        men = [u for u in view.units if soldier(view, u) and view.terrain(at(u)) != OCEAN and uid(u) not in self.kit.memory.posts]
        self.sally(seat, [u for u in men if view.kind(u)["attack"] >= view.kind(u)["defense"]])
        fields = {}
        for i in [uid(u) for u in men]:
            u, view = unit_of(seat, i), board(seat)
            if seat.over or not u or u["moves_left"] <= 0:
                continue
            kind = view.kind(u)
            strikes = kind["attack"] >= max(3, kind["defense"] + 1)
            if at(u) in view.home and (not strikes or at(u) in view.points or len(view.ours[at(u)]) < 2):
                continue        # a town's only man stays, and so does who is where he is needed
            best, via = view.field(LAND, at(u), kind["flags"] or 0, careful=True)
            far = lambda p: best[p] / (kind["move"] or 1)
            homes = [p for p in best if p in view.home and p != at(u) and far(p) <= self.days]
            wanted = [p for p in homes if p in view.points and len(view.ours[p]) < self.hoard] if strikes else []
            # From a town he leaves only if he is in the other one tonight.
            if at(u) in view.home:
                here = today(view, u)[0]
                wanted = [p for p in wanted if p in here]
                homes = []
            goal = min(wanted or homes, key=lambda p: (not self.pressed(view, p) if strikes else 0, far(p), p), default=None)
            if goal is not None:
                self.follow(seat, u, via, goal, "In the first turns the men stay behind walls: in the open they are killed one by one.")
        for u in [unit_of(seat, uid(u)) for u in men]:
            if u and not seat.over and u["moves_left"] > 0 and at(u) in board(seat).home and u["orders"] not in (1, 2):
                seat.act("fortify", unit=u["index"])


FIX = StayIn
