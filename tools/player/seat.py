"""The other end of the seat (crates/totui/examples/seat.rs): a player's program, or a person at a prompt.

As a library: `Seat(scenario, civ, seed)` starts the engine, `act(action, ...)` gives an order and returns its result,
and `Seat.state` is what the seat sees now. `on_question` answers what the game asks.

As a program (a person's prompt; the engine stays up between two calls):
    seat.py serve SOCKET SCENARIO CIV SEED &      then    seat.py ask SOCKET < orders.txt
The orders are listed in `HELP`. Orders accepted since the start stand in `Seat.orders`; `replay` gives them again.
"""
import json
import os
import socket
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SIDES = ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2))


class Over(Exception):
    """The game has ended; `args[0]` is the message."""


class Seat:
    def __init__(self, scenario, civ, seed, policy="original-units-1", program=None):
        program = program or os.environ.get("SEAT", f"{ROOT}/target/release/examples/seat")
        self.start = {"scenario": scenario, "civ": civ, "seed": seed, "policy": policy}
        self.pipe = subprocess.Popen([program, scenario, str(civ), str(seed), policy],
                                     stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        self.civ, self.orders, self.messages, self.over = civ, [], [], None
        self.state, self.squares = None, {}
        self.hello = self.read()
        self.kinds = {u["id"]: u for u in self.hello["unit_types"]}
        self.width = self.hello["map"]["width"]
        self.flat = self.hello["map"]["flat"]
        self.wait("turn")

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
        while True:
            m = self.read()
            self.messages += m.get("messages") or []
            if m["type"] == "question":
                answer = self.on_question(m)
                self.orders.append(answer)
                self.write(answer)
            elif m["type"] in ("turn", "state"):
                self.state = m
                self.squares = {(s[0], s[1]): s for s in m["squares"]}
            elif m["type"] == "game_over":
                self.over = m
            elif m["type"] == "error":
                raise ValueError(m["error"])
            if m["type"] in types or m["type"] == "game_over":
                return m

    def on_question(self, q):
        return {"answer": q.get("default", 0)}

    # Orders.

    def act(self, action, **what):
        order = {"action": action, **what}
        self.write(order)
        result = self.wait("result")
        if result["type"] == "game_over":
            return result
        if not result["ok"]:
            return result
        if action not in ("save", "load"):
            self.orders.append(order)
        self.apply(order, result)
        if action in ("end_turn", "load"):
            self.wait("turn")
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

    def recorded(self):
        """The game as a file to show it again, with the build it is made with and, if it is over, the board it ended on."""
        board = (self.over or {}).get("board")
        known = {"board": board, "commit": self.hello.get("commit")}
        return {**self.start, **{k: v for k, v in known.items() if v}, "orders": self.orders}

    def end_turn(self):
        return self.act("end_turn")

    def close(self):
        self.pipe.stdin.close()
        self.pipe.wait(20)

    # The map: x is doubled, a step east is x + 2.

    def step(self, at, side):
        x, y = at[0] + side[0], at[1] + side[1]
        if not self.flat:
            x %= self.width
        return (x, y) if 0 <= x < self.width and 0 <= y < self.hello["map"]["height"] else None

    def around(self, at):
        return [p for p in (self.step(at, side) for side in SIDES) if p]

    def straight(self, a, b):
        """The steps of a straight line, the last one onto `b`."""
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


HELP = """b [X Y [R]]        the board around a place (terrain letter; own units A.., foreign a..)
u [NAME]           own units            f  foreign units in sight      c  own cities
C                  known foreign cities  s  the civ and its neighbours  o  objectives
m U X,Y [X,Y ..]   move step by step, straight between places (into an enemy: an attack)     g U X,Y  go to    x U X,Y  move with the yes to an incident
fort|sentry|skip|disband|unload|home|wake|found|road|... U
build CITY NAME    buy CITY    sell CITY ID    rates TAX SCIENCE    talk CIV
n                  news        e  end turn    save FILE    load FILE    raw {json}    q CITY  all of a city
"""


class Prompt(Seat):
    """Text in, text out."""
    TERRAIN = "dpgfhmtsjg~"  # desert plains grass forest hills mountains tundra swamp(s) jungle glacier ocean

    def on_question(self, q):
        if self.replies:
            answer = self.replies.pop(0)
        else:
            answer = {"answer": q.get("default", 0)}
        text = {k: v for k, v in q.items() if k not in ("type", "messages")}
        self.out.append(f"QUESTION {json.dumps(text)[:900]} -> {answer}")
        return answer

    def __init__(self, *a, **k):
        self.out, self.replies = [], []
        super().__init__(*a, **k)

    def named(self, kind):
        return self.kinds[kind]["name"]

    def board(self, x, y, r):
        s = self.state
        units, foreign = {}, {}
        for u in s["units"]:
            units.setdefault((u["x"], u["y"]), []).append(u)
        for u in s["seen_units"]:
            foreign.setdefault((u["x"], u["y"]), []).append(u)
        cities = {(c["x"], c["y"]): c for c in s["cities"]}
        others = {(c["x"], c["y"]): c for c in s["seen_cities"]}
        out = ["     " + "".join(f"{i:<4}" for i in range(x - 2 * r, x + 2 * r + 1, 2))]
        for row in range(y - r, y + r + 1):
            line = f"{row:>3}: "
            if (x - 2 * r + row) % 2:
                line += "  "
            for col in range(x - 2 * r + (x - 2 * r + row) % 2, x + 2 * r + 1, 2):
                at = (col % self.width if not self.flat else col, row)
                q = self.squares.get(at)
                cell = "    "
                if q:
                    t = self.TERRAIN[q[2]] if q[2] < 11 else "?"
                    road = "=" if q[5] & 0x30 else ("%" if q[4] else " ")
                    fort = "^" if q[5] & 0x40 and not q[5] & 2 else ""
                    cell = t + road + fort
                    mine, hers = units.get(at, []), foreign.get(at, [])
                    if at in cities:
                        cell = "@" + str(len(mine))
                    elif at in others:
                        cell = "#" + str(others[at]["owner"]) + (str(len(hers)) if hers else "")
                    elif mine:
                        cell = self.TERRAIN[q[2]] + self.named(mine[0]["type"])[0].upper() + (str(len(mine)) if len(mine) > 1 else "")
                    elif hers:
                        cell = self.TERRAIN[q[2]] + "!" + self.named(hers[0]["type"])[0].lower() + (str(len(hers)) if len(hers) > 1 else "")
                line += f"{cell:<4}"
            out.append(line)
        return "\n".join(out)

    def unit_line(self, u):
        parts = self.hello["move_fragments"]
        fuel = f" fuel {u['fuel']}" if u.get("fuel") is not None else ""
        mv = f" mv {u['moves_left'] / parts:.4g}" if "moves_left" in u else f" civ {u['owner']}"
        orders = {-1: "", 1: " F", 2: " F", 3: " sleeps", 12: " goto"}.get(u.get("orders", -1), f" order {u.get('orders')}")
        return f"{u['index']}:{u['name']}{'*' if u['veteran'] else ''} {u['x']},{u['y']} hp {u['hp']}/{u['hp_most']}{mv}{fuel}{orders}"

    def city_line(self, c):
        b = c["building"]["name"] if c["building"] else "-"
        riot = " DISORDER" if c["disorder"] else ""
        have = ",".join(i["name"] for i in c["improvements"])
        guard = sum((u["x"], u["y"]) == (c["x"], c["y"]) for u in self.state["units"])
        return (f"{c['index']}:{c['name']} {c['x']},{c['y']} size {c['size']} food {c['food']:+} sh {c['shields']} tax {c['tax']}"
                f" builds {b} {c['shield_box']}/{c['required']} price {c['price']} units {guard}{riot} [{have}]")

    def head(self):
        s, c = self.state, self.state["civ"]
        return (f"turn {s['turn']} {s['date']} gold {c['gold']} tax {c['tax']} lux {c['luxury']} sci {c['science']}"
                f" cities {len(s['cities'])} units {len(s['units'])}")

    def told(self):
        out, self.messages = [m.get("text") or json.dumps(m) for m in self.messages], []
        return "\n".join("  * " + t.replace("\n", " / ") for t in out)

    def result(self, r):
        if r["type"] == "game_over":
            return json.dumps(r)
        if not r["ok"]:
            return "REFUSED " + r["error"]
        u = r.get("unit")
        return f"{r.get('outcome')}" + (f" | {self.unit_line(u)}" if u else "") + (("\n" + self.told()) if self.messages else "")

    def line(self, text):
        w = text.split()
        if not w or w[0].startswith("#"):
            return ""
        k, s, n = w[0], self.state, lambda i: int(w[i])
        at = lambda t: [int(p) for p in t.split(",")]
        if k == "?":
            return HELP
        if k == "b":
            spot = (n(1), n(2)) if len(w) > 2 else (s["cities"] or s["units"])[0]
            x, y = spot if isinstance(spot, tuple) else (spot["x"], spot["y"])
            return self.board(x, y, n(3) if len(w) > 3 else 6)
        if k in "uf" and len(k) == 1:
            pool = s["units"] if k == "u" else s["seen_units"]
            want = " ".join(w[1:]).lower()
            pool = [u for u in pool if want in u["name"].lower()]
            pool.sort(key=lambda u: (u["y"], u["x"], u["type"]))
            return "\n".join(map(self.unit_line, pool)) or "none"
        if k == "c":
            return "\n".join(map(self.city_line, s["cities"]))
        if k == "C":
            return "\n".join(f"{c['index']}:{c['name']} {c['x']},{c['y']} size {c['size']} civ {c['owner']}" for c in s["seen_cities"])
        if k == "s":
            return self.head() + "\n" + json.dumps(s["others"])
        if k == "o":
            return json.dumps(self.hello["scenario"])
        if k == "q":
            return json.dumps(next(c for c in s["cities"] if str(c["index"]) == w[1]))
        if k == "n":
            return self.told() or "no news"
        if k == "reply":
            self.replies.append(json.loads(text.split(None, 1)[1]))
            return ""
        if k == "m":
            out, u = "", next((u for u in s["units"] if u["index"] == n(1)), None)
            if not u:
                return "no such unit"
            here, way = (u["x"], u["y"]), []
            for t in w[2:]:
                way += self.straight(here, tuple(at(t)))
                here = tuple(at(t))
            for p in way:
                r = self.act("move", unit=n(1), to=list(p))
                out = self.result(r)
                if r["type"] == "game_over" or not r["ok"] or not r.get("unit"):
                    break
            return out
        if k in "gx" and len(k) == 1:
            return self.result(self.act("goto", unit=n(1), to=at(w[2])) if k == "g" else self.act("move", unit=n(1), to=at(w[2]), sure=True))
        if k == "p":
            return self.result(self.act("paradrop", unit=n(1), to=at(w[2])))
        if k == "build":
            want, can = " ".join(w[2:]).lower(), next(c for c in s["cities"] if c["index"] == n(1))["can_build"]
            for t in can["units"]:
                if self.named(t).lower().startswith(want):
                    return self.result(self.act("build", city=n(1), unit_type=t))
            for i in can["improvements"]:
                if self.hello["improvements"][i - 1]["name"].lower().startswith(want):
                    return self.result(self.act("build", city=n(1), improvement=i))
            names = [self.named(t) for t in can["units"]] + [self.hello["improvements"][i - 1]["name"] for i in can["improvements"]]
            return f"cannot; {names}"
        if k == "buy":
            return self.result(self.act("buy", city=n(1)))
        if k == "sell":
            return self.result(self.act("sell", city=n(1), improvement=n(2)))
        if k == "rates":
            return self.result(self.act("rates", tax=n(1), science=n(2)))
        if k == "talk":
            return self.result(self.act("talk", civ=n(1)))
        if k == "e":
            r = self.end_turn()
            text = self.told()
            return text + "\n" + (json.dumps(self.over) if self.over else self.head())
        if k in ("save", "load"):
            r = self.act(k, file=os.path.abspath(w[1]))
            if r["ok"] and k == "save":
                with open(w[1] + ".orders", "w") as f:
                    json.dump(self.recorded(), f)
            elif r["ok"]:
                self.messages, self.over = [], None
                with open(w[1] + ".orders") as f:
                    self.orders = json.load(f)["orders"]
                return self.head()
            return "ok" if r["ok"] else r["error"]
        if k == "raw":
            order = json.loads(text.split(None, 1)[1])
            return self.result(self.act(order.pop("action"), **order))
        names = {"fort": "fortify", "home": "home_city", "found": "found_city", "irrigate": "irrigation"}
        return self.result(self.act(names.get(k, k), unit=n(1)))

    def run(self, text):
        out = []
        for line in text.splitlines():
            try:
                said = self.line(line)
            except (ValueError, IndexError, KeyError, StopIteration, OSError) as e:
                said = f"? {type(e).__name__} {e}"
            out += self.out
            self.out = []
            quiet = line.strip() and line.split()[0] not in ("b", "u", "f", "c", "C", "s", "o", "q", "n", "?")
            if said:
                out.append((f"> {line.strip()}: " if quiet else "") + said)
        return "\n".join(out) + "\n"


def replay(path, show=None):
    """Plays the orders of a file again in a new game; returns the seat."""
    with open(path) as f:
        game = json.load(f)
    orders = game["orders"]
    answers = iter([o for o in orders if "action" not in o])

    class Again(Seat):
        def on_question(self, q):
            return next(answers)

    seat = Again(game["scenario"], game["civ"], game["seed"], game["policy"])
    for o in orders:
        if "action" not in o:
            continue
        o = dict(o)
        r = seat.act(o.pop("action"), **o)
        if show:
            show(seat, o, r)
        if r["type"] == "result" and not r["ok"]:
            raise ValueError(f"refused on replay: {r['error']}")
    if game.get("board") and (seat.over or {}).get("board") != game["board"]:
        made = f", made with {game['commit']}" if game.get("commit") else ""
        raise ValueError(f"another board than the recorded {game['board']}{made}: {seat.over}")
    return seat


def serve(path, scenario, civ, seed, policy="original-units-1"):
    seat = Prompt(scenario, int(civ), int(seed), policy)
    if os.path.exists(path):
        os.unlink(path)
    server = socket.socket(socket.AF_UNIX)
    server.bind(path)
    server.listen()
    while True:
        peer, _ = server.accept()
        with peer, peer.makefile("r") as f:
            text = f.read()
            peer.sendall(seat.run(text).encode())
            if text.strip() == "quit":
                return


def ask(path):
    peer = socket.socket(socket.AF_UNIX)
    peer.connect(path)
    peer.sendall(sys.stdin.read().encode())
    peer.shutdown(socket.SHUT_WR)
    with peer.makefile("r") as f:
        sys.stdout.write(f.read())


if __name__ == "__main__":
    if sys.argv[1] == "serve":
        serve(*sys.argv[2:])
    elif sys.argv[1] == "ask":
        ask(sys.argv[2])
    elif sys.argv[1] == "replay":
        print(json.dumps(replay(sys.argv[2]).over))
