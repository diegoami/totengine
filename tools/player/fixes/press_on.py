from fixes import Fix
from fixes.common import board
from fixes.keep_peace import PEACEFUL, KeepPeace
from tactics import at


class Truce(KeepPeace):
    """Peace with all but the main opponent, as long as there are more wars than one can fight."""

    def __init__(self, of):
        super().__init__()
        self.of = of

    def harmless(self, seat, civ):
        return civ in self.of.too_many(board(seat))


class PressOn(Fix):
    name = "press_on"
    symptom = "the army has won its war and stands idle, for everybody else who holds points has a treaty with us"
    does = ("A side that has at least `share` of the towns it began with, and has not lost `lost` towns in the last eight turns, makes no peace with those who hold towns with points. From turn `after` on it also chooses its next "
            "opponent when it is at war with fewer than `wars` of those who have a town within `near` squares of ours: the one with the most points near us. His demand to withdraw is refused, which is war, and `muster` may march on him (it breaks the treaty if need be). An ally is never chosen. `few`: with more wars than that it makes peace with all but those whose towns are worth most to us (0: off).")
    numbers = {"after": 30, "share": 1.0, "lost": 2, "near": 12, "wars": 1, "few": 0}
    costs = "Treaties, and what others think of us."
    harm = "A side that can only just hold its own; a democracy, whose senate forbids it. Without `muster` nobody makes use of it."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.past, self.first = [], None
        self.truce = Truce(self)

    def strong(self, seat):
        lost = sum(len(a - b) for a, b in zip(self.past[-9:], self.past[-8:]))
        return self.first is None or len(seat.state["cities"]) >= self.share * self.first and lost < self.lost

    def prizes(self, view):
        """Points that each side holds, as far as we know, a near one counting for more."""
        out = {}
        for p, c in view.away.items():
            if p in view.points and view.home:
                out[c["owner"]] = out.get(c["owner"], 0) + view.points[p] / (min(view.apart(p, h) for h in view.home) + 4)
        return out

    def too_many(self, view):
        """Those who should be quiet for now: with more than `few` wars all but the `few` whose towns are worth most to us."""
        if not self.few:
            return set()
        prizes = self.prizes(view)
        wars = sorted((o for o, tie in view.ties.items() if tie == "War"), key=lambda o: (-prizes.get(o, 0), o))
        return set(wars[self.few:])

    def answer(self, seat, q):
        quiet = self.truce.answer(seat, q) if self.few else None
        if quiet is not None:
            return quiet
        if q["ask"] != "emissary" or not self.strong(seat):
            return None
        if q["section"].startswith("VIOLATOR"):
            return {"answer": 0} if q["civ"] in self.kit.memory.foes else None
        if q["section"] in PEACEFUL and self.prizes(board(seat)).get(q["civ"]):
            return {"answer": 0}
        return None

    def apply(self, seat):
        if self.few:
            self.truce.apply(seat)
            if seat.over:
                return
        view, foes = board(seat), self.kit.memory.foes
        self.past.append({at(c) for c in seat.state["cities"]})
        if self.first is None:
            self.first = len(self.past[0])
        if not self.strong(seat):
            foes.clear()
            return
        near = {c["owner"] for p, c in view.away.items() if any(view.apart(p, h) <= self.near for h in view.home)}
        foes -= {o for o in foes if view.ties.get(o) == "War"}      # it is war: nothing more to choose
        if seat.state["turn"] < self.after or foes or sum(view.ties.get(o) == "War" for o in near) >= self.wars:
            return
        prizes = {o: n for o, n in self.prizes(view).items() if o in near and view.ties.get(o) in ("Peace", "CeaseFire")}
        if prizes:
            foes.add(max(prizes, key=lambda o: (prizes[o], -o)))


FIX = PressOn
