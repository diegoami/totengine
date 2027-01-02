"""The fixes for a new game on an empty land, on the small made-up seat of test_fixes.py, and the table of world_games.py."""
import unittest

import world_games
from fixes import Kit
from test_fixes import FOOT, WORKER, Board

CART = 4
TREE = [("Alphabet", []), ("Monarchy", [0]), ("Republic", [0]), ("Space Flight", [0]), ("Plastics", [3]), ("Superconductor", [1]), ("Theology", [0])]


class Land(Board):
    """The same board as a new game: advances, wonders, caravans, and questions of trade."""

    def __init__(self):
        super().__init__()
        self.kinds[CART] = dict(self.kinds[WORKER], id=CART, name="Caravan", role=7)
        self.hello["advances"] = [dict(id=i, name=n, requires=r) for i, (n, r) in enumerate(TREE)]
        self.hello["scenario"] = dict(last_turn=None, objectives=[])
        self.hello["city_squares"] = [[1, 1], [2, 0], [1, -1]] + [[0, 2]] * 17 + [[0, 0]]
        self.state.update(player=1, turn=60, others=[])
        self.state["civ"].update(advances=[0], research_cost=100, research_progress=0)
        for c in self.state["cities"]:
            c.update(science=10, luxury=0, upkeep=0, shields=5, worked=[0, 20], building=dict(improvement=4, name="Temple"), required=40)
            c["can_build"] = dict(units=[FOOT, WORKER], improvements=[4, 6, 8])

    def act(self, action, **what):
        done = super().act(action, **what)
        if action == "rates":
            self.state["civ"].update(tax=what["tax"], science=what["science"], luxury=10 - what["tax"] - what["science"])
        return done

    def would_rates(self, *pairs):
        """Three trade arrows in ten go where they are sent; the first town riots without luxuries."""
        rows = []
        for tax, science in pairs:
            luxury = 10 - tax - science
            rows.append(dict(tax=tax, science=science, luxury=luxury, taxes=3 * tax, taxes_lost=0, upkeep=self.upkeep, research=3 * science, luxuries=3 * luxury, disorder=[1] if luxury < self.unrest else []))
        return rows

    upkeep, unrest = 0, 0

    def unit(self, i, *kind, **more):
        """Puts one on the board; by its number alone it is looked up, as a player does."""
        return super().unit(i, *kind, **more) if kind else next((u for u in self.state["units"] if u["index"] == i), None)

    def town(self, i):
        return next(c for c in self.state["cities"] if c["index"] == i)

    def guarded(self):
        """A man in every town, so that nothing is urgent."""
        for c in self.state["cities"]:
            self.unit(50 + c["index"], FOOT, c["x"], c["y"])
        return self

    def builds(self):
        return {o["city"]: o.get("improvement") or ("unit", o["unit_type"]) for o in self.given("build")}


class Growth(unittest.TestCase):
    def test_settlers_found_a_town_away_from_the_others(self):
        b, k = Land(), Kit([{"grow_cities": {"least": 1}}])
        b.unit(1, WORKER, 4, 4, moves_left=90)
        k.apply(b)
        found, last = b.given("found_city"), b.given("move")[-1]["to"]
        self.assertEqual([o["unit"] for o in found], [1])
        self.assertTrue(all(b.apart(tuple(last), (c["x"], c["y"])) >= 3 for c in b.state["cities"]))

    def test_the_program_does_not_order_settlers_who_have_a_goal(self):
        b, k = Land(), Kit([{"grow_cities": {"least": 1}}])
        b.unit(1, WORKER, 4, 4)
        k.apply(b)
        self.assertIs(k.before(b, {"action": "road", "unit": 1}), False)
        b.unit(2, FOOT, 4, 4)
        self.assertIsNone(k.before(b, {"action": "fortify", "unit": 2}))

    def test_no_place_is_looked_for_beyond_the_most_towns(self):
        b, k = Land(), Kit([{"grow_cities": {"least": 1, "most": 2}}])
        b.unit(1, WORKER, 4, 4, moves_left=90)
        k.apply(b)
        self.assertEqual(b.given("found_city"), [])

    def test_a_road_first_where_the_town_works(self):
        b, k = Land(), Kit(["work_land"])
        b.unit(1, WORKER, 5, 5)     # the square that both figures of the town's work mean
        k.apply(b)
        self.assertEqual(b.given("road"), [{"action": "road", "unit": 1}])
        b.orders.clear()
        for c in b.state["cities"]:
            b.squares[(c["x"] + 1, c["y"] + 1)][5] = 0x10
        b.unit(1, WORKER, 5, 5)
        b.state["units"].pop(0)
        b.state["units"][0]["id"] = 200
        Kit(["work_land"]).apply(b)
        self.assertEqual(b.given("irrigation"), [{"action": "irrigation", "unit": 1}])


