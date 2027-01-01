"""Hannibal as the Carthaginians: the plan of `docs/play/hannibal/strategy.md`, which won by hand, as a program.

Sell what costs keep, make archers, take Sicily by ship, cross the strait, go up Italy round Rome, and storm Rome last.
"""
import os
from collections import Counter
from heapq import heappop, heappush

from purse import Purse
from seat import why
from skills import LAND, OCEAN, SEA

SCENARIO, CIV = "Scenario/Hannibal/Hannibal.scn", 6
CARTHAGE, CLUPEA, NEW_CARTHAGE, CIRTA = (78, 102), (84, 100), (23, 83), (50, 108)
SAGUNTUM, RUSCINO = (24, 68), (33, 53)
LILYBAEUM, MESSANA, RHEGIUM = (86, 90), (104, 90), (108, 92)
ROME, TEANUM = (97, 59), (112, 56)
SICILY = [LILYBAEUM, (92, 96), (97, 99), (104, 100), (102, 96), (92, 88), (100, 90), MESSANA]
ITALY = [RHEGIUM, (114, 88), (109, 83), (118, 82), (115, 73), (109, 71), (118, 70), (121, 67), (123, 65), (116, 60),
         (104, 68), (100, 66), (103, 61), (104, 52), (96, 48), (92, 44), (85, 45), (83, 39), (82, 34), (87, 25), (80, 24)]
# No points in them, but the archers of the night come from there.
FEEDERS = [(76, 32), (90, 20), (94, 28), (98, 32), (103, 43), (101, 39)]
SELL = (23, 24, 6, 14, 10, 3, 9, 11)    # sewers, presses, libraries, colosseums, forums, granaries, aqueducts, basilicas
BARRACKS, WALLS, AQUEDUCT, SEWER, COLOSSEUM, BASILICA = 2, 8, 9, 23, 14, 11
GUARD, ARCHER, SHIP, MONEY = "Garrison", "Archers", "Quinquireme", "(Capitalization)"


