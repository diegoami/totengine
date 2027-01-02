"""A player program beside a person: the client holds each of its orders as a proposal (`docs/play/together.md`).

The game is the client's own and is played there; this end speaks the seat's protocol (`docs/play/protocol.md`) over
standard input and output, with a few words more:

- a result with `refused` is the person's No. The unit or the city is then left alone for this day: to the program it has no
  movement left and nothing to choose, and whatever else it orders there is refused here without asking anybody.
- `again` says that the person has played by hand. The order that waited is void. What the program had in its memory at the
  day's beginning is put back, the board is looked at anew (a `turn` follows) and the day begins from its start.
- an order carries `why`, if the program has given a reason (`Seat.because`): a sentence for the person.
- `draft`, in that word: the day that begins now is played on a copy, for a plan the person looks through. The next `again`
  ends the draft, and nothing of it stays.
- `paid`, in that word and in the first line, are the cities where something was bought today already, by whomever. A
  program pays once a day in a city; a day that begins a second time must not make it pay again.

A program is not changed for this. Where every proposal is taken it plays the very game it plays alone.
"""
import copy
import json
import sys

from seat import Over

LEFT = "the person has said no here today"
MOST_IN_VAIN = 100  # the very same order refused so often on one day, and the day is over: nothing would ever end it


class Again(Exception):
    """The person has played by hand."""


class Enough(Exception):
    """The program orders in vain and does not stop."""


class Pipe:
    """The client at the other end, in the place of an engine that `Seat` starts itself."""

    def __init__(self, stdin, stdout):
        self.stdin, self.stdout = stdout, stdin  # what the seat writes is what the client reads

    def wait(self, *_):
        return 0


def beside(player):
    """The program's class with a memory of its mornings and an ear for the person."""

    # What is no memory of the program's: the connection, the rules and the board, which are told anew.
    TOLD = {"pipe", "log", "hello", "kinds", "parts", "width", "flat", "civ", "start", "state", "squares", "orders", "messages", "over",
            "on_question", "beside_morning", "beside_day", "beside_heard", "beside_by_dawn", "beside_real", "beside_left", "beside_in_vain", "beside_paid"}

    class Beside(player):
        def __init__(self, *a, paid=(), **k):
            self.beside_left, self.beside_heard, self.beside_morning, self.beside_day, self.beside_in_vain, self.beside_paid = set(), [], None, None, {}, set()
            self.beside_by_dawn, self.beside_real = 0, None
            super().__init__(*a, **k)
            early = self.beside_paid  # bought by the person over a question that came before the first day
            self.dawn()
            self.beside_paid = set(paid) | early
            if self.beside_real:
                self.beside_real = list(self.beside_heard), set()
            self.pretend()

        def dawn(self):
            """A day begins: this is what the program knows of the days before."""
            self.beside_morning = copy.deepcopy({k: v for k, v in self.__dict__.items() if k not in TOLD})
            self.beside_day, self.beside_heard, self.beside_left, self.beside_in_vain = self.state["turn"], list(self.messages), set(), {}
            self.beside_by_dawn = len(self.beside_heard)
            self.beside_paid = set()

        def anew(self):
            """The day once more, as if nothing of it had been thought: half a plan is none."""
            for name in [n for n in self.__dict__ if n not in TOLD]:
                del self.__dict__[name]
            self.__dict__.update(copy.deepcopy(self.beside_morning))
            self.__dict__.pop("on_question", None)  # an answer prepared for a talk that was broken off
            self.beside_in_vain = {}
            paid, self.beside_paid = self.beside_paid, set()
            self.wait("turn")
            self.messages = list(self.beside_heard)
            if hasattr(self, "hear"):  # what it learns from the news since the morning is so, whoever brought it about
                self.hear(self.beside_heard[self.beside_by_dawn:])
            if self.state["turn"] != self.beside_day:
                self.dawn()
            self.beside_paid = paid
            self.pretend()

        # What comes in.

        def read(self):
            m = super().read()
            if m["type"] == "again":
                self.write({"action": "begun", "count": m["count"]})
                self.beside_paid = set(m.get("paid") or ())
                if self.beside_real:  # what the draft heard and was refused is as if it had never been
                    self.beside_heard, self.beside_left = self.beside_real
                self.beside_real = (list(self.beside_heard), set(self.beside_left)) if m.get("draft") else None
                if self.beside_morning is None:  # the game asked before the first day: there is none to begin anew, and what comes next is heard as ever
                    return self.read()
                raise Again
            self.beside_heard += m.get("messages") or []
            return m

        def wait(self, *types):
            m = super().wait(*types)
            if self.state and self.beside_day not in (None, self.state["turn"]):  # what was so yesterday is so no more
                self.beside_left, self.beside_paid = set(), set()
            self.pretend()
            return m

        def apply(self, order, r):
            super().apply(order, r)
            self.pretend()

        def pretend(self):
            """Units and cities that the person wants to be left alone have nothing left to do."""
            if not self.state:
                return
            for u in self.state["units"]:
                if ("unit", u["index"], u["id"]) in self.beside_left:
                    u["moves_left"] = 0
            for c in self.state["cities"]:
                if ("city", c["index"], c["id"]) in self.beside_left:
                    c["price"], c["can_build"] = None, {"units": [], "improvements": []}
                elif c["index"] in self.beside_paid:
                    c["price"] = None

        # What goes out.

        def write(self, message):
            if self.reason and message.get("action") not in (None, "begun", "state", "price", "would_rates", "save", "load"):
                message = {**message, "why": self.reason}
            super().write(message)

        def about(self, order):
            """Whom an order is for: the unit, else the city, else the kind of order."""
            for what, those in (("unit", "units"), ("city", "cities")):
                if what in order:
                    one = next((e for e in self.state[those] if e["index"] == order[what]), None)
                    return (what, order[what], one and one["id"])
            return ("civ", order["action"], order.get("civ"))

        def act(self, action, **what):
            order = {"action": action, **what}
            about = self.about(order)
            if about in self.beside_left and action not in ("price", "would_rates", "save", "load"):
                self.vain(order)
                return {"type": "result", "action": action, "ok": False, "error": LEFT}
            result = super().act(action, **what)
            if result.get("refused"):
                self.beside_left.add(about)
                self.pretend()
            if not result.get("ok", True):
                self.vain(order)
            if action == "end_turn" and result.get("ok") and not self.over:
                self.dawn()
            return result

        def vain(self, order):
            order = json.dumps(order, sort_keys=True)
            self.beside_in_vain[order] = self.beside_in_vain.get(order, 0) + 1
            if self.beside_in_vain[order] > MOST_IN_VAIN:
                raise Enough

        def through(self):
            """The whole game, with as many beginnings as it takes, and how it ended in the program's own words."""
            end = None
            while not self.over:
                try:
                    try:
                        end = self.play()
                    except Enough:
                        self.beside_in_vain = {}
                        self.end_turn()
                except Again:
                    while True:
                        try:
                            self.anew()
                            break
                        except Again:
                            pass
            return end or self.over

    return Beside


def main(module):
    out = sys.stdout
    sys.stdout = sys.stderr  # a program may print; the client's line is for the protocol alone
    game = json.loads(sys.stdin.readline())
    try:
        beside(module.PLAYER)(game["scenario"], game["civ"], game["seed"], paid=game.get("paid") or (), program=Pipe(sys.stdin, out)).through()
    except (Over, BrokenPipeError):
        pass
