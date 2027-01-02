from fixes import Fix
from fixes.build_up import at
from skills import LAND

STRUCTURAL, COMPONENT, MODULE = 36, 37, 38
NEEDED = ("Space Flight", "Plastics", "Superconductor")
APOLLO, FACTORY, WALLS, PALACE = 65, 15, 8, 1


class FlyHome(Fix):
    name = "fly_home"
    symptom = "the advances for a spaceship are there, and nobody builds one"
    does = ("Once a town may build parts of a spaceship, the strongest build `frame` structurals, `pairs` of engine and fuel and one module of each kind, and gold hurries them. It flies when "
            "all are there, or with fewer pairs when the years run out. Until it arrives the capital is held by `guards` men.")
    numbers = {"frame": 21, "pairs": 5, "guards": 5, "spend": 5000, "reserve": 30, "end": 521, "dear": 4.0}
    costs = "All that the strong towns make for some ten turns: about 4,200 shields."
    harm = "A scenario without the race; a capital that will not hold for a dozen turns."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.at_work, self.flying, self.given = {}, False, []

    def missing(self, seat):
        """The advances that the ship still lacks, with all that leads to them."""
        rows, have, out = seat.hello["advances"], set(seat.state["civ"]["advances"]), set()
        todo = [a["id"] for a in rows if a["name"] in NEEDED]
        while todo:
            i = todo.pop()
            if i not in have and i not in out:
                out.add(i)
                todo += [r for r in rows[i].get("requires") or [] if r is not None]
        return out

    def ready(self, seat):
        """Nothing more has to be learnt for the ship."""
        return not self.missing(seat)

    def days(self, seat):
        """Turns until then, at the pace of today."""
        civ, pace = seat.state["civ"], sum(c["science"] or 0 for c in seat.state["cities"])
        lacks = len(self.missing(seat))
        return max(0, lacks * (civ["research_cost"] or 0) - (civ["research_progress"] or 0)) / max(pace, 1) if lacks else 0

    def ship(self, seat):
        own = next((s for s in seat.state.get("ships") or [] if s["civ"] == seat.state["player"]), None)
        return own or {"parts": [0] * 6, "launched": False, "chance": 0, "flight": 0}

    def aims(self, seat):
        """How many of each kind: fewer engines where the time no longer allows more."""
        left = self.end - seat.state["turn"]
        pairs = self.pairs if left > 30 else 3
        frame = max(15, 4 * pairs + 1)
        return [min(self.frame, frame) if pairs < self.pairs else self.frame, pairs, pairs, 1, 1, 1]

    def apply(self, seat):
        ship, cities, self.given = self.ship(seat), seat.state["cities"], []
        self.at_work = {i: p for i, p in self.at_work.items() if any(c["index"] == i for c in cities)}
        if ship["launched"]:
            self.at_work, self.flying = {}, True
            self.hold(seat)
            return
        able = [c for c in cities if {STRUCTURAL, COMPONENT, MODULE} & set(c["can_build"]["improvements"])]
        if not able:
            self.at_work = {}
            return
        aims, parts = self.aims(seat), ship["parts"]
        lacks = {STRUCTURAL: max(0, aims[0] - parts[0]), COMPONENT: sum(max(0, a - p) for a, p in zip(aims[1:3], parts[1:3])),
                 MODULE: sum(max(0, a - p) for a, p in zip(aims[3:], parts[3:]))}
        if not any(lacks.values()):
            with seat.because("The ship is ready."):
                done = seat.act("launch_ship")
            seat.note(f"the ship flies: {done.get('ok')} {done.get('error')} {ship}")
            return
        self.at_work = {}
        # What is begun goes on; then the dearest part for the strongest town.
        for c in able:
            now = (c["building"] or {}).get("improvement")
            if lacks.get(now, 0) > 0:
                lacks[now] -= 1
                self.at_work[c["index"]] = now
        for c in sorted(able, key=lambda c: (-(c["shields"] or 0), c["index"])):
            if c["index"] in self.at_work or (c["shields"] or 0) < 5:
                continue
            part = next((p for p in (MODULE, COMPONENT, STRUCTURAL) if lacks[p] > 0 and p in c["can_build"]["improvements"]), None)
            if part is None:
                continue
            lacks[part] -= 1
            self.at_work[c["index"]] = part
            with seat.because("A part of the spaceship."):
                seat.act("build", city=c["index"], improvement=part)
        seat.look()
        rows = [(c["price"] / max(1, c["required"] - c["shield_box"]), c["price"], c["index"]) for c in seat.state["cities"]
                if c["index"] in self.at_work and c["price"] and c["shield_box"] and c["required"] - c["shield_box"] > (c["shields"] or 0)]
        for dear, price, index in sorted(rows):
            if dear <= self.dear and price <= self.purse(seat):
                self.buy(seat, index, "The sooner it flies the better.")

    def hold(self, seat):
        """The ship is lost with the capital."""
        c = next((c for c in seat.state["cities"] if any(b["id"] == PALACE for b in c["improvements"])), None)
        if not c:
            return
        self.at_work = {c["index"]: WALLS}
        men = [u for u in seat.state["units"] if at(u) == at(c) and seat.kinds[u["type"]]["domain"] == LAND and seat.kinds[u["type"]]["role"] == 1]
        best = max((k for k in c["can_build"]["units"] if seat.kinds[k]["domain"] == LAND and seat.kinds[k]["role"] == 1), key=lambda k: seat.kinds[k]["defense"] * seat.kinds[k]["hp"], default=None)
        order = {"improvement": WALLS} if WALLS in c["can_build"]["improvements"] else {"unit_type": best} if best is not None and len(men) < self.guards else None
        if not order:
            self.at_work = {}
            return
        with seat.because("The ship is lost with the capital."):
            if any((c["building"] or {}).get(k) != v for k, v in order.items()):
                seat.act("build", city=c["index"], **order)
                seat.look()
            self.buy(seat, c["index"], "The ship is lost with the capital.")

    def answer(self, seat, q):
        if q["ask"] != "ship_part":
            return None
        aims, parts = self.aims(seat), self.ship(seat)["parts"]
        # Several can be ready on one morning, and the ship as the seat knows it is that of last evening.
        rows = [o["id"] for o in q["options"]]
        kind = max(rows, key=lambda k: (aims[k] - parts[k] - self.given.count(k), -k))
        self.given.append(kind)
        return {"answer": kind}


FIX = FlyHome
