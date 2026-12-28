"""The American Revolution as the British: the plan of `docs/play/independence/strategy.md`, which won by hand, as a program.

It knows what a person knows who has looked at the map and at his own army: where the towns with points lie, and the lessons of the
hand game. Of the scenario's events it uses nothing.
"""
from hannibal import Carthage
from purse import Purse
from skills import LAND, OCEAN, SEA

SCENARIO, CIV = "Scenario/INDEPEND/independ.scn", 6
HALIFAX, QUEBEC, MONTREAL, NEW_YORK, BOSTON = (91, 19), (64, 2), (54, 12), (53, 45), (68, 32)
PHILADELPHIA, CHARLESTOWN, SAVANNAH, WILMINGTON = (48, 50), (22, 98), (17, 101), (34, 88)
NEWPORT, HARTFORD, SPRINGFIELD, ALBANY, MANCHESTER, WYOMING = (68, 38), (59, 37), (60, 34), (54, 32), (57, 27), (43, 39)
YORK, BALTIMORE, YORKTOWN, RICHMOND, HILLSBORO, CAMDEN = (41, 49), (41, 55), (41, 67), (37, 67), (29, 79), (20, 88)
# On the way to them, without points of their own.
TRENTON, ALEXANDRIA, PETERSBURG, TICONDEROGA, NORFOLK = (51, 47), (39, 57), (38, 70), (55, 21), (43, 71)
UNIVERSITY, BANK, LIBRARY, MARKET, AQUEDUCT, CATHEDRAL, HARBOUR, COURTHOUSE = 12, 10, 6, 5, 9, 11, 30, 7
WALLS, BATTERY = 8, 28
SELL = (UNIVERSITY, BANK, LIBRARY, MARKET, CATHEDRAL, AQUEDUCT, HARBOUR, COURTHOUSE)    # barracks stay, and walls and batteries at the front
GUN, FOOT, CHEAP = "Artillery", "Regulars", "War Party"

# Each front: which ground belongs to it, and its towns in the order they are wanted.
FRONTS = {
    "middle": (lambda x, y: 36 <= x <= 62 and 37 <= y <= 74, [NEW_YORK, TRENTON, PHILADELPHIA, YORK, BALTIMORE, ALEXANDRIA, YORKTOWN, RICHMOND, PETERSBURG, HILLSBORO, WYOMING]),
    "boston": (lambda x, y: x >= 58 and 22 <= y <= 42, [BOSTON, NEWPORT, HARTFORD, SPRINGFIELD, MANCHESTER, ALBANY]),
    "north": (lambda x, y: x <= 70 and y <= 36 and not (x >= 58 and y >= 22), [TICONDEROGA, ALBANY, MANCHESTER, SPRINGFIELD, HARTFORD, WYOMING]),
    "south": (lambda x, y: y >= 76, [CHARLESTOWN, SAVANNAH, WILMINGTON, CAMDEN]),
}


