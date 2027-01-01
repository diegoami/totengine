from fixes import Fix
from fixes.common import board, left
from skills import LAND
from tactics import at

PEACEFUL = ("PROPOSECEASE", "WALLCEASE", "GRANTCEASE", "PROPOSEPEACE")


class KeepPeace(Fix):
    name = "keep_peace"
    symptom = "war with sides that hold nothing we need, and sneak attacks by neighbours whose land we crossed"
    does = ("Takes every peace or cease-fire from a side that holds no town with points, and asks such a side for peace every `again` turns; withdraws "
            "when a neighbour complains; refuses attacks that break a treaty with such a side, and marches that end within two squares of a town at peace.")
    numbers = {"again": 8, "tribute": 50, "all": False}
    costs = "Tribute up to `tribute` gold; detours."
    harm = "Where the sides without points stand in the way of those with points. `all` makes peace with everybody, which also ends one's own war."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.asked, self.talking = {}, None

    def harmless(self, seat, civ):
        view = board(seat)
        return self.all or not any(c["owner"] == civ and p in view.points for p, c in view.away.items())

    def answer(self, seat, q):
        if q["ask"] == "talks" and self.talking is not None:
            return {"answer": next(self.talking, 0)}
        if q["ask"] != "emissary":
            return None
        if q["section"].startswith("VIOLATOR"):
            return {"answer": 1} if self.harmless(seat, q["civ"]) else None
        if self.harmless(seat, q["civ"]):
            if q["section"] in PEACEFUL:
                return {"answer": 1}
            if q["section"].startswith("TRIBUTE") and q["gold"] <= min(self.tribute, seat.state["civ"]["gold"] - 20):
                return {"answer": 1}
        return None

    def before(self, seat, order):
        if order["action"] != "move" or left(seat) < 2:
            return None
        view, to = board(seat), tuple(order["to"])
        owners = {u["owner"] for u in view.foes_at(to)} | ({view.away[to]["owner"]} if to in view.away else set())
        if order.get("sure") and owners and all(self.harmless(seat, o) for o in owners):
            return False
        u = next((u for u in view.units if u["index"] == order["unit"]), None)
        if not u or view.kind(u)["domain"] != LAND or view.kind(u)["role"] >= 5 or owners or to in view.home:
            return None
        near = lambda p: min((view.apart(p, q) for q, c in view.away.items() if abs(q[1] - p[1]) <= 6 and view.ties.get(c["owner"]) == "Peace"
                              and self.harmless(seat, c["owner"])), default=99)
        # He may cross their land as long as he can leave it today.
        return False if near(to) <= 2 and near(to) < near(at(u)) and u["moves_left"] <= view.cost(LAND, at(u), to, view.kind(u)["flags"] or 0) else None

    def apply(self, seat):
        now = seat.state["turn"]
        for o in list(seat.state["others"]):
            if o["relation"] != "War" or not o.get("talks") or not self.harmless(seat, o["civ"]) or now - self.asked.get(o["civ"], -99) < self.again:
                continue
            self.asked[o["civ"]], self.talking = now, iter((1, 2, 0))
            try:
                with seat.because(f"{o['name']} hold nothing that we need: peace."):
                    seat.act("talk", civ=o["civ"])
            finally:
                self.talking = None
            if seat.over:
                return
            seat.look()


FIX = KeepPeace
