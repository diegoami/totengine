from fixes import Fix
from fixes.common import at_war, board, enter, floors_of, soldier, uid
from city_care import infantry
from tactics import at


class WalkIn(Fix):
    name = "walk_in"
    symptom = "an enemy's town stands empty beside our soldiers and nobody goes in"
    does = ("Whoever has movement left at the end of the turn and reaches a town of an enemy in which nobody is seen goes beside it, looks again, and "
            "walks in. Guards that a town needs stay.")
    numbers = {"points_only": False}
    costs = "No gold. The soldier stands alone in the new town at night: use it with hold_conquered."
    harm = "A town that burns when it is taken at size 1, and baits."

    def apply(self, seat):
        view = board(seat)
        for target in sorted((p for p in view.away if at_war(view, p) and not view.foes_at(p)), key=lambda p: (-view.points.get(p, 0), p)):
            view = board(seat)
            if self.points_only and target not in view.points or target not in view.away or view.away[target]["size"] < 2 and target in view.points:
                continue
            floors = floors_of(seat, view, 1, 2) if any(view.apart(at(u), target) <= 12 for u in view.units) else None
            if floors is None:
                continue
            kept = {uid(u) for p in view.home for u in sorted(infantry(view, p), key=view.shield, reverse=True)[: floors[p]]}
            men = [u for u in view.units if soldier(view, u) and view.kind(u)["attack"] and u["moves_left"] > 0 and uid(u) not in kept and view.apart(at(u), target) <= 6]
            if men:
                enter(seat, target, men, "Nobody is in the town.")


FIX = WalkIn
