from city_care import attempt_entertainer, food_box
from fixes import Fix


class BrakeGrowth(Fix):
    name = "brake_growth"
    symptom = "towns grow into disorder: the new citizen is the unhappy one too many"
    does = ("A town without a happy margin whose food box is within two harvests of full gets an entertainer in place of a worked square, if that "
            "leaves food and shields at zero or better. So the margin is there before the citizen is.")
    numbers = {"rows": None, "tries": 4}
    costs = "The yield of a square for each such town, and growth."
    harm = "Where size wins (taxes, points by population) or temples are cheap. A scenario with small towns hardly needs it."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.learnt, self.odd = self.rows or 10, set()

    def apply(self, seat):
        seat.look()
        for index in sorted(c["index"] for c in seat.state["cities"]):
            c = next((c for c in seat.state["cities"] if c["index"] == index), None)
            box = food_box(c) if c else None
            if box is None or (c["x"], c["y"]) in self.odd or c["happy"] is None or any(s != 1 for s in c["specialists"] or []):
                continue
            # The seat is not told how long the box is: a fuller one than it can be teaches it.
            if not self.rows and box > (c["size"] + 1) * self.learnt:
                self.learnt = -(-box // (c["size"] + 1))
            if c["happy"] > c["unhappy"] or c["disorder"] or (c["food"] or 0) <= 0 or box + 2 * c["food"] < (c["size"] + 1) * self.learnt:
                continue
            try:
                for square in sorted(set(c["worked"]) - {20})[: self.tries]:
                    if attempt_entertainer(seat, c, square):
                        break
            except RuntimeError:    # the game has set its citizens otherwise meanwhile: that town is left alone from now on
                self.odd.add((c["x"], c["y"]))


FIX = BrakeGrowth
