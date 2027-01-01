"""The Fall of Rome as the West Romans: the plan of `docs/play/rome/strategy.md` as orders for the skills.

The realm is long, old and rich; its soldiers beat nobody. Its buildings become gold, its workshops make Diplomats, and
what the Huns and Vandals take today is bought back tomorrow with their garrison in it.
"""
from purse import Purse
from skills import LAND, OCEAN, SEA

SCENARIO, CIV = "FallRome/ROMFALL.scn", 1
LONDINIUM, EBURACUM, GESORIACUM = (24, 38), (22, 28), (29, 45)
DUROCORTORUM = (34, 52)
ROMA, SYRACUSAE, CARTHAGO, ARELATE = (47, 79), (47, 93), (38, 96), (33, 71)
BYZANTINES, HUNS = 6, 7
LAST = 110  # the last turn we move in; the count is taken when turn 111 begins
EAST = [(58, 72), (55, 69), (52, 66), (49, 57), (60, 62), (47, 65), (50, 70)]  # from here envoys leave for the Huns
INFANTRY, ASSASSIN = "WRE Roman Inf.", "Assassin"
# The buildings that go, the dearest to keep first; the figures are their numbers in the rules.
CARAVAN, MINING, IRRIGATION, SHIPYARD, WATER, AMPHI, CHURCH, LIBRARY, GRANARY, COAST, BARRACKS, MARKET, AQUEDUCT, TEMPLE = (
    25, 15, 24, 34, 23, 14, 11, 6, 3, 28, 2, 5, 9, 4)
HARBOR, COURTHOUSE, FORUM, WALLS = 30, 7, 10, 8
LATE = (MARKET, HARBOR, FORUM, AQUEDUCT, AMPHI, COURTHOUSE, TEMPLE)  # in the last days these go too, and the walls on the very last
GOING = (CARAVAN, MINING, IRRIGATION, SHIPYARD, WATER, AMPHI, CHURCH, LIBRARY, GRANARY, COAST, BARRACKS, MARKET, AQUEDUCT, TEMPLE)