class Towns(unittest.TestCase):
    def test_an_empty_town_makes_a_guard_first(self):
        b = Land()
        Kit(["build_up"]).apply(b)
        self.assertEqual(b.builds(), {1: ("unit", FOOT), 2: ("unit", FOOT)})
        # Also in the first years, when nobody asks for more guards and two men look at the land already.
        b = Land()
        b.state["turn"] = 20
        b.unit(8, FOOT, 10, 10)
        b.unit(9, FOOT, 12, 12)
        Kit(["build_up"]).apply(b)
        self.assertEqual(b.builds(), {1: ("unit", FOOT), 2: ("unit", FOOT)})

    def test_settlers_while_there_is_room(self):
        b = Land().guarded()
        Kit([{"grow_cities": {"least": 1}}, "build_up"]).apply(b)
        self.assertIn(("unit", WORKER), b.builds().values())

    def test_what_the_program_would_build_or_buy_is_left(self):
        k = Kit(["build_up"])
        for action in ("build", "buy", "sell"):
            self.assertIs(k.before(Land(), {"action": action, "city": 1}), False)

    def test_the_guard_of_a_town_stays_and_a_second_may_go(self):
        b, k = Land().guarded(), Kit(["build_up"])
        b.unit(9, FOOT, 4, 4, hp=5)
        self.assertIs(k.before(b, {"action": "move", "unit": 51, "to": [5, 5]}), False)
        self.assertIsNone(k.before(b, {"action": "move", "unit": 9, "to": [5, 5]}))

    def test_a_new_palace_where_it_is_soon_done_when_the_capital_is_lost(self):
        b = Land().guarded()
        for c in b.state["cities"]:
            c["can_build"]["improvements"] = [1, 4, 6]
            c["shield_box"] = 15
        b.town(2)["shields"] = 9
        k = Kit(["build_up"])
        k.apply(b)
        self.assertEqual([c for c, what in b.builds().items() if what == 1], [2])
        b.orders.clear()
        b.town(1)["improvements"] = [dict(id=1, name="Palace", wonder=False)]
        Kit(["build_up"]).apply(b)
        self.assertNotIn(1, b.builds().values())

    def test_with_nothing_to_do_no_settlers_without_end(self):
        for there, made in ((0, True), (2, False)):
            b = Land().guarded()
            for c in b.state["cities"]:
                c["can_build"] = dict(units=[FOOT, WORKER], improvements=[])
            for i in range(there):
                b.unit(20 + i, WORKER, 10, 10)
            Kit(["build_up"]).apply(b)
            self.assertEqual(("unit", WORKER) in b.builds().values(), made, there)

    def test_walls_where_an_enemy_comes_near(self):
        b = Land().guarded()
        b.unit(9, FOOT, 4, 4)
        b.foe(1, FOOT, 5, 5)
        Kit(["build_up"]).apply(b)
        self.assertEqual(b.builds()[1], 8)

    def test_a_caravan_goes_into_the_wonder(self):
        b, k = Land().guarded(), Kit(["build_up"])
        b.town(1).update(can_build=dict(units=[FOOT], improvements=[41]))
        k.apply(b)
        self.assertEqual(b.builds()[1], 41)
        b.town(1).update(building=dict(improvement=41, name="Hanging Gardens"), required=200, shield_box=50)
        b.unit(7, CART, 5, 5)
        k.apply(b)
        self.assertEqual(b.given("help_wonder"), [{"action": "help_wonder", "unit": 7, "city": 1}])

    def test_without_a_wonder_it_trades_by_the_menu_at_home_and_by_a_step_abroad(self):
        for abroad in (False, True):
            b = Land().guarded()
            goal = dict(index=9, name="Far", x=16, y=4, owner=2, size=8, walled=False)
            if abroad:
                b.state["seen_cities"] = [goal]
                b.state["others"] = [dict(civ=2, name="Blues", relation="Peace", talks=True)]
            b.unit(7, CART, 14 if abroad else 6, 4)
            Kit(["build_up"]).apply(b)
            if abroad:
                self.assertEqual(b.given("move"), [{"action": "move", "unit": 7, "to": [16, 4]}])
            else:
                self.assertEqual([o["city"] for o in b.given("trade_route")], [2])


