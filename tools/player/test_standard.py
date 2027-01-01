"""Run with python3 -m unittest discover -s tools/player -p 'test_standard.py'.

The standard AI with tweaks, without any game: an engine of paper has the board and the AI's advice.
"""
import importlib
import json
import sys
import types
import unittest
import unittest.mock

import standard
from beside import beside
from standard import Build, Garrison, Keep, Led, NoSale, Only, Peace, Rates, Send, Stay, Targets, led

KINDS = [{"id": 0, "name": "Legion", "domain": 0, "role": 1, "attack": 4, "defense": 2, "hp": 10, "firepower": 1, "move": 1, "hold": 0, "flags": 0, "cost": 4},
         {"id": 1, "name": "Phalanx", "domain": 0, "role": 1, "attack": 1, "defense": 2, "hp": 10, "firepower": 1, "move": 1, "hold": 0, "flags": 0, "cost": 2},
         {"id": 2, "name": "Settlers", "domain": 0, "role": 5, "attack": 0, "defense": 1, "hp": 20, "firepower": 1, "move": 1, "hold": 0, "flags": 0, "cost": 4}]
HOME, GATE, FAR = (2, 2), (6, 2), (12, 2)


class Engine:
    """Plains, a row of three towns, and what the AI would say, one piece of advice after another."""

    def __init__(self, advice=(), units=(), gold=100, relation="War", questions=()):
        self.stdin = self.stdout = self
        self.advice, self.lines, self.asked, self.gold, self.turn = list(advice), [], [], gold, 1
        self.units = {i: {"index": i, "id": 100 + i, "type": k, "x": x, "y": y, "moves_left": 3, "orders": -1, "hp": 10, "name": KINDS[k]["name"]} for i, k, (x, y) in units}
        self.relation, self.questions = relation, list(questions)
        self.say({"type": "hello", "move_fragments": 3, "unit_types": KINDS, "improvements": [{"id": 8, "name": "City Walls"}], "terrain": [{"move_cost": 1, "defense": 2}] * 11,
                  "map": {"width": 20, "height": 6, "flat": True}, "scenario": {"civs": [{"civ": 1, "name": "Reds"}, {"civ": 2, "name": "Blues"}],
                  "objectives": [{"city": n, "x": p[0], "y": p[1], "points": 1} for n, p in (("Home", HOME), ("Gate", GATE), ("Far", FAR))]}})
        self.say(self.board("turn"))

    def say(self, m):
        self.lines.append(json.dumps(m) + "\n")

    def board(self, kind):
        city = lambda i, name, p: {"index": i, "id": 50 + i, "name": name, "x": p[0], "y": p[1], "price": 60, "building": {"name": "Legion", "unit_type": 0},
                                   "can_build": {"units": [0, 1, 2], "improvements": [8]}, "disorder": False, "size": 3}
        return {"type": kind, "turn": self.turn, "messages": [], "squares": [[x, y, 1, 0, False, 2 if (x, y) in (HOME, GATE, FAR) else 0] for y in range(6) for x in range(y % 2, 20, 2)],
                "civ": {"gold": self.gold, "tax": 5, "science": 5, "luxury": 0, "max_rate": 8}, "units": list(self.units.values()), "cities": [city(0, "Home", HOME), city(1, "Gate", GATE)],
                "seen_units": [], "seen_cities": [{"index": 2, "id": 52, "name": "Far", "x": FAR[0], "y": FAR[1], "owner": 2, "size": 3, "walled": False}],
                "others": [{"civ": 2, "name": "Blues", "relation": self.relation}]}

    def write(self, line):
        m = json.loads(line)
        if "answer" in m:
            self.asked.append(m)
            return
        act = m["action"]
        if act == "state":
            return self.say(self.board("state"))
        self.asked.append(m)
        out = {"type": "result", "action": act, "ok": True, "messages": []}
        if act == "standard":
            order = self.advice.pop(0) if self.advice else None
            return self.say({**out, "order": order, "part": "units"})
        for q in self.questions:
            self.say(q)
        self.questions = []
        u = self.units.get(m.get("unit"))
        if u and act == "move":
            (u["x"], u["y"]), u["moves_left"] = m["to"], u["moves_left"] - 3
        if u and act == "fortify":
            u["moves_left"], u["orders"] = 0, 1
        self.say({**out, "unit": u, "city": next((c for c in self.board("turn")["cities"] if c["index"] == m.get("city")), None)})
        if act == "end_turn":
            self.turn += 1
            for u in self.units.values():
                u["moves_left"] = 3
            self.say(self.board("turn"))

    def readline(self):
        return self.lines.pop(0) if self.lines else ""

    def orders(self):
        return [m for m in self.asked if m.get("action") != "standard"]


def move(i, to):
    return {"action": "move", "unit": i, "to": list(to), "plain": True}