class Rome(Purse):
    def __init__(self, *a, **k):
        super().__init__(*a, plan={"rules": {
            "bribe": 700, "reserve": 100, "honest": True, "tribute": 600, "strong": 4, "striker": 5, "march": 7, "shield": INFANTRY,
            "attacker": ASSASSIN, "sally": 0.85, "precious": ("Pope Leo I", "WRE Roman Emperor", "WRE General"), "errand": 6,
            "steps": True}}, **k)  # a dear unit is paid in steps: built anew after it was paid for on the same day
        self.wanted, self.lurking = {}, {}

    def play(self):
        while not self.over:
            self.turn()
            if not self.over:
                self.end_turn()
        return self.over

    # What each city should have.

    def establishment(self, p):
        return self.wanted.get(p, (1, 0))

    def appraise(self):
        points = self.objectives()
        self.wanted = {}
        for c in self.cities:
            p = self.at(c)
            alarm, worth = self.danger(p), points.get(p, 0)
            men = min(3 + int(alarm * 0.7 + 0.5), 6) if worth >= 3 else min(2 + int(alarm * 0.4 + 0.5), 4) if worth or p == GESORIACUM else 1 + (alarm >= 1)
            self.wanted[p] = (men, 1 if worth >= 3 and self.state["turn"] > 3 else 0)

    # Money.

    def sell_idle(self, days):
        """A building whose upkeep a poor realm does not earn, one a city and turn; on the last day everything."""
        for c in list(self.cities):
            have = {b["id"] for b in c["improvements"]}
            for i in GOING + (LATE if days <= 5 else ()) + ((WALLS,) if days <= 0 else ()):
                if i not in have:
                    continue
                kept = i == MARKET and c["tax"] >= 10 and days > 12 or i == AQUEDUCT and c["size"] >= 7 or i == WATER and c["size"] >= 15 \
                    or i == COAST and self.at(c) in (ROMA, SYRACUSAE, CARTHAGO) or i == AMPHI and c["size"] > 6 or i == TEMPLE and c["size"] > 3
                if kept and days > 5:
                    continue
                why = "The end is near: only its gold still counts." if days <= 5 else "It costs more than it brings here, and its gold buys cities."
                with self.because(why):
                    sold = self.act("sell", city=c["index"], improvement=i).get("ok")
                if sold:
                    break
        self.look()

    def shopping(self, targets=None):
        """Every point that can be had, and what was ours, the cheapest point first."""
        points, friends = self.objectives(), {o["civ"] for o in self.state["others"] if o["relation"] in ("Peace", "Alliance", "CeaseFire")}
        out = []
        for c in self.state["seen_cities"]:
            p = self.at(c)
            if c["owner"] in friends or self.prices.get(p, 0) >= 10 ** 5 or not points.get(p) and p not in self.once and c["owner"] != HUNS:
                continue
            worth = points.get(p) or 0.4
            if c["owner"] == HUNS:  # who has no cities sends no riders
                worth += 1
            out.append((self.guess(p) / worth, p))
        return [p for _, p in sorted(out)]

    def spree(self, gold):
        """What a city may cost today."""
        t = self.state["turn"]
        if t >= LAST - 3:
            return max(gold - 50, 0)
        return 2500 if gold > 8000 else 1250 if gold > 3000 or t < 30 else 500

    # A day.

    def turn(self):
        t, days = self.state["turn"], LAST - self.state["turn"]
        self.once |= {self.at(c) for c in self.cities}
        self.tally()
        for m in self.messages:
            if m.get("section") == "CITYCAPTURE":
                self.note("  * " + m["text"])
        self.messages.clear()
        self.blocked, self.front = set(), "hold"
        if self.state["civ"]["science"]:
            with self.because("What is learnt comes too late for this war; the gold buys cities."):
                self.act("rates", tax=7, science=0)
        self.sell_idle(days)
        self.appraise()
        self.rule["bribe"] = self.spree(self.state["civ"]["gold"])
        self.rule["reserve"] = 100 if days > 3 else 0
        self.plan["posts"] = [self.at(c) for c in self.cities if self.objectives().get(self.at(c))]
        if days <= 0:
            self.voyages(self.shopping(), buy=False)
            self.armada(days)
            self.look()
            self.last_day()
        self.reserved = {u["index"] for u in self.units if self.envoy(u) and self.at(u) in self.PORTS} if t >= 70 else set()
        if t >= self.MOLES:
            self.reserved = self.passengers()
        shop = self.shopping()
        if t >= LAST - 18:  # from now on only points count, and nobody waits for a quiet night for long
            shop = [p for p in shop if self.objectives().get(p)]
            self.daring = 1 if days > 8 else 3
        huns = [p for p in shop if self.foreign_city_at(p)["owner"] == HUNS] if t <= 45 else []
        self.rule["errand"] = 3 if t < LAST - 18 else 9
        marching = LAST - self.MARCH <= t
        if marching:
            self.march(days)
        else:
            self.errands([p for p in shop if p not in huns][:12] if t > 1 else [ARELATE], each=1, limits={p: 9 for p in huns}, first=huns)
        if days > 0:
            if t >= self.MOLES and not marching:
                self.moles()
            self.britain()
            if t >= 60:
                self.harbour()
            if days <= 40:
                self.armada(days)
            self.posts()
            self.on_demand(shop)
        self.quiet()
        self.sally()
        self.stopgaps()
        self.garrisons()
        self.come_away()
        self.workshops()
        self.quiet()
        self.settle_down()

    def on_demand(self, shop):
        """A city that was lost and has no envoy on the way gets one from the workshop nearest to it."""
        points = self.objectives()
        for q in shop:
            if not points.get(q) or not self.foreign_city_at(q) or self.guess(q) > 1300 or q in self.sent.values() and any(
                    v == q and self.unit(i) and self.apart(self.at(self.unit(i)), q) <= 9 for i, v in self.sent.items()):
                continue
            cost, _ = self.field(LAND, q)
            near = [c for c in self.cities if cost.get(self.at(c), 10 ** 6) <= 6 * self.parts and c["shields"] >= 1 and self.at(c) not in self.commissions]
            if near:
                self.commissions[self.at(min(near, key=lambda c: cost[self.at(c)] - 2 * c["shields"]))] = "Diplomat"

    def britain(self):
        """Londinium counts three points and is bought back from the sea: a ship and envoys in Gesoriacum."""
        self.commissions = {}
        lost = [q for q in (LONDINIUM, EBURACUM) if self.foreign_city_at(q) and self.guess(q) < 1500]
        if lost and self.city_at(GESORIACUM):
            ships = [u for u in self.units if self.kind(u)["domain"] == SEA and self.kind(u)["hold"] and self.apart(self.at(u), GESORIACUM) <= 14]
            here = [u for u in self.here(GESORIACUM, LAND) if self.envoy(u) and u["index"] not in self.sent]
            if self.state["civ"]["gold"] > 2000 and LONDINIUM in lost:
                self.commissions = {} if ships and here else {GESORIACUM: "Roman Warship" if not ships else "Diplomat"}
        self.voyages(lost, [GESORIACUM], buy=self.state["turn"] < LAST)

    PORTS = (SYRACUSAE, CARTHAGO, (50, 90), ROMA, (51, 113))

    def harbour(self):
        """Idle ships lie in the southern ports."""
        ports = [q for q in self.PORTS if self.city_at(q)]
        for u in self.ships():
            if u["index"] in self.missions or self.at(u) in ports or u["moves_left"] <= 0 or self.at(u) == GESORIACUM:
                continue
            sea, _ = self.field(SEA, self.at(u))
            near = [q for q in ports if q in sea]
            if near:
                with self.because("Ships gather in the southern ports for the last weeks."):
                    self.go(u, min(near, key=lambda q: sea[q] + 40 * self.parts * sum(self.kind(x)["domain"] == SEA for x in self.here(q))))

    def ships(self):
        return [u for u in self.units if self.kind(u)["domain"] == SEA and self.kind(u)["hold"]]

    def armada(self, days):
        """The last weeks: ships and envoys in the southern ports, for every point on the shores."""
        ports, gold = [q for q in self.PORTS if self.city_at(q)], self.state["civ"]["gold"]
        for q in ports:
            ships = sum(self.kind(u)["domain"] == SEA and self.kind(u)["hold"] > 0 for u in self.here(q))
            envoys = sum(self.envoy(u) and u["index"] not in self.sent for u in self.here(q, LAND))
            if days > 2 and (ships or q == SYRACUSAE) and envoys < 2 * max(ships, 1):
                self.commissions[q] = "Diplomat"
            elif q == SYRACUSAE and not ships and days > 2:
                self.commissions[q] = "Roman Warship"
            self.note(f"  port {q}: {ships} ships, {envoys} envoys")
        if days <= 9:
            points = self.objectives()
            goals = [q for q in points if self.foreign_city_at(q) and not self.closed(q)
                     and (self.bond(q) or self.guess(q) <= self.rule["bribe"])]
            self.voyages(sorted(goals, key=lambda q: self.guess(q) / points[q]), ports, buy=days > 0, due=days + 1)

    def stages(self, start, goal, moves):
        """These ships sleep on the open sea."""
        way = self.way(SEA, start, goal)
        return way and [way[min(k + moves, len(way)) - 1] for k in range(0, len(way), moves)]

    # The end. Friends have the points that nobody can take from us any more on the last turn.

    MOLES = 88

    def moles(self):
        """Envoys wait near the cities of friends for the last day, a day's walk away: who stands on their fields is sent home."""
        self.lurking = {i: q for i, q in self.lurking.items() if self.unit(i) and self.foreign_city_at(q)}
        points, t = self.objectives(), self.state["turn"]
        wanted = sorted((q for q in points if self.foreign_city_at(q) and self.friendly(q) and self.prices.get(q, 0) < 10 ** 5), key=lambda q: self.guess(q) / points[q])
        ways = {q: self.field(LAND, q)[0] for q in set(wanted) | set(self.lurking.values())}
        free = [u for u in self.units if self.envoy(u) and u["index"] not in self.sent and u["index"] not in self.lurking and u["index"] not in self.reserved and self.terrain(self.at(u)) != OCEAN]
        for turn in range(2):
            for q in wanted:
                if sum(v == q for v in self.lurking.values()) > turn or not free or turn and points.get(q, 0) < 3:
                    continue
                days = lambda u: ways[q].get(self.at(u), 10 ** 6) / self.kind(u)["move"]
                u = min(free, key=days)
                if days(u) <= min(LAST - t + 1, 14):
                    self.lurking[u["index"]] = q
                    free.remove(u)
                    self.note(f"  an envoy goes to wait at {self.foreign_city_at(q)['name']}, {days(u):.0f} days")
        for i, q in list(self.lurking.items()):
            u = self.unit(i)
            left = ways[q].get(self.at(u), 10 ** 6)
            if not self.foreign_city_at(q):
                continue
            if left > self.kind(u)["move"] - self.parts // 3 and u["moves_left"] > 0:
                self.shy = 2 if self.friendly(q) else 1
                with self.because(f"An envoy waits near {self.foreign_city_at(q)['name']}, to buy it on the last day."):
                    self.steal_on(u, q, ways[q])
                self.shy = 1
                u = self.unit(i)
                if u:
                    self.note(f"    envoy {i} for {self.foreign_city_at(q)['name']} waits at {self.at(u)}, {ways[q].get(self.at(u), 999) / self.kind(u)['move']:.1f} days")
        self.dashing |= set(self.lurking)

    lurking = {}

    def friendly(self, q):
        """To buy this city at the single price would be a broken treaty."""
        owner = self.foreign_city_at(q)["owner"]
        return any(o["civ"] == owner and o["relation"] in ("Peace", "Alliance", "CeaseFire") for o in self.state["others"])

    MARCH = 12

    def closed(self, q):
        """Constantinople cannot be bought, nor what lies beside it."""
        c = self.foreign_city_at(q)
        return c["owner"] == BYZANTINES and c["name"] in ("Constantinople", "Nicomedia") or self.prices.get(q, 0) >= 10 ** 5

    def march(self, days):
        """The last days by land: every envoy goes to the nearest point he can still reach. An enemy's city is bought at once;
        near a friend's he waits for the last day."""
        points, old = self.objectives(), {**self.lurking, **self.sent}
        self.lurking, self.sent = {}, {}
        free = [u for u in self.units if self.envoy(u) and u["index"] not in self.reserved and u["orders"] != 3
                and self.terrain(self.at(u)) != OCEAN]
        goals = [q for q in points if self.foreign_city_at(q) and not self.closed(q)]
        ways = {q: self.field(LAND, q)[0] for q in goals}
        pairs = []
        for u in free:
            for q in goals:
                left = (ways[q].get(self.at(u), 10 ** 6) - self.parts) / self.kind(u)["move"]
                if left <= days + 0.7:
                    dear = self.guess(q) * (1 + self.friendly(q)) / points[q] / 600
                    pairs.append((left + min(dear, 4) - 0.7 * (old.get(u["index"]) == q), u["index"], q, left))
        pairs.sort()
        for most in (1, 2, 3):
            for _, i, q, _ in pairs:
                if i not in self.sent and sum(v == q for v in self.sent.values()) < most:
                    self.sent[i] = q
        self.dashing = set(self.sent)
        left = {(i, q): d for _, i, q, d in pairs}
        for i, q in list(self.sent.items()):
            u, city = self.unit(i), self.foreign_city_at(q)
            if not u or not city or u["moves_left"] <= 0:
                continue
            friend = self.friendly(q)
            self.shy = 2 if friend else 1
            self.rule["bribe"] = min(self.spree(self.state["civ"]["gold"]), 700 * points[q])  # the last day buys more with it
            with self.because(f"An envoy waits near {city['name']}, to buy it on the last day." if friend else
                              f"An envoy on the way to buy {city['name']}{' back' if q in self.once else ''}."):
                if not (not friend and self.bribe(q, u)):
                    u = self.unit(i)
                    if u and not (friend and left[i, q] <= 0.4):
                        self.steal_on(u, q, ways[q])
            self.shy = 1
            u = self.unit(i)
            if u:
                self.note(f"    envoy {i} for {city['name']} is at {self.at(u)}, {(ways[q].get(self.at(u), 999) - self.parts) / self.kind(u)['move']:.1f} days")

    def passengers(self):
        """Two envoys for every ship in a port; the others go by land."""
        out = set()
        for q in self.PORTS:
            ships = sum(self.kind(u)["domain"] == SEA and self.kind(u)["hold"] > 0 for u in self.here(q))
            able = sorted(u["index"] for u in self.here(q, LAND) if self.envoy(u) and u["index"] not in self.lurking and u["index"] not in self.sent)
            out |= set(able[:2 * max(ships, 1)] if self.city_at(q) else ())
        return out

    def last_day(self):
        """Every envoy asks at a city in his reach. A friend takes twice the price without a word; paid once it is war, and
        war sends home who stands near his cities: so only the last city of each friend is bought at the single price."""
        self.betray = True
        points, asked, tried = self.objectives(), {}, set()
        points = {q: n for q, n in points.items() if not self.foreign_city_at(q) or not self.closed(q)}
        for _ in range(4):
            paths, used = self.paths(), {i for i, _ in asked.values()}
            goals = sorted((q for q in points if self.foreign_city_at(q) and q not in asked and self.prices.get(q, 0) < 10 ** 5),
                           key=lambda q: (-points[q], self.guess(q)))
            for q in goals:
                spots = self.beside(q)
                able = sorted((min(best[s] for s in spots if s in best), i) for i, best in paths.items()
                              if i not in used and (i, q) not in tried and any(s in best for s in spots))
                for _, i in able[:2]:
                    tried.add((i, q))
                    price = self.quote(i, q, paths[i])
                    used.add(i)
                    if price and price < 10 ** 5:
                        asked[q] = i, price
                        break
        # The best that the gold buys: twice the price at friends, but once for the dearest of each.
        best, gold = (0, 0, ()), self.state["civ"]["gold"]
        wares = sorted(asked, key=lambda q: asked[q][1] / points[q])[:14]
        for mask in range(1 << len(wares)):
            some = [q for k, q in enumerate(wares) if mask >> k & 1]
            once = {}
            for q in some:
                if self.friendly(q):
                    owner = self.foreign_city_at(q)["owner"]
                    once[owner] = max(once.get(owner, 0), asked[q][1])
            cost = sum(asked[q][1] * (1 + self.friendly(q)) for q in some) - sum(once.values())
            if cost <= gold - 20 * len(some):
                best = max(best, (sum(points[q] for q in some), -cost, tuple(some)))
        chosen, last = best[2], {}
        for q in sorted(chosen, key=lambda q: asked[q][1]):
            if self.friendly(q):
                last[self.foreign_city_at(q)["owner"]] = q
        gold += best[1]
        # One broken treaty may bring his allies in, and they send our people home too: what is left buys silence.
        for owner, q in sorted(last.items(), key=lambda x: asked[x[1]][1]):
            if len(last) > 1 and asked[q][1] <= gold - 20 * len(chosen):
                gold -= asked[q][1]
                last.pop(owner)
        self.note(f"  asked at {len(asked)}, chosen {len(chosen)}, {gold} gold will be left")
        for q in sorted(chosen, key=lambda q: (q in last.values(), -points[q])):
            i, price = asked[q]
            if self.unit(i) and self.foreign_city_at(q):
                self.deal(i, q, 1 if q in last.values() or not self.friendly(q) else 2)
        for _ in range(3):
            if not self.purchases():
                break

    def paths(self):
        """What each envoy can reach today, with a move to spare."""
        envoys = [u for u in self.units if self.envoy(u) and u["moves_left"] > 1]
        return {u["index"]: self.field(LAND, self.at(u), u["moves_left"] - 1)[0] for u in envoys}

    def beside(self, q):
        return [s for s in self.around(q) if self.terrain(s) is not None and not self.foes_at(s) and not self.foreign_city_at(s)]

    def quote(self, i, q, best):
        """The envoy goes up to the city and asks."""
        if self.unit(i)["orders"] == 3:
            self.act("wake", unit=i)
        spots = [s for s in self.beside(q) if s in best]
        u = self.go(self.unit(i), min(spots, key=lambda s: best[s])) if spots else None
        if not u or self.apart(self.at(u), q) != 1 or u["moves_left"] <= 0:
            return None
        self.look()
        city = self.foreign_city_at(q)
        r = self.act("price", unit=i, city=city["index"]) if city else {}
        said = "".join(c for c in str(r.get("error")) if c.isdigit())
        self.prices[q] = r.get("price") or int(said or 10 ** 6)
        self.note(f"  {city and city['name']} asks {self.prices[q]}{'' if r.get('price') else ' ' + str(r.get('error'))} for {self.objectives()[q]}")
        return self.prices[q]

    def deal(self, i, q, choice=1):
        city = self.foreign_city_at(q)
        r = self.act("incite", unit=i, city=city["index"], **({"choice": 2} if choice == 2 else {}))
        self.look()
        done = self.city_at(q) is not None
        self.note(f"{city['name']} is bought for {self.prices[q]}" if done else f"{city['name']} was not to be had: {r.get('error') or r.get('outcome')}")
        return done

    def purchases(self):
        """Every envoy asks at one city; the cheapest points are bought. How many were."""
        points, paths, offers, used = self.objectives(), self.paths(), [], set()
        goals = sorted((q for q in points if self.foreign_city_at(q) and self.prices.get(q, 0) < 10 ** 5), key=lambda q: (-points[q], self.guess(q)))
        for q in goals:
            spots = self.beside(q)
            able = sorted((min(best[s] for s in spots if s in best), i) for i, best in paths.items() if i not in used and any(s in best for s in spots))
            for _, i in able[:2]:
                used.add(i)
                price = self.quote(i, q, paths[i])
                if price:
                    if price < 10 ** 5:
                        offers.append((price / points[q], price, i, q))
                    break
        return sum(self.deal(i, q) for _, price, i, q in sorted(offers) if self.foreign_city_at(q) and price <= self.state["civ"]["gold"])

    CRUSADE = 14

    def crusade(self, p):
        """The first turns every eastern city sends envoys to the Huns."""
        t = self.state["turn"]
        if p not in EAST or t > 45:
            return False
        prey = any(c["owner"] == HUNS and self.prices.get(self.at(c), 0) < 10 ** 5 for c in self.state["seen_cities"])
        return t <= self.CRUSADE and sum(self.envoy(u) for u in self.units) < 12 or prey and sum(q[0] >= 58 for q in self.sent.values()) < 4

    # Who is in sight comes in.

    def beside_us(self):
        """Armed strangers within two squares, by city: seen today, they strike before the next morning."""
        foes = [self.at(e) for e in self.enemies() if self.kind(e)["domain"] == LAND and self.kind(e)["attack"]]
        return {p: n for p in map(self.at, self.cities) for n in [sum(self.apart(q, p) <= 2 for q in foes)] if n}

    def least(self, p):
        """The guards a city needs with enemies beside it."""
        worth = self.objectives().get(p, 0)
        return 2 + (worth >= 1) + (worth >= 3)

    def stopgaps(self):
        """A city without a guard and with enemies beside it falls by a walk. What is bought today stands there only
        tomorrow, so somebody must go in now: a guard who can be spared and gets there today, else an envoy."""
        near = self.beside_us()
        guards = lambda p: [u for u in self.here(p, LAND) if self.shieldman(u)]
        for p in sorted(near, key=lambda p: (-self.objectives().get(p, 0), -self.city_at(p)["size"])):
            if guards(p):
                continue
            able = []
            for u in self.units:
                q = self.at(u)
                if self.kind(u)["domain"] != LAND or u["moves_left"] <= 0 or q == p or self.apart(q, p) > 6 or self.precious(u):
                    continue
                if self.shieldman(u):
                    if self.city_at(q) and len(guards(q)) <= (self.least(q) if q in near else 1):
                        continue
                elif not self.envoy(u) or u["index"] in self.reserved or any(self.envoy(x) for x in self.here(p, LAND)):
                    continue
                cost = self.field(LAND, q, u["moves_left"])[0].get(p)
                if cost is not None and cost <= u["moves_left"]:
                    able.append((not self.shieldman(u), cost, u["index"]))
            if able:
                i = min(able)[2]
                self.orders_out.pop(i, None)
                with self.because("This city stands empty and they are beside it: whoever can be there today goes in."):
                    self.go(self.unit(i), p)

    # A neighbour with whom there is peace counts our soldiers about his cities: he sends them home, and soon he strikes.

    def doorstep(self):
        """The squares about the cities of those who keep a treaty with us and are no allies."""
        near = {o["civ"] for o in self.state["others"] if o["relation"] in ("Peace", "CeaseFire")}
        cities = [self.at(c) for c in self.state["seen_cities"] if c["owner"] in near]
        return {q for p in cities for r in self.around(p) for q in (r, *self.around(r))} - {self.at(c) for c in self.cities}

    def travel(self, u, goal):
        """Nobody sleeps on a neighbour's doorstep: the day's march ends before it."""
        way, left, reach, p = self.way(LAND, self.at(u), goal), u["moves_left"], [], self.at(u)
        for q in way or ():
            if left <= 0:
                break
            left -= self.cost(LAND, p, q)
            reach.append(q)
            p = q
        theirs = self.doorstep()
        if not reach or reach[-1] not in theirs:
            return super().travel(u, goal)
        while reach and (reach[-1] in theirs or not self.city_at(reach[-1]) and self.threatened(reach[-1]) and self.shield(u) < 2.5):
            reach.pop()
        if reach:
            self.walk(u, reach)

    def come_away(self):
        """Whoever stands there still goes to the nearest city of ours."""
        theirs = self.doorstep()
        for u in list(self.units):
            u = self.unit(u["index"])
            if not u or u["moves_left"] <= 0 or self.at(u) not in theirs or self.kind(u)["domain"] != LAND or self.kind(u)["role"] >= 5 \
                    or self.terrain(self.at(u)) == OCEAN:
                continue
            cost, _ = self.field(LAND, self.at(u))
            homes = [self.at(c) for c in self.cities if self.at(c) in cost]
            if homes:
                self.orders_out.pop(u["index"], None)
                with self.because("There is peace, and it stands too near to their city. They would send it home, and like us less for it."):
                    self.go(u, min(homes, key=lambda q: cost[q]))

    def workshops(self):
        t, points = self.state["turn"], self.objectives()
        gold = lambda: self.state["civ"]["gold"]
        building = lambda name: sum(bool(c["building"]) and c["building"]["name"] == name for c in self.cities)
        envoys = sum(self.envoy(u) for u in self.units)
        quota = 14 if t < 70 else 24
        names = {i["id"]: i for i in self.hello["improvements"]}
        under_way = building("Diplomat")
        for c in sorted(self.cities, key=lambda c: -self.pressure(self.at(c))):
            p, b, worth, alarm = self.at(c), c["building"], points.get(self.at(c), 0), self.alarm.get(self.at(c), 0)
            men, killers = (sum(test(u) for u in self.here(p, LAND)) for test in (self.shieldman, self.striker))
            want, now = self.wanted.get(p, (1, 0)), b["name"] if b else None
            if p in self.commissions:
                name = self.commissions[p]
            elif self.crusade(p):
                name = "Diplomat"
            elif men < min(want[0], 2) or men < want[0] and alarm >= 0.8:
                name = INFANTRY
            elif killers < want[1] and c["shields"] >= 2:
                name = ASSASSIN
            elif now == "Diplomat" or envoys + under_way < quota:
                name = "Diplomat"
                under_way += now != "Diplomat"
            elif men < want[0]:
                name = INFANTRY
            else:
                name = None
            unit = b and "unit_type" in b
            why = "Envoys buy back what is lost." if name == "Diplomat" else f"It has {men} of the {want[0]} guards it needs." if name == INFANTRY \
                else "It strikes at who stands before the walls." if name == ASSASSIN else "Ships carry the envoys."
            if name and name != now and (unit or c["shield_box"] <= 8):
                for k in c["can_build"]["units"]:
                    if self.kinds[k]["name"] == name:
                        with self.because(why):
                            c = self.act("build", city=c["index"], unit_type=k).get("city") or c
                        break
            elif not name and (not b or unit and c["shield_box"] <= 8 or now in {i["name"] for i in c["improvements"]}):
                have = {i["name"] for i in c["improvements"]}
                wares = [names[i] for i in c["can_build"]["improvements"] if i < 39 and names[i]["name"] not in have and i not in (1, 35)]
                if wares:
                    with self.because("No soldier is needed here now: what is built is sold later."):
                        c = self.act("build", city=c["index"], improvement=min(wares, key=lambda i: i["cost"])["id"]).get("city") or c
            price, b = c.get("price"), c["building"]
            if not price or not b or "unit_type" not in b:
                continue
            if b["name"] == "Diplomat":
                rush = t == 0 and (p in EAST or p == DUROCORTORUM)
                ordered = p in self.commissions
                hurry = rush or self.crusade(p) and gold() > 1500 or gold() > 4000 and envoys < 10 or gold() > 1200 and envoys < quota and t <= 45 \
                    or ordered and gold() > 500
                with self.because("An envoy is wanted soon. Paid in steps over some days it costs less."):
                    paid = hurry and self.fund(c, 1 if rush else 0)
                if paid and b["name"] == "Diplomat":
                    envoys += c["shield_box"] >= 72
                continue
            if p in self.commissions:
                most = 950 if p == GESORIACUM else 260 if gold() > 1500 else 0
            elif b["name"] == INFANTRY:
                most = (170 if worth >= 3 else 120 if worth else 0) if men < want[0] and (alarm >= 0.8 or men == 0) else 0
            else:
                most = 240 if gold() > 2500 and alarm >= 1 else 0
            if price <= most and gold() - price >= 250:
                with self.because(why if p in self.commissions or b["name"] == INFANTRY else "Enemies are near this city."):
                    self.act("buy", city=c["index"])

    LADDER = ((34, INFANTRY), (72, "WRE Legion"))

    def fund(self, c, at_once):
        """A dear unit is paid in steps, a day each: up to the price of a cheaper one, and then it is again a Diplomat that
        is built. The last shields of a price cost most."""
        gold = self.state["civ"]["gold"]
        most = 700 if at_once else 170 if self.rule["steps"] else 260
        step = None if at_once or not self.rule["steps"] else next((name for box, name in self.LADDER if c["shield_box"] < box), None)
        if step:
            kind = next((k for k in c["can_build"]["units"] if self.kinds[k]["name"] == step), None)
            diplomat = c["building"]["unit_type"]
            if kind is None:
                return False
            c = self.act("build", city=c["index"], unit_type=kind).get("city") or c
        done = False
        if c.get("price") and c["price"] <= most and gold - c["price"] >= 250:
            done = self.act("buy", city=c["index"]).get("ok")
        if step:
            self.act("build", city=c["index"], unit_type=diplomat)
        return done


PLAYER = Rome
