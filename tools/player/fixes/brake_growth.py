from city_care import food_box, manage_citizens
from fixes import Fix


class BrakeGrowth(Fix):
    name = "brake_growth"
    symptom = "towns grow into disorder: the new citizen is the unhappy one too many"
    does = ("A town without a happy margin whose food box is within two harvests of full gets an entertainer in place of a worked square, if that "
            "leaves food and shields at zero or better. So the margin is there before the citizen is.")
    numbers = {"rows": None}
    costs = "The yield of a square for each such town, and growth."
    harm = "Where size wins (taxes, points by population) or temples are cheap. A scenario with small towns hardly needs it."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.learnt = self.set["rows"] or 10

    def apply(self, seat):
        if not self.set["rows"]:        # the seat is not told how long the box is: a fuller one than it can be teaches it
            for c in seat.state["cities"]:
                box = food_box(c)
                if box and box > (c["size"] + 1) * self.learnt:
                    self.learnt = -(-box // (c["size"] + 1))
        manage_citizens(seat, food_rows=self.learnt, slow_growth=True)


FIX = BrakeGrowth
