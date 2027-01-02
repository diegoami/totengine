"""OpenCiv2's bot `conqueror.py` in our seat: what it says and hears there, put into the words of our protocol.

world_games.py conquer SEEDS --game new:original:small:3 --difficulty 0 --barbarians 0 --out DIR

The bot itself stands unchanged in openciv2/ (MIT, its authors' notice beside it). A measurement and no partner: docs/play/conqueror.md.
Where the two protocols differ, this file does what OpenCiv2's game would do for the bot, and nothing that helps it beyond that:

- `goto` of a unit under way: ours names no target, so the last one given is remembered;
- a Go To into a foreign town ends beside it: our engine's Go To would walk into an empty one without taking it;
- a step that breaks a treaty is a question there, which the bot always answers with yes: here the order says `sure`;
- `arrange` is a click on the middle of the city's map;
- the epochs of the advances come from the installation's Rules.txt, for our `hello` has none, and what a unit requires is a number there.
"""
import importlib.util
import os
import sys

from skills import Player

HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "openciv2")
# Our sections, which are the game's own, by the bot's words for them (docs/BOTS.md there).
ASKS = {"PROPOSECEASE": "ceasefire", "WALLCEASE": "ceasefire", "GRANTCEASE": "ceasefire", "PROPOSEPEACE": "peace", "PROPOSEALLIANCE": "alliance", "GIVECASH": "ceasefire_for_gold",
        "GIVECIV": "ceasefire_for_advance", "CASHFORPEACE": "peace_for_gold", "GROVEL": "surrender", "TRIBUTE": "tribute", "TAKECIV": "demand_advance",
        "SELLTECH": "sell_advance", "PERHAPSTHROWIN": "sweetener", "EXCHANGE": "exchange_advances", "EMISSARY": "audience"}


def advances():
    """Epoch, category and abbreviation of each advance, in the order of the rules."""
    path = os.path.join(os.environ["CIVTOT_HOME"], "Original", "Rules.txt")
    with open(path, encoding="latin-1") as f:
        lines = f.read().split("@CIVILIZE\n", 1)[1].splitlines()
    rows = []
    for line in lines:
        cells, _, short = line.partition(";")
        cells = cells.split(",")
        if len(cells) < 7:
            break
        rows.append((int(cells[5]), int(cells[6]), short.split()[0].lower()))
    return rows


