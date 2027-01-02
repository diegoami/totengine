"""Reads the record of a game that a person has played, with a program beside them or alone, for whoever improves the program.

together.py FILE [--quick] [--all] [--anyway]

It says where the person disagreed, what they did instead and what came of it, their remarks, and points, gold and army by turn.
The game is given again to the engine for that (`seat.py`), so that units and cities have names and one sees how they fared:
that takes a minute or two and needs CIVTOT_HOME and the built `seat`. --quick does without, with numbers only; --all shows
every disagreement and not the first forty. A record made with another edition of its scenario
than the one here is not given again, unless with --anyway. How to use what it says: docs/play/together.md.
"""
import json
import os
import sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from seat import ROOT, OtherEdition, replay

LATER = 5  # so many turns on one looks how a unit or a city has fared
LEVELS = ("Chieftain", "Warlord", "Prince", "King", "Emperor", "Deity")


class Names:
    """What the installation calls things; numbers where nobody has asked it."""

    def __init__(self):
        self.kinds, self.wares, self.cities, self.techs = {}, {}, {}, {}

    def learn(self, seat):
        if not self.kinds:
            self.kinds = {k: u["name"] for k, u in seat.kinds.items()}
            self.wares = {i["id"]: i["name"] for i in seat.hello["improvements"]}
            self.techs = {a["id"]: a["name"] for a in seat.hello["advances"]}
        for c in seat.state["cities"] + seat.state["seen_cities"]:
            self.cities[c["x"], c["y"]] = c["name"]

    def unit(self, kind):
        return self.kinds.get(kind, f"unit type {kind}")

    def place(self, at):
        if not at:
            return ""
        at = tuple(at)
        if at in self.cities:
            return self.cities[at]
        near = min(self.cities, key=lambda c: abs(c[0] - at[0]) + abs(c[1] - at[1]), default=None)
        far = near and (abs(near[0] - at[0]) + abs(near[1] - at[1])) // 2
        return f"{at[0]},{at[1]}" + (f" ({far} from {self.cities[near]})" if near and far <= 12 else "")

    def order(self, o):
        if "action" not in o:
            return f"answers {o.get('answer')}" + (f" {o['text']!r}" if o.get("text") else "")
        words = [o["action"]]
        if "to" in o:
            words.append("to " + self.place(o["to"]))
        if "unit_type" in o:
            words.append(self.unit(o["unit_type"]))
        if "improvement" in o:
            words.append(self.wares.get(o["improvement"], f"improvement {o['improvement']}"))
        words += [f"{k} {o[k]}" for k in ("tax", "science", "civ", "square") if k in o]
        return " ".join(words)


class Fates:
    """How units and cities have fared, seen while the game is given again."""

    def __init__(self, game, names):
        self.names, self.met, self.turns, self.owners = names, {}, [], {}
        self.given = iter([o["action"] for o in game["orders"] if "action" in o and not o.get("during")])

    def look(self, seat):
        """The board as a turn begins."""
        self.names.learn(seat)
        s = seat.state
        self.turns.append(s["turn"])
        self.met[s["turn"]] = {u["index"]: (u["id"], (u["x"], u["y"]), u["hp"]) for u in s["units"]}
        self.owners[s["turn"]] = {(c["x"], c["y"]) for c in s["cities"]}

    def after(self, seat, *_):
        if next(self.given) == "end_turn" and not seat.over:
            self.look(seat)

    def of(self, r):
        """What became of the unit or the city that a refused proposal was about."""
        first = next((t for t in self.turns if t > r["turn"]), None)
        last = max((t for t in self.turns if t <= r["turn"] + LATER), default=None)
        if first is None:
            return "the record ends that turn"
        if "unit" in r:
            was = self.met.get(r["turn"], {}).get(r["unit"]) or self.met[first].get(r["unit"])
            for t in self.turns:
                if first <= t <= last:
                    now = self.met[t].get(r["unit"])
                    if was is None or now is None or now[0] != was[0]:
                        return f"the unit is gone on turn {t}"
            now = self.met[last][r["unit"]]
            return f"on turn {last} the unit stands at {self.names.place(now[1])} with {now[2]} hit points"
        if "city" in r:
            lost = next((t for t in self.turns if first <= t <= last and tuple(r["place"]) not in self.owners[t]), None)
            return f"the city is lost by turn {lost}" if lost else f"on turn {last} the city is still held"
        return ""


def instead(orders, r):
    """The person's orders from there until the program has the word again, those for the same unit or city first."""
    out = []
    for o in orders[r["after_order"]:]:
        if o.get("by") == "program":
            break
        out.append(o)
    key = "unit" if "unit" in r else "city" if "city" in r else None
    same = [o for o in out if key and o.get(key) == r[key]]
    return same, len(out)


