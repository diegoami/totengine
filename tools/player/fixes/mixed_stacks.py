from fixes import Fix
from fixes.common import board, today, soldier, unit_of, walk, uid
from skills import LAND, OCEAN
from tactics import at


class MixedStacks(Fix):
    name = "mixed_stacks"
    symptom = "a whole stack dies at night behind a weak defender, or catapults sleep alone in the open"
    does = ("Whoever would sleep in the open near an enemy without a defender of `shield` beside him goes back to a town of ours or to a square with a "
            "defender, if he reaches one today. With `most` no more than that many may come together on such a square (0: no limit).")
    numbers = {"most": 0, "shield": 2.0}
    costs = "A day for those who go back."
    harm = ("A limit (`most`): with 4 the American Revolution program lost 4 points a game and won none of 12, without it the loss was gone. Who is refused the camp "
            "stands outside it, uncovered, and the army is no longer strong enough in one place. Use one only for a side whose big stacks are seen to die.")

    def open(self, view, p):
        return p not in view.home and view.terrain(p) != OCEAN and not view.squares[p][5] & 0x40

    def before(self, seat, order):
        if not self.most or order["action"] != "move":
            return None
        view, to = board(seat), tuple(order["to"])
        if to not in view.ours or to not in view.risk or to in view.theirs or not self.open(view, to):
            return None
        return False if sum(view.kind(u)["domain"] == LAND for u in view.ours[to]) >= self.most else None

    def apply(self, seat):
        view = board(seat)
        covered = lambda v, p: any(v.defender(v.kind(u)) and v.shield(u) >= self.shield for u in v.ours.get(p, []))
        weak = [uid(u) for p, us in list(view.ours.items()) if p in view.risk and p in view.squares and self.open(view, p) and not covered(view, p)
                for u in us if soldier(view, u) and u["moves_left"] > 0]
        for ident in weak:
            u, view = unit_of(seat, ident), board(seat)
            if not u:
                continue
            best, via = today(view, u)
            safe = [p for p in best if p != at(u) and (p in view.home or covered(view, p) and (not self.most or len(view.ours[p]) < self.most))]
            if safe:
                with seat.because("Nobody covers him out here at night."):
                    walk(seat, ident, via, min(safe, key=lambda p: (p not in view.home, best[p], p)))


FIX = MixedStacks
