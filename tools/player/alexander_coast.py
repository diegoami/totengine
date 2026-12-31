"""Development imitation policy for Alexander. Match roles on the live board.

Training data are the Chieftain hand record and the acting unit's identity,
type and location before each unit order. No recorded replies or outcomes
drive decisions. The timetable is fixed, so a late landing can ruin a game.
"""
import json
from pathlib import Path

from alexander import CIV, SCENARIO, Macedon
from seat import ROOT

__all__ = ["CIV", "SCENARIO", "PLAYER"]
DEMO = Path(ROOT) / "docs/play/alexander-assisted/31001.orders"
ROLES = Path(__file__).with_name("alexander_roles.json")


def schedule():
    roles = iter(json.loads(ROLES.read_text()))
    turns = [[]]
    for order in json.loads(DEMO.read_text())["orders"]:
        action = order.pop("action", None)
        if action == "end_turn":
            turns.append([])
        elif action:
            role = next(roles) if "unit" in order else None
            turns[-1].append((action, order, role))
    if next(roles, None) is not None:
        raise ValueError("extra roles in training data")
    return turns


class Coast(Macedon):
    def play(self):
        self.plan_turns = schedule()
        self.cast = {}
        self.began = dict(substitutions=0, missing=0, refused=0)
        return super().play()

    def actor(self, role, index):
        key, kind, x, y = role
        candidates = [u for u in self.units if u["type"] == kind]
        for u in candidates:
            if u["id"] == self.cast.get(key):
                return u
        # A newly recruited replacement must be on station. Never take
        # another role's ship or a recycled slot now holding a different unit.
        taken = set(self.cast.values())
        available = [u for u in candidates if self.at(u) == (x, y) and u["id"] not in taken]
        if not available:
            return None
        u = min(available, key=lambda u: (u["index"] != index, -u["moves_left"], u["index"]))
        self.cast[key] = u["id"]
        self.began["substitutions"] += int(u["index"] != index)
        return u

    def turn(self):
        t = self.state["turn"] - 1
        if not 0 <= t < len(self.plan_turns):
            return
        for action, args, role in self.plan_turns[t]:
            if self.over:
                break
            if "city" in args:
                owned = any(c["index"] == args["city"] for c in self.cities)
                if owned == (action == "incite"):
                    continue
            if role:
                u = self.actor(role, args["unit"])
                if not u:
                    self.began["missing"] += 1
                    continue
                args = dict(args, unit=u["index"])
                if action == "move" and self.apart(self.at(u), tuple(args["to"])) > 1:
                    action, args = "goto", dict(unit=u["index"], to=args["to"])
            result = self.act(action, **args)
            if not result.get("ok"):
                self.began["refused"] += 1
            elif action == "incite" and not self.over:
                self.look()


PLAYER = Coast


def training_roles():
    """Rebuild the unit annotations using a verified replay of the demonstration."""
    from seat import replay

    before, roles = {}, []

    def snapshot(seat):
        before.clear()
        before.update({u["index"]: [u["id"], u["type"], u["x"], u["y"]]
                       for u in seat.state["units"]})

    def after(seat, order, result):
        if "unit" in order:
            roles.append(before[order["unit"]])
        snapshot(seat)

    replay(DEMO, show=after, initial=snapshot).close()
    return roles


if __name__ == "__main__":
    print(json.dumps(training_roles()))
