"""The common fixes on a small made-up seat: flat plains of 20 by 20, a town at 4,4 and one at 8,4, movement in thirds."""
import unittest
from contextlib import nullcontext

import try_fixes
from fixes import Kit, fix, fixed, names, parsed
from seat import Seat

PLAIN, FOOT, TOWER, ENVOY, WORKER = 1, 0, 1, 2, 3


def kind(i, name, attack, defense, role=0, cost=2, **more):
    return dict(id=i, name=name, attack=attack, defense=defense, move=3, hp=1, firepower=1, cost=cost, hold=0, domain=0, role=role, range=0, flags=0, **more)


class Board(Seat):
    """Takes every order; the rules that matter here are in `act`."""

    def __init__(self, *a, **k):
        self.orders, self.over, self.messages, self.width, self.flat, self.parts = [], None, [], 20, True, 3
        self.kinds = {k["id"]: k for k in (kind(FOOT, "Phalanx", 1, 2, 1), kind(TOWER, "Tower", 6, 1), kind(ENVOY, "Diplomat", 0, 0, 6), kind(WORKER, "Settlers", 0, 1, 5))}
        ground = dict(id=PLAIN, name="Plains", move_cost=1, defense=2, food=1, shields=1, trade=0, closed=False)
        self.hello = dict(map=dict(width=20, height=20, flat=True), terrain=[ground] * 11, ways=dict(road=1, rail=0, river=1), improvements=[dict(id=4, upkeep=1), dict(id=6, upkeep=1), dict(id=8, upkeep=0)],
                          difficulty=3, city_squares=[[1, 1], [2, 0], [1, -1]] + [[0, 2]] * 18,
                          scenario=dict(last_turn=50, objectives=[dict(x=8, y=4, points=3), dict(x=14, y=4, points=1)]))
        self.squares = {(x, y): [x, y, PLAIN, 0, 0, 0] for x in range(20) for y in range(20) if (x + y) % 2 == 0}
        self.state = dict(turn=10, civ=dict(gold=500, government=1, tax=5, luxury=0, science=5, max_rate=7), others=[dict(civ=2, name="Blues", relation="War", talks=True)], units=[],
                          seen_units=[], seen_cities=[], cities=[self.city(1, "Ur", 4, 4), self.city(2, "Kish", 8, 4)])

    @staticmethod
    def city(i, name, x, y, **more):
        return dict(dict(index=i, id=10 + i, name=name, x=x, y=y, size=5, food=1, food_box=10, shields=3, support=0, tax=2, happy=1, unhappy=1, disorder=False, specialists=[], worked=[0, 1, 20], improvements=[],
                         building=dict(unit_type=TOWER, name="Tower"), shield_box=0, required=20, price=60, can_build=dict(units=[FOOT, TOWER, ENVOY], improvements=[4, 8])), **more)

    def unit(self, i, kind, x, y, **more):
        u = dict(dict(index=i, id=100 + i, type=kind, name=self.kinds[kind]["name"], x=x, y=y, moves_left=3, hp=10, hp_most=10, veteran=False, orders=-1, home_city=1), **more)
        self.state["units"].append(u)
        return u

    def foe(self, i, kind, x, y):
        self.state["seen_units"].append(dict(index=i, owner=2, type=kind, name="foe", x=x, y=y, veteran=False, hp=10, hp_most=10))

    def look(self):
        self.state = dict(self.state)
        return self.state

    def because(self, text):
        return nullcontext()

    def act(self, action, **what):
        self.orders.append({"action": action, **what})
        unit = next((u for u in self.state["units"] if u["index"] == what.get("unit")), None)
        city = next((c for c in self.state["cities"] if c["index"] == what.get("city")), None)
        if action == "move":
            unit.update(x=what["to"][0], y=what["to"][1], moves_left=max(0, unit["moves_left"] - 3))
        elif action == "build":
            city.update(building={k: v for k, v in what.items() if k != "city"}, price=40)
        elif action == "buy":
            self.state["civ"]["gold"] -= city["price"]
            city["price"] = None
        elif action == "work":
            city["worked"] = sorted(set(city["worked"]) ^ {what["square"]})
            city["specialists"] = [1] * (3 - len(city["worked"]))
            city["disorder"] = len(city["worked"]) > self.calm_at
        return {"type": "result", "ok": True, "city": city, "unit": unit, "rates": []}

    calm_at = 9

    def given(self, *actions):
        return [o for o in self.orders if o["action"] in actions]