class Research(unittest.TestCase):
    def test_one_goal_after_another(self):
        b, k = Land(), Kit(["learn_govern"])
        k.apply(b)
        self.assertEqual(b.given("research_goal"), [{"action": "research_goal", "advance": 1}])
        b.state["civ"]["advances"] = [0, 1]
        k.apply(b)
        self.assertEqual(b.given("research_goal")[-1]["advance"], 2)
        self.assertEqual(k.answer(b, {"ask": "research", "default": 4, "options": []}), {"answer": 4})

    def test_the_republic_waits_for_its_year(self):
        names = [(54, "Monarchy"), (71, "Republic")]
        for turn, known, chosen in ((60, names[:1], 2), (60, names, 2), (150, names, 5)):
            b, k = Land(), Kit(["learn_govern"])
            b.state["turn"] = turn
            b.state["civ"]["advances"] = [i for i, _ in known]
            b.hello["advances"] = [dict(id=i, name=f"no {i}", requires=[]) for i in range(100)]
            k.apply(b)
            self.assertEqual(len(b.given("revolution")), 1)
            options = [dict(id=g) for g in range(1, 7)]
            self.assertEqual(k.answer(b, {"ask": "government", "options": options}), {"answer": chosen})

    def test_the_republic_comes_sooner_where_the_land_is_full(self):
        for settled, chosen in ((999, None), (100, 5)):
            b, k = Land(), Kit([{"grow_cities": {"least": 99}}, {"learn_govern": {"free": 180, "settled": settled}}])
            b.hello["advances"] = [dict(id=i, name=f"no {i}", requires=[]) for i in range(100)]
            b.state["civ"].update(advances=[54, 71], government=2)
            for turn in range(110, 130):
                b.state["turn"] = turn
                k.apply(b)
            self.assertEqual(len(b.given("revolution")) > 0, chosen is not None, settled)

    def test_the_rates_are_ordered_once_and_bring_most_science(self):
        for upkeep, unrest, rates in ((0, 0, (3, 7)), (14, 0, (6, 4)), (0, 2, (1, 7)), (0, 4, (3, 7))):
            b = Land()
            b.upkeep, b.unrest = upkeep, unrest
            b.state["civ"]["gold"] = 0
            b.town(1)["upkeep"] = upkeep
            k = Kit([{"learn_govern": {"riot": 2}}])
            k.apply(b)
            self.assertEqual([(o["tax"], o["science"]) for o in b.given("rates")], [rates], (upkeep, unrest))
            k.apply(b)
            self.assertEqual(len(b.given("rates")), 1)      # the same again is no order
        # Where a riot costs more than a tenth of luxuries, the luxuries are paid.
        b = Land()
        b.unrest = 4
        b.state["civ"]["gold"] = 0
        Kit([{"learn_govern": {"riot": 9}}]).apply(b)
        self.assertEqual([(o["tax"], o["science"]) for o in b.given("rates")], [(0, 6)])

    def test_when_nothing_is_left_to_learn_all_is_taxes_but_what_calms(self):
        b = Land()
        b.unrest = 2
        b.state["civ"]["advances"] = [0, 1, 3, 4, 5]
        Kit(["learn_govern", "fly_home"]).apply(b)
        self.assertEqual([(o["tax"], o["science"]) for o in b.given("rates")], [(7, 1)])

    def test_the_rates_are_its_own(self):
        k = Kit(["learn_govern"])
        for action in ("rates", "revolution", "research_goal"):
            self.assertIs(k.before(Land(), {"action": action}), False)


class Talks(unittest.TestCase):
    def setUp(self):
        self.b, self.k = Land(), Kit([{"trade_knowledge": {"every": 1, "price": 100}}])
        self.b.state["others"] = [dict(civ=2, name="Blues", relation="Peace", talks=False), dict(civ=3, name="Reds", relation="War", talks=True)]

    def test_it_asks_who_is_no_enemy(self):
        self.k.apply(self.b)
        self.assertEqual(self.b.given("audience"), [{"action": "audience", "civ": 2}])

    def test_it_proposes_an_exchange_once_and_then_takes_its_leave(self):
        menu = lambda key, *roles: {"ask": "audience", "civ": 2, "section": key, "options": [dict(id=i, role=r) for i, r in enumerate(("Leave", *roles))]}
        main, favour, said = menu("DIPLOMACYMENU", "Line(1)", "Line(7)", "Line(8)"), menu("FAVORMENU", "Line(1)", "Line(2)"), []
        self.assertIsNone(self.k.answer(self.b, main))      # a talk that somebody else has asked for
        act = self.b.act

        def asked(action, **what):
            if action == "audience":
                said.extend(self.k.answer(self.b, q)["answer"] for q in (main, favour, favour, main))
            return act(action, **what)
        self.b.act = asked
        self.k.apply(self.b)
        self.assertEqual(said, [2, 1, 1, 0])

    def test_offers_of_knowledge_are_taken_and_bought_if_cheap(self):
        for key, gold, yes in (("EXCHANGE0", 0, 1), ("LEARN", 0, 1), ("SELLTECH", 100, 1), ("SELLTECH", 101, 0)):
            self.assertEqual(self.k.answer(self.b, {"ask": "emissary", "section": key, "gold": gold}), {"answer": yes})
        self.assertIsNone(self.k.answer(self.b, {"ask": "emissary", "section": "TRIBUTE0", "gold": 50}))