def fresh(name="conqueror"):
    """The bot's module anew: it keeps a game's memory in its globals, and one process plays several games."""
    if HERE not in sys.path:
        sys.path.insert(0, HERE)
    spec = importlib.util.spec_from_file_location(f"{name}_of_a_game", os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class Conquer(Player):
    def __init__(self, *a, **k):
        self.bot, self.targets = fresh(), {}
        self.tally = {}
        super().__init__(*a, **k)

    def greeted(self):
        super().greeted()
        self.bot.BOT.act = self.obey
        self.bot.log = lambda *words: self.note(" ".join(map(str, words)))
        self.bot.BOT.on_hello(self.as_hello(self.hello))

    # What the game says, in the bot's words.

    def as_hello(self, hello):
        rows = advances()
        numbers = {"nil": -1, "no": -2, **{short: i for i, (_, _, short) in enumerate(rows)}}
        whole = lambda row: {k: 0 if v is None else v for k, v in row.items()}
        needs = lambda row, *keys: {k: numbers[row[k].lower()] for k in keys}
        # Hit points and shields stand in tens in the rules, and the bot has them whole.
        units = [{**whole(u), **needs(u, "requires", "obsolete_by"), "hp": 10 * u["hp"], "cost": 10 * u["cost"]} for u in hello["unit_types"] if u["attack"] is not None]
        row = lambda i: rows[i] if i < len(rows) else (3, 0, "")
        return {**hello, "unit_types": units, "improvements": [{**whole(i), **needs(i, "requires"), "cost": 10 * (i["cost"] or 0)} for i in hello["improvements"]], "terrain": [whole(t) for t in hello["terrain"]],
                "advances": [{**a, "requires": a["requires"] or [-2, -2], "epoch": row(a["id"])[0], "category": row(a["id"])[1]} for a in hello["advances"]]}

    def as_unit(self, u):
        if u is None:
            return None
        out = {**u, "home_city": -1 if u.get("home_city") is None else u["home_city"]}
        if u["orders"] == 11:
            out["goto"] = list(self.targets.get(u["id"], (u["x"], u["y"])))
        return out

    def as_city(self, c):
        if c is None:
            return None
        return {**c, "improvements": [b["id"] for b in c["improvements"]], "building": {k: v for k, v in (c["building"] or {"improvement": 0}).items() if k != "name"},
                "happy": c["happy"] or 0, "unhappy": c["unhappy"] or 0, "disorder": bool(c["disorder"])}

    def as_civ(self):
        civ = self.state["civ"]
        rates = {k: 0 if civ[k] is None else civ[k] for k in ("tax", "luxury", "science", "max_rate")}
        ship = next((s for s in self.state.get("ships", ()) if s["civ"] == self.civ), None)
        # (an advance that is asked for has no number yet)
        return {**civ, **rates, "researching": -1 if civ["researching"] is None else civ["researching"],
                "spaceship": {"exists": bool(ship), "launched": bool(ship and ship["launched"]), "arrival_year": 0, "parts": ship["parts"] if ship else [0] * 6}}

    def as_turn(self):
        s = self.state
        others = [{**o, **{word: o["relation"].lower().replace("_", "") == word for word in ("war", "ceasefire", "peace", "alliance")}, "embassy": False} for o in s["others"]]
        return {**s, "year": s["turn"], "civ": self.as_civ(), "others": others, "units": [self.as_unit(u) for u in s["units"]], "cities": [self.as_city(c) for c in s["cities"]]}

    # What the bot says, in ours.

    def obey(self, action):
        order = dict(action)
        word = order.pop("action")
        if word == "arrange":
            word, order = "work", {"city": order["city"], "square": 20}
        if word == "move":
            order["sure"] = True
        unit = self.unit(order["unit"]) if "unit" in order else None
        goal = tuple(order["to"]) if word == "goto" else None
        if goal and unit and any((c["x"], c["y"]) == goal for c in self.state["seen_cities"]):
            order["to"] = self.beside(unit, goal)
        r = self.act(word, **order)
        if r["type"] == "game_over":
            return {"ok": False, "error": "the game is over", "unit": None}
        if r["ok"] and word == "goto" and unit:
            self.targets[unit["id"]] = goal
        key = word if r["ok"] else f"{word} refused: {r.get('error')}"
        self.tally[key] = self.tally.get(key, 0) + 1
        now = self.unit(order["unit"]) if "unit" in order else None
        # Another unit can have the number of one that is gone.
        out = {**r, "unit": self.as_unit(now) if now and unit and now["id"] == unit["id"] else None, "civ": self.as_civ()}
        if "city" in order:
            out["city"] = self.as_city(next((c for c in self.state["cities"] if c["index"] == order["city"]), None))
        return out

    def beside(self, unit, city):
        """The square next to this town that is nearest to the unit: from there the bot's own step attacks or takes it."""
        land = [p for p in self.around(city) if p in self.squares and self.squares[p][2] != 10 and not any((u["x"], u["y"]) == p for u in self.state["seen_units"])]
        at = (unit["x"], unit["y"])
        return list(min((p for p in land if p != at), key=lambda p: self.apart(at, p), default=city))

    def unit(self, index):
        return next((u for u in self.state["units"] if u["index"] == index), None)

    def on_question(self, q):
        ask = q["ask"]
        if ask == "emissary":
            ask = next((word for section, word in ASKS.items() if q["section"].startswith(section)), None)
        said = self.bot.BOT.on_question({**q, "ask": ask, "buttons": []})
        default = {"answer": q.get("default", 0)}
        if q["ask"] == "emissary" and ask in ("tribute", "demand_advance", "sell_advance", "sweetener") and not said:
            return default
        return {"answer": said["answer"]} if "answer" in said else default

    def turn(self):
        self.bot.BOT.on_turn(self.as_turn())

    def recorded(self):
        for what, n in sorted(self.tally.items(), key=lambda t: -t[1]):
            self.note(f"{n:6} {what}")
        return super().recorded()


PLAYER = Conquer
