"""The other end of the seat (crates/totui/examples/seat.rs): a player's program, or a person at a prompt.

As a library: `Seat(scenario, civ, seed, policy)` starts the engine (`policy` is one for all the others, or with exceptions by
number, `original-units-1,6=character-1`; `difficulty=0..5` and `barbarians=0..3` for others than the file's), `act(action, ...)` gives an order and returns its result,
and `Seat.state` is what the seat sees now. `on_question` answers what the game asks.

A person's prompt on top of it is `hand.py`. Orders accepted since the start stand in `Seat.orders`; `replay` gives
them again: seat.py replay FILE. An unfinished record goes on with seat.py resume FILE SAVE, then `load SAVE` in `hand.py`.
A record names the edition of its scenario; with other files here both stop and say so, and go on all the same with --anyway.
"""
import json
import os
import subprocess
import sys
from contextlib import contextmanager
from functools import wraps

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SIDES = ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2))


class Over(Exception):
    """The game has ended; `args[0]` is the message."""


class OtherEdition(ValueError):
    """A record was made with another edition of its scenario than the one here."""


UNNAMED = "The record does not name the edition of the scenario it was made with; another edition here may be the cause."


def why(reason):
    """For a method: all it orders has this reason (`Seat.because`), a text or a function of the method's own arguments."""
    def around(method):
        @wraps(method)
        def said(self, *a, **k):
            with self.because(reason if isinstance(reason, str) else reason(self, *a, **k)):
                return method(self, *a, **k)
        return said
    return around


