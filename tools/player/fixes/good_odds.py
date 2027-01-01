from fixes import Fix
from fixes.common import board, left
from tactics import at


class GoodOdds(Fix):
    name = "good_odds"
    symptom = "attackers are thrown away one by one at bad odds"
    does = ("An attack whose chance, as far as it can be seen, is under `least` is not made. Where at least twice as many attackers as defenders "
            "stand beside the place `wear` is enough, since they wear it down together.")
    numbers = {"least": 0.4, "wear": 0.15, "end": 3}
    costs = "No gold. Attacks wait until there are more or better men."
    harm = "Cheap men against dear ones, and the last `end` turns, when it lets everything through. What it does not see it lets through too."

    def before(self, seat, order):
        if order["action"] != "move" or left(seat) < self.end:
            return None
        view, target = board(seat), tuple(order["to"])
        foes = view.foes_at(target)
        u = next((u for u in view.units if u["index"] == order["unit"]), None)
        if not foes or not u or target not in view.around(at(u)):
            return None
        odds = view.duel(u, target)["win_estimate"]
        if odds is None or odds >= self.least:
            return None
        beside = [m for p in view.around(target) for m in view.ours.get(p, []) if view.kind(m)["attack"] and m["moves_left"] > 0]
        return None if len(beside) >= 2 * len(foes) and odds >= self.wear else False


FIX = GoodOdds
