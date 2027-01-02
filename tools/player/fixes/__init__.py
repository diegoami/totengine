"""Common improvements for a custom AI, each in a small file of its own, to be tried one by one (docs/play/common-fixes.md).

    from fixes import fixed
    PLAYER = fixed(MyPlayer, ["rehome", "calm_cities", {"hold_conquered": {"guards": 3}}])

The list is that of a tweak file's "use". `python3 tools/player/fixes/__init__.py` prints every fix with its symptom, its numbers and its price.

A fix knows only what the seat was told. After the moves of a turn it gives orders of its own (`apply`); before each order of the
program or of the standard AI it may refuse it or put another in its place (`before`), and gives none there.
"""
import os
import sys
import time
from importlib import import_module

HERE = os.path.dirname(os.path.abspath(__file__))
if __name__ == "__main__":  # else whoever asks for the fixes has found them, and beside a client nothing is read from the disk
    sys.path.insert(0, os.path.dirname(HERE))

STUBBORN = 3    # so many refusals of the same order, and the unit's day is over: a program may ask for ever
HOPELESS = 50   # so many, and the order is given after all


class Fix:
    """What every fix says of itself; `numbers` are its settings with their defaults."""
    name = symptom = does = costs = harm = ""
    numbers = {}

    def __init__(self, **numbers):
        unknown = set(numbers) - set(self.numbers)
        if unknown:
            raise ValueError(f"{self.name} has no {', '.join(sorted(unknown))}; it has {', '.join(self.numbers) or 'no numbers'}")
        self.set = {**self.numbers, **numbers}
        self.kit, self.paid = None, 0

    def __getattr__(self, key):
        """A number by its name."""
        numbers = self.__dict__.get("set", {})
        if key in numbers:
            return numbers[key]
        raise AttributeError(key)

    def apply(self, seat):
        """Its orders after the moves of the turn."""

    def before(self, seat, order):
        """None: the order is given. False: it is not. Another order: that one in its place."""

    def answer(self, seat, question):
        """Its answer to what the game asks, or None."""

    # Money: `spend` is the most a turn, `reserve` is never touched.

    def purse(self, seat):
        """What the fix may still spend today."""
        return max(0, min(self.spend - self.paid, seat.state["civ"]["gold"] - self.reserve))

    def buy(self, seat, index, why):
        """Pays for what the town builds, if the purse allows it."""
        city = next((c for c in seat.state["cities"] if c["index"] == index), None)
        price = city and city.get("price")
        if not price or price > self.purse(seat):
            return False
        before = seat.state["civ"]["gold"]
        with seat.because(why):
            done = seat.act("buy", city=index).get("ok")
        self.paid += before - seat.state["civ"]["gold"]
        return bool(done)


def names():
    """All that are there. In a client there are no files: the fixes of its programs are built in, and nobody asks for a list."""
    if not os.path.isdir(HERE):
        return []
    return sorted(f[:-3] for f in os.listdir(HERE) if f.endswith(".py") and f not in ("__init__.py", "common.py", "land.py"))


def fix(name):
    """The class of a fix."""
    try:
        return import_module(f"fixes.{name}").FIX
    except ModuleNotFoundError as e:
        if e.name != f"fixes.{name}":
            raise
        raise ValueError(f"no fix is called {name!r}; there are {', '.join(names())}") from None


def parsed(uses):
    """A list as in a tweak file, as (name, numbers)."""
    out = []
    for use in uses:
        rows = [(use, {})] if isinstance(use, str) else list(use.items())
        out += [(name, dict(numbers or {})) for name, numbers in rows]
    return out


