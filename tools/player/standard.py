"""The standard AI (the original's, `original-units-1`) in a person's seat, corrected where it goes wrong.

`Led` asks the engine for the AI's next order, and gives it unless a tweak says no or orders something else. Without a tweak the
AI plays the seat alone. A file of tweaks is short (docs/play/protocol.md, "A file of tweaks"): tweaks/NAME.py with

    from standard import *
    SCENARIO, CIV = "Scenario/Somewhere/Some.scn", 3
    TWEAKS = [Garrison(2, ["Home"]), Targets(["Gate", "Far"]), Keep(200)]
    PLAYER = led(TWEAKS)

standard.py SCENARIO CIV SEEDS [--idle] [--orders DIR] plays it without tweaks; judge.py tweaks.NAME SEEDS plays a file of them.

The AI itself knows more than the seat sees, as the original's does, unless `led(..., sees="seat")`. The tweaks only know what
the seat was told.
"""
import json
import math
import os
import sys

from skills import LAND, OCEAN, Player

__all__ = ["Led", "led", "Tweak", "Garrison", "Stay", "Targets", "Send", "Keep", "NoSale", "Sell", "Peace", "Build", "Rates", "Only", "Use", "LAND", "OCEAN"]
MOST = 4000  # advice in one turn, beyond what any side could need


class Tweak:
    """What a tweak may do; each has its own ways of these. `p` is the player: its units, cities, ways and attacks are those of
    `skills.Player`. The reason is said beside a person, and in the log."""

    reason = "by the plan for this scenario"

    def morning(self, p):
        """Before the AI's first order of the turn. Units that this tweak orders itself are to be put in `p.mine` (by index)."""

    def judge(self, p, order, part):
        """Of an order the AI would give: None for no opinion, True, False, or another order in its place."""

    def question(self, p, q):
        """An answer to what the game asks, or None."""

    def evening(self, p):
        """After the AI's last order, before the turn ends."""


class Led(Player):
    TWEAKS, SEES, USE, GOVERNS = (), None, (), True

    def __init__(self, *a, **k):
        self.mine, self.asked = set(), False
        if self.USE:  # each game its own, for they remember things
            self.TWEAKS = (*self.TWEAKS, Use(self.USE))
        super().__init__(*a, **k)

    def on_question(self, q):
        for t in self.TWEAKS:
            answer = t.question(self, q)
            if answer is not None:
                return answer
        return q.get("standard") or super().on_question(q)

    def advice(self, no=False):
        """What the AI would order now: `order` is None when it is through. It is no order and stands in no record."""
        said = {"action": "standard"}
        if not self.asked and self.SEES:
            said["sees"] = self.SEES
        if not self.asked and self.GOVERNS:
            said["governs"] = True
        if no:
            said["no"] = True
        self.write(said)
        r = self.wait("result")
        if not r.get("ok", True):
            raise ValueError(f"the standard AI cannot lead this seat: {r['error']}")
        self.asked = True
        return r

    def judged(self, order, part):
        """The order to give, or None, and why."""
        if order.get("unit") in self.mine:
            return None, None
        for t in self.TWEAKS:
            word = t.judge(self, order, part)
            if word is None:
                continue
            if word is False:
                return None, t.reason
            return (order if word is True else word), t.reason
        return order, None

    def turn(self):
        self.mine = set()
        for t in self.TWEAKS:
            with self.because(t.reason):
                t.morning(self)
            if self.over:
                return
        no = False
        for _ in range(MOST):
            r = self.advice(no)
            order = r.get("order")
            if self.over or not order:
                break
            given, why = self.judged(order, r.get("part"))
            no = given is None
            if given:
                with self.because(why or "the standard AI would do this"):
                    done = self.act(**given)
                no = not done.get("ok", True)
            elif why:
                self.note(f"not {order}: {why}")
            if self.over:
                return
        for t in self.TWEAKS:
            with self.because(t.reason):
                t.evening(self)
            if self.over:
                return

    def play(self):
        while not self.over:
            self.turn()
            if not self.over:
                self.end_turn()
        return self.over

    # For the tweaks.

    def place(self, name):
        """Where a city of this name stands, ours or one we know of; a place (x, y) is itself. None: nobody knows it."""
        if not isinstance(name, str):
            return tuple(name)
        for c in [*self.cities, *self.state["seen_cities"]]:
            if c["name"] == name:
                return self.at(c)
        at = next(((o["x"], o["y"]) for o in self.hello["scenario"]["objectives"] if o["city"] == name), None)
        if not at and ("unknown", name) not in self.known:
            self.known[("unknown", name)] = True
            self.note(f"NOBODY KNOWS A CITY CALLED {name}: is it written as in the game, and has it been seen?")
        return at

    def civ_of(self, who):
        """The number of a side, by its name or itself."""
        return who if isinstance(who, int) else next((c["civ"] for c in self.hello["scenario"]["civs"] if c["name"] == who), None)

    def fighters(self, at=None):
        """Our land units that fight, at a place or everywhere."""
        return [u for u in self.units if self.kind(u)["domain"] == LAND and self.kind(u)["role"] < 5 and (at is None or self.at(u) == at)
                and (self.kind(u)["defense"] > 1 or self.kind(u)["attack"])]

    def named_kind(self, name):
        return next((k for k in self.kinds.values() if k["name"] == name), None)