class Seat:
    def __init__(self, scenario, civ, seed, policy="original-units-1", program=None, corrections=None, difficulty=None, barbarians=None, characters=None, more=()):
        program = program or os.environ.get("SEAT", f"{ROOT}/target/release/examples/seat")
        self.start = {"scenario": scenario, "civ": civ, "seed": seed, "policy": policy}
        # The game is there already when a client runs the player beside itself (`beside.py`).
        self.pipe = program if hasattr(program, "stdout") else subprocess.Popen([program, scenario, str(civ), str(seed), policy]
                                     + ([] if corrections is None else [f"corrections={corrections}"])
                                     + ([] if difficulty is None else [f"difficulty={difficulty}"])
                                     + ([] if barbarians is None else [f"barbarians={barbarians}"])
                                     + ([] if characters is None else [f"characters={characters}"])
                                     + list(more),
                                     stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        self.civ, self.orders, self.messages, self.over = civ, [], [], None
        self.state, self.squares = None, {}
        self.hello = self.read()
        self.greeted()
        self.learn()
        self.width = self.hello["map"]["width"]
        self.flat = self.hello["map"]["flat"]
        self.wait("turn")

    def greeted(self):
        """The game has said what it is, and nothing is played yet."""

    def learn(self):
        """What is kept of the rules; they can change during a game."""
        self.kinds = {u["id"]: u for u in self.hello["unit_types"]}
        self.parts = self.hello["move_fragments"]

    # What the game says.

    def read(self):
        line = self.pipe.stdout.readline()
        if not line:
            raise Over({"type": "end", "reason": "the engine stopped"})
        return json.loads(line)

    def write(self, message):
        self.pipe.stdin.write(json.dumps(message) + "\n")

    def wait(self, *types):
        """Reads up to a message of one of the types; answers questions on the way."""
        refused, answered = None, False
        while True:
            m = self.read()
            self.messages += m.get("messages") or []
            if m["type"] == "question":
                answer = self.on_question(m) if refused is None else self.on_refused(m, refused)
                refused, answered = None, True
                self.orders.append(answer)
                self.write(answer)
                continue
            if m["type"] == "error" and answered:
                # The game takes no such answer and puts the question again. It is no part of the record.
                self.orders.pop()
                refused, answered = m["error"], False
                continue
            answered = False
            if m["type"] in ("turn", "state"):
                self.state = m
                if m.get("rules"):  # the scenario has changed them: another season
                    self.hello.update(m["rules"])
                    self.learn()
                self.squares = {(s[0], s[1]): s for s in m["squares"]}
            elif m["type"] == "game_over":
                self.over = m
            elif m["type"] == "error":
                raise ValueError(m["error"])
            if m["type"] in types or m["type"] == "game_over":
                return m

    def on_question(self, q):
        return {"answer": q.get("default", 0)}

    def on_refused(self, q, why):
        """The answer to a question whose first answer the game refused; a program's fault ends the game."""
        raise ValueError(why)

    # Orders.

    reason = None

    @contextmanager
    def because(self, text):
        """What is ordered inside has this reason, a short sentence for a person. It is no part of an order or of a record:
        only `beside.py` passes it on."""
        before, self.reason = self.reason, text
        try:
            yield
        finally:
            self.reason = before

    def act(self, action, **what):
        order = {"action": action, **what}
        self.write(order)
        result = self.wait("result")
        if result["type"] == "game_over":
            return result
        if not result["ok"]:
            return result
        if action not in ("save", "load", "price", "would_rates"):
            self.orders.append(order)
        self.apply(order, result)
        if action in ("end_turn", "load"):
            self.wait("turn")
        elif action in ("key", "pick", "cross"):
            self.look()  # a script may have done anything
        elif result.get("won") is not None or "occupied" in str(result.get("outcome")) or self.carries(order):
            self.look()  # a stack fell, or a cargo moved
        return result

    def carries(self, order):
        unit = next((u for u in self.state["units"] if u["index"] == order.get("unit")), None)
        return unit is None or self.kinds[unit["type"]]["hold"] or 0x80 & (self.kinds[unit["type"]]["flags"] or 0)

    def apply(self, order, r):
        s = self.state
        if "unit" in order:
            s["units"] = [u for u in s["units"] if u["index"] != order["unit"]] + ([r["unit"]] if r.get("unit") else [])
        if "city" in order and r.get("city"):
            s["cities"] = [r["city"] if c["index"] == order["city"] else c for c in s["cities"]]
        if "seen_units" in r:
            s["seen_units"] = r["seen_units"]
        if "gold" in r:
            s["civ"]["gold"] = r["gold"]
        for q in r.get("squares") or []:
            self.squares[(q[0], q[1])] = q

    def look(self):
        self.write({"action": "state"})
        self.wait("state")
        return self.state

    def settings(self):
        """The settings the game is played with, and the file's own where they are others."""
        out = []
        for name, key in (("difficulty", "difficulty"), ("barbarians", "barbarian_level")):
            now, filed = self.hello.get(key, "?"), self.hello.get(key + "_of_file")
            out.append(f"{name} {now}" + ("" if filed in (None, now) else f" (the file's {filed})"))
        return " ".join(out)

    def recorded(self):
        """The game as a file to show it again, with the build it is made with and, if it is over, the board it ended on."""
        board = (self.over or {}).get("board")
        known = {"board": board, "commit": self.hello.get("commit"), "corrections": self.hello.get("corrections"),
                 "characters": self.hello.get("characters"), "difficulty": self.hello.get("difficulty"),
                 "barbarian_level": self.hello.get("barbarian_level"), "edition": self.hello.get("edition"), "world": self.hello.get("world")}
        return {**self.start, **{k: v for k, v in known.items() if v is not None}, "orders": self.orders}

    def would_rates(self, *pairs):
        """What these (tax, science) would bring, each a dict in the same order; nothing is ordered (docs/play/protocol.md)."""
        r = self.act("would_rates", rates=[{"tax": t, "science": s} for t, s in pairs])
        if not r.get("ok"):
            raise ValueError(r.get("error") or "the game is over")
        return r["rates"]

    def end_turn(self):
        return self.act("end_turn")

    def close(self):
        self.pipe.stdin.close()
        for _ in self.pipe.stdout:  # after the end of a game its last message may still wait to be read, and so the engine to stop
            pass
        self.pipe.wait(20)
        self.pipe.stdout.close()

    # The map: x is doubled, a step east is x + 2.

    def step(self, at, side):
        x, y = at[0] + side[0], at[1] + side[1]
        if not self.flat:
            x %= self.width
        # Another map's rows count on from 1024 times its number.
        return (x, y) if 0 <= x < self.width and at[1] // 1024 == y // 1024 and y % 1024 < self.hello["map"]["height"] else None

    def ground(self, p):
        """The rules' row for the terrain of a seen place; another map has its own rows by the same numbers."""
        maps = self.hello.get("terrain_of_maps")
        return (maps[p[1] // 1024] if maps else self.hello["terrain"])[self.squares[p][2]]

    def around(self, at):
        return [p for p in (self.step(at, side) for side in SIDES) if p]

    def straight(self, a, b):
        """The steps of a straight line, the last one onto `b`."""
        if (b[0] + b[1]) % 2 or not (0 <= b[0] < self.width and 0 <= b[1] % 1024 < self.hello["map"]["height"]):
            raise ValueError(f"no such place: {b}")
        out = []
        while a != b:
            a = min(self.around(a), key=lambda p: (self.apart(p, b), abs(p[0] - b[0]) + 2 * abs(p[1] - b[1])))
            out.append(a)
        return out

    def apart(self, a, b):
        dx, dy = abs(a[0] - b[0]), abs(a[1] - b[1])
        if not self.flat:
            dx = min(dx, self.width - dx)
        return (dx + dy) // 2


def replay(path, show=None, initial=None, anyway=False):
    """Plays the orders of a file again in a new game; returns the seat. With another edition of the scenario than the record's
    it stops before the first order (`OtherEdition`), unless it is to go on `anyway`. What goes wrong then names the likely cause."""
    with open(path) as f:
        game = json.load(f)
    causes = [] if game.get("edition") else [UNNAMED]
    try:
        return replayed(path, game, show, initial, anyway, causes)
    except OtherEdition:
        raise
    except ValueError as e:
        if not causes:
            raise
        raise ValueError(f"{e}. {causes[0]}") from e


def replayed(path, game, show, initial, anyway, causes):
    orders = game["orders"]
    # What a person ordered while a question stood open comes with the answers.
    answers = iter([o for o in orders if "action" not in o or o.get("during")])
    more = ["again"] + ([f"settings={json.dumps(game['settings'])}"] if game.get("settings") else []) if "together" in game else []
    if game.get("world"):  # first, for the levels stand beside it
        more.insert(0, f"world={json.dumps(game['world'])}")
    if game.get("edition"):
        more.append(f"edition={json.dumps(game['edition'])}")

    class Stops(Exception):
        """A person's record ends with a question that nobody has answered yet."""

    class Again(Seat):
        def greeted(self):
            other = self.hello.get("other_edition")
            if other and not anyway:
                self.close()
                raise OtherEdition(f"{other['said']} To play it all the same: --anyway")
            if other:
                causes.append(other["cause"])

        def on_question(self, q):
            answer = next(answers, None)
            if answer is None:
                raise Stops if game.get("position") else ValueError("the game asks something that nobody asked then")
            return answer

    if "character-1" in game["policy"] and not game.get("characters"):
        raise ValueError(f"{path} does not say which settings its characters played by")
    seat = Again(game["scenario"], game["civ"], game["seed"], game["policy"], corrections=game.get("corrections"),
                 characters=game.get("characters"),
                 difficulty=game.get("difficulty"), barbarians=game.get("barbarian_level"), more=more)
    if initial:
        initial(seat)
    for o in orders:
        if "action" not in o or o.get("during"):
            continue
        o = dict(o)
        try:
            r = seat.act(o.pop("action"), **o)
        except Stops:
            break
        if show:
            show(seat, o, r)
        if r["type"] == "result" and not r["ok"]:
            raise ValueError(f"refused on replay: {r['error']}")
    if game.get("position") and not game.get("board"):  # a person's game, which stops before the scenario does
        seat.write({"action": "board"})
        here = seat.read()
        while here["type"] != "result":
            here = seat.read()
        if here.get("board") != game["position"]:
            raise ValueError(f"another board than the recorded {game['position']}, made with {game.get('commit')}: {here}")
        return seat
    if not game.get("board"):
        print(f"{path} names no board, so nobody can tell whether this is the recorded game; it was made with "
              f"{game.get('commit') or 'a build it does not name'}", file=sys.stderr)
    if game.get("board") and (seat.over or {}).get("board") != game["board"]:
        made = f", made with {game['commit']}" if game.get("commit") else ""
        raise ValueError(f"another board than the recorded {game['board']}{made}: {seat.over}")
    return seat


def resume(path, save, anyway=False):
    """Plays an unfinished record again up to its last order and keeps the position, so that `hand.py` can `load` it and go on."""
    seat = replay(path, anyway=anyway)
    if seat.over:
        raise ValueError("this game is over")
    r = seat.act("save", file=os.path.abspath(save))
    if not r["ok"]:
        raise ValueError(r["error"])
    with open(save + ".orders", "w") as f:
        json.dump(seat.recorded(), f)
    return seat


def main():
    words = [a for a in sys.argv[1:] if a != "--anyway"]
    anyway = len(words) < len(sys.argv) - 1
    if words[:1] == ["replay"]:
        at = replay(words[1], anyway=anyway)
        print(at.settings(), file=sys.stderr)  # the board alone on the first stream, for programs
        print(json.dumps(at.over or {"stops": at.state["turn"], "board": "as recorded"}))
    elif words[:1] == ["resume"]:
        at = resume(words[1], words[2], anyway)
        print(f"{at.settings()}, turn {at.state['turn']}, {len(at.state['cities'])} cities, {len(at.state['units'])} units, {at.state['civ']['gold']} gold: kept in {words[2]}")


if __name__ == "__main__":
    try:
        main()
    except ValueError as e:  # what a record says of itself is for a person, and no fault of this program
        sys.exit(str(e))