class Kit:
    """The fixes of one game. They keep what they remember here, so a game has a kit of its own."""

    def __init__(self, uses):
        from fixes.common import Memory
        self.fixes = [fix(name)(**numbers) for name, numbers in parsed(uses)]
        if len({f.name for f in self.fixes}) < len(self.fixes):
            raise ValueError("a fix is named twice")
        self.memory, self.busy = Memory(), False
        self.told = {f.name: {"orders": 0, "refused": 0, "gold": 0, "seconds": 0.0} for f in self.fixes}
        self.no, self.day = {}, None
        for f in self.fixes:
            f.kit = self

    def has(self, name):
        return any(f.name == name for f in self.fixes)

    def apply(self, seat):
        """All fixes in their order; the last thing of a turn before its end."""
        from tactics import LandSteps
        if seat.over or not self.fixes:
            return
        self.busy = True
        if not hasattr(seat, "land_steps"):
            seat.land_steps = LandSteps()
        try:
            seat.look()
            self.memory.morning(seat)
            for f in self.fixes:
                if seat.over:
                    break
                orders, gold, began = len(seat.orders), seat.state["civ"]["gold"], time.time()
                f.paid = 0
                f.apply(seat)
                told = self.told[f.name]
                told["orders"] += len(seat.orders) - orders
                told["gold"] += f.paid
                told["seconds"] += time.time() - began
            self.memory.evening(seat)
        finally:
            self.busy = False

    def before(self, seat, order):
        if self.busy or seat.over or not self.fixes or order.get("action") in ("end_turn", "state", "save", "load", "price", "skip"):
            return None
        if self.day != seat.state["turn"]:
            self.day, self.no = seat.state["turn"], {}
        for f in self.fixes:
            verdict = False if self.posted(seat, order) == f.name else f.before(seat, order)
            if verdict is None:
                continue
            key = repr(sorted(order.items()))
            self.no[key] = self.no.get(key, 0) + 1
            if self.no[key] > HOPELESS:
                return None
            self.told[f.name]["refused"] += 1
            if verdict is False and self.no[key] >= STUBBORN and "unit" in order:
                return {"action": "skip", "unit": order["unit"]}
            return verdict
        return None

    def answer(self, seat, question):
        for f in self.fixes:
            said = f.answer(seat, question)
            if said is not None:
                return said
        return None

    def posted(self, seat, order):
        """The fix that has sent this unit to a town that needs it: nobody else moves it until it is there."""
        if not (self.memory.posts or self.memory.armies) or order["action"] not in ("move", "goto", "paradrop", "airlift", "fortify", "sentry", "disband"):
            return None
        from fixes.common import uid
        u = next((u for u in seat.state["units"] if u["index"] == order.get("unit")), None)
        return self.memory.armies.get(uid(u)) or self.memory.posts.get(uid(u), (None, None))[1] if u else None

    def report(self):
        return {name: {**told, "seconds": round(told["seconds"], 1)} for name, told in self.told.items()}


def fixed(player, uses):
    """The player's class with the fixes in it: all it orders is looked at, and they have their turn before its `end_turn`."""
    parsed(uses)

    class Fixed(player):
        def __init__(self, *a, **k):
            self.kit = Kit(uses)
            super().__init__(*a, **k)

        def act(self, action, **what):
            if action == "end_turn":
                self.kit.apply(self)
                if self.over:
                    return self.over
            verdict = self.kit.before(self, {"action": action, **what})
            if verdict is None:
                return super().act(action, **what)
            if verdict is False:
                return {"type": "result", "action": action, "ok": False, "error": "kept back by a fix"}
            verdict = dict(verdict)
            return super().act(verdict.pop("action"), **verdict)

        def on_question(self, q):
            said = self.kit.answer(self, q) if self.state else None
            return super().on_question(q) if said is None else said

    Fixed.__name__ = player.__name__
    return Fixed


def told(name):
    """A fix in words, as lines."""
    f = fix(name)
    return [name, f"  for:   {f.symptom}", f"  does:  {f.does}", f"  set:   {', '.join(f'{k}={v}' for k, v in f.numbers.items()) or 'nothing'}",
            f"  costs: {f.costs}", f"  harm:  {f.harm}"]


if __name__ == "__main__":
    for n in sys.argv[1:] or names():
        print("\n".join(told(n)))