def led(tweaks=(), sees=None, use=(), governs=True):
    """A player class with these tweaks, and after them the common fixes named in `use` (tools/player/fixes). `sees="seat"`: the AI is to know no more than the seat does; not in a game with scripts.
    `governs=False`: it never changes the government, for programs that were judged so, before 2027-01-02."""
    class WithTweaks(Led):
        TWEAKS, SEES, USE, GOVERNS = tuple(tweaks), sees, tuple(use), governs
    return WithTweaks


class Use(Tweak):
    """Common fixes of the library `fixes`: `before` looks at each order of the AI, `apply` has the last word of the turn."""

    reason = "a common fix"

    def __init__(self, names):
        from fixes import Kit
        self.kit = Kit(list(names))

    def judge(self, p, order, part):
        return self.kit.before(p, order)

    def question(self, p, q):
        return self.kit.answer(p, q)

    def evening(self, p):
        self.kit.apply(p)


class Garrison(Tweak):
    """At least `n` soldiers in each of these cities of ours, by name or place; without a list in every objective of ours, and in each
    city that is one later. The best defenders stay. Who is missing is sent from a place with more, if one is at most `reach`
    steps away by land."""

    def __init__(self, n, cities=None, reach=12, give_every=1):
        self.n, self.cities, self.reach, self.give = n, cities, reach, give_every
        self.reason = f"at least {n} soldiers are to hold this city"

    def places(self, p):
        wanted = p.objectives() if self.cities is None else [p.place(c) for c in self.cities]
        return [w for w in wanted if w and p.city_at(w)]

    def holds(self, p, at):
        return sorted(p.fighters(at), key=lambda u: (-p.kind(u)["defense"] * u["hp"], u["index"]))

    def morning(self, p):
        places = self.places(p)
        for at in places:
            lack = self.n - len(p.fighters(at))
            if lack <= 0:
                continue
            near, _ = p.field(LAND, at, self.reach * p.parts)
            spare = []
            for u in p.fighters():
                here = p.at(u)
                if here == at or here not in near or u["index"] in p.mine or u["moves_left"] <= 0 or p.terrain(here) == OCEAN:
                    continue
                if here in places:
                    least = self.n
                else:
                    least = self.give if p.city_at(here) else 0
                if len(p.fighters(here)) > least:
                    spare.append((near[here], -p.kind(u)["defense"], u["index"]))
            for _, _, i in sorted(spare):
                u = p.unit(i)
                if lack <= 0 or p.over:
                    break
                here = p.at(u)
                if len(p.fighters(here)) <= (self.n if here in places else self.give if p.city_at(here) else 0):
                    continue
                p.mine.add(i)
                u = p.go(u, at)
                if u and p.at(u) == at:
                    p.fortify(u)
                lack -= u is not None

    def judge(self, p, order, part):
        u = p.unit(order["unit"]) if "unit" in order else None
        if not u or order["action"] in ("fortify", "sentry") or p.at(u) not in self.places(p):
            return None
        if u["index"] in [g["index"] for g in self.holds(p, p.at(u))[:self.n]]:
            return False
        return None


class Stay(Tweak):
    """Nobody who fights leaves these cities."""

    reason = "nobody is to leave this city"

    def __init__(self, *cities):
        self.cities = cities

    def judge(self, p, order, part):
        u = p.unit(order["unit"]) if "unit" in order else None
        if not u or order["action"] in ("fortify", "sentry") or p.at(u) not in [p.place(c) for c in self.cities]:
            return None
        return False if u["index"] in [f["index"] for f in p.fighters(p.at(u))] else None


