"""Assyria in Seeds of Greatness. Run with tools/player/judge.py."""

from collections import Counter
from heapq import heappop, heappush

from landwar import LandWar
from skills import LAND, OCEAN

SCENARIO = "Scenario/Ancient Empires 3500 BC (Assyrians)/AE-3500B.SCN"
CIV = 3
WHEEL = [65, 22, 86, 11, 87]
CROWN = [0, 1, 13, 88, 9, 12, 54]
# Public rule slots. Fortifications and the ram come before the late chariot line.
SIEGE = [27, 29, 47, 18, 91]
BRONZE = [16, 8, 30, 36, 33, 83, 50, 15, 51, 17]
IRON = [58, 64, 56, 77, 39, 44, 52, 35, 42]


class Assyria(LandWar):
    def on_question(self, q):
        if q["ask"] in ("research", "government"):
            ids = {x["id"] for x in q["options"]}
            order = WHEEL + [41] + CROWN + SIEGE + BRONZE + IRON
            if q["ask"] == "government":
                order = [2, 1]
            for i in order:
                if i in ids:
                    return {"answer": i}
        if q["ask"] == "emissary" and q["section"] in (
            "EXCHANGE0",
            "EXCHANGEOTHER",
            "PROPOSECEASE",
            "PROPOSEPEACE",
        ):
            return {"answer": 1}
        return super().on_question(q)

    def carries(self, order):
        if order["action"] in ("build", "buy", "work"):
            return False
        return super().carries(order)

    def towns(self):
        civ = self.state["civ"]
        if civ["government"] == 1 and 54 in civ["advances"]:
            self.act("revolution")
        rate = civ["max_rate"]
        if rate and civ["science"] != rate:
            self.act("rates", science=rate, tax=10 - rate)
        self.quiet()
        if self.state["turn"] % 12 == 0:
            self.busy()
        homes = Counter(self.at(u) for u in self.units if self.kind(u)["attack"])
        farms = len(self.settlers()) + len(self.cities)
        for c in sorted(self.cities, key=lambda c: self.apart(self.at(c), self.goal)):
            at = self.at(c)
            can = c["can_build"]["units"]
            if homes[at] == 0 and (
                self.state["turn"] > 32 or any(self.apart(at, self.at(e)) < 5 for e in self.enemies())
            ):
                choice = [11, 6, 3, 5]
            elif 8 in c["can_build"]["improvements"] and (
                self.state["turn"] > 130
                or any(self.apart(at, self.at(e)) < 6 and e["type"] != 2 for e in self.state["seen_units"])
            ):
                if (c["building"] or {}).get("improvement") != 8:
                    c = self.act("build", city=c["index"], improvement=8).get("city") or c
                if c["price"] and c["shield_box"] and c["price"] <= self.state["civ"]["gold"] - 5:
                    self.act("buy", city=c["index"])
                continue
            elif farms < 23 and self.state["turn"] < 120 and (c["size"] >= 2 or c["food"] > 0):
                choice = [0]
            else:
                if 2 in c["can_build"]["improvements"] and c["shields"] >= 2:
                    if (c["building"] or {}).get("improvement") != 2:
                        self.act("build", city=c["index"], improvement=2)
                    continue
                choice = [56, 28, 27, 6, 11, 10, 24, 23, 7, 4, 3, 5]
            kind = next((k for k in choice if k in can), None)
            if kind is None:
                continue
            if (c["building"] or {}).get("unit_type") != kind:
                c = self.act("build", city=c["index"], unit_type=kind).get("city") or c
            if (
                (kind or c["size"] >= 2)
                and c["price"]
                and c["shield_box"]
                and c["price"] <= self.state["civ"]["gold"] - 10
            ):
                self.act("buy", city=c["index"])

    def expand(self):
        used = [self.at(c) for c in self.cities + self.state["seen_cities"]]
        for u in self.settlers():
            start = self.at(u)
            costs, _ = self.field(LAND, start, most=4 * self.parts)
            free = [
                p
                for p in costs
                if all(self.apart(p, q) >= 2 for q in used)
                and self.terrain(p) in (1, 2, 3, 6, 9, 11, 12, 14)
                and not self.foes_at(p)
            ]
            if not free:
                continue
            site = max(
                free,
                key=lambda p: (
                    7 * self.squares[p][4]
                    + 4 * (self.terrain(p) == 2)
                    + 2 * self.yields(p)
                    + 0.5 * self.worth_of_site(p)
                    - 0.6 * costs[p]
                ),
            )
            used.append(site)
            u = self.go(u, site)
            if u and self.at(u) == site and u["moves_left"]:
                self.act("found_city", unit=u["index"])

    def distances(self, starts):
        """Work backwards from the objective. Unseen squares cost one turn."""
        costs = {self.goal: 0}
        queue = [(0, self.goal)]
        while queue and starts:
            d, p = heappop(queue)
            if costs[p] < d:
                continue
            starts.discard(p)
            for q in self.around(p):
                if self.terrain(q) == OCEAN or q in self.squares and self.ground(q).get("closed"):
                    continue
                new = d + (self.cost(LAND, q, p) if p in self.squares else self.parts)
                if new < costs.get(q, 100000):
                    costs[q] = new
                    heappush(queue, (new, q))
        return costs

    def defend(self):
        for u in list(self.units):
            if not u["moves_left"] or not self.kind(u)["attack"] or self.kind(u)["domain"] != LAND:
                continue
            at = self.at(u)
            if not self.city_at(at) or u["orders"] in (1, 2):
                continue
            targets = [q for q in self.around(at) if self.enemies_at(q) and not self.foreign_city_at(q)]
            if targets and len(self.here(at, LAND)) > 1 and self.kind(u)["attack"] >= 4:
                self.act("move", unit=u["index"], to=list(targets[0]), sure=True)
            elif self.kind(u)["attack"] <= 3 and u["orders"] == -1:
                self.act("fortify", unit=u["index"])

    def march_on(self):
        hold = Counter()
        troops = []
        for u in sorted(self.units, key=lambda u: -self.kind(u)["defense"]):
            if not self.kind(u)["attack"] or self.kind(u)["domain"] != LAND:
                continue
            p = self.at(u)
            if self.city_at(p) and hold[p] < 1 and self.kind(u)["attack"] < 5:
                hold[p] += 1
            elif u["moves_left"] and self.kind(u)["attack"] >= 4:
                troops.append(u)
        if not troops:
            return
        # Form a column before leaving town. Men already outside keep moving.
        if len(troops) < 8 and self.state["turn"] < 325:
            troops = [u for u in troops if not self.city_at(self.at(u))]
        if not troops:
            return
        close = sum(self.apart(self.at(u), self.goal) <= 2 for u in troops)
        storm = close >= 4 or self.state["turn"] >= 340
        dist = self.distances({self.at(u) for u in troops})
        for u in sorted(troops, key=lambda u: dist.get(self.at(u), 100000)):
            visited = set()
            while u and self.at(u) not in visited and u["moves_left"] and not self.city_at(self.goal):
                p = self.at(u)
                visited.add(p)
                opts = [
                    q
                    for q in self.around(p)
                    if q not in visited
                    and q in dist
                    and self.terrain(q) != OCEAN
                    and dist[q] <= dist.get(p, 0) + 2
                ]
                for q in sorted(opts, key=lambda q: dist[q]):
                    if q == self.goal and not storm:
                        u = None
                        break
                    r = self.act("move", unit=u["index"], to=list(q), sure=True)
                    if r.get("ok"):
                        u = r.get("unit")
                        break
                else:
                    break

    def play(self):
        # Assyria, Persia, Babylonia, Hittites and Egypt in the public objective list.
        targets = list(self.objectives())
        self.began = {"peak": 0, "towns": 0, "first": {}, "samples": []}
        while not self.over:
            self.goal = next((targets[i] for i in (2, 4, 1, 0, 3) if not self.city_at(targets[i])), None)
            if self.cities:
                finished = self.goal is None
                if finished:
                    self.goal = targets[2]
                self.towns()
                self.expand()
                self.defend()
                if not finished and self.state["turn"] >= 95:
                    self.march_on()
            held = [i + 1 for i, p in enumerate(targets) if self.city_at(p)]
            for i in held:
                self.began["first"].setdefault(i, self.state["turn"])
            self.began["peak"] = max(self.began["peak"], len(held))
            self.began["towns"] = max(self.began["towns"], len(self.cities))
            if self.state["turn"] % 25 == 0:
                self.began["samples"].append([self.state["turn"], len(self.cities), len(held)])
            if self.log and self.state["turn"] % 10 == 0:
                self.note(
                    f"{held} objectives, {len(self.cities)} towns, target {self.goal}, units {Counter(u['type'] for u in self.units)}"
                )
            self.end_turn()
        return self.over


PLAYER = Assyria
