"""Synthetic traces and frozen orders. Run python3 tools/player/test_trace.py."""
from copy import deepcopy
from pathlib import Path
import unittest

from campaign_trace import Trace, analyse, indicators, requests
from seat import Seat


class Diagnostics(unittest.TestCase):
    def test_orders_do_not_imply_arrival(self):
        o = dict(action="goto", unit=2, to=[4, 0])
        row, = requests([o, {"answer": 1}, {"action": "end_turn"}, o], [], 13)
        self.assertEqual((row["first"], row["last"], row["slots"], row["repeats"]), (13, 14, [2], 1))
        self.assertNotIn("arrivals", row)

    def test_stationary_and_combat_are_distinct(self):
        order = dict(event="goto", unit="2:1", origin=(0, 0), observed=(0, 0), to=(8, 0))
        data = indicators([order, order, dict(order, event="move", won=True),
                           dict(event="treasury", action="buy", delta=-20),
                           dict(event="attacked", lost=["a", "b"])], [])
        self.assertEqual(data["stationary_gotos"], 2)
        self.assertEqual(data["repeated_stationary"][0]["count"], 2)
        self.assertEqual(data["attacks"], {"won": 1})
        self.assertEqual(data["reported_defensive_losses"], 2)
        self.assertEqual(data["treasury_decreases"], {"buy": 20})

    def test_frozen_routes(self):
        base = Path(__file__).resolve().parents[2] / "docs/play/ae3500-hand"
        for name, counts in [("program-782403", [74, 2, 0, 0]), ("babylon-prince-20030", [35, 0, 33, 19])]:
            r = analyse(base / (name + ".orders"), [(93, 25), (72, 20), (73, 17), (73, 15)], start=2)
            self.assertNotIn("replay", r)
            self.assertEqual([p["orders"] for p in r["requests"]], counts)

    def test_state_transitions_and_reuse(self):
        s = Seat.__new__(Seat)
        s.width, s.flat, s.messages = 10, True, []
        city = dict(name="A", x=4, y=0)
        s.hello = dict(scenario=dict(objectives=[city]), map=dict(height=2))
        s.kinds = {0: dict(domain=0, role=6, defense=2)}
        unit = dict(type=0, index=2, id=90, x=0, y=0)
        s.state = dict(units=[unit], cities=[], seen_units=[], civ=dict(gold=5), turn=4)
        s.over = None
        trace = Trace([(4, 0)])
        trace.initial(s)
        snapshot = deepcopy(s.state)
        trace.observe(s, dict(unit=2, to=[4, 0]), dict(action="goto"))
        self.assertEqual(s.state, snapshot)
        row = trace.cohort["2:90"]
        trace.assign(2, (6, 0))
        trace.assign(2, (6, 0))
        self.assertEqual(len(trace.cohort), 1)
        self.assertEqual([e["event"] for e in trace.events], ["goto", "assignment", "assignment"])
        self.assertIsNone(row["departed"])
        self.assertEqual(row["arrivals"], [])
        self.assertEqual(trace.events[0]["distance_delta"], 0)
        unit["x"] = 4
        s.state.update(turn=5, cities=[city])
        trace.observe(s, {}, dict(action="end_turn"))
        self.assertEqual(row["departed"], 5)
        self.assertEqual(row["arrivals"][0]["elapsed"], 1)
        self.assertEqual(trace.samples[-1]["garrisons"][0]["guards"], 0)
        self.assertEqual(trace.samples[-1]["held"], [(4, 0)])
        unit.update(id=91, x=0)
        s.state.update(turn=6, cities=[])
        s.messages.append(dict(section="ATTACKED", x=4, y=0, civ=3, lost=["A"]))
        trace.observe(s, {}, dict(action="end_turn"))
        self.assertEqual(row["missing"], 6)
        self.assertEqual(row["last"], (4, 0))
        self.assertEqual(trace.samples[-1]["cohort"], [])
        self.assertEqual([e["event"] for e in trace.events[-4:]], ["attacked", "disappeared", "appeared", "lost"])


if __name__ == "__main__":
    unittest.main()