class Targets(Tweak):
    """These cities are to be taken, in this order: one after another, or `at_once` so many; one that too few
    can reach by land is passed over. Soldiers within `reach` steps by land that
    can be spared (`leave` stay in each city of ours) gather in our city nearest to it, march together when there are enough of them, `force`
    for each defender and one more, and attack by the odds. From turn `start` on. A city of a side we have a treaty with is left alone unless
    `treaties=False`. An army that has stood before the city for `PATIENCE` turns without the odds goes back for two more. What the AI does
    besides goes on."""

    PATIENCE = 3

    def __init__(self, cities, at_once=1, reach=14, leave=1, start=0, force=1.5, treaties=True):
        self.cities, self.at_once, self.reach, self.leave, self.start, self.force, self.treaties = list(cities), at_once, reach, leave, start, force, treaties
        self.reason = "this city is the next to be taken"

    def open(self, p):
        out = []
        for name in self.cities:
            at = p.place(name)
            there = at and p.foreign_city_at(at)
            if there and not p.city_at(at) and not (self.treaties and there["owner"] in p.peaceful()):
                out.append(at)
        return out

    def spare(self, p, near, at):
        """Who could go, the nearest first: attackers, and of each city the best defenders stay."""
        out = []
        for here in {p.at(u) for u in p.fighters()}:
            if here not in near or here == at or p.terrain(here) == OCEAN:
                continue
            there = sorted(p.fighters(here), key=lambda u: (-p.kind(u)["defense"] * u["hp"], u["index"]))
            out += there[self.leave if p.city_at(here) else 0:]
        out = [u for u in out if u["index"] not in p.mine and p.kind(u)["attack"] > 1]
        return sorted(out, key=lambda u: (near[p.at(u)], -p.kind(u)["attack"], u["index"]))

    def morning(self, p):
        if p.state["turn"] < self.start:
            return
        sieges, under_way = p.known.setdefault("sieges", {}), 0
        for at in self.open(p):
            if under_way == self.at_once:
                return
            near, _ = p.field(LAND, at, self.reach * p.parts, None, True)
            siege = sieges.setdefault(at, {"army": [], "marching": False, "more": 0, "waits": 0})
            army = [i for i, n in siege["army"] if p.unit(i) and p.unit(i)["id"] == n and i not in p.mine]
            held = len(p.foes_at(at)) or p.garrison.get(at, p.rule["expect"] // 2)
            need = math.ceil(held * self.force) + 1 + siege["more"]
            for u in self.spare(p, near, at):
                if len(army) >= need:
                    break
                if u["index"] not in army:
                    army.append(u["index"])
            siege["army"] = [(i, p.unit(i)["id"]) for i in army]
            towns = [p.at(c) for c in p.cities if p.at(c) in near]
            rally = min(towns, key=lambda t: (near[t], t), default=None)
            ready = [i for i in army if rally is None or near.get(p.at(p.unit(i)), 10 ** 6) <= near[rally]]
            if len(ready) >= need:
                siege["marching"] = True
            elif len(ready) <= need // 2:
                siege["marching"] = False
            if not army or len(army) < need and not siege["marching"]:
                continue  # too few for it: the AI may have them
            p.mine |= set(army)
            under_way += 1
            if siege["marching"]:
                before = len(p.orders)
                self.march(p, [p.unit(i) for i in ready], at, near)
                stood = not any(o.get("action") in ("move", "occupy") for o in p.orders[before:])
                siege["waits"] = siege["waits"] + 1 if stood else 0
                if siege["waits"] >= self.PATIENCE:  # never the odds: back for more
                    siege.update(marching=False, waits=0, more=siege["more"] + 2)
            for i in army:
                u = p.unit(i)
                if p.over:
                    return
                if u and i not in ready or u and not siege["marching"]:
                    p.fortify(p.go(u, rally) if rally else u)

    def march(self, p, army, at, near):
        """To one square beside the city, and then whoever has the odds."""
        beside = [q for q in p.around(at) if q in near and p.terrain(q) not in (None, OCEAN) and not p.foes_at(q) and not p.foreign_city_at(q)]
        spot = min(beside, key=lambda q: (-len(p.here(q, LAND)), near[q], -(p.ground(q).get("defense") or 0), q), default=None)
        p.note(f"{len(army)} against {p.named(at)}, by {spot}")
        for u in sorted(army, key=lambda u: (-p.kind(u)["defense"], u["index"])):
            if p.over:
                return
            u = p.unit(u["index"])
            if u and spot and p.apart(p.at(u), at) > 1:
                p.go(u, spot)
        quarry = p.quarry
        p.quarry = quarry if self.treaties else quarry | {p.foreign_city_at(at)["owner"]}
        try:
            if p.storm(at):
                p.note(f"{p.named(at)} is ours")
        finally:
            p.quarry = quarry


class Send(Tweak):
    """So many units of a kind (`None`: whoever fights) go from one place to another and stay there, from turn `start` on; it is over
    when they are there, or on turn `until`."""

    def __init__(self, n, kind, to, frm=None, start=0, until=10 ** 6):
        self.n, self.kind, self.to, self.frm, self.start, self.until = n, kind, to, frm, start, until
        self.key = ("sent", n, kind, str(to), str(frm), start)
        self.reason = f"to {to if isinstance(to, str) else tuple(to)}, by the plan"

    def morning(self, p):
        if not self.start <= p.state["turn"] < self.until:
            return
        goal, frm = p.place(self.to), self.frm and p.place(self.frm)
        if not goal:
            return
        sent = p.known.setdefault(self.key, [])
        sent[:] = [(i, n) for i, n in sent if p.unit(i) and p.unit(i)["id"] == n]
        free = [u for u in p.fighters() if (not self.kind or p.kind(u)["name"] == self.kind) and (not frm or p.at(u) == frm)
                and u["index"] not in p.mine and (u["index"], u["id"]) not in sent]
        for u in sorted(free, key=lambda u: (p.apart(p.at(u), goal), u["index"])):
            if len(sent) >= self.n:
                break
            if p.at(u) == goal or p.way(LAND, p.at(u), goal):
                sent.append((u["index"], u["id"]))
        for i, _ in sent:
            p.mine.add(i)
            u = p.unit(i)
            if u and p.at(u) != goal:
                u = p.go(u, goal)
            if u and p.at(u) == goal:
                p.fortify(u)
            if p.over:
                return


class Keep(Tweak):
    """`gold` is kept: the AI buys only what leaves so much. `but`: names of units and improvements that may be bought all the same."""

    def __init__(self, gold, but=()):
        self.gold, self.but = gold, but
        self.reason = f"{gold} gold are to be kept"

    def judge(self, p, order, part):
        if order["action"] != "buy":
            return None
        c = next((c for c in p.cities if c["index"] == order["city"]), None)
        if not c or (c["building"] or {}).get("name") in self.but:
            return None
        return False if p.state["civ"]["gold"] - (c["price"] or 0) < self.gold else None


class NoSale(Tweak):
    """No building is sold."""

    reason = "nothing is to be sold"

    def judge(self, p, order, part):
        return False if order["action"] == "sell" else None


class Sell(Tweak):
    """Buildings that cost more than they bring are sold, those named first and one a turn in each city, while there is less gold than `below`. A computer's side
    pays no upkeep, so the AI keeps them all; a person's can be eaten up by it."""

    def __init__(self, things, below=10 ** 9, cities=None):
        self.things, self.below, self.cities = things, below, cities
        self.reason = "its upkeep is more than it brings"

    def morning(self, p):
        for c in list(p.cities):
            if p.state["civ"]["gold"] >= self.below:
                return
            if self.cities is not None and p.at(c) not in [p.place(n) for n in self.cities]:
                continue
            there = {i["name"]: i["id"] for i in c["improvements"] if not i["wonder"]}
            first = next((n for n in self.things if n in there), None)
            if first:
                p.act("sell", city=c["index"], improvement=there[first])

    def judge(self, p, order, part):
        if order["action"] != "build" or "improvement" not in order:
            return None
        names = {i["id"]: i["name"] for i in p.hello["improvements"]}
        return False if names.get(order["improvement"]) in self.things else None


class Peace(Tweak):
    """Peace with these sides, or with everybody: what they offer is signed, they are asked for it every `every` turns, and no order that breaks a
    treaty with them is given."""

    PEACE = ("PROPOSECEASE", "WALLCEASE", "GRANTCEASE", "PROPOSEPEACE", "PROPOSEALLIANCE")
    reason = "there is to be peace with them"

    def __init__(self, *sides, every=6):
        self.sides, self.every = sides, every

    def means(self, p, civ):
        return not self.sides or civ in [p.civ_of(s) for s in self.sides]

    def question(self, p, q):
        if q["ask"] == "emissary" and q["section"] in self.PEACE and self.means(p, q["civ"]):
            return {"answer": 1}
        if q["ask"] == "audience" and self.means(p, q["civ"]) and getattr(p, "asks_peace", None) == q["civ"]:
            p.asks_peace = None
            line = next((o["id"] for o in q["options"] if o["role"] == "Line(2)"), 0)
            return {"answer": line}
        return None

    def morning(self, p):
        for o in p.state["others"]:
            if o["relation"] in ("War", "CeaseFire") and self.means(p, o["civ"]) and (p.state["turn"] + o["civ"]) % self.every == 0:
                p.asks_peace = o["civ"]
                r = p.act("audience", civ=o["civ"])
                p.asks_peace = None
                p.note(f"peace is asked of civ {o['civ']}: {r.get('error') or 'heard'}")
                if p.over:
                    return
                p.look()

    def judge(self, p, order, part):
        if order["action"] not in ("move", "occupy", "paradrop", "pillage") or not order.get("sure"):
            return None
        to = tuple(order["to"]) if "to" in order else None
        city = next((c for c in p.state["seen_cities"] if c["index"] == order.get("city") or p.at(c) == to), None)
        owners = {u["owner"] for u in p.foes_at(to)} if to else set()
        owners |= {city["owner"]} if city else set()
        return False if any(self.means(p, o) for o in owners) or not owners and not self.sides else None


class Build(Tweak):
    """In these cities (`None`: everywhere) the first of these things that can be built is, before what the AI wants: names of units and
    improvements. With `once`, no unit is built where that many of it stand in the city."""

    def __init__(self, things, cities=None, once=None):
        self.things, self.cities, self.once = things, cities, once
        self.reason = f"{things[0]} first"

    def wanted(self, p, c):
        """The order for it, or None; with True when it is being built already."""
        ids = {i["name"]: i["id"] for i in p.hello["improvements"]}
        for name in self.things:
            kind = p.named_kind(name)
            if kind and kind["id"] in c["can_build"]["units"]:
                if self.once is not None and sum(u["type"] == kind["id"] for u in p.here(p.at(c))) >= self.once:
                    continue
                order = {"unit_type": kind["id"]}
            elif ids.get(name) in c["can_build"]["improvements"]:
                order = {"improvement": ids[name]}
            else:
                continue
            return order, bool(c["building"]) and c["building"].get("name") == name
        return None, False

    def mine(self, p, c):
        return self.cities is None or p.at(c) in [p.place(n) for n in self.cities]

    def morning(self, p):
        for c in list(p.cities):
            if self.mine(p, c):
                order, there = self.wanted(p, c)
                if order and not there:
                    p.act("build", city=c["index"], **order)

    def judge(self, p, order, part):
        if order["action"] != "build":
            return None
        c = next((c for c in p.cities if c["index"] == order["city"]), None)
        return False if c and self.mine(p, c) and self.wanted(p, c)[0] else None


class Rates(Tweak):
    """The shares of taxes and science, in tenths, whatever the AI would have; the rest is for luxuries."""

    reason = "the rates are fixed by the plan"

    def __init__(self, tax, science):
        self.tax, self.science = tax, science

    def morning(self, p):
        c = p.state["civ"]
        if (c["tax"], c["science"]) != (self.tax, self.science):
            p.act("rates", tax=self.tax, science=self.science)
            p.look()

    def judge(self, p, order, part):
        return False if order["action"] == "rates" else None


class Only(Tweak):
    """Another tweak for some of the turns: `first` to `last`, both included."""

    def __init__(self, tweak, first=0, last=10 ** 6):
        self.tweak, self.first, self.last, self.reason = tweak, first, last, tweak.reason

    def now(self, p):
        return p.state is not None and self.first <= p.state["turn"] <= self.last

    def morning(self, p):
        return self.tweak.morning(p) if self.now(p) else None

    def judge(self, p, order, part):
        return self.tweak.judge(p, order, part) if self.now(p) else None

    def question(self, p, q):
        return self.tweak.question(p, q) if self.now(p) else None

    def evening(self, p):
        return self.tweak.evening(p) if self.now(p) else None


PLAYER = led()


def main():
    """judge.py for the seat that is named, without a tweak."""
    import judge
    words = [a for a in sys.argv[1:] if not a.startswith("--")]
    os.environ["STANDARD_SEAT"] = json.dumps([words[0], int(words[1])])
    for w in words[:2]:
        sys.argv.remove(w)
    sys.argv.insert(1, "standard")
    judge.main()


# The seat for judge.py, whose workers begin anew: in the environment.
SCENARIO, CIV = json.loads(os.environ.get("STANDARD_SEAT", '[null, null]'))

if __name__ == "__main__":
    if "--beside" in sys.argv:  # a client runs it beside a person and names the scenario itself
        import beside
        beside.main(sys.modules[__name__])
    elif len(sys.argv) < 4:
        sys.exit(__doc__)
    else:
        main()