class Carthage(Purse):
    # Parts of the plan to leave out, to measure what each is worth: archers (cavalry instead), sales, waves, ships, guards.
    without = frozenset(filter(None, os.environ.get("WITHOUT", "").split(",")))

    def __init__(self, *a, **k):
        super().__init__(*a, plan={}, **k)
        self.goals, self.strait, self.storms = {}, set(), []
        self.drawn, self.links, self.nears, self.wave = 0, {}, {}, set()

    def play(self):
        while not self.over:
            self.day()
            if not self.over:
                self.end_day()
        return self.over

    def end_day(self):
        for u in self.units:
            if self.kind(u)["domain"] == LAND and u["moves_left"] > 0 and self.kind(u)["role"] != 5 and self.kind(u)["move"] > 0:
                with self.because("Nothing else to do today: it guards where it stands."):
                    self.fortify(u)
        self.messages.clear()
        self.end_turn()
        for m in self.messages:
            if m.get("section") == "CITYCAPTURE":
                self.note("  * " + m["text"])
        if not self.over:
            z = Counter(self.zone(u) for u in self.units if self.fighter(u))
            self.note(f"== {self.state['turn']} points {self.points()} cities {len(self.cities)} gold {self.state['civ']['gold']} "
                      f"shields {sum(c['shields'] for c in self.cities)}-{sum(c['support'] for c in self.cities)} fighters {dict(z)} "
                      f"ships {len(self.fleet())} {self.storms}")
        self.storms = []

    def points(self):
        return sum(n for q, n in self.objectives().items() if self.city_at(q))

    def nearness(self, target):
        """As in LandWar, by one search from all sides of the target, over a map remembered for ten days."""
        turn = self.state["turn"]
        if turn >= self.drawn + 10 or not self.links:
            self.drawn, self.links = turn, {}
            land = {p for p in self.squares if self.enters(LAND, p, None)}
            for p in land:
                self.links[p] = [(q, self.cost(LAND, q, p)) for q in self.around(p) if q in land]
            self.nears = {}
        if target not in self.nears or self.nears[target][0] != turn:
            best, heap = {}, []
            for s in self.around(target):
                if s in self.links and not self.foreign_city_at(s):
                    best[s] = 0
                    heappush(heap, (0, s))
            while heap:
                d, p = heappop(heap)
                if d > best[p]:
                    continue
                for q, step in self.links[p]:
                    if d + step < best.get(q, 10 ** 9):
                        best[q] = d + step
                        heappush(heap, (d + step, q))
            self.nears[target] = (turn, best)
        return self.nears[target][1]

    # Who and where.

    def due(self, q):
        """Is this town theirs, and is it time to take it? Here always; `hannibal_road.py` follows the author's order."""
        return bool(self.foreign_city_at(q))

    def zone(self, u):
        x, y = u["x"], u["y"]
        if self.terrain((x, y)) == OCEAN and not self.city_at((x, y)):
            return "sea"
        if y >= 96 and 44 <= x <= 88:
            return "africa"
        if 86 <= x <= 105 and 87 <= y <= 104:
            return "sicily"
        if x >= 106 and y <= 94 or x >= 90 and y <= 86 or x >= 66 and y <= 50:
            return "italy"
        return "west" if x < 66 else "islands"

    def fighter(self, u):
        k = self.kind(u)
        return k["domain"] == LAND and k["attack"] > 1 and k["move"] > 0

    def guards(self, p):
        return sorted(u["index"] for u in self.here(p, LAND) if u["name"] == GUARD)

    def mover(self, u):
        """Every fighter may go; a garrison soldier only when enough others hold the place."""
        if self.fighter(u):
            return True
        if u["name"] != GUARD or u["x"] < 30:
            return False
        p = self.at(u)
        if not self.city_at(p):
            return True
        keep = 3 if self.zone(u) == "italy" else 2 if p == CIRTA else 1
        return u["index"] in self.guards(p)[keep:]

    def fleet(self):
        return [u for u in self.units if self.kind(u)["domain"] == SEA]

    def fit(self, u):
        return u["hp"] >= 0.75 * u["hp_most"]

    # Gold and yards.

    def trade(self):
        names = {i["name"]: i["cost"] * 10 for i in self.hello["improvements"]}
        foes = [self.at(e) for e in self.state["seen_units"] if e["owner"] != 5]
        for c in list(self.cities) if "sales" not in self.without else ():
            have = {i["id"] for i in c["improvements"]}
            p = self.at(c)
            far = (c["x"] < 60 or c["y"] >= 80) and not any(self.apart(e, p) <= 6 for e in foes)
            for i in ((WALLS,) if far and self.state["turn"] > 25 else ()) + SELL:
                if i not in have or i == SEWER and c["size"] >= 16 or i == AQUEDUCT and c["size"] >= 8 \
                        or i == COLOSSEUM and c["size"] > 6 or i == BASILICA and c["size"] > 8:
                    continue
                with self.because("It costs more than it brings, and its gold buys soldiers."):
                    sold = self.act("sell", city=c["index"], improvement=i).get("ok")
                if sold:
                    break
        self.look()
        # What is nearly built is bought when it sells for more than the rest costs.
        for c in list(self.cities):
            b = c["building"]
            if b and "unit_type" not in b and c["price"] and c["price"] <= 0.95 * names.get(b["name"], 0) \
                    and self.state["civ"]["gold"] > c["price"] + 50:
                with self.because("Finished it is sold for more than the rest costs."):
                    self.act("buy", city=c["index"])
        self.look()

    def wanted(self, c):
        p, turn = self.at(c), self.state["turn"]
        fleet = len(self.fleet())
        yards = {CARTHAGE: 3, (63, 101): 4, (76, 98): 5 if turn > 12 else 0}
        if fleet < yards.get(p, 0):
            return SHIP
        have, zone = len(self.guards(p)), self.zone(c)
        if "guards" in self.without and zone == "italy":
            have = 3
        if zone in self.crowded and have >= 1:
            return MONEY
        need = 3 if zone == "italy" else 3 if p == CIRTA else 1 if zone in ("africa", "sicily") or turn < 60 else 2
        if have < need or not any(i["id"] == BARRACKS for i in c["improvements"]):
            return GUARD
        return "Cavalry" if "archers" in self.without else ARCHER

    def yards(self):
        idle = Counter(self.zone(u) for u in self.units if self.fighter(u) and u["index"] not in self.wave)
        self.crowded = {z for z, most in (("west", 40), ("africa", 24), ("sicily", 24), ("italy", 130)) if idle[z] > most}
        for c in list(self.cities):
            want, b = self.wanted(c), c["building"]
            if b and (b["name"] == want or "unit_type" not in b and c["shield_box"] > 15):
                continue
            reasons = {MONEY: "Enough men stand in this land: the shields become gold.", GUARD: "This town has fewer guards than it needs.",
                       SHIP: "Ships carry the men over the water."}
            with self.because(reasons.get(want, "Attackers for the war against Rome.")):
                if want == MONEY:
                    self.act("build", city=c["index"], improvement=39)
                for t in c["can_build"]["units"]:
                    if self.kinds[t]["name"] == want:
                        self.act("build", city=c["index"], unit_type=t)
        self.look()

    @why("Units are bought in steps: first up to the price of a cheap one, the rest on another day.")
    def buying(self, keep, cap=130):
        gold = self.state["civ"]["gold"]
        cap = 400 if gold > 2500 else 250 if gold > 1200 else cap
        """Units are bought in the steps their prices allow: a cheap one, then the dearer one on another day."""
        steps = sorted((k["cost"] * 10, i) for i, k in self.kinds.items() if k["name"] in (GUARD, ARCHER, "Carthaginian") or "archers" in self.without and k["name"] == "Cavalry")
        front = lambda c: self.zone(c) == "italy" and len(self.guards(self.at(c))) < 3
        for c in sorted(self.cities, key=lambda c: (-(self.wanted(c) == SHIP and len(self.fleet()) < 3), -front(c), -(c["shield_box"] or 0))):
            b = c["building"]
            if not b or "unit_type" not in b or not c["shield_box"] or self.state["civ"]["gold"] < keep + 20:
                continue
            full, want, best = c["required"], b["unit_type"], None
            if c["price"] and c["price"] <= (900 if self.kinds[want]["name"] == SHIP else cap):
                best = (want, c["price"])
            elif self.kinds[want]["name"] not in (GUARD, SHIP) and gold < 1200:
                for cost, i in steps:
                    if c["shield_box"] < cost < full:
                        r = self.act("build", city=c["index"], unit_type=i).get("city") or c
                        if r["price"] and r["price"] <= cap:
                            best = (i, r["price"])
                self.act("build", city=c["index"], unit_type=want)
            if best and self.state["civ"]["gold"] - best[1] >= keep:
                if best[0] != want:
                    self.act("build", city=c["index"], unit_type=best[0])
                self.act("buy", city=c["index"])
        self.look()

    # Ways over the water.

    def board(self, ship, men):
        """The men sleep, the ship takes the sleepers with it; everybody else in the port is woken."""
        ids = {m["index"] for m in men}
        for u in self.here(self.at(ship), LAND):
            if u["orders"] == 3 and u["index"] not in ids:
                self.act("wake", unit=u["index"])
        for m in men:
            if m["orders"] != 3:
                self.act("wake", unit=m["index"])
                self.act("sentry", unit=m["index"])

    def waiting(self, port, guards=True):
        men = [u for u in self.here(port, LAND) if self.mover(u) and u["moves_left"] > 0 and (guards or u["name"] != GUARD)]
        men.sort(key=lambda u: -self.strength(u))
        # Sicily is finished before Italy gets everybody.
        if port == MESSANA and any(self.due(q) for q in SICILY):
            men = men[10:]
        return men

    def cargo_of(self, port):
        """Three men: two attackers to one guard, as long as there are both."""
        men = self.waiting(port)
        arms, shields = [u for u in men if u["name"] != GUARD], [u for u in men if u["name"] == GUARD]
        few = sum(u["name"] == GUARD and self.zone(u) == "italy" and self.mover(u) for u in self.units) < 16
        return (arms[:2] + shields[:1] + arms[2:3] if few else arms[:3])[:3]

    def cross(self, port, to, most=24):
        """The ships in one port carry men into another town of ours, and come back while the day lasts."""
        moved = 0
        for _ in range(4):
            ships = [u for u in self.fleet() if self.at(u) == port and u["moves_left"] > 0]
            for s in ships:
                men = self.cargo_of(port)
                if not men or moved >= most:
                    return
                self.board(s, men)
                self.go(self.unit(s["index"]), to)
                self.look()
                moved += len(men)
                u = self.unit(s["index"])
                if u and self.at(u) == to and u["moves_left"] > 0:
                    self.go(u, port)
            self.look()
            if not ships:
                return

    def land(self, port, water, ground):
        """All ships of the port put their men ashore beside a town."""
        for s in [u["index"] for u in self.fleet() if self.at(u) == port]:
            men = self.cargo_of(port)
            if not men:
                break
            self.board(self.unit(s), men)
            self.go(self.unit(s), water)
            self.look()
            if not self.unit(s) or self.at(self.unit(s)) != water:
                continue
            for m in men:
                if self.unit(m["index"]) and self.at(self.unit(m["index"])) == water:
                    self.act("wake", unit=m["index"])
                    self.act("move", unit=m["index"], to=list(ground))
            self.look()
            if self.unit(s) and self.unit(s)["moves_left"] > 0:
                self.go(self.unit(s), port)

    beach = (85, 91), (86, 92)    # the first landing: from which water, on which ground

    def bridge(self):
        """Our port in Sicily that the ships from Africa go to."""
        return LILYBAEUM if self.city_at(LILYBAEUM) else None

    @why("The ships bring men from Spain and Africa to Sicily and Italy.")
    def shipping(self):
        if "ships" in self.without:
            return
        self.strait &= {u["index"] for u in self.fleet()}
        ours = self.city_at(MESSANA)
        for u in self.fleet():
            if ours and len(self.strait) < 3 and u["x"] >= 66:
                self.strait.add(u["index"])
        for i in [u["index"] for u in self.fleet()]:
            u = self.unit(i)
            if not u or u["moves_left"] <= 0:
                continue
            p = self.at(u)
            loaded = not self.city_at(p) and self.here(p, LAND)
            if loaded:
                to = MESSANA if ours else self.bridge() or CLUPEA
            elif i in self.strait:
                to = MESSANA
            elif p == NEW_CARTHAGE and self.waiting(NEW_CARTHAGE):
                to = MESSANA if ours else self.bridge() or CLUPEA
                self.board(u, self.waiting(NEW_CARTHAGE)[:3])
            else:
                to = CLUPEA
            if p != to:
                self.go(u, to)
        self.look()
        if not self.bridge():
            ready, hulls = self.waiting(CLUPEA), [u for u in self.fleet() if self.at(u) == CLUPEA]
            if len(hulls) >= 2 and len([u for u in ready if u["name"] != GUARD and self.fit(u)]) >= 2 * len(hulls) + 1:
                self.land(CLUPEA, *self.beach)
        else:
            self.cross(CLUPEA, self.bridge(), 12)
        if ours and self.city_at(RHEGIUM):
            self.cross(MESSANA, RHEGIUM)
        elif ours and len([u for u in self.waiting(MESSANA, False) if self.fit(u)]) >= 14:
            for _ in range(3):
                self.land(MESSANA, (106, 90), (108, 90))

    # Fighting.

    def sure(self, q, least=0.4):
        """Who stands beside the town and may well win, the surest first."""
        out = []
        for u in self.units:
            if self.apart(self.at(u), q) == 1 and self.fighter(u) and u["moves_left"] > 0 and self.foes_at(q):
                o = self.odds(u, q) or 0
                if o >= least:
                    out.append((o, u["index"]))
        return sorted(out, reverse=True)

    @why(lambda self, q, least=0.3: f"Enough good attackers stand beside {self.named(q)}.")
    def storm(self, q, least=0.3):
        fought, name = set(), self.foreign_city_at(q)["name"]
        while self.foes_at(q) and not self.over:
            o = [x for x in self.sure(q, least) if x[1] not in fought] or self.sure(q, 0.85)
            if not o:
                break
            fought.add(o[0][1])
            self.attack(self.unit(o[0][1]), q, sure=True)
            self.look()
        self.enter(q)
        self.storms.append(f"{name} {len(fought)}{'!' if self.city_at(q) else ''}")

    @why(lambda self, q: f"Wave after wave against {self.named(q)}: no single man beats it.")
    def assault(self, q):
        """Wave after wave, losses or not: for a town that no single man beats."""
        ids = [u["index"] for u in self.units if self.apart(self.at(u), q) == 1 and self.fighter(u) and u["moves_left"] >= self.parts
               and u["hp"] >= 0.6 * u["hp_most"]]
        name, n = self.foreign_city_at(q)["name"], 0
        for i in sorted(ids, key=lambda i: -self.strength(self.unit(i))):
            if not self.foes_at(q) or self.over:
                break
            self.attack(self.unit(i), q, sure=True)
            self.look()
            n += 1
        self.enter(q)
        self.storms.append(f"{name} assault {n}{'!' if self.city_at(q) else ''} left {len(self.foes_at(q))}")

    @why(lambda self, q: f"Nobody defends {self.named(q)} any more.")
    def enter(self, q):
        if not self.over and not self.foes_at(q) and self.foreign_city_at(q) \
                and any(self.apart(self.at(u), q) == 1 and u["moves_left"] > 0 and self.kind(u)["domain"] == LAND for u in self.units):
            self.goal = q
            self.walk_in(q)
            self.look()

    def chances(self):
        """Whoever stands beside a town with enough good attackers storms it, whatever the goal of the day."""
        for q in [SAGUNTUM, CIRTA, RUSCINO] + SICILY + ITALY + FEEDERS + [TEANUM, ROME]:
            if self.over or not self.due(q) or self.foreign_city_at(q)["owner"] == 5:
                continue
            foes = len(self.foes_at(q))
            if not foes:
                self.enter(q)
            elif len(self.sure(q)) >= (0.7 if self.state["turn"] == 1 else 0.9) * foes:
                self.storm(q, 0.25 if self.state["turn"] == 1 else 0.3)

    @why("The odds are good, and the way must be free.")
    def clearing(self, ids, least=0.75):
        for i in ids:
            for _ in range(3):
                u = self.unit(i)
                if not u or not self.fighter(u) or u["moves_left"] < self.parts * 2 // 3 or u["hp"] < 0.4 * u["hp_most"]:
                    break
                t = [(self.odds(u, q) or 0, q) for q in self.around(self.at(u))
                     if self.foes_at(q) and self.enemies_at(q) and not self.foreign_city_at(q) and self.terrain(q) != OCEAN]
                if not t or max(t)[0] < least:
                    break
                self.attack(u, max(t)[1])
                self.look()

    @why(lambda self, ids, q: f"To the army before {self.named(q)}.")
    def close_in(self, ids, q):
        """As near to the town as the day allows, on the strongest ground beside it."""
        near = self.nearness(q)
        fields = {}
        for i in ids:
            u = self.unit(i)
            if not u or u["moves_left"] <= 0:
                continue
            key = (self.at(u), u["moves_left"])
            if key not in fields:
                fields[key] = self.field(LAND, *key)[0]
            places = [x for x in fields[key] if x in near and not self.foes_at(x) and not self.foreign_city_at(x)]
            if places:
                to = min(places, key=lambda x: (near[x], -self.footing(x)))
                if to != self.at(u):
                    self.go(u, to)
        self.look()

    @why("The night is safer in a town of ours, and the hurt recover there.")
    def to_town(self, ids, reach=None):
        """To the nearest town of ours, if there is one in reach."""
        fields = {}
        for i in ids:
            u = self.unit(i)
            if not u or u["moves_left"] <= 0 or self.city_at(self.at(u)):
                continue
            key = (self.at(u), reach or u["moves_left"])
            if key not in fields:
                f = self.field(LAND, *key)[0]
                fields[key] = min((q for q in map(self.at, self.cities) if q in f), key=lambda q: f[q], default=None)
            if fields[key]:
                self.go(u, fields[key])
        self.look()

    def camp(self, name, ids, towns, men=8):
        """An army keeps one goal till it falls. It waits inside our town nearest to it until it is strong enough."""
        self.blocked = set()
        hurt = [i for i in ids if self.fighter(self.unit(i)) and self.unit(i)["hp"] < 0.5 * self.unit(i)["hp_most"]]
        self.to_town(hurt, 10 ** 6)
        ids = [i for i in ids if i not in hurt and self.unit(i)]
        self.clearing(ids)
        ids = [i for i in ids if self.unit(i)]
        towns = [q for q in towns if self.due(q)]
        if not ids or not towns:
            return
        mid = Counter(self.at(self.unit(i)) for i in ids).most_common(1)[0][0]
        far = {q: self.nearness(q).get(mid) for q in towns}
        far = {q: n for q, n in far.items() if n is not None}
        if not far:
            return
        old, turn = self.goals.get(name), self.state["turn"]
        if not old or old[0] not in far or turn - old[1] > 12 or min(far.values()) <= self.parts < far[old[0]]:
            old = self.goals[name] = (min(far, key=lambda q: far[q]), turn)
        q, near = old[0], self.nearness(old[0])
        need = max(men, len(self.foes_at(q)) + 1)
        ready = [i for i in ids if self.fighter(self.unit(i)) and self.fit(self.unit(i)) and near.get(self.at(self.unit(i)), 10 ** 6) <= 4 * self.parts]
        if len(ready) >= need:
            self.close_in(ids, q)
            self.clearing([i for i in ids if self.unit(i)])
            self.chances()
            if self.city_at(q):
                self.to_town(ids)
            else:
                self.to_town([i for i in ids if self.unit(i) and not self.guards(self.at(self.unit(i)))])
            return
        homes = [p for p in map(self.at, self.cities) if p in near]
        if homes and near[min(homes, key=lambda p: near[p])] > 14 * self.parts:
            self.close_in(ids, q)
        elif homes:
            front = min(homes, key=lambda p: near[p])
            for i in ids:
                u = self.unit(i)
                if u and self.at(u) != front and u["moves_left"] > 0:
                    with self.because(f"The army for {self.named(q)} gathers in {self.named(front)}."):
                        self.travel(u, front)
            self.look()

    @why("This town needs its guards.")
    def posts(self, zones):
        """Who is bound to a town overseas: the foot soldiers first, more where the enemy is near."""
        bound = set()
        free = [u for u in self.units if self.kind(u)["domain"] == LAND and self.kind(u)["attack"] > 0 and self.kind(u)["move"] > 0
                and self.zone(u) in zones]
        romans = [self.at(e) for e in self.state["seen_units"] if e["owner"] == 1]
        for c in sorted((c for c in self.cities if self.zone(c) in zones), key=lambda c: -c["size"]):
            q = self.at(c)
            f, _ = self.field(LAND, q, through=True)
            need = 7 if q == ROME else 3 if zones == ("italy",) else 2
            need += need < 7 and any(self.apart(e, q) <= 2 for e in romans)
            for u in sorted((u for u in free if u["index"] not in bound and self.at(u) in f),
                            key=lambda u: (f[self.at(u)] > 3 * self.parts, self.kind(u)["defense"] < 3, f[self.at(u)]))[:need]:
                bound.add(u["index"])
                if self.at(u) != q and u["moves_left"] > 0:
                    self.go(u, q)
        self.look()
        return bound

    def loose(self, zone, bound=()):
        return [u["index"] for u in self.units if u["index"] not in bound and self.zone(u) == zone and self.mover(u)]

    # The theatres.

    def spain(self):
        if self.state["turn"] == 1:
            for q in (CIRTA, SAGUNTUM):
                if self.foreign_city_at(q):
                    self.storm(q, 0.25)
        men = [self.unit(i) for i in self.loose("west") if self.fighter(self.unit(i))]
        first = [q for q in (SAGUNTUM, RUSCINO) if self.foreign_city_at(q)]
        if first and self.state["turn"] < 12:
            for q in first:
                self.close_in([u["index"] for u in men if self.unit(u["index"]) and self.apart(self.at(u), q) <= 9 and (q != RUSCINO or u["y"] <= 62)], q)
                self.chances()
            return
        self.alps([u["index"] for u in men if self.unit(u["index"])])
        c = self.city_at(CARTHAGE)
        for u in self.waiting(NEW_CARTHAGE, False):
            if c and self.act("airlift", unit=u["index"], to_city=c["index"]).get("ok"):
                break
        self.look()

    @why("Spain's soldiers gather and cross the mountains twenty at a time.")
    def alps(self, ids, size=20):
        """Hannibal's way: Spain's soldiers gather in Ruscino and cross the mountains twenty at a time, never fewer."""
        self.blocked = set()
        self.wave = {i for i in self.wave if i in ids}
        if len(self.wave) < (1 if "waves" in self.without else 6):
            self.wave = set()
        late = self.state["turn"] > 150
        home = [i for i in ids if i not in self.wave and not (self.at(self.unit(i)) == NEW_CARTHAGE and self.airmen(i))]
        there = [i for i in home if self.apart(self.at(self.unit(i)), RUSCINO) <= 1 and self.fit(self.unit(i))]
        if len(there) >= (1 if "waves" in self.without else size) and not self.wave and not late:
            self.wave = set(there)
            self.note(f"  a wave of {len(there)} leaves Ruscino")
        self.clearing(self.wave)
        if self.wave:
            goal = next((q for q in ((80, 24), (82, 34), (87, 25), (76, 32)) if self.due(q)), None)
            if goal:
                self.close_in([i for i in self.wave if self.unit(i)], goal)
        self.clearing([i for i in home if self.unit(i)])
        for i in home:
            u = self.unit(i)
            if u and i not in self.wave and self.at(u) != RUSCINO and u["moves_left"] > 0:
                self.travel(u, RUSCINO if self.city_at(RUSCINO) else SAGUNTUM)
        self.look()

    def airmen(self, i):
        """The first six in New Carthage stay for the crossing to Carthage, one a day."""
        return i in [u["index"] for u in self.waiting(NEW_CARTHAGE, False)[:6]]

    @why("To the port from which the ships leave for Sicily.")
    def africa(self):
        men = [self.unit(i) for i in self.loose("africa")]
        foe = self.foreign_city_at(CIRTA)
        if foe:
            near = [u["index"] for u in men if self.apart(self.at(u), CIRTA) <= (3 if self.state["turn"] < 4 else 30) and self.fighter(u)]
            if near:
                self.close_in(near, CIRTA)
                self.chances()
        guards = len(self.guards(CIRTA)) if self.city_at(CIRTA) else 3
        for u in men:
            u = self.unit(u["index"])
            if not u or u["moves_left"] <= 0 or foe and self.fighter(u) and self.state["turn"] >= 4:
                continue
            to = CLUPEA
            if u["name"] == GUARD and u["x"] <= 72 and guards < 3:
                to, guards = CIRTA, guards + 1
            if self.at(u) != to:
                self.go(u, to)
        self.look()

    def sicily(self):
        bound = self.posts(("sicily",))
        ids = self.loose("sicily", bound)
        towns = [q for q in SICILY if self.due(q)]
        if towns:
            self.camp("sicily", ids, towns, 5)
        elif self.city_at(MESSANA):
            for i in ids:
                u = self.unit(i)
                if u and self.at(u) != MESSANA and u["moves_left"] > 0:
                    self.go(u, MESSANA)
            self.look()

    def italy(self):
        bound = self.posts(("italy",))
        ids = self.thin(self.loose("italy", bound))
        points = [q for q in ITALY if self.due(q)]
        turn = self.state["turn"]
        south = [i for i in ids if self.unit(i)["y"] > 50]
        north = [i for i in ids if i not in south]
        fighters = [i for i in ids if self.fighter(self.unit(i)) and self.fit(self.unit(i))]
        rome = self.due(ROME) and self.city_at((96, 48)) and turn >= 60 and \
            (len(points) <= 2 and turn < 190 and len(fighters) >= 25 or len(fighters) >= 80)
        if rome:
            self.last_storm(ids, fighters)
            return
        feeders = [q for q in FEEDERS if self.due(q)] if len(points) <= 4 else []
        heights = [TEANUM] if self.due(TEANUM) and self.city_at(ROME) else []
        if heights and len(fighters) >= 30:
            self.close_in(fighters, TEANUM)
            if len([1 for i in fighters if self.unit(i) and self.apart(self.at(self.unit(i)), TEANUM) == 1]) >= 24:
                self.assault(TEANUM)
            return
        lower = [q for q in points if q[1] > 50]
        upper = [q for q in points if q[1] <= 50] + feeders
        if south:
            self.camp("south", south, lower or upper)
        if north:
            self.camp("north", [i for i in north if self.unit(i)], upper or lower)

    @why("All gather for the storm on Rome.")
    def last_storm(self, ids, fighters):
        """Everybody gathers in Perusia; the guards go ahead to the road before Rome; then all attack on one day."""
        gather, before = (96, 48), (97, 57)
        self.blocked = set()
        there = [i for i in fighters if self.apart(self.at(self.unit(i)), gather) <= 1 or self.apart(self.at(self.unit(i)), ROME) <= 2]
        beside = [i for i in fighters if self.apart(self.at(self.unit(i)), ROME) == 1]
        self.goals["rome"] = self.goals.get("rome") if len(there) >= 30 else None
        if len(beside) >= 40:
            self.assault(ROME)
            self.to_town([i for i in ids if self.unit(i)])
            return
        if len(there) >= 55 or self.goals["rome"]:
            self.goals["rome"] = True
            guards = [i for i in ids if self.unit(i)["name"] == GUARD]
            for i in guards + (there if any(self.at(self.unit(i)) == before for i in guards) or not guards else []):
                u = self.unit(i)
                if u and self.at(u) != before and u["moves_left"] > 0:
                    self.go(u, before)
            self.look()
            beside = [i for i in fighters if self.unit(i) and self.apart(self.at(self.unit(i)), ROME) == 1 and self.unit(i)["moves_left"] >= self.parts]
            if len(beside) >= 45:
                self.assault(ROME)
            return
        for i in ids:
            u = self.unit(i)
            if u and self.at(u) != gather and u["moves_left"] > 0:
                self.travel(u, gather)
        self.look()

    @why("Too many guards here: half its shields go into new archers.")
    def thin(self, ids, each=16):
        """Too many guards do not storm a wall: the surplus gives half its shields to a town that makes archers."""
        guards = [i for i in ids if self.unit(i)["name"] == GUARD]
        gone = 0
        for i in guards[each:]:
            u = self.unit(i)
            c = self.city_at(self.at(u))
            if c and gone < 10 and c["building"] and c["building"]["name"] == ARCHER and c["shield_box"] < c["required"]:
                gone += bool(self.act("disband", unit=i).get("ok"))
                self.look()
        return [i for i in ids if self.unit(i)]

    def day(self):
        turn = self.state["turn"]
        self.blocked = set()
        self.chances()
        self.trade()
        self.yards()
        self.buying(60 if turn > 6 else 150)
        self.quiet()
        self.blocked = set()
        for part in (self.spain, self.africa, self.shipping, self.sicily, self.italy):
            if self.over:
                return
            part()
        self.chances()


PLAYER = Carthage