class Fixes(unittest.TestCase):
    def test_every_fix_says_all_of_itself_and_takes_only_its_numbers(self):
        for n in names():
            f = fix(n)
            self.assertEqual(f.name, n)
            for word in (f.symptom, f.does, f.costs, f.harm):
                self.assertGreater(len(word), 20, n)
            with self.assertRaises(ValueError):
                f(nonsense=1)
        self.assertEqual(parsed(["rehome", {"hold_conquered": {"guards": 3}}]), [("rehome", {}), ("hold_conquered", {"guards": 3})])
        with self.assertRaises(ValueError):
            Kit(["nonsense"])

    def test_every_fix_passes_a_quiet_board(self):
        for n in names():
            b = Board()
            b.unit(1, FOOT, 4, 4)
            b.unit(2, FOOT, 8, 4)
            Kit([n]).apply(b)

    def test_without_fixes_nothing_is_ordered(self):
        b = Board()
        Kit([]).apply(b)
        self.assertEqual(b.orders, [])

    def test_a_riot_is_calmed_by_the_fewest_entertainers_and_they_go_back(self):
        b, k = Board(), Kit(["calm_cities"])
        b.calm_at = 2
        b.state["cities"][0].update(disorder=True, happy=0, unhappy=1)
        k.apply(b)
        self.assertEqual(len(b.given("work")), 1)
        self.assertFalse(b.state["cities"][0]["disorder"])
        b.calm_at = 9
        b.state["cities"][0].update(happy=2, unhappy=0)
        k.apply(b)
        self.assertEqual(b.state["cities"][0]["worked"], [0, 1, 20])

    def test_a_riot_that_nothing_calms_leaves_the_squares_as_they_were(self):
        b = Board()
        b.calm_at = -1
        b.state["cities"][0].update(disorder=True, happy=0, unhappy=1)
        Kit(["calm_cities"]).apply(b)
        self.assertEqual(b.state["cities"][0]["worked"], [0, 1, 20])

    def test_a_won_town_keeps_its_guards_and_others_may_go(self):
        b, k = Board(), Kit([{"hold_conquered": {"guards": 1}}])
        k.apply(b)
        b.state["cities"].append(b.city(3, "Gaza", 12, 4))
        b.unit(1, FOOT, 12, 4)
        b.unit(2, TOWER, 12, 4)
        b.look()
        go = lambda i: k.before(b, {"action": "move", "unit": i, "to": [13, 5]})
        self.assertEqual((go(1), go(2)), (False, None))
        b.state["turn"] += 20
        k.apply(b)
        b.state["turn"] += 20
        k.apply(b)
        self.assertIsNone(go(1))

    def test_a_point_town_gets_its_second_guard_from_the_town_with_three(self):
        b, k = Board(), Kit(["guard_objectives"])
        for i in range(3):
            b.unit(i, FOOT, 4, 4)
        b.unit(9, FOOT, 8, 4)
        for _ in range(4):
            k.apply(b)
            for u in b.state["units"]:
                u["moves_left"] = 3
            b.state["turn"] += 1
            b.look()
        self.assertEqual(sum((u["x"], u["y"]) == (8, 4) for u in b.state["units"]), 2)

    def test_a_soldier_sent_by_a_fix_is_moved_by_nobody_else(self):
        b, k = Board(), Kit(["guard_objectives"])
        u = b.unit(1, FOOT, 4, 4)
        k.memory.send(u, (8, 4), "guard_objectives")
        self.assertIs(k.before(b, {"action": "move", "unit": 1, "to": [5, 5]}), False)

    def test_units_that_all_have_the_same_number_are_told_apart(self):
        """As in Ancient Empires 1200 BC, where every unit's number is 2."""
        b, k = Board(), Kit(["guard_objectives"])
        sent, other = b.unit(1, FOOT, 4, 4, id=2), b.unit(2, FOOT, 4, 4, id=2)
        k.memory.send(sent, (8, 4), "guard_objectives")
        self.assertEqual([k.before(b, {"action": "move", "unit": u["index"], "to": [5, 5]}) for u in (sent, other)], [False, None])

    def test_a_copy_of_the_player_keeps_no_view_of_the_board(self):
        import copy
        from fixes.common import board
        b = Board()
        first = board(b)
        self.assertIs(board(b), first)
        b.look()
        self.assertIsNot(board(b), first)
        self.assertIsNone(copy.deepcopy(b.__dict__["_glance"]).view)

    def test_kept_steps_find_the_same_ways_as_the_plain_search(self):
        from tactics import LandSteps, View
        b = Board()
        b.hello["terrain"] = [dict(b.hello["terrain"][0], id=i, move_cost=1 + i % 3, closed=i == 7) for i in range(11)]
        for n, q in enumerate(b.squares.values()):
            q[2], q[4], q[5] = n * 7 % 11, n % 5 == 0, 0x10 * (n % 3 == 0)
        b.foe(5, FOOT, 6, 8)
        b.land_steps = LandSteps()
        for road in (0x10, 0x30):       # the second time a railroad has been built
            b.squares[6, 4] = [6, 4, 1, 0, 0, road]
            b.look()
            kept, plain = View(b), View(b)
            plain.land_steps = None
            for how in (dict(), dict(reverse=True), dict(careful=True), dict(budget=6), dict(flags=0x200, passage=True), dict(goal=(8, 4))):
                self.assertEqual(kept.field(0, (4, 4), **how), plain.field(0, (4, 4), **how), how)

    def test_money_is_spent_within_the_purse(self):
        b = Board()
        b.state["civ"]["gold"] = 400
        b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=14, y=4, size=3, walled=False)]
        b.unit(1, FOOT, 4, 4), b.unit(2, FOOT, 8, 4)
        k = Kit([{"spend_gold": {"reserve": 200, "share": 0.5}}])
        k.apply(b)
        self.assertEqual((b.state["civ"]["gold"], k.report()["spend_gold"]["gold"]), (340, 60))
        b.state["turn"] = 50
        k.apply(b)
        self.assertEqual(b.state["civ"]["gold"], 340)   # what is bought on the last day comes too late

    def test_bad_odds_are_refused_and_a_stubborn_unit_is_skipped(self):
        b, k = Board(), Kit(["good_odds"])
        b.unit(1, FOOT, 6, 6)
        b.foe(5, FOOT, 7, 7)
        blow = {"action": "move", "unit": 1, "to": [7, 7]}
        self.assertEqual([k.before(b, blow) for _ in range(3)], [False, False, {"action": "skip", "unit": 1}])
        b.state["units"][0]["type"] = TOWER
        b.look()
        self.assertIsNone(k.before(b, blow))

    def test_the_last_days_storm_and_walk_in(self):
        b = Board()
        b.state["turn"] = 48
        b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=14, y=4, size=3, walled=False)]
        b.unit(1, TOWER, 13, 5)
        Kit(["last_days"]).apply(b)
        self.assertEqual(b.given("move")[-1]["to"], [14, 4])

    def test_an_army_gathers_marches_together_and_takes_the_town(self):
        b, k = Board(), Kit(["take_objectives"])
        b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=14, y=4, size=3, walled=False)]
        b.foe(5, FOOT, 14, 4)
        for i in (1, 2):
            b.unit(i, FOOT, 4, 4), b.unit(10 + i, FOOT, 8, 4)
        for i in (3, 4, 5, 6):
            b.unit(i, TOWER, 4, 4)
        for day in range(8):
            k.apply(b)
            army = k.memory.armies
            if day == 0:
                self.assertGreaterEqual(len(army), 2)
                feet = [u["index"] for u in b.state["units"] if u["type"] == FOOT and (u["index"], u["id"]) in army]
                self.assertLessEqual(len(feet), 1)          # one shield for the nights, and not out of the point town
                self.assertFalse({11, 12} & set(feet))
                who = next(iter(army))[0]
                self.assertIs(k.before(b, {"action": "fortify", "unit": who}), False)
            if any(o["to"] == [14, 4] for o in b.given("move")):
                break
            for u in b.state["units"]:
                u["moves_left"] = 3
            b.state["turn"] += 1
            b.look()
        self.assertEqual(b.given("move")[-1]["to"], [14, 4])
        # The guards have stayed.
        self.assertEqual(sum((u["x"], u["y"]) == (8, 4) and u["type"] == FOOT for u in b.state["units"]), 2)

    def muster(self, **numbers):
        b, k = Board(), Kit([{"muster": {"least": 4, "wait": 0, **numbers}}])
        b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=14, y=4, size=3, walled=False)]
        b.foe(5, FOOT, 14, 4)
        for i in (1, 2):
            b.unit(i, FOOT, 4, 4), b.unit(10 + i, FOOT, 8, 4)
        return b, k, k.fixes[0]

    def next_day(self, b):
        for u in b.state["units"]:
            u["moves_left"] = 3
        b.state["turn"] += 1
        b.look()

    def test_nobody_leaves_the_muster_before_it_is_full(self):
        b, k, fix = self.muster()
        for i in (3, 4, 5):
            b.unit(i, TOWER, 4, 4)
        for _ in range(5):
            k.apply(b)
            self.next_day(b)
        self.assertEqual({(u["x"], u["y"]) for u in b.state["units"] if u["type"] == TOWER}, {(8, 4)})      # the town nearest to them
        self.assertIs(k.before(b, {"action": "move", "unit": 3, "to": [9, 5]}), False)
        self.assertEqual([c["building"]["unit_type"] for c in b.state["cities"]], [TOWER, TOWER])
        b.unit(6, TOWER, 8, 4), b.unit(7, TOWER, 8, 4)
        for _ in range(6):
            k.apply(b)
            if any(o["to"] == [14, 4] for o in b.given("move")):
                break
            self.next_day(b)
        self.assertIn([14, 4], [o["to"] for o in b.given("move")])
        self.assertEqual(sum(u["type"] == FOOT and (u["x"], u["y"]) in ((4, 4), (8, 4)) for u in b.state["units"]), 4)    # the guards are at home

    def test_a_side_that_loses_towns_or_grows_by_itself_does_not_gather(self):
        b, k, fix = self.muster()
        for i in (3, 4, 5):
            b.unit(i, TOWER, 4, 4)
        k.apply(b)
        self.assertTrue(k.memory.armies)
        b.state["cities"] += [b.city(3, "Nippur", 2, 10), b.city(4, "Kutha", 4, 10)]
        self.next_day(b)
        k.apply(b)
        b.state["cities"] = b.state["cities"][:2]
        self.next_day(b)
        k.apply(b)
        self.assertEqual((fix.why, k.memory.armies, fix.factories), ("holds", {}, set()))

    def test_who_never_met_us_is_an_enemy_and_who_has_a_treaty_is_none(self):
        b, k, fix = self.muster()
        from fixes.common import board
        for tie, yes in (("Unspecified", True), ("War", True), ("Peace", False), ("CeaseFire", False)):
            b.state["others"][0]["relation"] = tie
            b.look()
            self.assertEqual(fix.enemy(board(b), (14, 4)), yes, tie)

    def test_who_goes_to_look_is_followed_by_the_others_the_same_day(self):
        b, k, fix = self.muster()
        b.state["seen_units"] = []
        men = [b.unit(i, TOWER, 11, 5) or b.state["units"][-1] for i in (3, 4, 5, 6, 7)]
        from fixes.common import uid
        army = dict(target=(14, 4), near={}, men=[uid(u) for u in men], marching=True, day=b.state["turn"], best=99, resting=False, rally=(8, 4))
        days = []

        def strike(seat, war, them):        # the first finds somebody there, the second attacks
            days.append(1)
            if len(days) == 1:
                b.foe(5, FOOT, 14, 4)
                b.look()
            return True
        fix.strike, fix.sally = strike, lambda *a: None
        fix.goes(b, army)
        self.assertEqual(len(days), 2)

    def test_a_town_without_points_is_given_up_for_one_with_points(self):
        for give_up, gone in ((False, False), (True, True)):
            b, k = Board(), Kit([{"guard_objectives": {"give_up": give_up, "walls": False, "spend": 0}}])
            b.hello["scenario"]["objectives"] = [dict(x=8, y=4, points=1)]
            b.unit(1, FOOT, 4, 4), b.unit(2, FOOT, 8, 4)
            b.foe(5, FOOT, 5, 5)
            b.look()
            k.apply(b)
            u = next(u for u in b.state["units"] if u["index"] == 1)
            self.assertEqual((u["x"], u["y"]) != (4, 4), gone)

    def test_a_town_with_many_points_keeps_more_men_near_the_end(self):
        for left, stay in ((70, False), (40, True)):
            b, k = Board(), Kit([{"guard_objectives": {"prize": 3, "hoard": 4, "walls": False, "spend": 0}}])
            b.hello["scenario"]["objectives"] = [dict(x=8, y=4, points=3)]
            b.hello["scenario"]["last_turn"] = b.state["turn"] + left
            for i in (1, 2, 3):
                b.unit(i, FOOT, 8, 4)
            b.look()
            from fixes.common import left as days
            self.assertEqual(days(b), left)
            self.assertEqual([k.before(b, {"action": "move", "unit": i, "to": [9, 5]}) for i in (1, 2, 3)].count(False), 3 if stay else 2)

    def test_in_the_first_turns_nobody_leaves_the_walls(self):
        b, k = Board(), Kit([{"stay_in": {"until": 20}}])
        b.unit(1, FOOT, 4, 4), b.unit(2, TOWER, 4, 4), b.unit(3, TOWER, 6, 4)
        b.state["turn"] = 3
        b.look()
        self.assertIs(k.before(b, {"action": "move", "unit": 2, "to": [5, 5]}), False)
        self.assertIs(k.before(b, {"action": "disband", "unit": 2}), False)
        k.apply(b)
        u = next(u for u in b.state["units"] if u["index"] == 3)
        self.assertIn((u["x"], u["y"]), ((4, 4), (8, 4)))
        b.state["turn"] = 21
        b.look()
        self.assertIsNone(k.before(b, {"action": "move", "unit": 2, "to": [5, 5]}))

    def test_who_stands_before_a_town_is_struck_from_within(self):
        b, k = Board(), Kit([{"sortie": {"build": False, "odds": 0.1}}])
        b.unit(1, FOOT, 4, 4), b.unit(2, TOWER, 4, 4)
        b.foe(5, FOOT, 5, 5)
        b.look()
        self.assertIs(k.before(b, {"action": "disband", "unit": 2}), False)
        self.assertIs(k.before(b, {"action": "move", "unit": 2, "to": [3, 5]}), False)
        k.apply(b)
        self.assertIn((2, [5, 5]), [(o["unit"], o["to"]) for o in b.given("move")])

    def test_a_muster_whose_town_another_army_took_goes_on(self):
        b, k, fix = self.muster()
        for i in (3, 4, 5):
            b.unit(i, TOWER, 4, 4)
        k.apply(b)
        self.assertEqual(fix.camp["target"], (14, 4))
        b.state["seen_cities"] = []
        b.state["seen_units"] = []
        b.look()
        fix.work(b)
        self.next_day(b)
        k.apply(b)

    def test_an_army_crosses_the_water_and_takes_a_town(self):
        b, k = Board(), Kit([{"landings": {"least": 2, "unknown": 1}}])
        boat = 9
        b.kinds[boat] = dict(kind(boat, "Transport", 0, 1, 4), domain=2, hold=6, move=15)
        for (x, y), q in list(b.squares.items()):
            if x in (10, 11, 12):
                b.squares[x, y] = [x, y, 10, 0, 0, 0]
        b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=14, y=4, size=5, walled=False)]
        for i in (1, 2):
            b.unit(i, FOOT, 8, 4)
        for i in (3, 4, 5):
            b.unit(i, TOWER, 8, 4)
        b.unit(6, boat, 8, 4, moves_left=15)
        b.look()
        fix = k.fixes[0]
        for _ in range(8):
            k.apply(b)
            if not fix.trip and fix.tally["sailed"]:
                break
            # Who is aboard goes where the ship goes: the small board knows nothing of that.
            ship = next(u for u in b.state["units"] if u["type"] == boat)
            for u in b.state["units"]:
                if u["type"] != boat and b.squares[u["x"], u["y"]][2] == 10:
                    u.update(x=ship["x"], y=ship["y"])
            self.next_day(b)
            ship["moves_left"] = 15
        self.assertEqual((fix.tally["sailed"], fix.tally["landed"]), (1, 1))
        self.assertIn([14, 4], [o["to"] for o in b.given("move")])

    def test_a_scout_goes_to_a_town_with_points_that_nobody_has_seen(self):
        b, k = Board(), Kit(["scouts"])
        b.hello["scenario"]["objectives"] = [dict(x=14, y=4, points=1, city="Far")]
        for i in (1, 2, 3):
            b.unit(i, TOWER if i == 3 else FOOT, 8, 4, moves_left=6 if i == 3 else 3)
        b.kinds[TOWER] = dict(b.kinds[TOWER], move=6)
        b.squares = {p: q for p, q in b.squares.items() if p[0] <= 12}
        b.look()
        k.apply(b)
        self.assertEqual({o["unit"] for o in b.given("move")}, {3})
        u = next(u for u in b.state["units"] if u["index"] == 3)
        self.assertGreater(u["x"], 8)
        b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=14, y=4, size=3, walled=False)]
        b.look()
        k.apply(b)
        self.assertEqual(k.memory.armies, {})

    def test_who_has_won_his_war_chooses_the_next(self):
        from fixes.common import board
        b, k = Board(), Kit([{"press_on": {"near": 12}}, {"muster": {"wait": 0}}])
        b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=14, y=4, size=3, walled=False)]
        b.state["others"][0]["relation"] = "Peace"
        b.state["turn"] = 10
        b.look()
        k.apply(b)
        self.assertEqual(k.memory.foes, set())
        demand = dict(ask="emissary", section="VIOLATOR", civ=2, default=1)
        self.assertIsNone(k.answer(b, demand))
        self.assertEqual(k.answer(b, dict(demand, section="PROPOSEPEACE")), {"answer": 0})
        b.state["turn"] = 31
        b.look()
        k.apply(b)
        self.assertEqual(k.memory.foes, {2})
        self.assertEqual(k.answer(b, demand), {"answer": 0})
        self.assertTrue(k.fixes[1].enemy(board(b), (14, 4)))
        # A second war only if the number says so.
        for wars, foes in ((1, set()), (2, {2})):
            k = Kit([{"press_on": {"near": 12, "wars": wars}}])
            b.state["others"] = [b.state["others"][0], dict(b.state["others"][0], civ=3, relation="War")]
            b.state["seen_cities"] = [b.state["seen_cities"][0], dict(index=9, owner=3, name="Near", x=12, y=6, size=3, walled=False)]
            b.look()
            k.apply(b)
            self.assertEqual(k.memory.foes, foes)

    def test_an_army_marches_to_a_place_that_only_the_scenario_has_named(self):
        for blind in (False, True):
            b, k, fix = self.muster(blind=blind)
            b.state["seen_cities"], b.state["seen_units"] = [], []
            b.squares = {p: q for p, q in b.squares.items() if p[0] <= 11}
            for i in range(3, 12):
                b.unit(i, TOWER, 8, 4)
            b.look()
            for _ in range(3):
                k.apply(b)
                self.next_day(b)
            far = max(u["x"] for u in b.state["units"] if u["type"] == TOWER)
            self.assertEqual(far > 9, blind)
        # When the land is known and there is no town, nobody goes there any more.
        from fixes.common import board
        b.squares = {(x, y): [x, y, PLAIN, 0, 0, 0] for x in range(20) for y in range(20) if (x + y) % 2 == 0}
        b.look()
        self.assertFalse(fix.enemy(board(b), (14, 4)))

    def test_each_town_is_a_goal_once(self):
        from fixes.common import board
        for blind in (False, True):
            b, k, fix = self.muster(blind=blind)
            b.state["seen_cities"].append(dict(index=8, owner=2, name="Farther", x=16, y=8, size=3, walled=False))
            b.look()
            self.assertEqual(sorted(t for _, t, _ in fix.goals(board(b))), [(14, 4), (16, 8)])

    def test_a_siege_takes_the_weapon_for_the_walls(self):
        from fixes.common import board
        b, k = Board(), Kit([{"siege": {"wait": 0}}])
        b.kinds[4] = kind(4, "Ram", 4, 1, cost=2)
        b.kinds[4]["flags"] = 0x40
        b.kinds[TOWER] = dict(b.kinds[TOWER], attack=4, move=9)
        for c in b.state["cities"]:
            c["can_build"]["units"] = [FOOT, TOWER, 4]
        b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=14, y=4, size=3, walled=True)]
        for i in range(5, 9):
            b.foe(i, FOOT, 14, 4)
        for i in (1, 2):
            b.unit(i, FOOT, 4, 4), b.unit(10 + i, FOOT, 8, 4)
        b.unit(3, TOWER, 8, 4)
        for i in range(20, 32):
            b.unit(i, 4, 8, 4)
        b.look()
        k.apply(b)
        fix = k.fixes[0]
        self.assertEqual(fix.weapon(board(b), (14, 4))[0], 4)
        army = {i for a in fix.field_armies for i, _ in a["men"]}
        self.assertTrue(army & set(range(20, 32)) and 3 not in army)        # the fast one would only be wasted on the walls
        # They make one step a day, and make it.
        self.next_day(b)
        k.apply(b)
        self.assertGreater(min(u["x"] for u in b.state["units"] if u["index"] in range(20, 32) and (u["index"], u["id"]) in fix.field_armies[0]["men"]), 8)

    def test_a_long_wait_ends(self):
        b, k, fix = self.muster(wait=20)
        moods = []
        for _ in range(21):
            moods.append(fix.mood(b))
            b.look()
        self.assertEqual((moods[18], moods[19]), ("first", "gathers"))

    def test_no_army_sleeps_near_a_town_of_a_civ_that_would_send_it_home(self):
        from fixes.common import board, watched
        b, k, fix = self.muster()
        b.state["seen_cities"].append(dict(index=8, owner=3, name="Friends", x=12, y=8, size=3, walled=False))
        b.state["others"].append(dict(b.state["others"][0], civ=3, relation="Peace"))
        b.look()
        land = watched(board(b))
        self.assertEqual(len(land), 20)
        self.assertTrue({(12, 6), (13, 5), (15, 7)} <= land and not {(12, 8), (12, 4), (16, 8), (14, 4)} & land)
        b.state["others"][-1]["relation"] = "War"
        b.look()
        self.assertEqual(watched(board(b)), set())

    def test_an_army_whose_way_is_cut_is_given_up(self):
        b, k = Board(), Kit(["take_objectives"])
        b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=14, y=4, size=3, walled=False)]
        b.hello["scenario"]["objectives"] = [dict(x=14, y=4, points=1)]
        fix = k.fixes[0]
        for i in range(4):
            b.unit(i, TOWER, 4, 4)
        k.apply(b)
        self.assertTrue(k.memory.armies)
        b.hello["terrain"] = [dict(t, closed=i == 7) for i, t in enumerate(b.hello["terrain"])]
        for p in b.around((14, 4)):     # mountains that nobody enters
            b.squares[p] = [*p, 7, 0, 0, 0]
        b.state["turn"] += 1
        fix.setout = 2.0        # it is still gathering
        for war in fix.wars:
            war["marching"] = False
        b.look()
        k.apply(b)
        self.assertEqual((fix.wars, k.memory.armies), ([], {}))

    def wonders(self):
        b = Board()
        b.hello["improvements"] += [dict(id=40, name="Pyramids", wonder=True, cost=20, requires="Mas", upkeep=0), dict(id=41, name="Gardens", wonder=True, cost=20, requires="Pot", upkeep=0)]
        for i in b.hello["improvements"]:
            i.setdefault("wonder", False)
        b.state["civ"]["advances"] = [47]       # Masonry
        b.state["wonders"] = []
        for c in b.state["cities"]:
            c["can_build"]["improvements"] = [4, 8, 40]
        for i in range(2):
            b.unit(i, FOOT, 8, 4)
        return b

    def test_a_wonder_is_begun_where_it_counts_and_not_dropped(self):
        b, k = self.wonders(), Kit(["finish_wonders"])
        k.apply(b)
        self.assertEqual(b.given("build"), [{"action": "build", "city": 2, "improvement": 40}])     # the town with two guards
        self.assertEqual(b.given("research_goal"), [{"action": "research_goal", "advance": 65}])     # Pottery, for the Gardens
        self.assertIs(k.before(b, {"action": "build", "city": 2, "unit_type": FOOT}), False)
        b.state["units"].clear()
        b.look()
        k.apply(b)
        self.assertEqual((len(b.given("build")), k.fixes[0].sites), (1, {2: 40}))
        ask = {"ask": "research", "default": 3, "options": [{"id": 3}, {"id": 65}]}
        self.assertEqual(k.answer(b, ask), {"answer": 65})
        self.assertEqual(k.answer(b, {**ask, "options": [{"id": 3}]}), {"answer": 3})

    def test_gold_hurries_the_caravans_of_a_wonder(self):
        for hurry in (False, True):
            b, k = self.wonders(), Kit([{"finish_wonders": {"hurry": hurry, "reserve": 0}}])
            b.kinds[4] = kind(4, "Caravan", 0, 1, role=7, cost=5)
            for c in b.state["cities"]:
                c["can_build"]["units"] = [FOOT, 4]
                c["shield_box"] = 1
            for i in range(10, 12):
                b.unit(i, FOOT, 4, 4)
            b.look()
            k.apply(b)
            wonder = next(iter(k.fixes[0].sites))
            self.assertEqual({o["city"] for o in b.given("buy")} - {wonder}, k.fixes[0].suppliers if hurry else set())
            self.assertEqual(len(k.fixes[0].suppliers), 1)

    def test_wonders_wait_until_nobody_can_take_them(self):
        b, k = self.wonders(), Kit(["late_wonders"])
        b.kinds[4] = kind(4, "Caravan", 0, 1, role=7, cost=5)
        b.hello["civ"] = 1
        for c in b.state["cities"]:
            c["can_build"]["units"] = [FOOT, 4]
        for i in range(10, 12):
            b.unit(i, FOOT, 4, 4)
        b.hello["scenario"]["last_turn"] = 250
        b.state["turn"] = 100
        b.look()
        k.apply(b)
        self.assertEqual({o.get("improvement") for o in b.given("build")}, {None})
        self.assertEqual({o["unit_type"] for o in b.given("build")}, {4})
        self.assertIs(k.before(b, {"action": "build", "city": 1, "improvement": 40}), False)
        b.state["turn"] = 240
        for i in range(20, 24):
            b.unit(i, 4, *k.fixes[0].store)
        b.look()
        k.apply(b)
        self.assertIn(40, {o.get("improvement") for o in b.given("build")})
        # A rival with more points than we should have with one more: then there is no need to wait.
        k = Kit(["late_wonders"])
        b.state["turn"], b.state["wonders"] = 100, [dict(wonder=n, **{"in": dict(city="Far", index=7, owner=2)}) for n in range(2, 9)]
        b.look()
        self.assertFalse(k.fixes[0].hidden(b))

    def test_a_caravan_hands_over_at_the_gate(self):
        """The game refuses it a plain step into a town that builds a wonder."""
        for gate, helps in ((False, 0), (True, 1)):
            b, k = self.wonders(), Kit([{"finish_wonders": {"gate": gate}}])
            b.kinds[4] = kind(4, "Caravan", 0, 1, role=7, cost=5)
            b.unit(30, 4, 6, 4, moves_left=9)
            act, asked = b.act, []

            def game(action, **more):
                if action == "move" and more["unit"] == 30 and not more.get("plain") and tuple(more["to"]) in ((4, 4), (8, 4)):
                    return dict(ok=False, error="caravan options")
                if action == "help_wonder":
                    asked.append(more)
                    return dict(ok=True)
                return act(action, **more)
            b.act = game
            b.look()
            k.apply(b)
            self.assertEqual(len(asked), helps)

    def test_where_wonders_are_no_points_none_is_begun(self):
        b, k = self.wonders(), Kit(["finish_wonders"])
        del b.state["wonders"]
        k.apply(b)
        self.assertEqual(b.orders, [])
        self.assertIsNone(k.answer(b, {"ask": "research", "default": 3, "options": [{"id": 65}]}))

    def test_a_town_on_an_unknown_square_stops_no_fix(self):
        """As Artaxata in the Roman Civil Wars: its name is known and not the ground it stands on."""
        for name in names():
            b = Board()
            b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=14, y=4, size=3, walled=False)]
            del b.squares[14, 4]
            for i in range(4):
                b.unit(i, TOWER, 8, 4), b.unit(10 + i, FOOT, 4, 4)
            b.unit(20, ENVOY, 8, 4)
            b.state["turn"] = 48 if name == "last_days" else 10
            Kit([name]).apply(b)

    def test_they_storm_by_rail_from_afar(self):
        b = Board()
        b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=14, y=4, size=3, walled=False)]
        b.state["cities"].append(b.city(3, "Lagash", 0, 18))
        b.hello["scenario"]["objectives"] = [dict(x=14, y=4, points=1)]
        b.foe(5, FOOT, 14, 4)
        for q in b.squares.values():
            q[5] = 0x30
        for i in range(6):
            b.unit(i, TOWER, 0, 18)
        self.assertGreater(b.apart((0, 18), (14, 4)), 12)
        Kit(["take_objectives"]).apply(b)
        self.assertEqual(b.given("move")[-1]["to"], [14, 4])

    def test_no_war_on_who_has_a_treaty_unless_told(self):
        b = Board()
        b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=14, y=4, size=3, walled=False)]
        b.state["others"][0]["relation"] = "Peace"
        for i in range(6):
            b.unit(i, TOWER, 8, 4)
        for numbers, war in (({}, False), ({"against": (2,)}, True)):
            k = Kit([{"take_objectives": numbers}])
            k.apply(b)
            self.assertEqual(bool(k.memory.armies), war)

    def test_peace_with_who_has_nothing_we_need(self):
        b, k = Board(), Kit(["keep_peace"])
        asks = {"ask": "emissary", "section": "PROPOSEPEACE", "civ": 2, "gold": 0}
        self.assertEqual(k.answer(b, asks), {"answer": 1})
        b.state["seen_cities"] = [dict(index=7, owner=2, name="Far", x=14, y=4, size=3, walled=False)]
        b.look()
        self.assertIsNone(k.answer(b, asks))
        self.assertIsNone(k.answer(b, {"ask": "research"}))

    def test_a_program_with_fixes_gives_its_orders_through_them(self):
        class Program(Board):
            def play(self):
                self.end_turn()
        p = fixed(Program, ["rehome"])()
        p.unit(1, FOOT, 8, 4)
        p.state["cities"][0].update(shields=-1, support=2)
        p.play()
        self.assertEqual([o["action"] for o in p.orders], ["home_city", "end_turn"])