class WithoutTweaks(unittest.TestCase):
    def test_every_advice_is_given_and_none_is_recorded(self):
        said = [move(1, (4, 2)), {"action": "buy", "city": 0}, {"action": "sell", "city": 0, "improvement": 8}]
        e = Engine(said, [(1, 0, HOME)])
        p = Led("a.scn", 1, 1, program=e)
        p.turn()
        self.assertEqual(e.orders(), said)
        self.assertEqual([o["action"] for o in p.orders], ["move", "buy", "sell"])
        self.assertEqual(sum(m.get("action") == "standard" for m in e.asked), 4)
        self.assertNotIn("sees", e.asked[0])

    def test_it_can_be_kept_to_what_the_seat_sees(self):
        e = Engine([])
        p = led(sees="seat")("a.scn", 1, 1, program=e)
        p.turn()
        p.turn()
        self.assertEqual(e.asked, [{"action": "standard", "sees": "seat", "governs": True}, {"action": "standard"}])

    def test_it_changes_the_government_unless_it_was_judged_without(self):
        for player, governs in ((Led, True), (led(), True), (led(governs=False), False)):
            e = Engine([])
            player("a.scn", 1, 1, program=e).turn()
            self.assertEqual(e.asked[0].get("governs", False), governs)

    def test_who_was_judged_without_says_so(self):
        # Until each is judged anew: a change here makes another player of it (check_partners.py).
        for name in ("civil_war_south", "rise_of_rome", "rise_of_rome_wonders", "american_revolution"):
            self.assertFalse(importlib.import_module(f"tweaks.{name}").PLAYER.GOVERNS, name)

    def test_its_answer_to_a_question_is_taken(self):
        q = {"type": "question", "ask": "research", "default": 3, "options": [], "messages": []}
        for more, answer in (({"standard": {"answer": 7}}, {"answer": 7}), ({}, {"answer": 3})):
            e = Engine([move(1, (4, 2))], [(1, 0, HOME)], questions=[{**q, **more}])
            Led("a.scn", 1, 1, program=e).turn()
            self.assertIn(answer, e.asked)


class TheSideIsGiven(unittest.TestCase):
    def test_rise_of_rome_plays_the_side_it_is_told(self):
        """The word in the environment is for judge.py alone; beside a person the client says which side it is."""
        for word in (None, "7", "", "Rome"):
            env = {} if word is None else {"RISE_OF_ROME_CIV": word}
            with unittest.mock.patch.dict("os.environ", env):
                if word is None:
                    import os
                    os.environ.pop("RISE_OF_ROME_CIV", None)
                sys.modules.pop("tweaks.rise_of_rome", None)
                module = importlib.import_module("tweaks.rise_of_rome")
                with unittest.mock.patch.object(Led, "__init__", lambda self, *a, **k: None):
                    player = module.PLAYER("x", 4, 1)
                self.assertEqual(module.CIV, 7 if word == "7" else 4)
                self.assertEqual(player.USE, ("guard_objectives", "calm_cities", "rehome"))
                self.assertEqual(type(player.TWEAKS[0]).__name__, "StartingWalls")
        sys.modules.pop("tweaks.rise_of_rome", None)