def report(path, quick=False, everything=False, out=print, anyway=False):
    with open(path) as f:
        game = json.load(f)
    t = game.get("together")
    if not t:
        out("This record has no notes of a person: it is a program's own game. seat.py replay shows it.")
        return
    names, fates, end = Names(), None, None
    if not quick and os.environ.get("CIVTOT_HOME") and os.path.exists(os.environ.get("SEAT", f"{ROOT}/target/release/examples/seat")):
        fates = Fates(game, names)
        try:
            end = replay(path, fates.after, fates.look, anyway).over
        except OtherEdition as why:
            out(f"ANOTHER EDITION: {why}. What follows has numbers only.")
            names, fates = Names(), None
        except (ValueError, OSError, StopIteration) as why:
            out(f"NOT THE SAME GAME on this build: {why}. What follows has numbers only; for the rest take the build {game.get('commit')}.")
            names, fates = Names(), None
    orders = game["orders"]
    by = Counter(o.get("by") for o in orders)
    out(f"{game['scenario']}, civ {game['civ']}, seed {game['seed']}, against {game['policy']}, "
        f"{LEVELS[game['difficulty']]}, barbarians {game['barbarian_level']}, build {game.get('commit')}")
    if game.get("world"):
        out(f"A new game on a generated world: {game['world']['setup']}")
    else:
        out(f"Settings: {json.dumps(game['settings'])}" if game.get("settings") else "Settings: the scenario's own")
    programs = ", ".join(f"{p['name']} from turn {p['from_turn']}" for p in t["programs"]) or "none, a game by hand"
    out(f"Program: {programs}")
    if end:
        out(f"Ended on turn {end.get('turn')}: {end.get('verdict') or end.get('reason')}, {end.get('own')} points")
    else:
        out(f"The record goes to turn {t['turn']}" + (" and the game was not over" if game.get("unfinished") else ""))
    refused = t["refused"]
    out(f"Orders: {by['program']} of the program's taken, {by['person']} by the person; "
        f"{t['proposals']} proposals, {sum(r['answer'] == 'no' for r in refused)} refused, "
        f"{sum(r['answer'] == 'by hand' for r in refused)} left for an order by hand")

    out("\n== Remarks ==")
    for r in t["remarks"]:
        about = [f"turn {r['turn']}"] + ([names.unit(r["unit_type"])] if "unit_type" in r else []) + ([names.place(r["place"])] if r.get("place") else [])
        if "order" in r:
            about.append("on the proposal: " + names.order(r["order"]))
        out(f"- {', '.join(about)}: {r['text']}")
    if not t["remarks"]:
        out("none")

    if t.get("plans"):
        out("\n== Plans of the day ==")
        for p in t["plans"]:
            out(f"turn {p['turn']:3}: {p['rows']} to do, {p['stay']} stay; {len(p['not_ticked'])} not ticked, {len(p['taken_over'])} taken over by the person")
            for what, rows in (("not ticked", p["not_ticked"]), ("taken over", p["taken_over"])):
                for r in rows if everything else rows[:8]:
                    given = "; ".join(names.order(o) for o in r["orders"][:4]) or "to stay"
                    out(f"         {what}: {r['group']} at {names.place(r['place']) or 'home'}: the program wanted {given}")

    out("\n== Disagreements by kind ==")
    kinds = Counter((r["order"].get("action", "answer"), names.unit(r["unit_type"]) if "unit_type" in r else "", r["answer"]) for r in refused)
    for (action, unit, how), n in kinds.most_common():
        out(f"{n:4} {action:12} {unit:20} {how}")
    where = Counter(names.place(r.get("place")) for r in refused if r.get("place"))
    out("Most often at: " + ", ".join(f"{p} {n}" for p, n in where.most_common(8)) if where else "none")

    out("\n== Each of them ==")
    shown = refused if everything else refused[:40]
    for r in shown:
        same, n = instead(orders, r)
        done = "; ".join(names.order(o) for o in same[:4]) or ("nothing with it" if n else "nothing")
        more = f" ({n} orders by hand in all)" if n > len(same) else ""
        who = names.unit(r["unit_type"]) if "unit_type" in r else ""
        fate = fates.of(r) if fates else ""
        out(f"turn {r['turn']:3} #{r['proposal']} {who} {names.place(r.get('place'))}: {names.order(r['order'])} -> {r['answer']}; "
            f"instead: {done}{more}" + (f"; {fate}" if fate else ""))
    if len(refused) > len(shown):
        out(f"... and {len(refused) - len(shown)} more (--all)")

    out("\n== Turn by turn ==")
    out("turn points gold cities units   orders by program / person")
    turns = t["turns"]
    for i, d in enumerate(turns):
        upto = turns[i + 1]["after_order"] if i + 1 < len(turns) else len(orders)
        given = Counter(o.get("by") for o in orders[d["after_order"]:upto])
        army = ", ".join(f"{names.unit(k)} {n}" for k, n in sorted(d["units"], key=lambda u: -u[1])[:5])
        out(f"{d['turn']:4} {d['points']:6} {d['gold']:5} {d['cities']:5} {sum(n for _, n in d['units']):5}   {given['program']:4} / {given['person']:<4} {army}")
    out("\nOne game shows mistakes and ideas and proves nothing: judge a new version on fresh seeds against the old one.")


if __name__ == "__main__":
    files = [a for a in sys.argv[1:] if not a.startswith("--")]
    if len(files) != 1:
        sys.exit(__doc__)
    report(files[0], "--quick" in sys.argv, "--all" in sys.argv, anyway="--anyway" in sys.argv)