class Ship(unittest.TestCase):
    def setUp(self):
        self.b, self.k = Land().guarded(), Kit(["fly_home"])
        self.fix = self.k.fixes[0]

    def test_what_is_missing_has_all_that_leads_to_it(self):
        self.assertEqual(self.fix.missing(self.b), {1, 3, 4, 5})    # Theology and the Republic lead nowhere
        self.b.state["civ"]["advances"] = [0, 1, 3]
        self.assertEqual(self.fix.missing(self.b), {4, 5})
        self.assertEqual(self.fix.days(self.b), 10)

    def test_shields_are_saved_in_a_wonder_and_the_fullest_town_takes_apollo(self):
        b = self.b
        for c, box in ((1, 90), (2, 200)):
            b.town(c).update(building=dict(improvement=64, name="Wonder"), shield_box=box, required=600, can_build=dict(units=[FOOT], improvements=[6, 64, 65]))
        b.town(1)["building"] = dict(improvement=6, name="Library")
        b.town(1)["shield_box"] = 0
        b.state["civ"]["advances"] = [0, 1, 3]
        self.k.apply(b)
        self.assertEqual(b.builds(), {1: 64})   # ten days yet: no Apollo Program, which would open the race
        b.orders.clear()
        b.state["civ"]["advances"] = [0, 1, 3, 4, 5]
        self.k.apply(b)
        self.assertEqual(b.builds(), {2: 65})
        self.assertEqual(b.given("buy"), [{"action": "buy", "city": 2}])

    def test_the_dearest_part_for_the_largest_stock(self):
        b = self.b
        for c, box in ((1, 90), (2, 330)):
            b.town(c).update(building=dict(improvement=64, name="Wonder"), shield_box=box, required=600, can_build=dict(units=[FOOT], improvements=[36, 37, 38]))
        self.k.apply(b)
        self.assertEqual(b.builds()[2], 38)

    def test_it_flies_when_all_is_there_and_the_capital_is_held(self):
        b = self.b
        for c in b.state["cities"]:
            c["can_build"]["improvements"] = [36, 8]
        b.state["ships"] = [dict(civ=1, launched=False, parts=[21, 5, 5, 1, 1, 0], chance=0, flight=0), dict(civ=2, launched=True, parts=[9] * 6, chance=99, flight=1)]
        self.k.apply(b)
        self.assertEqual(b.given("launch_ship"), [])
        b.state["ships"][0]["parts"][5] = 1
        self.k.apply(b)
        self.assertEqual(len(b.given("launch_ship")), 1)
        b.orders.clear()
        b.state["ships"][0]["launched"] = True
        b.town(2)["improvements"] = [dict(id=1, name="Palace", wonder=False)]
        self.k.apply(b)
        self.assertEqual(b.builds(), {2: 8})

    def test_near_the_end_it_has_no_fewer_engines(self):
        # With three pairs it would fly for twenty years and come too late.
        for turn in (100, 450, 510):
            self.b.state.update(turn=turn, date="A.D. 2010")
            self.assertEqual(self.fix.aims(self.b), [21, 5, 5, 1, 1, 1])

    def test_the_program_does_not_launch_it(self):
        self.assertIs(self.k.before(self.b, {"action": "launch_ship"}), False)

    def test_two_parts_on_one_morning_are_not_the_same(self):
        q = {"ask": "ship_part", "options": [dict(id=3), dict(id=4), dict(id=5)]}
        self.assertEqual([self.k.answer(self.b, q)["answer"] for _ in range(3)], [3, 4, 5])

    def test_without_the_race_it_orders_nothing(self):
        self.b.hello["advances"] = self.b.hello["advances"][:3]
        for c in self.b.state["cities"]:
            c["can_build"]["improvements"] = [64, 65]
        self.k.apply(self.b)
        self.assertEqual(self.b.orders, [])


class Table(unittest.TestCase):
    def test_the_place_is_by_score_and_the_figures_stand_beside_the_best_of_the_others(self):
        side = lambda civ, score, cities: dict(dict.fromkeys(world_games.SHOWN, 0), civ=civ, score=score, cities=cities)
        row = {"turn": 50, "civs": [side(1, 7, 3), side(2, 9, 2), side(3, 7, 5)]}
        self.assertEqual([world_games.place(row, c) for c in (1, 2, 3, 4)], [2, 1, 2, None])
        lines = world_games.table([{"civ": 1, "rounds": [row]}, {"civ": 4, "rounds": [row]}]).splitlines()
        self.assertEqual(len(lines), 4)     # the head, turn 50 and the end; who is gone counts nowhere
        self.assertTrue(lines[2].startswith("| 50 | 1 | 2.0 | 3.0 (5.0) |"), lines[2])


if __name__ == "__main__":
    unittest.main()