class British(Purse):
    WATCH, STACK = (4, 3), 5    # guards of a town with three points, and of any near the enemy; men on one square in the open
    BOLD = (0.85, 0.7, 0.6)    # least chance of a sally, to set out for a town, to storm it
    MASONS = 10    # the turn from which towns with points get walls
    LONELY, KEEP, SHIFT, BAND = 0.2, 2, 16, 3    # see strikes, bombard, shipping, day
    HERO = True
    ROSTER = (3, 2)    # men in a town with three points, and with one
    rivers = True
    SOUTH = SAVANNAH    # where the southern fleet lands first
    TRIBES, SHIELDS = False, 14   # war parties are built instead of Regulars; so many good defenders are kept
    GUNS = 0                      # so many good defenders are kept before every town makes guns; 0: Regulars always
    MARCH = False                 # war parties march with the armies
    HOME = 99           # men without a task go home from the open when an enemy town is this near
    OVER = 0.7          # the battle for New York in the head: from here on the army crosses
    EARLY = 0.4         # odds for the storm of New York on the first two days
    NEVER_REST = False  # convoys go to Brooklyn until New York is ours
    CONVOYS = {BOSTON: 3, NEW_YORK: 3}    # guns that sail there together; Philadelphia from the sea did not pay on eight seeds
    CONVOY = 3    # guns that sail to Boston together
    CROSS, GROUP = 1, 3    # the day Brooklyn's army goes over to New York, and how many sleep on a square there

    def __init__(self, *a, **k):
        guards = {**{q: self.WATCH[0] for q in (NEW_YORK, BOSTON, PHILADELPHIA, CHARLESTOWN)}, QUEBEC: 2, MONTREAL: 2}
        plan = {"rules": {"shield": FOOT, "attacker": GUN, "stack": self.STACK, "guards": 1, "front": self.WATCH[1], "setout": self.BOLD[1], "storm": self.BOLD[2], "last": 0.05, "sally": self.BOLD[0],
                          "near": 4, "unknown": 2, "stay": 0.6, "roof": 0.1}, "guards": guards}
        super().__init__(*a, plan=plan, **k)
        self.route, self.storms, self.aims, self.since = {}, [], {}, {}
        self.drawn, self.links, self.nears, self.convoy = 0, {}, {}, 0
        self.posted, self.landed_at, self.goal_today = {}, {}, (0, None)

    nearness = Carthage.nearness

    def play(self):
        while not self.over:
            self.day()
            if not self.over:
                self.end_day()
        return self.over

    def points(self):
        return sum(n for q, n in self.objectives().items() if self.city_at(q))

    def end_day(self):
        self.settle_down()
        self.messages.clear()
        had = {self.at(c): c["name"] for c in self.cities}
        self.end_turn()
        for m in self.messages:
            if m.get("section") in ("ATTACKED", "CITYCAPTURE"):
                self.note("  * " + m["text"])
        if self.state["turn"] % 5 == 0:
            where = {}
            for u in self.units:
                if self.kind(u)["domain"] == LAND and self.kind(u)["cost"] > 1:
                    c = self.city_at(self.at(u))
                    k = c["name"][:9] if c else "sea" if self.terrain(self.at(u)) == OCEAN else str(self.at(u))
                    where[k] = where.get(k, 0) + 1
            self.note("  men: " + ", ".join(f"{k} {n}" for k, n in sorted(where.items(), key=lambda x: -x[1])))
        lost = [n for q, n in had.items() if not self.city_at(q)]
        self.note(f"== {self.state['turn']} points {self.points()} cities {len(self.cities)} gold {self.state['civ']['gold']} "
                  f"guns {sum(u['name'] == GUN for u in self.units)} units {len(self.units)}{' lost ' + ', '.join(lost) if lost else ''}")

    # What the odds did not know: batteries of ports, and towns that burn.

    def defence(self, d, p, attacker):
        strength = super().defence(d, p, attacker)
        if self.kind(attacker)["domain"] == SEA and self.foreign_city_at(p) and self.kind(d)["domain"] == LAND:
            strength *= 2
        return strength

    def expected(self, target):
        """What an unseen town is held by, as the hand game taught: militia, and Continentals in the great ones."""
        if self.foes_at(target) or target in self.known:
            return super().expected(target)
        great = self.objectives().get(target, 0) == 3
        kind = next(i for i, k in self.kinds.items() if k["name"] == ("Continentals" if great else "Militia"))
        hp = self.kinds[kind]["hp"] * 10
        return [{"type": kind, "name": self.kinds[kind]["name"], "hp": hp, "hp_most": hp, "veteran": False, "x": target[0], "y": target[1]}] * (3 if great else 1)

    def guards(self, p):
        """War parties and Tories stay, for each stops one attack; one good shield stays with them where three points are at stake."""
        want = self.rule["front"] if self.threatened(p) else self.rule["guards"]
        want = max(want, self.plan.get("guards", {}).get(p, 0))
        away = self.marching | self.elsewhere()
        here = [u for u in self.here(p, LAND) if self.fighter(u) and self.kind(u)["move"] > 0 and u["name"] != "C. Cornwallis" and u["index"] not in away]
        cheap = [u for u in here if u["name"] in (CHEAP, "Tories")]
        good = sorted((u for u in here if u not in cheap), key=lambda u: (u["name"] == GUN, -self.shield(u)))
        first = min(2, self.objectives().get(p, 0)) if self.threatened(p) else 0
        return (good[:first] + sorted(cheap, key=lambda u: -self.shield(u)) + good[first:])[:want]

    def spared(self, q):
        """A town without walls loses a citizen for each defender beaten and one to its conqueror: is it still there then?"""
        c = self.foreign_city_at(q)
        if c and q not in self.objectives():
            return True
        return bool(c) and (c["size"] >= 2 if c["walled"] else c["size"] >= max(1, len(self.foes_at(q))) + 1 + (len(self.foes_at(q)) > 0))

    # Gold and yards.

    def trade(self):
        foes = [self.at(e) for e in self.state["seen_units"] if e["owner"] in (0, 3, 5) and self.kind(e)["domain"] == LAND]
        for c in list(self.cities):
            have, p = {i["id"] for i in c["improvements"]}, self.at(c)
            quiet = p[0] >= 86 or self.state["turn"] < 12 and not any(self.apart(e, p) <= 9 for e in foes) and p[1] <= 14
            for i in SELL + ((WALLS,) if quiet else ()) + ((BATTERY,) if p in (HALIFAX, (91, 13)) else ()):
                if i in have and not (i == AQUEDUCT and c["size"] >= 8 or i == CATHEDRAL and c["size"] > 6 or i == HARBOUR and c["size"] > 6):
                    if self.act("sell", city=c["index"], improvement=i).get("ok"):
                        break
        self.look()

    def yard(self, c):
        """Guns come from towns with barracks, where they are veterans, and from the strong ones."""
        return any(i["name"] == "Barracks" for i in c["improvements"]) or c["shields"] >= 5

    def bare(self, c):
        """A town with points, beyond the first days, that has no walls yet."""
        return self.state["turn"] >= self.MASONS and self.objectives().get(self.at(c)) and not any(i["id"] == WALLS for i in c["improvements"]) \
            and WALLS in c["can_build"]["improvements"] and (self.at(c)[1] > 14 or self.state["turn"] > 30)

    def wanted(self, c):
        p, here = self.at(c), self.here(self.at(c), LAND)
        if self.bare(c) and len(here) >= 2:
            return "City Walls"
        need = {3: 4, 1: 2}.get(self.objectives().get(p, 0), 1)
        if len(here) < (2 if self.yard(c) else need) and c["shields"] >= c["support"]:
            return CHEAP
        if self.TRIBES:  # per shield nobody but a veteran gun beats more than a war party
            if any(i["name"] == "Barracks" for i in c["improvements"]):
                return GUN
            good = sum(self.shield(u) >= 2 for u in self.units if self.kind(u)["domain"] == LAND and self.kind(u)["move"] > 0)
            return FOOT if good < self.SHIELDS and c["shields"] - c["support"] >= 3 else CHEAP
        if self.GUNS and not self.yard(c) and c["shields"] - c["support"] >= 2:  # enough good defenders: guns from everybody
            return FOOT if sum(self.shield(u) >= 2 for u in self.units if self.kind(u)["domain"] == LAND and self.kind(u)["move"] > 0) < self.GUNS else GUN
        return GUN if self.yard(c) else FOOT if c["shields"] - c["support"] >= 2 else CHEAP

    def workshop(self):
        ids = {k["name"]: i for i, k in self.kinds.items()}
        for c in list(self.cities):
            want, b = self.wanted(c), c["building"]
            if b and (b["name"] == want or "unit_type" not in b and c["shield_box"] > 15):
                continue
            if want == "City Walls":
                self.act("build", city=c["index"], improvement=WALLS)
            elif ids[want] in c["can_build"]["units"]:
                self.act("build", city=c["index"], unit_type=ids[want])
        self.look()
        gold = lambda: self.state["civ"]["gold"]
        thin = lambda c: len(self.here(self.at(c), LAND)) < 2 and bool(self.objectives().get(self.at(c)))
        for c in sorted(self.cities, key=lambda c: (-(thin(c) and self.threatened(self.at(c))), -bool(self.bare(c)) * self.objectives().get(self.at(c), 0), -self.yard(c), -(c["shield_box"] or 0))):
            b = c["building"]
            if b and b["name"] == "City Walls" and c["price"] and c["price"] <= min(gold() - 10, 175):
                self.act("buy", city=c["index"])
                continue
            if not b or "unit_type" not in b or gold() < 25:
                continue
            want = b["unit_type"]
            if not c["shield_box"]:
                if thin(c) and b["name"] == CHEAP and (self.threatened(self.at(c)) or not self.here(self.at(c), LAND)) and c["price"] and c["price"] <= gold():
                    self.act("buy", city=c["index"])
                continue
            # The price grows with the square of what is missing, so a gun is paid in two days: up to a cheaper unit today, and then
            # the gun is ordered again. What was paid stays in the box.
            if c["price"] and c["price"] <= min(gold() - 10, 135 if gold() < 1200 else 270):
                self.act("buy", city=c["index"])
                continue
            for name in (FOOT, "Tories"):
                if name == b["name"] or ids[name] not in c["can_build"]["units"] or not c["shield_box"] < self.kinds[ids[name]]["cost"] * 10 < c["required"]:
                    continue
                r = self.act("build", city=c["index"], unit_type=ids[name]).get("city") or c
                if r["price"] and r["price"] <= min(gold() - 10, 135):
                    self.act("buy", city=c["index"])
                    break
            self.act("build", city=c["index"], unit_type=want)
        self.look()

    # Ships.

    def warships(self):
        return [u for u in self.units if self.kind(u)["domain"] == SEA and not self.kind(u)["hold"] and self.kind(u)["attack"] >= 3 and self.kind(u)["move"] > 5 * self.parts]

    def broadsides(self, least=0.85):
        """Warships look for enemies on one square, on the shore or at sea, that they surely beat; the fullest square first."""
        for u in self.warships():
            for _ in range(2):
                u = self.unit(u["index"])
                if not u or u["moves_left"] < self.parts or u["hp"] < 0.5 * u["hp_most"]:
                    break
                sea, _ = self.field(SEA, self.at(u), u["moves_left"] - self.parts)
                goals = []
                for q in {self.at(e) for e in self.state["seen_units"]}:
                    if self.foreign_city_at(q) or not self.enemies_at(q) or self.apart(q, self.at(u)) > 9:
                        continue
                    if min((self.chance(u, f, q, self.parts) for f in self.foes_at(q)), default=0) < least:
                        continue
                    spots = [s for s in self.around(q) if s in sea and (s == self.at(u) or self.terrain(s) == OCEAN and not self.foes_at(s))]
                    if spots:
                        goals.append((len(self.foes_at(q)), -min(sea[s] for s in spots), q, min(spots, key=lambda s: sea[s])))
                if not goals:
                    break
                _, _, q, s = max(goals)
                u = self.go(u, s)
                if not u or self.at(u) != s or u["moves_left"] < self.parts:
                    break
                self.attack(u, q, sure=True)
                self.look()
            u = self.unit(u["index"]) if u else None
            if u and u["moves_left"] > 0 and not self.city_at(self.at(u)):
                sea, _ = self.field(SEA, self.at(u))
                ports = [self.at(c) for c in self.cities if self.at(c) in sea]
                if ports:
                    self.go(u, min(ports, key=lambda p: sea[p]))

    def bombard(self, q):
        """The fleet fires before the storm; one warship in all is kept against landings."""
        for u in self.warships():
            u = self.unit(u["index"])
            if not u or len(self.warships()) <= self.KEEP or not self.foes_at(q) or u["hp"] < 0.6 * u["hp_most"] or self.kind(u)["attack"] < 5:
                continue
            sea, _ = self.field(SEA, self.at(u), max(u["moves_left"] - self.parts, 0))
            spots = [s for s in self.around(q) if s in sea and self.terrain(s) == OCEAN and not self.foes_at(s)]
            if spots:
                u = self.go(u, min(spots, key=lambda s: sea[s]))
                if u and self.apart(self.at(u), q) == 1 and u["moves_left"] >= self.parts:
                    self.attack(u, q, sure=True)
                    self.look()

    def aboard(self, ship):
        p = self.at(ship)
        return [] if self.city_at(p) else self.here(p, LAND)

    def beach(self, target, ship):
        """(land beside the town, water beside that land): strong ground first, and few of ours on it."""
        sea, _ = self.field(SEA, self.at(ship), ship["moves_left"])
        out = []
        for s in self.around(target):
            if self.terrain(s) in (None, OCEAN) or self.foes_at(s) or self.foreign_city_at(s) or self.city_at(s):
                continue
            for w in self.around(s):
                if self.terrain(w) == OCEAN and w in sea and not self.foes_at(w):
                    out.append((len(self.here(s, LAND)) >= self.GROUP, -self.footing(s), sea[w], s, w))
        return [(s, w) for _, _, _, s, w in sorted(out)]

    def ashore_with(self, ship, target):
        """The men of one ship go ashore beside the town, three to a square, the best shield first."""
        spots = self.beach(target, ship)
        if not spots:
            return False
        s, w = spots[0]
        ship = self.go(ship, w)
        self.look()
        if not ship or self.at(self.unit(ship["index"]) or ship) != w:
            return False
        for u in sorted((u for u in self.here(w, LAND) if u["name"] != "C. Cornwallis"), key=lambda u: -self.shield(u)):
            places = [q for q in self.around(w) if self.terrain(q) not in (None, OCEAN) and self.apart(q, target) == 1
                      and not self.foes_at(q) and not self.foreign_city_at(q)]
            places.sort(key=lambda q: (len(self.here(q, LAND)) >= self.GROUP, len(self.here(q, LAND)), q != s, -self.footing(q)))
            if places:
                self.act("wake", unit=u["index"])
                self.act("move", unit=u["index"], to=list(places[0]))
                self.look()
        return True

    def board(self, ship, men):
        ids = {m["index"] for m in men}
        for u in self.here(self.at(ship), LAND):
            if u["orders"] == 3 and u["index"] not in ids:
                self.act("wake", unit=u["index"])
        for m in men:
            if m["orders"] != 3:
                self.act("wake", unit=m["index"])
                self.act("sentry", unit=m["index"])

    def passengers(self, port):
        """Who may leave the port: guns first, one foot soldier to three guns; the guard stays."""
        keep = {u["index"] for u in self.guards(port)}
        men = [u for u in self.here(port, LAND) if u["index"] not in keep and self.fighter(u) and self.kind(u)["move"] > 0 and u["moves_left"] > 0
               and u["hp"] >= 0.6 * u["hp_most"] and self.kind(u)["cost"] > 1 and self.kind(u)["attack"] < 15]
        guns = [u for u in men if u["name"] == GUN]
        rest = sorted((u for u in men if u not in guns), key=lambda u: -self.shield(u))
        return rest[:1] + guns + rest[1:]

    def shipping(self):
        """Halifax feeds the war: to Boston's beach while Boston is theirs, then into the port nearest to the fighting."""
        self.route = {i: t for i, t in self.route.items() if self.unit(i)}
        for u in [u for u in self.units if self.kind(u)["domain"] == SEA and self.kind(u)["hold"] >= 3]:
            i, p = u["index"], self.at(u)
            men = self.aboard(u)
            if any(m["name"] == "C. Cornwallis" for m in men):
                if self.city_at(NEW_YORK):
                    self.sail_to(u, NEW_YORK)
                continue
            if men and self.route.get(i) == (57, 45):
                continue
            if men and self.route.get(i) == NEW_YORK and self.foreign_city_at(NEW_YORK) and self.state["turn"] > self.CROSS and self.NEVER_REST:
                self.to_brooklyn(u)
                continue
            if men:
                goal = self.route.get(i) or (NEW_YORK if self.foreign_city_at(NEW_YORK) else CHARLESTOWN if p[1] > 80 else NEW_YORK)
                if self.city_at(goal):
                    self.sail_to(u, goal)
                elif self.foreign_city_at(goal):
                    far = self.apart(p, goal)
                    if not self.ashore_with(u, goal) and far > 2 and self.unit(i):
                        beside = [w for w in self.around(goal) if self.terrain(w) == OCEAN]
                        sea, _ = self.field(SEA, p)
                        beside = [w for w in beside if w in sea and not self.foes_at(w)]
                        if beside:
                            self.sail_to(self.unit(i), min(beside, key=lambda w: sea[w]))
                continue
            self.route.pop(i, None)
            if p == HALIFAX:
                men = self.passengers(HALIFAX)
                goal = self.convoy_goal()
                hulls = [h for h in self.units if self.kind(h)["domain"] == SEA and self.kind(h)["hold"] >= 3 and self.at(h) == HALIFAX]
                need = self.CONVOYS.get(goal)
                if need and sum(g["name"] == GUN for g in men) >= need and len(hulls) >= 2:
                    self.convoy = self.state["turn"]  # all of them on one day
                if goal and men and (self.convoy == self.state["turn"] if need else len(men) >= 4):
                    men = men[: self.kind(u)["hold"]]
                    self.board(u, men)
                    self.route[i] = goal
                    self.landed_at[goal] = self.state["turn"]
                    self.note(f"  ship {i} sails for {goal} with {[m['name'] for m in men]}")
                    if goal == NEW_YORK:
                        self.to_brooklyn(u)
                    else:
                        self.sail_to(u, goal if self.city_at(goal) else {BOSTON: (70, 32), PHILADELPHIA: (47, 51)}[goal])
            elif p[1] < 80:
                self.sail_to(u, HALIFAX)

    def landed(self, q):
        return any(self.apart(self.at(u), q) <= 2 for u in self.units if u["name"] == GUN)

    def convoy_goal(self):
        """Boston from the sea, then Philadelphia from the Delaware; a town that threw one convoy back waits for the other's turn.
        One goal a day."""
        if self.goal_today[0] != self.state["turn"]:
            self.goal_today = (self.state["turn"], self.choose_convoy())
        q = self.goal_today[1]
        return q if q and (self.foreign_city_at(q) or self.city_at(q)) else None

    def choose_convoy(self):
        open_ = [q for q in self.CONVOYS if self.foreign_city_at(q)]
        if self.foreign_city_at(NEW_YORK):
            open_ = [NEW_YORK] if self.NEVER_REST else [q for q in open_ if q == BOSTON]
        return min(open_, key=lambda q: (self.landed_at.get(q, 0), q != BOSTON)) if open_ else self.needy()

    def needy(self):
        """The port nearest to the towns that are still wanted."""
        return next((q for q in (PHILADELPHIA, NEW_YORK, BOSTON) if self.city_at(q)), None)

    def sail_to(self, ship, goal):
        """A day's voyage; never to a square beside an enemy ship."""
        hostile = {q for e in self.state["seen_units"] if self.kind(e)["domain"] == SEA and self.kind(e)["attack"] >= 3 and self.enemies_at(self.at(e))
                   for q in [self.at(e)] + list(self.around(self.at(e)))}
        old, self.blocked = self.blocked, {q for q in hostile if not self.city_at(q) and q != goal}
        self.go(ship, goal)
        self.blocked = old
        self.look()

    # Cornwallis.

    def hero(self):
        return next((u for u in self.units if u["name"] == "C. Cornwallis"), None)

    def attack(self, u, p, sure=False):
        """He answers for the camp; he attacks only what cannot hurt him."""
        if u["name"] == "C. Cornwallis" and self.HERO and (u["hp"] < 20 or (self.odds(u, p) or 0) < 0.99 or self.foreign_city_at(p) and len(self.foes_at(p)) > 1):
            return False
        return super().attack(u, p, sure)

    def walk(self, u, way):
        """A town looks empty from afar: before the last step into it we look again."""
        for k, p in enumerate(way):
            if self.foreign_city_at(p):
                u = super().walk(u, way[:k]) if k else u
                self.look()
                u = u and self.unit(u["index"])
                if not u or self.apart(self.at(u), p) != 1 or self.foes_at(p):
                    return u
                return super().walk(u, way[k:])
        return super().walk(u, way)

    def spare_the_hero(self):
        """Hurt as he is he waits aboard a ship off Brooklyn, and goes ashore in New York when it is ours."""
        u = self.hero()
        if not u or not self.HERO or self.at(u) == (57, 45) or self.state["turn"] <= 2 and self.foreign_city_at(NEW_YORK):
            return  # on top of the camp he answers for all of them
        p = self.at(u)
        if self.terrain(p) == OCEAN and not self.city_at(p):
            if self.city_at(NEW_YORK) and self.apart(p, NEW_YORK) == 1:
                self.act("wake", unit=u["index"])
                self.act("move", unit=u["index"], to=list(NEW_YORK))
                self.look()
        elif not self.city_at(p) and self.foreign_city_at(NEW_YORK) and u["moves_left"] > 0:
            for s in self.units:
                q = self.at(s)
                if self.kind(s)["domain"] == SEA and self.kind(s)["hold"] >= 3 and self.apart(q, p) == 1 and self.terrain(q) == OCEAN \
                        and len(self.here(q, LAND)) < sum(self.kind(x)["hold"] for x in self.here(q, SEA)):
                    if self.act("move", unit=u["index"], to=list(q)).get("ok"):
                        self.act("sentry", unit=u["index"])
                        self.look()
                        break

    def groups(self, army):
        """Under Cornwallis, when he is well, the army camps on one square: he answers for all of them."""
        h = self.hero()
        if h and h["hp"] >= 0.5 * h["hp_most"] and any(u["index"] == h["index"] for u in army):
            rest = sorted((u for u in army if u["index"] != h["index"]), key=lambda u: -self.strength(u))
            return [[h] + rest[:9]] + ([rest[9:]] if rest[9:] else [])
        return super().groups(army)

    def homeward(self):
        """Evening: whoever has no task and stands in the open goes to the nearest town of ours; if none can be reached at all,
        away from the enemy's towns, onto the strongest ground."""
        self.blocked = set()
        busy = self.marching_all() | set(self.posted)
        camp = {(57, 45)} if self.foreign_city_at(NEW_YORK) else set()
        theirs = [self.at(c) for c in self.state["seen_cities"] if c["owner"] in (3, 5)]
        for u in list(self.units):
            u, p = self.unit(u["index"]), self.at(u)
            if not u or u["index"] in busy or not self.fighter(u) or self.kind(u)["domain"] != LAND or u["moves_left"] <= 0 or self.kind(u)["move"] <= 0 \
                    or self.city_at(p) or p in camp or self.terrain(p) == OCEAN or u["name"] in ("C. Cornwallis", "Home Forces") or self.kind(u)["cost"] <= 1:
                continue
            danger = min((self.apart(q, p) for q in theirs), default=99)
            if danger > self.HOME:
                continue
            way, _ = self.field(LAND, p, 12 * self.parts)
            homes = [self.at(c) for c in self.cities if self.at(c) in way]
            if homes:
                self.go(u, min(homes, key=lambda q: way[q]))
            elif danger <= 2:
                reach, _ = self.field(LAND, p, u["moves_left"])
                spots = [q for q in reach if not self.foes_at(q) and not self.foreign_city_at(q)]
                if spots:
                    self.go(u, max(spots, key=lambda q: (min(min(self.apart(t, q) for t in theirs), 3), self.footing(q), -reach[q])))
        self.look()

    # The roster.

    def roster(self):
        """Every town with points has its number of men, or men on the way to it: the nearest who are not needed elsewhere,
        war parties first, for they are quick and cheap."""
        self.posted = {i: q for i, q in self.posted.items() if self.unit(i) and self.city_at(q) and self.at(self.unit(i)) != q}
        points = self.objectives()
        towns = sorted((c for c in self.cities if points.get(self.at(c))), key=lambda c: -points[self.at(c)])
        inside = {self.at(c): [u for u in self.here(self.at(c), LAND) if self.fighter(u) and u["index"] not in self.marching_all()] for c in self.cities}
        need = lambda q: self.ROSTER[0] if points.get(q, 0) == 3 else self.ROSTER[1]
        spare = [u for u in self.units if self.fighter(u) and self.kind(u)["move"] > 0 and u["index"] not in self.posted and u["index"] not in self.marching_all()
                 and u["name"] != "C. Cornwallis" and self.terrain(self.at(u)) != OCEAN and u["hp"] >= 0.4 * u["hp_most"]
                 and (not self.city_at(self.at(u)) or len(inside.get(self.at(u), ())) > need(self.at(u)) * bool(points.get(self.at(u))) + (not points.get(self.at(u))) * 0)]
        for c in towns:
            q = self.at(c)
            short = need(q) - len(inside[q]) - sum(t == q for t in self.posted.values())
            if short <= 0:
                continue
            near = self.nearness(q)
            days = lambda u: near.get(self.at(u), 10 ** 6) / self.parts * (0.5 if u["name"] == CHEAP else 1)
            for u in sorted(spare, key=lambda u: (days(u) + (3 if u["name"] == GUN else 0)))[:short]:
                if days(u) > 9:
                    break
                home = self.at(u)
                if self.city_at(home) and points.get(home) and len(inside.get(home, ())) <= need(home):
                    continue
                if home in inside:
                    inside[home] = [x for x in inside[home] if x["index"] != u["index"]]
                self.posted[u["index"]] = q
                spare.remove(u)
        self.blocked = set()
        for i, q in list(self.posted.items()):
            u = self.unit(i)
            if u and u["moves_left"] > 0:
                self.go(u, q)
        self.look()

    def marching_all(self):
        return {i for f in self.fronts.values() for i in f.get("army", ())}

    # Land.

    def opening(self):
        """The ships shoot what stands outside. The army gathers in Brooklyn, where the Americans break on it, and crosses together."""
        turn, camp = self.state["turn"], (57, 45)
        self.broadsides(0.9)
        self.spare_the_hero()
        for u in [u for u in self.units if self.kind(u)["domain"] == SEA and self.kind(u)["hold"] >= 3 and self.aboard(u)]:
            u = self.unit(u["index"])
            if not u:
                continue
            if u["y"] > 80:
                self.route[u["index"]] = self.SOUTH if self.foreign_city_at(self.SOUTH) else CHARLESTOWN
            elif self.foreign_city_at(NEW_YORK) and turn < self.CROSS and self.apart(self.at(u), camp) < 8:
                self.route[u["index"]] = camp
                waters = [w for w in self.around(camp) if self.terrain(w) == OCEAN and not self.foes_at(w)]
                sea, _ = self.field(SEA, self.at(u))
                waters = [w for w in waters if w in sea]
                if waters:
                    w = min(waters, key=lambda w: sea[w])
                    self.go(u, w)
                    self.look()
                    for m in self.here(w, LAND):
                        self.act("wake", unit=m["index"])
                        self.act("move", unit=m["index"], to=list(camp))
                    self.look()
            elif self.foreign_city_at(NEW_YORK):
                self.route[u["index"]] = NEW_YORK
        if self.foreign_city_at(NEW_YORK) and turn >= self.CROSS:
            self.over_the_river(camp)

    def to_brooklyn(self, ship):
        """Beside the camp, whoever is aboard goes ashore into it; from afar, a day's voyage nearer."""
        camp, i = (57, 45), ship["index"]
        sea, _ = self.field(SEA, self.at(ship))
        waters = [w for w in self.around(camp) if w in sea and self.terrain(w) == OCEAN and not self.foes_at(w)]
        if waters:
            self.sail_to(ship, min(waters, key=lambda w: sea[w]))
        ship = self.unit(i)
        if ship and self.apart(self.at(ship), camp) <= 1 and not self.foes_at(camp):
            for m in self.aboard(ship):
                if m["name"] != "C. Cornwallis":
                    self.act("wake", unit=m["index"])
                    self.act("move", unit=m["index"], to=list(camp))
            self.look()

    def over_the_river(self, camp):
        """The army stays in one camp under Cornwallis until the battle for New York, played in the head, is won often enough;
        then all of it crosses and storms on the same day. Beside the town a night kills everybody who stands there."""
        men = [u for u in self.units if self.kind(u)["domain"] == LAND and self.apart(self.at(u), camp) <= 1 and self.fighter(u) and self.kind(u)["cost"] > 1
               and u["name"] != "C. Cornwallis" and u["hp"] >= 0.6 * u["hp_most"] and u["moves_left"] > 0 and self.apart(self.at(u), NEW_YORK) > 1]
        beside = [s for s in self.around(NEW_YORK) if self.terrain(s) not in (None, OCEAN) and not self.foes_at(s)]
        steps = {}
        for u in men:
            f, _ = self.field(LAND, self.at(u), u["moves_left"])
            near = [s for s in beside if s in f and f[s] < u["moves_left"]]
            if near:
                steps[u["index"]] = min(near, key=lambda s: f[s])
        scout = next((u for u in men if u["index"] in steps and u["name"] in ("Tories", CHEAP)), None)
        if scout and not self.foes_at(NEW_YORK):
            self.go(scout, steps.pop(scout["index"]))
            self.look()
        army = [(u, u["moves_left"] - self.field(LAND, self.at(u), u["moves_left"])[0][steps[u["index"]]]) for u in men if u["index"] in steps]
        army += [(u, u["moves_left"]) for u in self.units if self.kind(u)["domain"] == LAND and self.apart(self.at(u), NEW_YORK) == 1 and u["moves_left"] > 0
                 and self.fighter(u) and self.terrain(self.at(u)) != OCEAN and u["name"] != "C. Cornwallis"]
        if not army:
            return
        sure = self.forecast(army, NEW_YORK)
        self.note(f"  over the river: {len(army)} men against {len(self.expected(NEW_YORK))}: {sure:.2f}")
        if sure >= self.OVER:
            for u, _ in army:
                if u["index"] in steps and self.unit(u["index"]):
                    self.go(self.unit(u["index"]), steps[u["index"]])
            self.look()

    def strikes(self):
        """Sieges: beside a town the battles are played in the head first; guns begin, and whoever has a move left walks in."""
        for q in sorted((self.at(c) for c in self.state["seen_cities"] if c["owner"] in (3, 5)), key=lambda q: -self.objectives().get(q, 0)):
            for _ in range(2):
                c = self.foreign_city_at(q)
                if self.over or not c:
                    break
                if not self.foes_at(q):
                    if any(self.apart(self.at(u), q) <= 3 and u["moves_left"] for u in self.units if self.kind(u)["domain"] == LAND) and \
                            (c["size"] >= 2 or q not in self.objectives()):
                        self.goal = q
                        self.walk_in(q)
                        self.look()
                    break
                men = [u for u in self.units if self.kind(u)["domain"] == LAND and self.apart(self.at(u), q) == 1 and self.terrain(self.at(u)) != OCEAN
                       and u["moves_left"] > 0 and self.kind(u)["attack"] > 0]
                if not men or q in self.objectives() and not self.spared(q):
                    break
                if len(men) >= 3:
                    self.bombard(q)
                    if self.over or not self.foes_at(q):
                        continue
                odds = self.forecast([(u, u["moves_left"]) for u in men], q)
                self.note(f"  {len(men)} beside {c['name']}, {len(self.foes_at(q))} in it: {odds:.2f}")
                # Men who came by sea and have no town behind them fare worse by waiting for the night.
                lonely = self.state["turn"] <= 6 and not any(self.nearness(q).get(self.at(t), 10 ** 6) <= 5 * self.parts for t in self.cities)
                early = q == NEW_YORK and self.state["turn"] <= 2  # every night there more men walk in
                if odds < (self.EARLY if early else self.LONELY if lonely and q != NEW_YORK else self.rule["storm"]):
                    break
                for u in sorted(men, key=lambda u: (-self.strength(u) * min(u["moves_left"], self.parts), u["name"] == "C. Cornwallis")):
                    u = self.unit(u["index"])
                    if not u or not self.foes_at(q) or self.over:
                        continue
                    if u["name"] == "C. Cornwallis" and (self.odds(u, q) or 0) < 0.9:
                        continue
                    self.attack(u, q, sure=True)
                    self.look()
                self.storms.append(c["name"])

    def worthwhile(self, name, towns, belongs):
        """The towns in the order of what they bring for the way there, those first that the army can take as it is."""
        men = [u for u in self.units if belongs(u) and self.fighter(u) and self.strength(u) >= 3 and self.terrain(self.at(u)) != OCEAN]
        army = self.fronts.get(name, {}).get("army", set())
        old = self.aims.get(name)
        if old in towns and any(self.unit(i) for i in army) and self.state["turn"] - self.since.get(name, 0) < 12:
            near = self.nearness(old)
            hope = self.forecast([(self.unit(i), self.parts) for i in army if self.unit(i) and self.strength(self.unit(i)) >= 3
                                  and near.get(self.at(self.unit(i)), 10 ** 6) <= 14 * self.parts], old)
            if hope >= 0.4:
                return [old] + [q for q in towns if q != old]
            self.fronts[name]["army"] = set()  # a siege without hope is given up
        if not men or not towns:
            return towns
        free = [u for u in men if u["index"] not in {g["index"] for c in self.cities for g in self.guards(self.at(c))}]
        rank = {}
        for q in towns:
            near = self.nearness(q)
            able = [u for u in free if near.get(self.at(u), 10 ** 6) <= 14 * self.parts]
            days = min((near[self.at(u)] / self.parts for u in able), default=99)
            sure = self.forecast([(u, self.parts) for u in able], q) if able else 0
            if sure < 0.3:
                rank[q] = (False, 0)
                continue
            rank[q] = (sure >= 0.8, sure * (self.objectives().get(q, 0) + 0.3) / (days + 4))
        out = sorted(towns, key=lambda q: rank[q], reverse=True)
        if out[0] != old:
            self.aims[name], self.since[name] = out[0], self.state["turn"]
        return out

    def day(self):
        turn = self.state["turn"]
        self.blocked = set()
        if turn <= 2 or self.foreign_city_at(NEW_YORK) and (turn <= 12 or self.NEVER_REST):
            self.opening()
        self.spare_the_hero()
        self.strikes()
        self.broadsides()
        self.sally()
        self.raid()
        self.trade()
        self.workshop()
        self.shipping()
        self.look()
        self.roster()
        wanted = {name: [q for q in towns if self.foreign_city_at(q) and (self.spared(q) or not self.foes_at(q) and self.foreign_city_at(q)["size"] > 2)]
                  for name, (_, towns) in FRONTS.items()}
        idle = [FRONTS[name][0] for name in ("boston", "north") if not any(q in self.objectives() for q in wanted[name])]
        for name, (ground, towns) in FRONTS.items():
            if self.over:
                return
            if ground in idle:  # its war is over: the men go to the middle
                self.fronts.pop(name, None)
                continue
            grounds = [ground] + (idle if name == "middle" else [])
            belongs = lambda u, gs=grounds: any(g(u["x"], u["y"]) for g in gs) and (u["name"] != CHEAP or self.MARCH) and u["index"] not in self.posted and u["name"] != "Home Forces" and self.kind(u)["move"] > 0
            left = wanted[name]
            bound = {g["index"] for c in self.cities for g in self.guards(self.at(c))}
            free = [u for u in self.units if belongs(u) and u["index"] not in bound and self.fighter(u) and self.strength(u) >= 3]
            if len(free) < self.BAND and not self.fronts.get(name, {}).get("army"):
                left = []  # nobody sets out alone
            if name == "middle" and turn <= 12 and self.foreign_city_at(NEW_YORK):
                continue  # they wait in Brooklyn
            self.campaign(self.worthwhile(name, left, belongs), name, belongs)
        self.blocked = set()
        for u in list(self.units):  # Nova Scotia's men gather where the ships are
            if u["x"] >= 86 and self.fighter(u) and self.city_at(self.at(u)) and self.at(u) != HALIFAX and u["moves_left"] > 0 \
                    and u["index"] not in {g["index"] for g in self.guards(self.at(u))}:
                self.go(u, HALIFAX)
        self.strikes()
        if self.HOME:
            self.homeward()
        self.quiet()


PLAYER = British
