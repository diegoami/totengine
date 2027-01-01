from city_care import infantry
from fixes import Fix
from fixes.common import at_war, board, call_up, floors_of, healthy, left, soldier
from skills import LAND, OCEAN
from tactics import at


class UseIdle(Fix):
    name = "use_idle"
    symptom = "soldiers stand for many turns where nobody needs them, while towns are empty or the front waits"
    does = ("A soldier that has stood `turns` turns at one place beyond what the place needs goes to the nearest point or front town that lacks "
            "guards, and if none does to the town of ours nearest to an enemy's town with points, where the base finds him.")
    numbers = {"turns": 5, "guards": 2, "days": 10, "most": 6}
    costs = "Nothing but the march; `most` soldiers a turn."
    harm = "A base that gathers an army on purpose: give more `turns`. Towns that seem safe because their guards are seen."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.stood = {}

    def apply(self, seat):
        view, now = board(seat), seat.state["turn"]
        self.stood = {u["id"]: self.stood[u["id"]] if self.stood.get(u["id"], (None,))[0] == at(u) else (at(u), now)
                      for u in view.units if soldier(view, u)}
        memory = self.kit.memory
        floors = floors_of(seat, view, self.guards, self.guards)
        kept = {u["id"] for p in view.home for u in sorted(infantry(view, p), key=view.shield, reverse=True)[: floors[p]]}
        front = self.front(view)
        idle = [u for u in view.units if u["id"] in self.stood and now - self.stood[u["id"]][1] >= self.turns and u["id"] not in kept
                and u["moves_left"] > 0 and healthy(u) and at(u) != front and view.terrain(at(u)) != OCEAN][: 40]
        needs = {p: floors[p] - len(infantry(view, p)) for p in view.home}
        needs = dict(sorted(((p, n) for p, n in needs.items() if n > 0), key=lambda x: (-view.points.get(x[0], 0), -x[1], x[0])))
        guards = [u for u in idle if view.defender(view.kind(u)) and view.kind(u)["defense"] >= 2]
        call_up(seat, self, needs, guards[: self.most], self.days)
        if front and left(seat) > 3:
            sent = set(memory.posts)
            others = [u for u in idle if u["id"] not in sent and view.kind(u)["attack"]][: self.most]
            if others:
                call_up(seat, self, {front: len(others) + len(memory.coming(front))}, others, self.days)

    def front(self, view):
        """The town of ours nearest to an enemy's town that counts."""
        goals = [p for p in view.away if p in view.points and at_war(view, p)]
        pairs = [(view.apart(h, g), h) for h in view.home for g in goals if h[1] // 1024 == g[1] // 1024]
        return min(pairs)[1] if pairs else None


FIX = UseIdle
