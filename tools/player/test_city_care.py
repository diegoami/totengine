from contextlib import nullcontext
import unittest

from city_care import CityCare, manage_citizens, rehome_stationed


class PreviewSeat:
    def __init__(self):
        self.over = None
        self.orders = []
        self.kinds = {0: {"role": 1}, 1: {"role": 5}}
        self.state = {"units": [], "cities": []}

    def look(self):
        return self.state

    def because(self, _):
        return nullcontext()

    def act(self, action, **args):
        self.orders.append((action, args))
        if action == "home_city":
            unit = next(u for u in self.state["units"] if u["index"] == args["unit"])
            source, target = self.state["cities"]
            self.state["cities"] = [dict(source, shields=source["shields"] + 1, support=source["support"] - 1),
                                    dict(target, shields=target["shields"] - 1)]
            self.state["units"] = [dict(u, home_city=target["index"]) if u is unit else u for u in self.state["units"]]
        elif action == "work":
            [city] = self.state["cities"]
            square = args["square"]
            leaving = square in city["worked"]
            food_change = {2: 2, 7: 1}[square] * (-1 if leaving else 1)
            self.state["cities"] = [dict(city, worked=sorted(set(city["worked"]) ^ {square}),
                                         food=city["food"] + food_change,
                                         happy=int(leaving), specialists=[1] if leaving else [])]
        return {"ok": True}


class CityCareTests(unittest.TestCase):
    def test_move_support_only_with_a_shield_to_spare_afterward(self):
        seat = PreviewSeat()
        seat.state["cities"] = [dict(index=1, name="Ur", x=0, y=0, support=3, shields=-1, disorder=False),
                                dict(index=2, name="Larsa", x=2, y=0, support=1, shields=2, disorder=False)]
        seat.state["units"] = [dict(index=i, x=2, y=0, home_city=1, type=kind)
                               for i, kind in [(0, 1), (1, 0), (2, 0)]]
        rehome_stationed(seat)
        self.assertEqual(seat.orders, [("home_city", {"unit": 1})])
        self.assertEqual([c["shields"] for c in seat.state["cities"]], [0, 1])
        seat.state["cities"][1]["shields"] = 2
        rehome_stationed(seat)
        self.assertEqual(len(seat.orders), 1)
        rehome_stationed(seat, at_zero=True)
        self.assertEqual(seat.orders[-1], ("home_city", {"unit": 2}))

    def test_unsafe_entertainer_is_restored_before_trying_another_tile(self):
        seat = PreviewSeat()
        seat.state["cities"] = [dict(index=1, name="Ur", size=3, food_box=80, food=1, shields=1,
                                     happy=0, unhappy=0, disorder=False, specialists=[], worked=[2, 7, 20])]
        manage_citizens(seat, food_rows=20, slow_growth=True)
        self.assertEqual([args["square"] for _, args in seat.orders], [2, 2, 7])
        [city] = seat.state["cities"]
        self.assertEqual((city["food"], city["happy"], city["worked"]), (0, 1, [2, 20]))

    def test_explicit_capture_is_remembered_on_the_first_turn_then_expires(self):
        seat = PreviewSeat()
        seat.hello, seat.squares, seat.parts, seat.width, seat.flat = {}, {}, 4, 20, True
        seat.state.update(turn=21, seen_units=[], seen_cities=[], others=[],
                          cities=[dict(id=11, index=2, x=2, y=0)])
        care = CityCare(fixes=())
        care.apply(seat, captured=[(2, 0)])
        self.assertEqual(care.recent, {(2, 0): 21})
        seat.state["turn"] = 26
        care.apply(seat)
        self.assertEqual(care.recent, {})


if __name__ == "__main__":
    unittest.main()
