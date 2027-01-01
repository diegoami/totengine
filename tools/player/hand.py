"""A person's prompt for the seat; the engine stays up between two calls.

    hand.py serve SOCKET SCENARIO CIV SEED &      then    hand.py ask SOCKET < orders.txt
"""
import json
import math
import os
import socket
import sys

import advisor
from alexander import Macedon

HELP = """report | checklist | json COMMAND | advice COMMAND (read only)
""" + " ".join(sorted(advisor.COMMANDS)) + """
w [N]  days as the program plays them    d [N]  days without a campaign
b [X Y [R]]        the board around a place (terrain letter; own units A.., foreign a..)
u [NAME]           own units            f  foreign units in sight      c  own cities
C                  known foreign cities  s  the civ and its neighbours  o  objectives
m U X,Y [X,Y ..]   move step by step, straight between places (into an enemy: an attack)     g U X,Y  go to    x U X,Y  move with the yes to an incident
fort|sentry|skip|disband|unload|home|wake|found|join|road|... U
build CITY NAME    buy CITY    sell CITY ID    rates TAX SCIENCE    talk CIV
n                  news        e  end turn    save FILE    load FILE    price U CITY    incite U CITY    py EXPR (p: the seat)    raw {json}    q CITY  all of a city
"""


def helper():
    """A file of the player's own shorthands, read afresh each time: PLAYER_HELPER=/path/to/file.py"""
    path, names = os.environ.get("PLAYER_HELPER"), {}
    if path:
        with open(path) as f:
            exec(compile(f.read(), path, "exec"), names)
    return type("H", (), {k: staticmethod(v) for k, v in names.items() if callable(v)})


