from fixes.common import board, healthy, soldier, uid, unit_of
from fixes.take_objectives import TakeObjectives
from skills import LAND, OCEAN
from tactics import at


class Scouts(TakeObjectives):
    name = "scouts"
    symptom = "towns with points lie a few squares away and nobody has ever seen them, so no army goes there"
    does = ("The scenario tells everybody where the towns with points are. To those whose town nobody has seen yet, the nearest first, go up to `scouts` fast units, one to each, over known land and into the unknown, "
            "until the town is in sight. Who comes no nearer for `patience` turns turns to another.")
    numbers = {"scouts": 3, "patience": 6, "far": 40, "rest": 25}
    costs = "`scouts` of the fastest men."
    harm = "Who is met offers peace, and a program that accepts has one opponent less: in Ancient Empires it cost 4 points a game. Across the sea it finds nothing: it knows no ships."
    days, guards, front = 8, 2, 3

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.sent, self.given_up = {}, {}       # target: [man, nearest so far, day of that]

    def before(self, seat, order):
        return None

    def apply(self, seat):
        memory, now, view = self.kit.memory, seat.state["turn"], board(seat)
        for target, (i, _, _) in list(self.sent.items()):
            if target in view.home or target in view.away or not unit_of(seat, i):
                self.leave(target)
        hidden = sorted((min(view.apart(p, h) for h in view.home), p) for p in view.points
                        if p not in view.home and p not in view.away and p not in self.sent and now - self.given_up.get(p, -99) >= self.rest) if view.home else []
        for far, target in hidden:
            if len(self.sent) >= self.scouts or far > self.far:
                break
            men = [u for u in view.units if soldier(view, u) and view.kind(u)["move"] >= 2 * view.parts and healthy(u) and view.terrain(at(u)) != OCEAN
                   and uid(u) not in memory.armies and uid(u) not in memory.posts and (at(u) not in view.home or len(view.ours[at(u)]) > 2)]
            if not men:
                break
            u = min(men, key=lambda u: (view.apart(at(u), target) // 4, view.kind(u)["cost"] or 0, u["index"]))
            self.sent[target] = [uid(u), 999, now]
            memory.armies[uid(u)] = self.name
        for target in list(self.sent):
            self.goes(seat, target)
            if seat.over:
                return

    def leave(self, target):
        self.kit.memory.armies.pop(self.sent.pop(target)[0], None)

    def goes(self, seat, target):
        """As near as known ground leads, again and again while there is movement: each step shows more of it."""
        row = self.sent[target]
        for _ in range(6):
            u, view = unit_of(seat, row[0]), board(seat)
            if not u or seat.over or target in view.away or target in view.home:
                self.leave(target)
                return
            if u["moves_left"] <= 0:
                break
            best, via = view.field(LAND, at(u), view.kind(u)["flags"] or 0, careful=True)
            edge = [p for p in best if p == at(u) or p not in view.theirs and p not in view.away and any(q not in view.squares for q in view.around(p))]
            goal = min(edge, key=lambda p: (view.apart(p, target) + best[p] / view.parts / 4, p), default=at(u))
            here = view.apart(at(u), target)
            if here < row[1]:
                row[1:] = here, seat.state["turn"]
            if goal == at(u):
                break
            left = u["moves_left"]
            self.follow(seat, u, via, goal, "The scenario names a town there that nobody has seen: he goes to look.")
            u = unit_of(seat, row[0])
            if seat.over or not u or u["moves_left"] == left:
                break
        if target in self.sent and seat.state["turn"] - row[2] >= self.patience:
            self.given_up[target] = seat.state["turn"]
            self.leave(target)


FIX = Scouts