class Tries(unittest.TestCase):
    """The rounds, with made-up games: `a` brings two points, `b` one more on top of `a` and none alone, `c` costs one."""

    def climb(self, worth):
        class Trials:
            class a:
                seeds, seeds_text, player = range(8), "1-8", "made_up"

            def play(self, kits):
                return [[dict(own=10 + seed % 3 + worth(tuple(k), seed), won=False, disorder=0, seconds=1, use=k) for seed in range(8)] for k in kits]
        said = []
        return try_fixes.climb(Trials(), ["a", "b", "c"], 1.0, 9, said.append), "\n".join(said)

    def setUp(self):
        self.parsed, try_fixes.parsed = try_fixes.parsed, lambda uses: [(u, {}) for u in uses]

    def tearDown(self):
        try_fixes.parsed = self.parsed

    def test_the_best_is_kept_and_the_rest_tried_on_top(self):
        kept, said = self.climb(lambda k, seed: 2 * ("a" in k) + ("a" in k and "b" in k) - ("c" in k))
        self.assertEqual(kept, ["a", "b"])
        self.assertIn("looks better than it is", said)
        self.assertIn("After 6 tries", said)

    def test_luck_on_some_seeds_is_no_help(self):
        kept, _ = self.climb(lambda k, seed: (3 if seed % 2 else -2.9) * len(k))
        self.assertEqual(kept, [])

    def test_points_of_a_side_that_decides_count_against_us(self):
        hello = lambda who: dict(scenario=dict(thresholds=dict(protagonist=who), objectives=[dict(points=3), dict(points=1)]))
        self.assertEqual(try_fixes.score(dict(own=2, deciding=2), hello(None), 6), 2)
        self.assertEqual(try_fixes.score(dict(own=2, deciding=3), hello(4), 6), -3)
        self.assertEqual(try_fixes.score(dict(own=None, won=None), hello(4), 6), -4)    # wiped out
        self.assertEqual(try_fixes.worth(dict(own=None)), 0)

    def test_several_fixes_are_one_try(self):
        try_fixes.parsed = self.parsed
        self.assertEqual(try_fixes.called([{"use_idle": {}, "spend_gold": {"reserve": 5}}]), 'use_idle + spend_gold {"reserve": 5}')

    def test_a_fix_with_nothing_to_do_is_not_played_on(self):
        class Counted(try_fixes.Trials):
            def __init__(self):
                self.a, self.played = type("A", (), dict(seeds=list(range(6)), idle=2)), []

            def games(self, kits, seeds):
                self.played += [(tuple(k), s) for k in kits for s in seeds]
                return [[dict(own=5, won=False, board=f"{s}{'b' in k and s == 1}", seed=s) for s in seeds] for k in kits]
        t = Counted()
        out = t.play([[], ["a"], ["b"]])
        self.assertEqual([len([p for p in t.played if p[0] == k]) for k in ((), ("a",), ("b",))], [6, 2, 6])
        self.assertEqual([[bool(g.get("not_played")) for g in row].count(True) for row in out], [0, 4, 0])

    def test_the_best_of_many_is_ahead_by_luck(self):
        self.assertEqual([round(try_fixes.luck(n), 1) for n in (1, 2, 16)], [0.0, 0.6, 1.8])

    def test_it_says_what_so_few_seeds_can_show(self):
        self.assertEqual(try_fixes.seeds_for(1.0, 1.0, 12), 95)     # (2.8 x spread of 3.46)² games for one point
        self.assertEqual(try_fixes.seeds_for(0, 0, 12), 0)
        self.assertEqual(try_fixes.seeds_for(2, float("inf"), 1), 0)     # one seed says nothing of the spread
        _, said = self.climb(lambda k, seed: (3 if seed % 2 else -2.9) * len(k))
        self.assertIn("What 8 seeds can show", said)


if __name__ == "__main__":
    unittest.main()