class Prompt(Macedon):
    """Text in, text out."""
    TERRAIN = "dpgfhmtsjg~"  # desert plains grass forest hills mountains tundra swamp(s) jungle glacier ocean

    def on_question(self, q):
        self.stubborn = False
        if self.replies:
            answer = self.replies.pop(0)
        else:
            answer = super().on_question(q)
        text = {k: v for k, v in q.items() if k not in ("type", "messages", "about", "options")}
        self.out.append(f"QUESTION {json.dumps(text)[:300]} -> {answer}")
        return answer

    def on_refused(self, q, why):
        """The prompt cannot ask in the middle of an order, so what the game proposes is taken, and it says so."""
        if self.stubborn:
            raise ValueError(why)
        self.stubborn = True
        answer = {"answer": q.get("default", 0)}
        self.out.append(f"REFUSED {why}: the answer was not taken -> {json.dumps(answer)}")
        return answer

    stubborn = False  # the proposed answer to this question is given already

    def __init__(self, *a, **k):
        self.out, self.replies = [], []
        super().__init__(*a, log=lambda t: self.out.append(t), **k)

        self.memory = advisor.Memory()
        self.memory.observe(advisor.View(self))

    def apply(self, order, result):
        # A price quote contains no unit delta. Applying it would erase the envoy.
        if order["action"] != "price":
            super().apply(order, result)

    def act(self, action, **what):
        before = len(self.messages)
        result = super().act(action, **what)
        if action == "load" and result.get("ok"):
            self.memory = advisor.Memory()
        if not self.over:
            self.memory.observe(advisor.View(self), action, what, result, self.messages[before:])
        return result

    targets, workshop = [], None

    chains = []  # (from, to, how many stay behind, how many the other needs): how reserves move up in quiet days

    def forward(self):
        for a, b, stay, need in self.chains:
            if not self.city_at(a) or not self.city_at(b):
                continue
            keep = {u["index"] for u in sorted(self.here(a, 0), key=lambda u: -self.shield(u))[:stay]}
            for u in sorted(self.here(a, 0), key=lambda u: -self.strength(u)):
                if len(self.here(b, 0)) >= need:
                    break
                if u["index"] not in keep and self.fighter(u) and not self.precious(u) and u["hp"] >= 8 and u["moves_left"] > 0:
                    self.travel(u, b)

    def war(self, *targets):
        self.targets = list(targets)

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
                    t = self.TERRAIN[q[2]] if q[2] < 11 else "#"
                    road = "=" if q[5] & 0x30 else ("%" if q[4] else " ")
                    fort = "^" if q[5] & 0x40 and not q[5] & 2 else ""
                    cell = t + road + fort
                    mine, hers = units.get(at, []), foreign.get(at, [])
                    if at in cities:
                        cell = "@" + str(len(mine))
                    elif at in others:
                        cell = "#" + str(others[at]["owner"]) + (str(len(hers)) if hers else "")
                    elif mine:
                        cell = t + self.named(mine[0]["type"])[0].upper() + (str(len(mine)) if len(mine) > 1 else "")
                    elif hers:
                        cell = t + "!" + self.named(hers[0]["type"])[0].lower() + (str(len(hers)) if len(hers) > 1 else "")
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
        return (f"turn {s['turn']} {s['date']} {self.settings()} gold {c['gold']}"
                f" tax {c['tax']} lux {c['luxury']} sci {c['science']}"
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
        if k in advisor.COMMANDS or k in ("advice", "json"):
            return advisor.render(self, self.memory, (w[1:] or ["report"]) if k == "advice" else w)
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
            if len(w) == 3 and len(way) > 1:
                way = self.way(self.kind(u)["domain"], (u["x"], u["y"]), tuple(at(w[2]))) or way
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
        if k == "d":  # the house kept as the skills keep it, no campaign, and the turn's end
            said = []
            for _ in range(n(1) if len(w) > 1 else 1):
                self.sally()
                self.raid()
                self.quiet()
                self.busy()
                self.economy()
                self.forward()
                if self.chains:
                    self.crossing()
                self.settle_down()
                self.end_turn()
                said += self.out + [self.told(), self.head()]
                self.out = []
            return "\n".join(t for t in said if t)
        if k == "w":  # days as the plan's program would play them
            said = []
            for _ in range(n(1) if len(w) > 1 else 1):
                held = {c["index"] for c in self.state["cities"]}
                self.turn()
                self.end_turn()
                said += self.out + [self.told(), self.head()]
                self.out = []
                if self.over or not held <= {c["index"] for c in self.state["cities"]}:
                    break
            return "\n".join(t for t in said if t)
        if k in ("save", "load"):
            r = self.act(k, file=os.path.abspath(w[1]))
            if r["ok"] and k == "save":
                with open(w[1] + ".orders", "w") as f:
                    json.dump({**self.start, "edition": self.hello.get("edition"), "orders": self.orders, "advisor": self.memory.snapshot()}, f)
            elif r["ok"]:
                self.messages, self.over = [], None
                with open(w[1] + ".orders") as f:
                    checkpoint = json.load(f)
                    self.orders = checkpoint["orders"]
                    if "advisor" in checkpoint:
                        self.memory.restore(advisor.View(self), checkpoint["advisor"])
                return self.head()
            return "ok" if r["ok"] else r["error"]
        if k == "price":
            r = self.act("price", unit=n(1), city=n(2))
            return str(r.get("price") or r.get("error"))
        if k == "incite":
            r = self.act("incite", unit=n(1), city=n(2))
            self.look()
            self.memory.observe(advisor.View(self))
            return self.result(r)
        if k == "py":
            value = eval(text.split(None, 1)[1], {"p": self, "math": math, "H": helper()})
            return "" if value is None else str(value)
        if k == "raw":
            order = json.loads(text.split(None, 1)[1])
            return self.result(self.act(order.pop("action"), **order))
        names = {"fort": "fortify", "home": "home_city", "found": "found_city", "join": "join_city", "irrigate": "irrigation"}
        return self.result(self.act(names.get(k, k), unit=n(1)))

    def run(self, text):
        out = []
        for line in text.splitlines():
            try:
                said = self.line(line)
            except Exception as e:  # a slip of the person's must not end the game
                said = f"? {type(e).__name__} {e}"
            out += self.out
            self.out = []
            quiet = line.strip() and line.split()[0] not in ("json", "b", "u", "f", "c", "C", "s", "o", "q", "n", "?")
            if said:
                out.append((f"> {line.strip()}: " if quiet else "") + said)
        return "\n".join(out) + "\n"


def serve(path, scenario, civ, seed, *more):
    """`more`: the policy of the others, or with exceptions by number (original-units-1,6=character-1); difficulty=0..5 and barbarians=0..3 for other levels than the file's."""
    is_level = lambda w: w.startswith(("difficulty=", "barbarians="))
    levels = {k: int(v) for k, v in (w.split("=") for w in more if is_level(w))}
    policy = [w for w in more if not is_level(w)] or ["original-units-1"]
    seat = Prompt(scenario, int(civ), int(seed), policy=policy[0], **levels)
    print(f"{scenario} civ {civ} seed {seed} against {policy[0]}: {seat.settings()}", flush=True)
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
    else:
        ask(sys.argv[2])
