"""Gold and Diplomats as an army: the points that decide on the last day are bought in the last days.

A city far from its capital costs little, (gold of its owner + 1000) / (distance + 3) x size, and half of that if it was
ours once. It comes with its garrison, and nobody has the time to take it back.
"""
from landwar import LandWar
from skills import LAND, OCEAN, SEA

COURTHOUSE = 7


class Purse(LandWar):
    def __init__(self, *a, **k):
        super().__init__(*a, **k)
        self.patience, self.halved, self.sent = {}, {}, {}
        self.missions = {}  # ship: the city its envoys sail to

    def guess(self, target):
        """What a city may cost before anybody has asked."""
        city = self.foreign_city_at(target)
        price = 75 * city["size"]
        if target in self.once and not self.halved.get(target):  # a city that was ours costs half
            self.halved[target] = True
            if self.prices.get(target, 10 ** 6) < 10 ** 5:
                self.prices[target] //= 2
        return self.prices.get(target) or int(price / 2 if target in self.once else price)

    def alms(self, spare):
        """Gold beyond what the envoys need buys soldiers where the points are in danger."""
        for c in sorted(self.cities, key=lambda c: -self.pressure(self.at(c))):
            gold, price = self.state["civ"]["gold"], c.get("price")
            if price and self.pressure(self.at(c)) >= 0.5 and price <= min(gold - spare, 200) and c["building"] and "unit_type" in c["building"]:
                self.act("buy", city=c["index"])

    def sue_for_peace(self, every=4):
        """Whoever is at war with us is asked for talks now and then."""
        for o in self.state["others"]:
            if o["relation"] in ("War", "CeaseFire") and (self.state["turn"] + o["civ"]) % every == 0:
                talk, old = iter((1, 2, 0)), self.on_question
                self.on_question = lambda q, old=old, talk=talk: {"answer": next(talk, 0)} if q["ask"] == "talks" else old(q)
                r = self.act("talk", civ=o["civ"])
                self.on_question = old
                self.look()
                now = next((x["relation"] for x in self.state["others"] if x["civ"] == o["civ"]), None)
                self.note(f"talks with {o['civ']}: {r.get('error') or now}")

    def shopping(self, targets=None):
        """The cities worth their price, the cheapest point first."""
        points = self.objectives()
        out = [t for t in (targets or points) if self.foreign_city_at(t) and self.prices.get(t, 0) < 10 ** 5
               and self.foreign_city_at(t)["owner"] not in self.plan.get("friends", ())]
        return sorted(out, key=lambda t: self.guess(t) / points.get(t, 0.6))

    def market(self, targets=None):
        """One day of the envoys, by land and by sea."""
        self.front = "market"
        purse = self.state["civ"]["gold"] - self.rule["reserve"]
        wares = [t for t in self.shopping(targets) if self.guess(t) <= purse]
        self.note(f"market: {purse} gold, " + ", ".join(f"{self.foreign_city_at(t)['name']} {self.guess(t)}{'' if t in self.prices else '?'}"
                                                     for t in self.shopping(targets)[:9]))
        self.errands([t for t in self.shopping(targets) if self.guess(t) <= max(purse, 300)])
        self.posts()
        self.voyages([t for t in wares if self.foreign_city_at(t)])

    def errands(self, wares, each=2, limits=None, first=()):
        """By land: every city we want has envoys of its own, who keep to it until it is ours, and then stay near."""
        self.sent = {i: t for i, t in self.sent.items() if self.unit(i) and self.foreign_city_at(t) and not self.bond(t)}
        ways, limits, wares = {}, limits or {}, list(first) + [t for t in wares if t not in first]
        for t in wares:
            ways[t], _ = self.field(LAND, t)  # as the road is today: a way that is closed is no way
        free = [u for u in self.units if self.envoy(u) and u["index"] not in self.sent and u["index"] not in self.reserved
                and u["orders"] != 3 and self.terrain(self.at(u)) != OCEAN]
        for turn in range(each):
            for t in wares:
                if sum(v == t for v in self.sent.values()) > turn or not free or turn and any(m[0] == t for m in self.missions.values()):
                    continue
                days = lambda u: ways[t].get(self.at(u), 10 ** 6) / self.kind(u)["move"]
                u = min(free, key=days)
                left = self.rule.get("last_day", 150) - self.state["turn"]
                if days(u) <= min(limits.get(t, self.rule.get("errand", 30)), left + 1):
                    self.sent[u["index"]] = t
                    free.remove(u)
                    self.note(f"  an envoy sets out from {self.at(u)} to {self.foreign_city_at(t)['name']}, {days(u):.0f} days")
        for i, t in list(self.sent.items()):  # the road was closed behind him
            u = self.unit(i)
            if u and t in ways and self.at(u) not in ways[t] and self.city_at(self.at(u)):
                self.sent.pop(i)
        self.dashing = set(self.sent)
        for i, t in list(self.sent.items()):
            u = self.unit(i)
            if not u or u["moves_left"] <= 0 or not self.foreign_city_at(t) or t not in ways:
                continue
            with self.because(f"An envoy on the way to buy {self.foreign_city_at(t)['name']}{' back' if t in self.once else ''}."):
                bought = self.bribe(t, u)
                if not bought:
                    self.steal_on(self.unit(i), t, ways[t])
            if not bought:
                u = self.unit(i)
                if u:
                    self.note(f"    envoy {i} for {t} is at {self.at(u)}, {ways[t].get(self.at(u), 999) / self.kind(u)['move']:.1f} days")

    reserved = frozenset()  # envoys who wait for a ship
    betray = False  # may cities of friends be bought?

    def bond(self, target):
        """The city belongs to a friend by now: to buy it would be war with him."""
        return not self.betray and super().bond(target)

    def posts(self):
        """Near every city that counts and may fall, but not in it, an envoy waits: it is bought back the next day."""
        points, need = self.objectives(), {}
        for c in self.cities:
            p = self.at(c)
            if not points.get(p) or self.alarm.get(p, 0) < 0.2 and p not in self.plan.get("posts", ()):
                continue
            cost, _ = self.field(LAND, p, through=True)
            near = [self.at(q) for q in self.cities if self.at(q) != p and cost.get(self.at(q), 10 ** 6) <= 12 * self.parts]
            if near:
                q = min(near, key=lambda q: cost[q] + 2 * self.parts * min(self.alarm.get(q, 0), 3))
                need[q] = min(need.get(q, 0) + (2 if points[p] >= 3 else 1), 3)
        free = [u for u in self.units if self.envoy(u) and u["index"] not in self.sent and u["index"] not in self.reserved
                and u["orders"] != 3 and self.terrain(self.at(u)) != OCEAN]
        self.envoy_lack = {}
        self.posted = set()
        for q in sorted(need, key=lambda q: -need[q]):
            cost, _ = self.field(LAND, q, through=True)
            for _ in range(need[q]):
                able = [u for u in free if cost.get(self.at(u), 10 ** 6) <= 24 * self.parts]
                if not able:
                    self.envoy_lack[q] = self.envoy_lack.get(q, 0) + 1
                    continue
                u = min(able, key=lambda u: cost[self.at(u)])
                free.remove(u)
                self.dashing.add(u["index"])
                self.posted.add(u["index"])
                if self.at(u) != q:
                    with self.because("Near a city that counts an envoy waits: if it falls, it is bought back at once."):
                        self.steal_on(u, q, cost)

    envoy_lack = {}

    shy = 1  # how near to a stranger's city an envoy does not like to sleep; friends send home who stands on their fields

    def steal_on(self, u, target, cost):
        """An envoy's day on the road: as near as can be, to sleep where no soldier of a stranger is near."""
        if not u or u["moves_left"] <= 0:
            return
        friends = {o["civ"] for o in self.state["others"] if o["relation"] in ("Peace", "Alliance")}
        soldiers = [self.at(e) for e in self.state["seen_units"] if self.kind(e)["attack"] and e["owner"] not in friends
                    and self.kind(e)["domain"] == LAND]
        reach, _ = self.field(LAND, self.at(u), u["moves_left"])
        strangers = [self.at(c) for c in self.state["seen_cities"]]

        # Who waits longer dares more.
        best, day = self.patience.get((u["index"], target), (10 ** 6, self.state["turn"]))
        if cost.get(self.at(u), 10 ** 6) < best:
            day = self.state["turn"]
            self.patience[u["index"], target] = (cost.get(self.at(u), 10 ** 6), day)
        waited = max(1, self.state["turn"] - day) * self.daring

        def worth(p):
            """Days still to go, and days worth waiting for a night without soldiers about."""
            if self.city_at(p):
                risk = -0.4 / waited
            else:
                near = [self.apart(p, e) for e in soldiers]
                risk = 1.5 * (min(near, default=9) <= 1) + 0.7 * (min(near, default=9) == 2) + 1.0 * any(
                    self.apart(p, q) <= self.shy for q in strangers) + 0.4 * self.on_road(p)
                risk /= waited
            return cost[p] / self.kind(u)["move"] + risk - 0.1 * self.footing(p)
        places = [p for p in reach if p in cost and not self.foes_at(p) and not self.foreign_city_at(p)]
        if places:
            self.go(u, min(places, key=worth))

    daring = 1  # how much less than usual an envoy minds soldiers about his camp

    def on_road(self, p):
        q = self.squares.get(p)
        return bool(q and q[5] & 0x30)

    # Shields into gold. A building that is finished can be sold for as much gold as it had shields, one a city and turn,
    # and costs nobody's keep; a soldier too many costs a shield each turn for ever.

    USEFUL = ("City Walls",)
    engines = 0          # how many attackers the workshops keep up, whatever the garrisons lack
    treasure = 10 ** 6   # what is above this is spent at once

    def workshops(self):
        if not self.rule.get("counting_house"):
            return super().workshops()
        gold = lambda: self.state["civ"]["gold"]
        building = lambda name: sum(bool(c["building"]) and c["building"]["name"] == name for c in self.cities)
        shield, attacker = self.rule.get("shield", "Infantry"), self.rule.get("attacker", "Catapult")
        envoys = sum(self.envoy(u) for u in self.units) + building("Diplomat")
        settlers = len(self.settlers()) + building("Settlers")
        engines = sum(self.strength(u) >= 6 and self.fighter(u) for u in self.units) + building(attacker)
        short = sum(max(n, 0) for (p, k), n in self.lack.items() if k == 1 and self.city_at(p))
        land = len(self.site_cache.get("sites") or [])
        names = {i["id"]: i for i in self.hello["improvements"]}
        for c in sorted(self.cities, key=lambda c: -self.pressure(self.at(c))):
            p, b, alarm = self.at(c), c["building"], self.alarm.get(self.at(c), 0)
            men = sum(self.shieldman(u) for u in self.here(p, LAND))
            barracks = any(i["name"] == "Barracks" for i in c["improvements"])
            now = b["name"] if b else None
            busy = {"Diplomat": envoys, "Settlers": settlers, attacker: engines}
            quota = {"Diplomat": self.envoys_wanted, "Settlers": min(self.colonies, land), attacker: self.engines + short}
            if self.commissions.get(p):
                name = self.commissions[p]
            elif men < self.establishment(p)[0]:
                name = shield
            elif now in quota and busy[now] <= quota[now]:
                name = now
            elif settlers < quota["Settlers"] and c["size"] >= 2 and alarm < 0.3 and (c["food"] >= 0 or c["size"] >= 4):
                name = "Settlers"
                settlers += 1
            elif engines < quota[attacker] and (barracks or alarm >= 0.5 or c["shields"] >= 3 or short > 2):
                name = attacker
                engines += 1
            elif envoys < quota["Diplomat"] and not barracks:
                name = "Diplomat"
                envoys += 1
            else:
                name = None  # wares
            unit = b and "unit_type" in b
            court = self.needs_court(c) and men >= 2 and p not in self.commissions
            if court and now != "Courthouse" and (not unit or c["shield_box"] <= 8):
                c = self.act("build", city=c["index"], improvement=COURTHOUSE).get("city") or c
            if court:
                price = c.get("price")
                if price and c["building"]["name"] == "Courthouse" and price <= min(gold() - 60, 200):
                    self.act("buy", city=c["index"])
                continue
            if name and now != name and (unit or not c["shield_box"]):
                for t in c["can_build"]["units"]:
                    if self.kinds[t]["name"] == name:
                        c = self.act("build", city=c["index"], unit_type=t).get("city") or c
                        break
            have = {i["name"] for i in c["improvements"]}
            if not name and (unit and c["shield_box"] <= 6 or not b or now in have):
                wares = [names[i] for i in c["can_build"]["improvements"] if i in names and not names[i].get("wonder")
                         and names[i]["name"] not in have and names[i]["name"] != "Palace"]
                if wares:
                    best = min(wares, key=lambda i: (i["name"] not in self.USEFUL, i["cost"]))
                    c = self.act("build", city=c["index"], improvement=best["id"]).get("city") or c
            price, b = c.get("price"), c["building"]
            if not price or not b or "unit_type" not in b:
                continue
            if gold() - price >= self.treasure and price <= 130 and (b["name"] != attacker or alarm >= 0.5 or self.objectives().get(p)) \
                    or self.commissions.get(p) and price <= min(gold() - 5, self.commission_price) \
                    or b["name"] == shield and men < self.establishment(p)[0] and (alarm >= 0.5 or men == 0) and price <= min(gold() - 5, 110) \
                    or b["name"] == "Settlers" and price <= min(gold() - 60, max(80, gold() // 5)) \
                    or b["name"] == "Diplomat" and envoys <= 3 and price <= min(gold() - 60, max(80, gold() // 4)):
                self.act("buy", city=c["index"])

    def needs_court(self, c):
        """Strangers' envoys buy cities too, cheap ones: a Courthouse makes a far one that counts dear."""
        capital = next((self.at(k) for k in self.cities if any(i["name"] == "Palace" for i in k["improvements"])), None)
        have = {i["name"] for i in c["improvements"]}
        return bool(self.rule.get("courts") and capital and "Courthouse" not in have and self.apart(self.at(c), capital) >= 8
                    and self.objectives().get(self.at(c)) and any(i == COURTHOUSE for i in c["can_build"]["improvements"]))

    def wares(self):
        """What was made to be sold is sold; walls stay where an enemy may come."""
        for c in list(self.cities):
            keep = {"Palace", "Barracks", "Temple"} | ({"Courthouse"} if self.rule.get("courts") and self.objectives().get(self.at(c)) else set()) | ({"City Walls"} if self.alarm.get(self.at(c), 0) >= 0.1 or self.objectives().get(self.at(c)) else set())
            out = [i for i in c["improvements"] if not i["wonder"] and i["name"] not in keep]
            if out and self.act("sell", city=c["index"], improvement=out[0]["id"]).get("ok"):
                self.sold = getattr(self, "sold", 0) + 1

    def thrift(self):
        """Men beyond the need of a quiet city go, the worst first; half their price goes into what is built there."""
        if not self.rule.get("counting_house"):
            return super().thrift()
        starving = {c["index"] for c in self.cities if c["support"]}
        for c in list(self.cities):
            p, keep = self.at(c), self.establishment(self.at(c))
            for test, most in ((self.shieldman, keep[0] + (self.alarm.get(p, 0) >= 0.3)), (self.striker, max(keep[1], 2) + 2)):
                here = [u for u in self.here(p, LAND) if test(u) and not self.precious(u) and u["index"] not in self.orders_out
                        and u["index"] not in self.elsewhere() and u["home_city"] in starving]
                extra = sum(test(u) for u in self.here(p, LAND)) - most
                here.sort(key=lambda u: self.shield(u) if test == self.shieldman else self.strength(u))
                for u in here[:max(0, min(extra, 1))]:
                    if self.strength(u) < 6:
                        self.act("disband", unit=u["index"])
                        self.dismissed = getattr(self, "dismissed", 0) + 1
                        self.look()

    def voyages(self, wares, ports=None, buy=True, due=None, early=()):
        """Ships take envoys to the water beside a city, or to the shore nearest to it."""
        for i, (target, water, shore) in list(self.missions.items()):
            ship = self.unit(i)
            if not ship or not self.foreign_city_at(target) or not any(self.envoy(u) for u in self.here(self.at(ship), LAND)):
                self.missions.pop(i)
        self.busy_ships = set(self.missions) | {i for f in self.fronts.values() for i in f.get("hulls", set()) | f.get("ship", set())}
        hulls = [u for u in self.units if self.kind(u)["domain"] == SEA and self.kind(u)["hold"] and u["index"] not in self.busy_ships]
        for ship in hulls:
            if not self.city_at(self.at(ship)) or ports and self.at(ship) not in ports:
                continue
            aboard = [u for u in self.here(self.at(ship), LAND) if self.envoy(u) and u["moves_left"] > 0 and u["index"] not in self.sent
                      and u["orders"] != 3][:2]
            if not aboard:
                continue
            sought = [m[0] for m in self.missions.values()]
            best = None
            for t in wares:
                if sought.count(t) >= (2 if self.objectives().get(t, 0) >= 3 and not ports else 1) or sum(v == t for v in self.sent.values()):
                    continue
                landing = self.landing_for(ship, t)
                plan = landing and self.stages(self.at(ship), landing[0], self.kind(ship)["move"] // self.parts)
                if plan and due and (len(plan) > due or self.bond(t) and len(plan) != due - (t in early)):
                    continue  # at a friend's city one arrives on the day, neither before nor after
                if plan:
                    worth = (len(plan) + 3 + 4 * sought.count(t)) * self.guess(t) / self.objectives().get(t, 0.6)
                    if best is None or worth < best[0]:
                        best = worth, t, landing, len(plan)
            if best:
                _, t, landing, days = best
                self.missions[ship["index"]] = (t, *landing)
                self.note(f"  {len(aboard)} envoys sail from {self.at(ship)} to {self.foreign_city_at(t)['name']}, {days} days")
                self.embark(ship, aboard)
        for i, (target, water, shore) in list(self.missions.items()):
            ship = self.unit(i)
            if self.at(ship) != water:
                if self.foes_at(water):
                    landing = self.landing_for(ship, target)
                    if not landing:
                        continue
                    water, shore = landing
                    self.missions[i] = (target, water, shore)
                self.hug(ship, water)
                self.look()
                ship = self.unit(i)
            if not ship or self.at(ship) != water:
                continue
            for u in [u for u in self.cargo(ship) if self.envoy(u)] if buy else []:
                self.act("wake", unit=u["index"])
                u = self.unit(u["index"])
                if self.apart(water, target) == 1:
                    if self.bribe(target, u):
                        break
                elif shore and u["moves_left"] > 0:
                    self.act("move", unit=u["index"], to=list(shore))
                    self.look()
                    if self.unit(u["index"]):
                        self.sent[u["index"]] = target
        # Envoys without an errand go where ships are.
        ports = [] if ports else [self.at(u) for u in hulls if self.city_at(self.at(u)) and u["index"] not in self.missions]
        for u in list(self.units):
            if self.envoy(u) and self.city_at(self.at(u)) and ports and self.at(u) not in ports and u["orders"] != 3 and u["moves_left"] > 0 \
                    and u["index"] not in self.sent and u["index"] not in self.posted:
                cost, _ = self.field(LAND, self.at(u))
                near = [p for p in ports if cost.get(p, 10 ** 6) <= 30 * self.parts]
                if near:
                    self.go(u, min(near, key=lambda p: cost[p]))
        # Too few ships for what is to be had: one more.
        if wares and len(self.ships_all()) < self.fleet_wanted and not self.commissions and self.state["civ"]["gold"] > 200:
            yards = [c for c in self.cities if self.alarm.get(self.at(c), 0) < 2 and any(self.terrain(q) == OCEAN for q in self.around(self.at(c)))
                     and "Trireme" in {self.kinds[t]["name"] for t in c["can_build"]["units"]}]
            if yards:
                c = min(yards, key=lambda c: (c["building"] is None or c["building"]["name"] != "Trireme", -sum(self.envoy(u) for u in self.here(self.at(c), LAND)),
                                              c["price"] or 999))
                self.commissions = {**self.commissions, self.at(c): "Trireme"}

    fleet_wanted = 0
    commission_price = 10 ** 6  # what is ordered waits until it costs no more than this
    posted = frozenset()

    def ships_all(self):
        return [u for u in self.units if self.kind(u)["domain"] == SEA and self.kind(u)["hold"]]

    def landing_for(self, ship, target):
        """(water, shore): beside the city from the water if it can be, else the shore with the shortest walk."""
        water = self.anchorage(ship, target)
        if water:
            return water, None
        sea, _ = self.field(SEA, self.at(ship))
        land, _ = self.field(LAND, target)
        best = None
        for s, d in land.items():
            if d > 6 * self.parts or self.foes_at(s) or self.foreign_city_at(s) or self.terrain(s) == OCEAN:
                continue
            for w in self.around(s):
                if self.terrain(w) == OCEAN and w in sea and not self.foes_at(w) and not self.foreign_shore(w):
                    cost = sea[w] / self.parts + 2 * d / self.parts - 0.5 * self.footing(s)
                    if best is None or cost < best[0]:
                        best = cost, w, s
        return best and best[1:]

    def anchorage(self, ship, target):
        """Water beside the city, the nearest by sea."""
        sea, _ = self.field(SEA, self.at(ship))
        goals = [p for p in self.around(target) if self.terrain(p) == OCEAN and p in sea and not self.foes_at(p)]
        return min(goals, key=lambda p: sea[p], default=None)

    def sell_out(self, days_left):
        """Buildings are gold. The walls stay up to the last day: a city without them falls the next."""
        for c in list(self.cities):
            keep = {"Palace"} | ({"City Walls", "Courthouse"} if days_left > 0 else set()) | ({"Temple"} if days_left > 1 else set())
            wares = [b for b in c["improvements"] if not b["wonder"] and b["name"] not in keep]
            if wares and self.act("sell", city=c["index"], improvement=wares[0]["id"]).get("ok"):
                self.note(f"{c['name']} sells its {wares[0]['name']}")
