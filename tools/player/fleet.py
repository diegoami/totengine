"""A landing: ships and men gather in a port, sail together, land beside the walls on one day and storm on the next.

Coast cities far behind the front are held by two or three soldiers. `Fleet.invade` takes the first of its targets that
way, and what follows goes on by land from there with `campaign`, fed by the ships.
"""
from purse import Purse
from skills import LAND, OCEAN, SEA


class Fleet(Purse):
    def ships(self):
        return [u for u in self.units if self.kind(u)["domain"] == SEA and self.kind(u)["hold"]]

    def invade(self, port, targets, ships=4, front="fleet"):
        """One day of it. The state of the front: `army` the men, `hulls` their ships, `phase`."""
        self.blocked, self.front = set(), front
        targets = [t for t in targets if self.foreign_city_at(t)]
        me = self.fronts.setdefault(front, {})
        me["army"] = {i for i in me.get("army", ()) if self.unit(i)}
        me["hulls"] = {i for i in me.get("hulls", ()) if self.unit(i)}
        if me.get("phase") == "ashore":
            if targets and me["army"]:
                self.campaign(targets, front, lambda u: u["index"] in me["army"])
                self.fronts[front]["army"] = {i for i in me["army"] if self.unit(i)} if self.fronts[front]["army"] else set()
            if not me["army"] or not targets:
                me.clear()
            return
        if not targets or not self.city_at(port):
            me.clear()
            return
        target = targets[0]
        if me.get("phase") != "sail":
            self.muster(port, target, ships, me)
        if me.get("phase") == "sail":
            self.sail(target, me)

    def anchorage_of(self, p, port):
        """Can a ship sail from the city to the port?"""
        if not any(self.terrain(q) == OCEAN for q in self.around(p)):
            return False
        key = (p, port)
        if key not in self.sea_ways:
            self.sea_ways[key] = p == port or bool(self.stages(p, port, 3))
        return self.sea_ways[key]

    sea_ways = {}

    def landings(self, ship, target):
        """(land, water) beside the city, the strongest ground first."""
        sea, _ = self.field(SEA, self.at(ship))
        out = []
        for s in self.around(target):
            if self.terrain(s) in (None, OCEAN) or self.foes_at(s) or self.foreign_city_at(s):
                continue
            for w in self.around(s):
                if self.terrain(w) == OCEAN and w in sea and not self.foes_at(w):
                    out.append((-self.footing(s), sea[w], s, w))
        return sorted(out)

    def muster(self, port, target, ships, me):
        me["phase"] = "muster"
        taken = self.elsewhere() | set(self.missions)
        for u in sorted(self.ships(), key=lambda u: self.apart(self.at(u), port)):
            if len(me["hulls"]) < ships and u["index"] not in taken:
                me["hulls"].add(u["index"])
        room = sum(self.kind(self.unit(i))["hold"] for i in me["hulls"])
        room = max(room, 2 * ships)
        cost, _ = self.field(LAND, port, through=True)
        shields = max(1, room // 4)
        for test, most in ((lambda u: self.striker(u) and self.strength(u) >= 6, room - shields), (self.shieldman, shields)):
            have = sum(test(self.unit(i)) for i in me["army"])
            able = [u for u in self.units if test(u) and u["index"] not in me["army"] | self.elsewhere() and cost.get(self.at(u), 10 ** 6) <= 12 * self.parts
                    and u["hp"] >= 0.7 * u["hp_most"]]
            able.sort(key=lambda u: (cost[self.at(u)] > 2 * self.parts, not u["veteran"], cost[self.at(u)]))
            for u in able[: max(0, most - have)]:
                me["army"].add(u["index"])
        for i in me["army"]:
            u = self.unit(i)
            self.orders_out.pop(i, None)
            if u and self.at(u) != port and u["moves_left"] > 0:
                self.travel(u, port)
        for i in me["hulls"]:
            u = self.unit(i)
            if u and self.at(u) != port:
                self.hug(u, port)
        self.commissions = {}
        missing = ships - len(me["hulls"])
        yards = [c for c in self.cities if self.anchorage_of(self.at(c), port) and self.alarm.get(self.at(c), 0) < 2]
        for c in sorted(yards, key=lambda c: (c["building"]["name"] != "Trireme", c["price"] or 999))[:max(missing, 0)]:
            self.commissions[self.at(c)] = "Trireme"
        men = [self.unit(i) for i in me["army"] if self.unit(i) and self.at(self.unit(i)) == port]
        hulls = [self.unit(i) for i in me["hulls"] if self.unit(i) and self.at(self.unit(i)) == port]
        self.note(f"{self.front}: {len(men)} of {len(me['army'])} men and {len(hulls)} of {ships} ships at {port} for {self.foreign_city_at(target)['name']}")
        if len(hulls) >= ships and len(men) >= 2 * ships:
            men.sort(key=lambda u: -self.strength(u) - 20 * (self.shield(u) >= 1.5))
            go = [u for u in men if self.shieldman(u)][:shields] + [u for u in men if self.striker(u)]
            go = go[: sum(self.kind(h)["hold"] for h in hulls)]
            odds = self.forecast([(u, self.parts) for u in go if self.striker(u)], target)
            self.note(f"  the fleet sails, {len(go)} men, {odds:.2f}")
            me["army"], me["phase"] = {u["index"] for u in go}, "sail"
            for h in hulls:
                self.hold_all(self.here(port, LAND), me["army"])
                break

    def hold_all(self, here, chosen):
        """Only the chosen sleep and are taken along."""
        for u in here:
            if u["index"] in chosen:
                self.embark(None, [u])
            elif u["orders"] == 3:
                self.act("wake", unit=u["index"])

    def voyage_together(self, ships, waters):
        """Each ship on a square of its own, as one enemy ship sinks all that lie on one; and nobody arrives before the others
        can arrive on the same day."""
        def plans(i):
            h = self.unit(i)
            self.moored = {self.at(self.unit(k)) for k in ships if k != i and self.unit(k) and self.terrain(self.at(self.unit(k))) == OCEAN}
            sea, _ = self.field(SEA, self.at(h))
            goals = sorted((w for w in waters if w in sea and w not in self.moored), key=lambda w: sea[w])
            found = ((self.stages(self.at(h), w, self.kind(h)["move"] // self.parts), w) for w in goals)
            return next(((p, w) for p, w in found if p), (None, None))
        there = lambda i: self.at(self.unit(i)) in waters
        ships = [i for i in ships if self.unit(i)]
        days = {i: 0 if there(i) else len(plans(i)[0] or [0] * 9) for i in ships}
        for i in sorted(ships, key=lambda i: days[i]):
            if there(i) or days[i] == 1 and max(days.values()) > 1:
                continue
            plan, goal = plans(i)
            if plan:
                way = self.way(SEA, self.at(self.unit(i)), plan[0])
                if way:
                    self.walk(self.unit(i), way)
                    self.look()
        self.moored = frozenset()

    def sail(self, target, me):
        hulls = [self.unit(i) for i in me["hulls"]]
        afloat = [u for u in map(self.unit, me["army"]) if u and self.terrain(self.at(u)) == OCEAN or u and any(self.at(u) == self.at(h) for h in hulls)]
        me["army"] = {u["index"] for u in afloat}
        if not hulls or not afloat:
            self.note("  the fleet is lost")
            me.clear()
            return
        lands = self.landings(hulls[0], target)
        if not lands:
            self.note("  nowhere to land")
            return
        ground, _, shore, _ = lands[0]
        waters = {w for g, _, s, w in lands if s == shore}
        self.voyage_together([h["index"] for h in hulls], waters)
        self.look()
        hulls = [self.unit(i) for i in me["hulls"] if self.unit(i)]
        there = [h for h in hulls if self.at(h) in waters]
        loaded = [h for h in hulls if self.cargo(h)]
        self.note(f"  fleet at {[self.at(h) for h in hulls]}, lands at {shore}")
        if loaded and all(self.at(h) in waters for h in loaded):
            men = [u for h in there for u in self.cargo(h) if u["index"] in me["army"]]
            men = list({u["index"]: u for u in men}.values())
            for u in sorted(men, key=lambda u: -self.shield(u)):
                self.act("wake", unit=u["index"])
                self.act("move", unit=u["index"], to=list(shore))
                self.look()
            ashore = [i for i in me["army"] if self.unit(i) and self.terrain(self.at(self.unit(i))) != OCEAN]
            self.note(f"  {len(ashore)} land at {shore}")
            if ashore:
                me["phase"], me["army"] = "ashore", set(ashore)