class WithTweaks(unittest.TestCase):
    def play(self, tweaks, advice=(), units=(), turns=1, **more):
        e = Engine(advice, units, **more)
        p = led(tweaks)("a.scn", 1, 1, program=e)
        for n in range(turns):
            p.turn()
            if n + 1 < turns:
                p.end_turn()
        return e, p

    def test_a_no_is_said_to_the_ai(self):
        e, _ = self.play([NoSale()], [{"action": "sell", "city": 0, "improvement": 8}, move(1, (4, 2))], [(1, 0, HOME)])
        self.assertEqual([m.get("no") for m in e.asked if m["action"] == "standard"], [None, True, None])
        self.assertEqual(e.orders(), [move(1, (4, 2))])

    def test_another_order_in_its_place(self):
        class Instead(standard.Tweak):
            def judge(self, p, order, part):
                return {"action": "fortify", "unit": order["unit"]}
        e, _ = self.play([Instead()], [move(1, (4, 2))], [(1, 0, HOME)])
        self.assertEqual(e.orders(), [{"action": "fortify", "unit": 1}])

    def test_a_garrison_stays_and_is_filled_up(self):
        units = [(1, 1, HOME), (2, 0, HOME), (3, 1, HOME), (4, 1, GATE)]
        e, p = self.play([Garrison(2)], [move(1, (4, 2)), move(4, (8, 2))], units, turns=3)
        at = [p.at(u) for u in p.units]
        self.assertEqual((at.count(HOME), at.count(GATE)), (2, 2))
        self.assertNotIn(move(4, (8, 2)), e.orders())

    def test_nobody_leaves(self):
        e, _ = self.play([Stay("Home")], [move(1, (4, 2)), move(2, (8, 2)), move(3, (4, 2))], [(1, 0, HOME), (2, 0, GATE), (3, 2, HOME)])
        self.assertEqual(e.orders(), [move(2, (8, 2)), move(3, (4, 2))])  # settlers are no soldiers

    def test_gold_is_kept(self):
        buy = {"action": "buy", "city": 0}
        self.assertEqual(self.play([Keep(50)], [buy])[0].orders(), [])
        self.assertEqual(self.play([Keep(40)], [buy])[0].orders(), [buy])
        self.assertEqual(self.play([Keep(50, but=("Legion",))], [buy])[0].orders(), [buy])

    def test_they_go_where_they_are_sent_once(self):
        e, p = self.play([Send(1, "Legion", "Gate", "Home", start=2)], units=[(1, 0, HOME), (2, 0, HOME), (3, 1, HOME)], turns=5)
        self.assertEqual(sorted(p.at(u) for u in p.units), [HOME, HOME, GATE])
        self.assertEqual([m for m in e.orders() if m["action"] in ("move", "end_turn")][0]["action"], "end_turn")

    def test_the_target_is_taken_by_enough_of_them(self):
        few = [(1, 0, HOME), (2, 0, HOME)]
        e, p = self.play([Targets(["Far"])], units=few, turns=6)
        self.assertEqual({p.at(u) for u in p.units}, {HOME})
        e, p = self.play([Targets(["Far"])], units=[(i, 0, HOME) for i in range(1, 7)], turns=6)
        self.assertIn(FAR, {p.at(u) for u in p.units})
        self.assertEqual(sum(p.at(u) == HOME for u in p.units), 2, "one stays, and no more go than are needed")
        e, p = self.play([Targets(["Far"])], units=[(i, 0, HOME) for i in range(1, 7)], turns=6, relation="Peace")
        self.assertEqual({p.at(u) for u in p.units}, {HOME})
        e, p = self.play([Targets(["Nowhere", "Far"])], units=[(i, 0, HOME) for i in range(1, 7)], turns=6)
        self.assertIn(FAR, {p.at(u) for u in p.units})

    def test_peace_is_signed_asked_for_and_kept(self):
        q = {"type": "question", "ask": "emissary", "section": "PROPOSEPEACE", "civ": 2, "default": 0, "options": [], "messages": [], "standard": {"answer": 0}}
        e, _ = self.play([Peace("Blues")], [move(1, (4, 2))], [(1, 0, HOME)], questions=[q], relation="Peace")
        self.assertIn({"answer": 1}, e.asked)
        menu = {**q, "ask": "audience", "section": "DIPLOMACYMENU", "options": [{"id": 0, "role": "Leave"}, {"id": 1, "role": "Line(2)"}]}
        e, _ = self.play([Peace(every=1)], questions=[menu])
        self.assertEqual(e.asked[:2], [{"action": "audience", "civ": 2}, {"answer": 1}])
        sure = {**move(1, FAR), "sure": True}
        self.assertEqual(self.play([Peace("Blues")], [sure], [(1, 0, (10, 2))], relation="Peace")[0].orders(), [])

    def test_what_is_built_first(self):
        other = {"action": "build", "city": 1, "unit_type": 2}
        e, _ = self.play([Build(["Sphinx", "City Walls"], ["Gate"])], [other, {**other, "city": 0}])
        self.assertEqual(e.orders(), [{"action": "build", "city": 1, "improvement": 8}, {**other, "city": 0}])

    def test_rates_and_turns(self):
        e, _ = self.play([Only(Rates(7, 3), 2, 2)], [], turns=3)
        self.assertEqual([m for m in e.orders() if m["action"] == "rates"], [{"action": "rates", "tax": 7, "science": 3}])

    def test_common_fixes_are_asked_and_have_the_last_word(self):
        class Kit:
            def __init__(self, names):
                self.names = names

            def before(self, seat, order):
                return False if order["action"] == "sell" else None

            def answer(self, seat, question):
                return {"answer": 9}

            def apply(self, seat):
                seat.act("fortify", unit=1)
        library = types.ModuleType("fixes")
        library.Kit = Kit
        with unittest.mock.patch.dict(sys.modules, fixes=library):
            e = Engine([{"action": "sell", "city": 0, "improvement": 8}, {"action": "buy", "city": 0}], [(1, 0, HOME)],
                       questions=[{"type": "question", "ask": "ransom", "options": [], "messages": []}])
            p = led(use=["rehome"])("a.scn", 1, 1, program=e)
            p.turn()
        self.assertEqual([o["action"] for o in e.orders() if "action" in o], ["buy", "fortify"])
        self.assertIn({"answer": 9}, e.asked)
        self.assertEqual(p.TWEAKS[-1].kit.names, ["rehome"])

    def test_it_can_sit_beside_a_person(self):
        e = Engine([{"action": "sell", "city": 0, "improvement": 8}, move(1, (4, 2))], [(1, 0, HOME)])
        p = beside(led([NoSale()]))("a.scn", 1, 1, program=e)
        p.turn()
        self.assertEqual(e.orders(), [{**move(1, (4, 2)), "why": "the standard AI would do this"}])


if __name__ == "__main__":
    unittest.main()
