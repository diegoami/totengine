"""A player program with somebody beside it who meddles: does it still play sensibly when its day begins again and again?

disturbed.py MODULE SEEDS HOW     HOW: again (its day begins anew at a chance moment each day), no (one order in thirty is refused),
                                  forgets (every eighth day it is another program that knows nothing of the days before)
It says how each game ended, as `judge.py` does. The meddler gives no orders of his own, so this measures harm, not help.
"""
import importlib
import json
import os
import random
import sys
from concurrent.futures import ProcessPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from beside import Again, beside
from judge import seeds
from seat import Seat


def meddled(player, how, seed):
    chance = random.Random(f"{how} {seed}")

    class Meddled(beside(player)):
        orders_today, moment, bought = 0, 40, frozenset()

        def __init__(self, *a, **k):
            self.bought, self.said = set(), {}
            super().__init__(*a, **k)

        TOLD = ("orders_today", "moment", "bought", "said")

        def anew(self):
            """What the client says before a day begins again."""
            kept = {k: self.__dict__[k] for k in self.TOLD if k in self.__dict__}
            super().anew()
            self.__dict__.update(kept)

        def act(self, action, **what):
            asks = action not in ("price", "would_rates", "save", "load", "state")
            if asks:
                self.orders_today += 1
                if how == "again" and self.orders_today == self.moment:
                    self.beside_paid = set(self.bought)
                    self.write({"action": "state"})  # a look, which `anew` reads as the turn
                    raise Again
            order = {"action": action, **what}
            if how == "no" and asks and action != "end_turn" and self.about(order) not in self.beside_left and chance.random() < 1 / 30:
                self.beside_left.add(self.about(order))
                self.pretend()
                return {"type": "result", "action": action, "ok": False, "error": "no", "refused": True}
            r = super().act(action, **what)
            if r.get("ok") and action == "buy":
                self.bought.add(what["city"])
            if r.get("ok") and action == "end_turn":
                # Early or late: what is bought comes at a day's end.
                self.orders_today, self.moment, self.bought = 0, chance.randint(5, max(self.orders_today, 6)), set()
            return r

        def wait(self, *types):
            return super().wait(*(("turn", "state") if types == ("turn",) and how == "again" else types))

        def end_turn(self):
            r = super().end_turn()
            if how == "forgets" and not self.over and self.state["turn"] % 8 == 0:
                self.__dict__.update(forgetful(player, self))
                self.dawn()
            return r

    return Meddled


def forgetful(player, old):
    """The memory of a program that has just been seated, before this very board."""
    real = Seat.__init__

    def sit(self, *a, **k):
        for name in ("pipe", "start", "civ", "orders", "messages", "over", "state", "squares", "hello", "kinds", "parts", "width", "flat"):
            self.__dict__[name] = old.__dict__[name]

    Seat.__init__ = sit
    try:
        fresh = player(old.start["scenario"], old.start["civ"], old.start["seed"])
    finally:
        Seat.__init__ = real
    return {k: v for k, v in fresh.__dict__.items() if k not in ("pipe", "log")}


def game(job):
    module, seed, how = job
    m = importlib.import_module(module)
    p = meddled(m.PLAYER, how, seed)(m.SCENARIO, m.CIV, seed)
    over = p.through()  # a program may know better than the engine what is a victory: an author's event
    end = {k: over.get(k) for k in ("verdict", "won", "own", "turn", "reason")}
    p.close()
    return {"seed": seed, "how": how, **end}


if __name__ == "__main__":
    jobs = [(sys.argv[1], s, sys.argv[3]) for s in seeds(sys.argv[2])]
    with ProcessPoolExecutor(int(os.environ.get("JOBS", os.cpu_count() or 1))) as pool:
        out = []
        for r in pool.map(game, jobs):
            out.append(r)
            print(json.dumps(r), flush=True)
    print(f"{sum(bool(r['won']) for r in out)} won of {len(out)}")
