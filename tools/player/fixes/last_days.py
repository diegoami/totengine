from city_care import infantry
from fixes import Fix
from fixes.common import at_war, board, garrisoned, healthy, left, soldier, storm, uid
from tactics import at


class LastDays(Fix):
    name = "last_days"
    symptom = "points could have been had at the end, or were lost in the last turns"
    does = ("In the last `turns` turns only points count: whoever can reach an enemy's point town attacks it at odds of `least` or better and walks in, "
            "and the gold buys guards for the point towns in danger. Its own point towns keep their guards.")
    numbers = {"turns": 5, "least": 0.2, "keep": 2, "spend": 5000, "reserve": 0}
    costs = "The army and the gold: nothing of it is worth anything after the last turn."
    harm = "A scenario that goes on after its deadline, or one that counts units or money; attacks that fail leave a gap next turn."

    def apply(self, seat):
        if left(seat) >= self.turns:
            return
        view = board(seat)
        for target in sorted((p for p in view.away if p in view.points and at_war(view, p)), key=lambda p: (-view.points[p], len(view.foes_at(p)), p)):
            view = board(seat)
            kept = {uid(u) for p in view.home if p in view.points for u in sorted(infantry(view, p), key=view.shield, reverse=True)[: self.keep]}
            men = [u for u in view.units if soldier(view, u) and u["moves_left"] > 0 and uid(u) not in kept and healthy(u, 0.3) and view.apart(at(u), target) <= 12]
            if men:
                storm(seat, target, men, self.least, "These are the last days: only points count.")
        if left(seat) < 1 or seat.over:
            return
        seat.look()
        view = board(seat)
        for p in sorted((p for p in view.home if p in view.points), key=lambda p: (not view.nearby(p), -view.points[p], len(infantry(view, p)), p)):
            if view.nearby(p) and p in board(seat).home and self.purse(seat) > 20:
                garrisoned(seat, self, p, self.keep + 1, {q: self.keep if q in view.points else 0 for q in board(seat).home})


FIX = LastDays
