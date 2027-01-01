"""War on land with foot, horse and catapults, for scenarios before gunpowder: hold cities behind walls, kill what comes
near them, gather, march from strong ground to strong ground, storm together, and let Diplomats buy what is cheap.

`LandWar.campaign(targets)` is one turn of it. The plan of a scenario gives the order of the targets.
"""
import math

from settling import Settling
from skills import LAND, OCEAN, SEA

RULES = {
    "sally": 0.8,       # least chance to attack an enemy beside a city, out of the city
    "field": 0.75,      # the same on the march
    "storm": 0.6,       # how sure the army must be, all its battles played in the head, to storm a city
    "setout": 0.8,      # the same at full strength, to set out for it
    "last": 0.25,       # least chance of one attack in a storm
    "guards": 1,        # soldiers each city keeps
    "front": 2,         # the same for a city with enemies near
    "near": 5,          # how near makes a front
    "army": 5,          # attackers that set out together
    "stack": 3,         # the most that sleep on one square in the open: a beaten defender takes all with him
    "stay": 0.6,        # healthy enough to set out
    "reserve": 20,      # gold never spent
    "precious": (),     # units that fight only when it is safe
    "bribe": 450,       # the most a city is worth
    "roof": 0.5,        # days of march a night inside a city is worth to an army on its way
}


class LandWar(Settling):
    def __init__(self, *a, plan=None, **k):
        plan = dict(plan or {})
        plan["rules"] = {**RULES, **plan.get("rules", {})}
        self.prices, self.goal = {}, None
        self.fronts, self.front = {}, "main"
        self.alarm, self.orders_out, self.once = {}, {}, set()
        self.retired = set()  # soldiers on their way home to be disbanded for their shields
        super().__init__(*a, plan=plan, **k)

    # Each front has an army on the march and a camp where the next one gathers.

    def state_of(self, key, default):
        return self.fronts.setdefault(self.front, {}).setdefault(key, default)

    marching = property(lambda self: self.state_of("army", set()),
                        lambda self, v: self.fronts.setdefault(self.front, {}).update(army=v))
    camp = property(lambda self: self.state_of("camp", None),
                    lambda self, v: self.fronts.setdefault(self.front, {}).update(camp=v))
    camp_for = property(lambda self: self.state_of("camp_for", None),
                        lambda self, v: self.fronts.setdefault(self.front, {}).update(camp_for=v))

    def elsewhere(self):
        """Soldiers on the march of other fronts."""
        return {i for k, f in self.fronts.items() if k != self.front for i in f.get("army", ())}

    # Who is what.

    def envoy(self, u):
        return self.kind(u)["role"] == 6

    def fighter(self, u):
        k = self.kind(u)
        return k["domain"] == LAND and k["role"] < 2 and k["attack"] + k["defense"] > 0

    def strength(self, u):
        """What an attacker is worth: strength times firepower, by how whole he is."""
        k = self.kind(u)
        return k["attack"] * k["firepower"] * (1.5 if u["veteran"] else 1) * u["hp"] / 10

    def shield(self, u):
        k = self.kind(u)
        return k["defense"] * (1.5 if u["veteran"] else 1) * (0.3 + 0.7 * u["hp"] / u["hp_most"])

    def precious(self, u):
        return u["name"] in self.rule["precious"]

    def threatened(self, p):
        friends = {o["civ"] for o in self.state["others"] if o["relation"] in ("Peace", "Alliance")}
        return any(self.apart(self.at(e), p) <= self.rule["near"] and self.kind(e)["attack"] > 1
                   and self.kind(e)["domain"] == LAND and e["owner"] not in friends for e in self.state["seen_units"])

    # Cities.

    def guards(self, p):
        """The soldiers that stay in the city: the best shields, the cheapest first among equals."""
        want = self.rule["front"] if self.threatened(p) else self.rule["guards"]
        want = self.plan.get("guards", {}).get(p, want)
        away = self.marching | self.elsewhere()
        here = [u for u in self.here(p, LAND) if self.fighter(u) and u["index"] not in away and not self.precious(u)]
        if self.threatened(p):
            here.sort(key=lambda u: (-self.shield(u), self.strength(u)))
        else:  # the good ones are wanted elsewhere
            here.sort(key=lambda u: (self.shield(u) < 1.4, self.strength(u) >= 3, self.shield(u)))
        return here[:want]

    def engine_of_war(self, e):
        """A unit that breaks stacks and cities and cannot defend itself: worth a truce whenever it can be had."""
        k, relation = self.kind(e), next((o["relation"] for o in self.state["others"] if o["civ"] == e["owner"]), "War")
        return relation == "CeaseFire" and k["domain"] == LAND and k["attack"] * k["firepower"] >= 8 and k["defense"] <= 1

    def sally(self):
        """Enemies beside our cities and camps are attacked from inside: who wins stays where he is. A truce does not
        cover catapults that stand beside us."""
        places = {self.at(c) for c in self.cities} | {self.at(u) for u in self.units if self.kind(u)["domain"] == LAND}
        for p in sorted(places, key=lambda p: self.city_at(p) is None):
            for q in self.around(p):
                for _ in range(4):
                    foes = self.foes_at(q)
                    if self.over or not foes or self.foreign_city_at(q) or self.terrain(q) == OCEAN:
                        break
                    truce = not self.enemies_at(q)
                    if truce and (self.rule.get("honest") or not any(self.engine_of_war(e) for e in foes)):
                        break
                    able = [u for u in self.here(p, LAND) if self.fighter(u) and u["moves_left"] >= self.parts]
                    odds = {u["index"]: self.odds(u, q) or 0 for u in able}
                    least = 0.9 if truce else self.rule["sally"]
                    able = [u for u in able if odds[u["index"]] >= (0.97 if self.precious(u) else least)]
                    if not able:
                        break
                    u = max(able, key=lambda u: (odds[u["index"]] > 0.9, not self.precious(u), odds[u["index"]], -self.kind(u)["cost"]))
                    with self.because("They stand beside us: who is beaten today cannot attack tomorrow."):
                        self.attack(u, q, sure=truce)

    def raid(self):
        """Out of the cities: horsemen ride out, kill and ride back the same day, and whoever reaches catapults in the open
        with a move left kills them, truce or not, though he sleeps outside."""
        friends = {o["civ"] for o in self.state["others"] if o["relation"] in ("Peace", "Alliance") + (("CeaseFire",) if self.rule.get("honest") else ())}
        for u in sorted(self.units, key=lambda u: (self.kind(u)["cost"], -self.strength(u))):
            u = self.unit(u["index"])
            if not u or not self.fighter(u) or self.precious(u) or not self.city_at(self.at(u)) \
                    or u["hp"] < 6 or u["moves_left"] < self.kind(u)["move"] or not self.kind(u)["attack"]:
                continue
            home = self.at(u)
            best, _ = self.field(LAND, home, u["moves_left"] - 1)
            goals = []
            for q in {self.at(e) for e in self.state["seen_units"] if e["owner"] not in friends and self.kind(e)["domain"] == LAND}:
                if self.foreign_city_at(q) or self.terrain(q) == OCEAN or self.apart(home, q) > 4:
                    continue
                foes = self.foes_at(q)
                engines = sum(self.kind(e)["attack"] * self.kind(e)["firepower"] >= 8 for e in foes)
                for s in self.around(q):
                    if s == home or s not in best or self.foes_at(s) or self.foreign_city_at(s):
                        continue
                    left = u["moves_left"] - best[s]
                    returns = left >= self.parts + best[s] and bool(self.enemies_at(q))
                    if left > 0 and (engines or returns):
                        chance = min(self.chance(u, f, q, left) for f in foes)
                        if chance >= 0.85:
                            goals.append((engines, returns, chance, s, q))
            if goals:
                _, _, _, s, q = max(goals)
                u = self.go(u, s)
                if u and self.at(u) == s and self.foes_at(q) and u["moves_left"] > 0:
                    self.attack(u, q, sure=True)
                    u = self.unit(u["index"])
                if u and u["moves_left"] > 0:
                    self.go(u, home)

    def quiet(self):
        """No city riots: a square less worked and an entertainer more, before luxuries are thought of."""
        for c in list(self.cities):
            for _ in range(4):
                c = self.city_at(self.at(c))
                if not c or not c["disorder"]:
                    break
                worked = [w for w in c["worked"] if w != 20]
                with self.because("The city is in disorder: one square less, one entertainer more."):
                    done = worked and self.act("work", city=c["index"], square=worked[-1]).get("ok")
                if not done:
                    break

    def busy(self):
        """Entertainers a calm city does not need go back to work, on the best square that is free."""
        around = self.hello["city_squares"]
        for c in list(self.cities):
            for _ in range(4):
                c = self.city_at(self.at(c))
                if not c or c["disorder"] or not c["specialists"]:
                    break
                free = [k for k in range(20) if k not in c["worked"]]
                hungry = c["food"] < 1
                rank = lambda k: self.yields((c["x"] + around[k][0], c["y"] + around[k][1])) + (
                    4 * self.food((c["x"] + around[k][0], c["y"] + around[k][1])) if hungry else 0)
                done = False
                for k in sorted(free, key=rank, reverse=True)[:4]:
                    r = self.act("work", city=c["index"], square=k)
                    if r.get("ok") and k in r["city"]["worked"]:
                        done = True
                        if r["city"]["disorder"]:
                            self.act("work", city=c["index"], square=k)
                            done = False
                        break
                if not done:
                    break

    def food(self, p):
        q = self.squares.get(p)
        return (self.hello["terrain"][q[2]]["food"] or 0) if q else 0

    # The way to a city, seen from the city.

    def nearness(self, target):
        """For every place the cost for a foot soldier to walk to a neighbour of the target."""
        best = {}
        for s in self.around(target):
            if self.terrain(s) in (None, OCEAN) or self.foreign_city_at(s):
                continue
            for p, d in self.field(LAND, s, through=True)[0].items():
                best[p] = min(best.get(p, 10 ** 6), d)
        return best

    def rally(self, near):
        held = [self.at(c) for c in self.cities if self.at(c) in near]
        if not held:
            return None
        best = min(held, key=lambda p: near[p])
        # Nobody is sent to and fro: the old camp stays while it is not a day farther.
        if self.camp not in held or near[self.camp] > near[best] + 3 * self.parts or self.camp_for != self.goal:
            self.camp, self.camp_for = best, self.goal
        return self.camp

    def travel(self, u, goal):
        """Goes toward a place of ours; stops for the night in a city if there are enemies about."""
        way = self.way(LAND, self.at(u), goal)
        if not way:
            return
        left, reach, p = u["moves_left"], [], self.at(u)
        for q in way:
            if left <= 0:
                break
            left -= self.cost(LAND, p, q)
            reach.append(q)
            p = q
        while reach and not self.city_at(reach[-1]) and self.threatened(reach[-1]) and self.shield(u) < 2.5:
            reach.pop()
        if reach:
            self.walk(u, reach)

    def footing(self, p):
        return self.hello["terrain"][self.terrain(p)]["defense"]

    def reach(self, u, target):
        """The neighbour of the target the unit can attack from today, and what movement it would have there."""
        best, _ = self.field(LAND, self.at(u), max(u["moves_left"] - 1, 0))
        spots = [(best[s], -self.footing(s), s) for s in self.around(target)
                 if s in best and self.terrain(s) != OCEAN and not self.enemies_at(s) and not self.foreign_city_at(s)]
        if not spots:
            return None, 0
        cost, _, s = min(spots)
        return s, u["moves_left"] - cost

    def can_storm(self, army, target):
        out = []
        for u in army:
            s, left = self.reach(u, target)
            if s and left * 3 >= 2 * self.parts and not self.envoy(u):
                out.append(u)
        return out

    def step_first(self, army, spot):
        """An envoy opens a square that a zone of control bars: where one of ours stands others may follow."""
        for u in army:
            if self.envoy(u) and u["moves_left"] > 0 and not self.here(spot, LAND):
                self.go(u, spot)

    def assail(self, army, target):
        """Today: up to the walls, the price first, then the strongest first; then somebody walks in."""
        if self.bribe(target):
            return True
        for u in sorted(army, key=lambda u: -self.strength(u)):
            u = self.unit(u["index"])
            if not u or self.over or self.envoy(u) or not self.kind(u)["attack"]:
                continue
            s, left = self.reach(u, target)
            if not s:
                continue
            if self.at(u) != s:
                if not self.here(s, LAND):
                    cover = [c for c in map(lambda c: self.unit(c["index"]), army)
                             if c and self.kind(c)["defense"] > 1 and self.reach(c, target)[0]]
                    scout = max(cover, key=self.shield, default=None)
                    if scout and scout["index"] != u["index"]:
                        self.go(scout, s)
                    if not self.here(s, LAND):
                        self.step_first(army, s)
                u = self.go(u, s)
            if not u or self.apart(self.at(u), target) != 1 or u["moves_left"] <= 0:
                continue
            foes = self.foes_at(target)
            if not foes:
                break
            self.garrison[target] = len(foes)
            odds = self.odds(u, target)
            self.expected(target)
            least = 0.95 if self.precious(u) else self.rule["last"]
            if odds < least:
                self.note(f"  {u['name']} {u['index']} holds back: {odds:.2f}, {len(foes)} there")
                continue
            self.attack(u, target)
        if self.foes_at(target):
            return False
        if self.walk_in(target):
            self.garrison.pop(target, None)
            return True
        return False

    def bribe(self, target, envoy=None):
        """A Diplomat in reach asks the price, and pays it if the city is worth it."""
        city = self.foreign_city_at(target)
        if self.state["civ"]["gold"] - self.rule["reserve"] < 0.95 * self.prices.get(target, 0):
            return False
        for u in [envoy] if envoy else list(self.units):
            if not city or not self.envoy(u) or u["moves_left"] <= 0 or self.apart(self.at(u), target) > 6:
                continue
            best, _ = self.field(LAND, self.at(u), max(u["moves_left"] - 1, 0))
            spots = [s for s in self.around(target) if s in best and not self.foes_at(s)
                     and (self.terrain(s) != OCEAN or s == self.at(u))]
            if not spots:
                continue
            u = self.go(u, min(spots, key=lambda s: best[s]))
            if not u or self.apart(self.at(u), target) != 1 or u["moves_left"] <= 0:
                continue
            self.look()  # from afar the city was perhaps still another's
            city = self.foreign_city_at(target)
            if not city or self.bond(target):
                return False
            r = self.act("price", unit=u["index"], city=city["index"])
            price, gold = r.get("price"), self.state["civ"]["gold"]
            said = "".join(c for c in str(r.get("error")) if c.isdigit())
            self.prices[target] = price or int(said or 10 ** 6)
            self.note(f"  {city['name']} asks {price or r.get('error')}, we have {gold}")
            if price and price <= min(gold - self.rule["reserve"], self.rule["bribe"]):
                self.act("incite", unit=u["index"], city=city["index"])
                self.look()
                if self.city_at(target):
                    self.note(f"{city['name']} is bought for {price}")
                    return True
            elif u["moves_left"] > 0:  # nobody sleeps alone under the walls
                self.go(u, self.rally(self.nearness(target)))
            return False
        return False

    def bond(self, target):
        """Is it the city of a friend?"""
        owner = self.foreign_city_at(target)["owner"]
        return any(o["civ"] == owner and o["relation"] in ("Peace", "Alliance") for o in self.state["others"])

    def groups(self, army):
        """Small groups, each with a shield; envoys go with the best covered one."""
        shields = sorted([u for u in army if not self.envoy(u)], key=lambda u: -self.shield(u))
        count = max(1, math.ceil(len(shields) / self.rule["stack"]))
        out = [[u] for u in shields[:count]]
        rest = sorted(shields[count:], key=lambda u: -self.strength(u))
        for k, u in enumerate(rest):
            out[k % count].append(u)
        if out:
            out[0] += [u for u in army if self.envoy(u)]
        return out

    def dash(self, estimates, days=2):
        """Envoys travel alone to the cities we could buy, dearest hopes first in the order given, one envoy for each.
        They sleep where no soldier of a stranger is near."""
        purse = self.state["civ"]["gold"] - self.rule["reserve"]
        away = set()
        friends = {o["civ"] for o in self.state["others"] if o["relation"] in ("Peace", "Alliance")}
        for target, guess in estimates:
            guess = self.prices.get(target, guess)
            if not self.foreign_city_at(target) or guess > min(purse, self.rule["bribe"]):
                continue
            cost, _ = self.field(LAND, target, through=True)
            envoys = [u for u in self.units if self.envoy(u) and u["index"] not in away and u["orders"] != 3 and self.at(u) in cost
                      and self.terrain(self.at(u)) != OCEAN and cost[self.at(u)] <= days * self.kind(u)["move"]]
            if not envoys:
                continue
            u = min(envoys, key=lambda u: cost[self.at(u)])
            away.add(u["index"])
            purse -= guess
            if self.bribe(target, u):
                continue
            u = self.unit(u["index"])
            if not u or u["moves_left"] <= 0:
                continue
            soldiers = [self.at(e) for e in self.state["seen_units"] if self.kind(e)["attack"] and e["owner"] not in friends
                        and self.kind(e)["domain"] == LAND]
            reach, _ = self.field(LAND, self.at(u), u["moves_left"])
            safe = [p for p in reach if p in cost and not self.foes_at(p) and not self.foreign_city_at(p)
                    and self.apart(p, target) > 1 and all(self.apart(p, e) > 2 for e in soldiers)]
            if safe:
                self.go(u, min(safe, key=lambda p: (cost[p], -self.footing(p))))
        self.dashing = away

    dashing = frozenset()

    def night(self, group, near, taken):
        """Where a group sleeps: in a city, else few days from the target on strong ground, on a square of its own."""
        fields = [self.field(LAND, self.at(u), u["moves_left"])[0] for u in group if u["moves_left"] > 0]
        if not fields:
            return None
        places = set(fields[0]).intersection(*fields[1:]) if len(fields) > 1 else set(fields[0])
        places = [p for p in places if p in near and not self.foes_at(p) and not self.foreign_city_at(p)
                  and (self.city_at(p) or p not in taken)]

        def worth(p):
            shelter = self.rule["roof"] if self.city_at(p) else 0.15 * (self.footing(p) - 2)
            return near[p] / self.parts - shelter
        return min(places, key=worth) if places else None

    def clear(self, army):
        """On the march: enemies beside us that we beat are beaten."""
        for u in sorted(army, key=lambda u: -self.strength(u)):
            u = self.unit(u["index"])
            if not u or not self.fighter(u) or self.precious(u) or u["moves_left"] < self.parts:
                continue
            for q in self.around(self.at(u)):
                if self.enemies_at(q) and not self.foreign_city_at(q) and self.terrain(q) != OCEAN \
                        and (self.odds(u, q) or 0) >= self.rule["field"]:
                    self.attack(u, q)
                    break

    def campaign(self, targets, front="main", belongs=lambda u: True):
        """One day of the war of one front: on its first target that is still theirs, with the units that belong to it."""
        self.blocked, self.front = set(), front
        targets = [t for t in targets if self.foreign_city_at(t)]
        if not targets:
            self.fall_back(belongs)
            return
        target = targets[0]
        near = self.nearness(target)
        self.goal = target
        base = self.rally(near)
        self.marching = {i for i in self.marching if self.unit(i)}
        if base is None:
            self.note(f"no way to {target}")
            return
        mine = lambda u: belongs(u) and u["index"] not in self.retired | self.elsewhere() | self.marching | self.dashing and not self.precious(u)
        # Those who can be spared come to the city nearest the target.
        for c in list(self.cities):
            p = self.at(c)
            stay = {u["index"] for u in self.guards(p)}
            if p == base:
                continue
            for u in self.here(p, LAND):
                if (self.fighter(u) and u["index"] not in stay or self.envoy(u)) and u["moves_left"] > 0 \
                        and mine(u) and u["hp"] >= self.rule["stay"] * u["hp_most"] and not self.keep(u):
                    self.travel(u, base)
        for u in list(self.units):  # stragglers in the open
            u = self.unit(u["index"])
            if u and (self.fighter(u) or self.envoy(u)) and mine(u) and not self.city_at(self.at(u)) \
                    and self.terrain(self.at(u)) != OCEAN and u["moves_left"] > 0:
                self.travel(u, base)
        # Who has got no nearer for some days is no army any more: he comes to the camp like everybody.
        seen, today = self.state_of("seen", {}), self.state["turn"]
        for i in list(self.marching):
            now = near.get(self.at(self.unit(i)), 10 ** 6)
            best, day = seen.get((i, target), (10 ** 7, today))
            if now < best:
                seen[i, target] = (now, today)
            elif today - day > 4 and now > self.parts:
                self.marching.discard(i)
                seen.pop((i, target))
        army = [self.unit(i) for i in self.marching]
        stay = {u["index"] for u in self.guards(base)}
        ready = [u for u in self.here(base, LAND) if mine(u) and (self.fighter(u) and u["index"] not in stay
                 and u["hp"] >= self.rule["stay"] * u["hp_most"] or self.envoy(u)) and u["moves_left"] >= self.parts]
        hitters = lambda us: [(u, self.parts) for u in us if self.fighter(u) and self.strength(u) >= 3]
        enough = self.plan.get("setout", {}).get(target, self.rule["setout"])
        odds = self.forecast(hitters(army), target) if army else 0
        if ready and not army or army and odds < enough:
            both = self.forecast(hitters(army + ready), target)
            covers = [u for u in army + ready if self.shield(u) >= 1.5]
            self.note(f"{front}: at {self.city_at(base)['name']} for {self.foreign_city_at(target)['name']}: {len(hitters(ready))} to attack, "
                      f"{len(army)} on the way, {len(covers)} to cover, {both:.2f}")
            if both >= enough and covers:
                army += ready
                self.marching = {u["index"] for u in army}
            elif army and odds < self.rule["storm"]:
                self.note("  the army is too weak and comes back")
                self.fall_back(lambda u: u["index"] in {a["index"] for a in army})
                army = []
            if not army and self.bribe(target):
                return
        if army:
            self.advance(army, target, near, base)

    def keep(self, u):
        """A plan may hold a unit where it is (one that waits for a ship)."""
        return False

    def fall_back(self, belongs=lambda u: True):
        """Nobody stays in the open: every soldier goes to the nearest city of ours he can walk to."""
        self.marching = set()
        for u in list(self.units):
            u = self.unit(u["index"])
            if not u or not belongs(u) or u["index"] in self.elsewhere() or self.kind(u)["domain"] != LAND or u["index"] in self.retired or self.city_at(self.at(u)) \
                    or self.terrain(self.at(u)) == OCEAN or u["moves_left"] <= 0:
                continue
            cost, _ = self.field(LAND, self.at(u))
            homes = [self.at(c) for c in self.cities if self.at(c) in cost]
            if homes:
                self.go(u, min(homes, key=lambda p: cost[p]))

    def advance(self, army, target, near, base):
        close = sum(near.get(self.at(u), 10 ** 6) <= 1.4 * self.parts for u in army)
        if close * 2 >= len(army):
            self.quarry = frozenset({self.foreign_city_at(target)["owner"]})
        self.go_for(army, target, near, base)
        self.quarry = frozenset()

    def go_for(self, army, target, near, base):
        self.clear(army)
        army = [u for u in map(lambda u: self.unit(u["index"]), army) if u]
        strong = [u for u in army if self.fighter(u) and self.strength(u) >= 3]
        if len(strong) < 2 and not any(self.apart(self.at(u), target) == 1 for u in army):
            self.note("  the army is spent and goes home")
            self.marching = set()
            for u in army:
                self.travel(u, base)
            return
        today = [(u, self.reach(u, target)[1]) for u in strong + [u for u in army if u not in strong and self.fighter(u)]]
        today = [(u, left) for u, left in today if left > 0 and self.kind(u)["attack"] and not self.precious(u)]
        odds = self.forecast(today, target) if today else 0
        self.note(f"  {len(today)} can storm {self.foreign_city_at(target)['name']} today: {odds:.2f} against "
                  f"{len(self.expected(target))}{' behind walls' if self.walled(target) else ''}")
        if odds >= self.rule["storm"]:
            if self.assail(army, target):
                self.marching = set()
                for u in army:  # everybody who can comes in
                    u = self.unit(u["index"])
                    if u and u["moves_left"] > 0:
                        self.go(u, target)
                return
            army = [u for u in map(lambda u: self.unit(u["index"]), army) if u]
        movers = [u for u in army if u["moves_left"] > 0]
        taken = {self.at(u) for u in army if u["moves_left"] <= 0}
        for group in self.groups(movers):
            group = [u for u in map(lambda u: self.unit(u["index"]), group) if u and u["moves_left"] > 0]
            spot = self.night(group, near, taken) if group else None
            if not spot:
                continue
            taken.add(spot)
            self.note(f"  {len(group)} sleep at {spot}, {near[spot] / self.parts:.1f} from the walls")
            for u in sorted(group, key=lambda u: (not self.envoy(u), -self.shield(u))):
                u = self.unit(u["index"])
                if u and self.at(u) != spot:
                    self.go(u, spot)

    def settle_down(self):
        for u in list(self.units):
            if self.kind(u)["domain"] == LAND and u["moves_left"] > 0 and not self.envoy(u) and self.kind(u)["role"] < 5:
                with self.because("Nothing else to do today: it guards where it stands."):
                    self.fortify(u)

    # Money and workshops.

    def wants(self, city):
        """What a city builds: its guard, Settlers while there is land, Diplomats and shields that are wanted, attackers as
        long as they can be fed."""
        if self.at(city) in self.commissions:
            return self.commissions[self.at(city)]
        kinds = [u["name"] for u in self.units]
        kinds += [c["building"]["name"] for c in self.cities if c["building"] and c["index"] != city["index"]]
        barracks = any(i["name"] == "Barracks" for i in city["improvements"])
        shield, attacker = self.rule.get("shield", "Infantry"), self.rule.get("attacker", "Catapult")
        if self.short_of_guards(city):
            return shield
        land = self.site_cache.get("sites") or []
        if land and self.hinterland(city) and city["size"] >= 2 and city["food"] >= 1 \
                and kinds.count("Settlers") < min(self.rule.get("settlers", 5), len(land)):
            return "Settlers"
        if not barracks and kinds.count("Diplomat") < self.rule.get("envoys", 2):
            return "Diplomat"
        if not barracks and kinds.count(shield) < 2 * len(self.cities) + 2:
            return shield
        return attacker

    commissions = {}  # what a city builds whatever else is wanted, by its place

    def hinterland(self, city):
        return not self.threatened(self.at(city))

    def short_of_guards(self, city):
        p = self.at(city)
        want = self.rule["front"] if self.threatened(p) else self.rule["guards"]
        want = max(self.plan.get("guards", {}).get(p, 0), want)
        return len([u for u in self.here(p, LAND) if self.fighter(u) and self.shield(u) >= 1.5]) < want

    def economy(self):
        gold = lambda: self.state["civ"]["gold"]
        for c in sorted(self.cities, key=lambda c: (not self.short_of_guards(c), -c["shields"])):
            b, name = c["building"], self.wants(c)
            unit = b and "unit_type" in b
            if (unit or not c["shield_box"]) and not (b and b["name"] == name):
                for t in c["can_build"]["units"]:
                    if self.kinds[t]["name"] == name:
                        r = self.act("build", city=c["index"], unit_type=t)
                        c = r.get("city") or c
                        break
            price = c.get("price")
            urgent = self.short_of_guards(c) and self.threatened(self.at(c))
            if price and (urgent and price <= gold() - self.rule["reserve"] and price <= 130
                          or price <= self.rule.get("cheap", 60) and gold() - price >= self.rule.get("purse", 60)):
                self.act("buy", city=c["index"])

    def retire(self, home):
        """The retired walk to a workshop, and each turn two of them become half their price in shields there."""
        self.retired = {i for i in self.retired if self.unit(i)}
        done = 0
        for i in sorted(self.retired, key=lambda i: self.apart(self.at(self.unit(i)), home)):
            u = self.unit(i)
            if self.at(u) != home and u["moves_left"] > 0:
                u = self.go(u, home)
            city = self.city_at(home)
            if u and self.at(u) == home and city and city["building"] and city["shield_box"] < (city["required"] or 0):
                if self.act("disband", unit=i).get("ok"):
                    done += 1
                    self.look()
        return done

    def sell(self, unwanted, keep=20):
        """What only costs money becomes money, one building a city and turn; not while it calms a riot."""
        for c in list(self.cities):
            have = {b["id"] for b in c["improvements"]}
            for i in unwanted:
                if i in have:
                    if self.act("sell", city=c["index"], improvement=i).get("ok"):
                        self.note(f"{c['name']} sells its {next(b['name'] for b in c['improvements'] if b['id'] == i)}")
                    break

    # Small ships.

    def coastal(self, p):
        return self.terrain(p) == OCEAN and any(self.terrain(q) not in (None, OCEAN) for q in self.around(p))

    moored = frozenset()  # squares where ships of ours lie already: there no other sleeps

    def stages(self, start, goal, moves):
        """The voyage by days for a ship that must sleep beside land: the places of the nights, the goal last."""
        best, back, line = {start: 0}, {}, [start]
        for p in line:
            if p == goal:
                out = [goal]
                while back[out[-1]] != start:
                    out.append(back[out[-1]])
                return out[::-1]
            sea, _ = self.field(SEA, p, moves * self.parts, goal)
            for q in sorted(sea, key=lambda q: self.apart(q, goal)):
                if q not in best and q not in self.moored and (q == goal or self.coastal(q) and not self.foreign_shore(q)):
                    best[q], back[q] = best[p] + 1, p
                    line.append(q)
        return None

    def foreign_shore(self, p):
        """Beside a city that is not ours nobody sleeps."""
        return any(self.foreign_city_at(q) for q in self.around(p))

    def hug(self, ship, goal):
        """A Trireme's day toward the goal, along the shortest voyage whose every night is beside land."""
        moves = ship["moves_left"] // self.parts
        if moves <= 0 or self.at(ship) == goal:
            return ship
        plan = self.stages(self.at(ship), goal, self.kind(ship)["move"] // self.parts)
        if not plan:
            self.note(f"no safe voyage from {self.at(ship)} to {goal}")
            return ship
        way = self.way(SEA, self.at(ship), plan[0])
        return self.walk(ship, way) if way and len(way) <= moves else ship

    def embark(self, ship, people):
        """In a port those who sleep are taken along."""
        for u in people:
            if u["orders"] != 3:
                self.act("wake", unit=u["index"])
                self.act("sentry", unit=u["index"])

    def ferry(self, here, there, waiting):
        """Ships carry whoever waits in one port to another and come back for more."""
        for ship in [u for u in self.units if self.kind(u)["domain"] == SEA and self.kind(u)["hold"]]:
            ship = self.unit(ship["index"])
            if not ship or ship["moves_left"] <= 0 or ship["index"] in self.state_of("busy", set()):
                continue
            at_sea = self.terrain(self.at(ship)) == OCEAN
            aboard = [u for u in self.cargo(ship)] if at_sea else []
            queue = [u for u in self.here(here, LAND) if waiting(u)]
            if at_sea and aboard:
                self.hug(ship, there)
            elif self.at(ship) == here and queue:
                go = queue[: self.kind(ship)["hold"]]
                self.embark(ship, go)
                ship = self.hug(ship, there)
                self.look()
                self.note(f"{len(self.cargo(ship)) if ship else 0} sail from {here}")
            elif self.at(ship) != here and (queue or at_sea):
                self.hug(ship, here)

    def tally(self):
        """The day in figures, for whoever reads the log."""
        o = self.objectives()
        points = sum(n for p, n in o.items() if self.city_at(p))
        kinds = {}
        for u in self.units:
            kinds[u["name"]] = kinds.get(u["name"], 0) + 1
        c = self.state["civ"]
        war = [str(x["civ"]) for x in self.state["others"] if x["relation"] == "War"]
        self.note(f"= {points} points, {len(self.cities)} cities, {sum(c['shields'] for c in self.cities)} shields, "
                  f"gold {c['gold']}, war {''.join(war)}, " + " ".join(f"{k[:5]}{v}" for k, v in sorted(kinds.items())))

    # Holding a realm: every city has the shields and the strikers its danger asks for, and the rest moves up.

    def danger(self, p):
        """How hard a city is pressed: catapults seen near it lately count, and fade in some turns."""
        near = sum(1 for e in self.state["seen_units"] if self.kind(e)["domain"] == LAND and self.apart(self.at(e), p) <= 4
                   and self.kind(e)["attack"] * self.kind(e)["firepower"] >= self.rule.get("strong", 6) and not self.friend(e["owner"]))
        old = self.alarm.get(p, 0.0)
        self.alarm[p] = max(near, old * 0.85)
        return self.alarm[p]

    def friend(self, civ):
        return any(o["civ"] == civ and o["relation"] in ("Peace", "Alliance") for o in self.state["others"])

    def establishment(self, p):
        """(shields, strikers) for a city: a base by what it is worth, more by its danger."""
        worth, alarm = self.objectives().get(p, 0), self.danger(p)
        base = (2, 0) if worth or self.rule.get("inner", 1) > 1 else (1, 0)
        if alarm >= 0.3:
            base = (3, 2) if worth else (2, 1)
        if alarm >= 1.5:
            base = (4, 3) if worth >= 3 else (3, 2)
        least = self.plan.get("hold", {}).get(p)
        return tuple(max(a, b) for a, b in zip(base, least)) if least else base

    def striker(self, u):
        return self.fighter(u) and self.kind(u)["attack"] * self.kind(u)["firepower"] >= self.rule.get("striker", 4) and not self.precious(u)

    def shieldman(self, u):
        return self.fighter(u) and self.kind(u)["defense"] >= 2 and not self.striker(u)

    def garrisons(self):
        """Spare men walk to the city that lacks most, the nearest first; what each city still lacks is what it builds."""
        need, have = {}, {}
        for c in self.cities:
            p = self.at(c)
            need[p] = list(self.establishment(p))
            have[p] = [[u for u in self.here(p, LAND) if self.shieldman(u)], [u for u in self.here(p, LAND) if self.striker(u)]]
        on_way = {}
        for i, goal in list(self.orders_out.items()):
            u = self.unit(i)
            if not u or not self.city_at(goal) or self.at(u) == goal:
                self.orders_out.pop(i)
            else:
                on_way.setdefault(goal, []).append(u)
        for kind in (1, 0):
            test = self.striker if kind else self.shieldman
            lack = {p: need[p][kind] - len(have[p][kind]) - sum(test(u) for u in on_way.get(p, ())) for p in need}
            spare = []
            for p in need:
                extra = len(have[p][kind]) - need[p][kind]
                spare += sorted(have[p][kind], key=lambda u: -self.strength(u) if kind else -self.shield(u))[max(need[p][kind], 0):] if extra > 0 else []
            spare += [u for u in self.units if test(u) and not self.city_at(self.at(u)) and u["index"] not in self.orders_out
                      and u["index"] not in self.elsewhere() | self.retired and self.terrain(self.at(u)) != OCEAN]
            for p in sorted(lack, key=lambda p: (-self.objectives().get(p, 0) * (self.alarm.get(p, 0) > 0.3), -lack[p])):
                if lack[p] <= 0 or not spare:
                    continue
                cost, _ = self.field(LAND, p, through=True)
                for u in sorted(spare, key=lambda u: cost.get(self.at(u), 10 ** 6))[: lack[p]]:
                    if cost.get(self.at(u), 10 ** 6) <= self.rule.get("march", 12) * self.parts:
                        self.orders_out[u["index"]] = p
                        spare.remove(u)
                        lack[p] -= 1
            self.lack = {**getattr(self, "lack", {}), **{(p, kind): n for p, n in lack.items()}}
            if self.rule.get("reinforce", True):
                self.reinforce(test, spare, have, on_way, kind)
        for i, goal in self.orders_out.items():
            u = self.unit(i)
            if u and u["moves_left"] > 0:
                name = (self.city_at(goal) or {}).get("name", "a city of ours")
                with self.because(f"{name} has fewer men than it needs."):
                    self.travel(u, goal)
        for u in list(self.units):  # nobody without a task stays outside
            u = self.unit(u["index"])
            if u and self.fighter(u) and u["index"] not in self.orders_out and u["index"] not in self.elsewhere() | self.retired \
                    and not self.city_at(self.at(u)) and self.terrain(self.at(u)) != OCEAN and u["moves_left"] > 0:
                cost, _ = self.field(LAND, self.at(u))
                homes = [q for q in need if q in cost]
                if homes:
                    with self.because("It has no task out here and goes to the nearest city of ours."):
                        self.go(u, min(homes, key=lambda q: cost[q]))

    colonies = 0       # how many Settlers at once look for new land
    envoys_wanted = 0  # how many Diplomats the workshops keep
    saving = False     # gold is for cities, not for soldiers

    def pressure(self, p):
        return self.alarm.get(p, 0) * (1 + self.objectives().get(p, 0)) + 0.1 * self.objectives().get(p, 0)

    def reinforce(self, test, spare, have, on_way, kind):
        """Who is needed nowhere goes where the pressure for each man is greatest, if it is much greater than where he is."""
        count = {p: len(h[kind]) + sum(test(u) for u in on_way.get(p, ())) for p, h in have.items()}
        for goal in self.orders_out.values():
            if goal in count:
                count[goal] += 0
        for u in list(spare):
            here = self.at(u)
            if u["index"] in self.orders_out or here not in count:
                continue
            cost, _ = self.field(LAND, here, through=True)
            able = [p for p in count if cost.get(p, 10 ** 6) <= self.rule.get("march", 12) * self.parts and p != here]
            if not able:
                continue
            p = max(able, key=lambda p: self.pressure(p) / (1 + count[p]))
            if self.pressure(p) / (1 + count[p]) > 0.3 + 2 * self.pressure(here) / max(count[here], 1):
                self.orders_out[u["index"]] = p
                count[p] += 1
                count[here] -= 1

    def lost(self):
        """Cities that count for the victory and were ours."""
        now = {self.at(c) for c in self.cities}
        self.once |= now
        return sorted((p for p in self.objectives() if p in self.once - now and self.foreign_city_at(p)),
                      key=lambda p: -self.objectives()[p])

    def win_back(self):
        """What was lost is bought back: a city that was ours costs half. Failing that, those who are near storm it."""
        gone = self.lost()
        if not gone:
            self.fronts.pop("back", None)
            return
        guess = self.rule.get("ransom", 180)
        self.note(f"lost: {gone}, asked {[self.prices.get(p) for p in gone]}")
        if not hasattr(self, "market"):
            self.dash([(p, min(self.prices.get(p, guess), guess)) for p in gone], days=9)
        near = {p: self.nearness(p) for p in gone}

        def spared(u):
            p = self.city_at(self.at(u)) and self.at(u)
            if not self.striker(u) and self.shield(u) < 1.5:
                return False
            return not p or sum(self.striker(x) for x in self.here(p, LAND)) > self.establishment(p)[1] // 2 or not self.striker(u)

        def power(p):
            return sum(self.strength(u) >= 6 and near[p].get(self.at(u), 10 ** 6) <= 9 * self.parts and spared(u) for u in self.units)
        best = max(gone, key=lambda p: (power(p), self.objectives()[p]))
        if power(best) >= 3 or self.fronts.get("back", {}).get("army"):
            self.campaign([best], "back", lambda u: near[best].get(self.at(u), 10 ** 6) <= 9 * self.parts and spared(u)
                          and u["index"] not in self.orders_out)

    def thrift(self):
        """Quiet cities that starve for shields let their worst surplus men go."""
        for c in list(self.cities):
            p = self.at(c)
            if c["shields"] >= 2 or not c["support"] or self.alarm.get(p, 0) > 0.3:
                continue
            here = [u for u in self.here(p, LAND) if self.fighter(u) and u["home_city"] is not None and not self.precious(u)]
            keep = self.establishment(p)
            idle = sorted((u for u in here), key=lambda u: (self.strength(u) >= 3, self.shield(u), u["veteran"]))
            if len(self.here(p, LAND)) > sum(keep) + 1 and idle and c["building"] and (c["shield_box"] or 0) < (c["required"] or 0):
                self.act("disband", unit=idle[0]["index"])
                self.look()

    def workshops(self):
        """Each city builds what it or its neighbours lack; gold goes first where a point is in danger."""
        gone = self.lost()
        saved = min([self.prices.get(p, 180) for p in gone] or [60])
        saved = min(saved, 300) + self.rule["reserve"]
        gold = lambda: self.state["civ"]["gold"]
        envoys = sum(self.envoy(u) for u in self.units) + sum(bool(c["building"]) and c["building"]["name"] == "Diplomat" for c in self.cities)
        settlers = sum(u["name"] == "Settlers" for u in self.units)
        shield, attacker = self.rule.get("shield", "Infantry"), self.rule.get("attacker", "Catapult")

        def urgency(c):
            p = self.at(c)
            return -(self.alarm.get(p, 0) * (1 + self.objectives().get(p, 0)) + 2 * max(self.lack.get((p, 0), 0), 0))
        total = sum(max(n, 0) for (_, k), n in self.lack.items() if k == 1)
        for c in sorted(self.cities, key=urgency):
            p = self.at(c)
            barracks = any(i["name"] == "Barracks" for i in c["improvements"])
            men = len([u for u in self.here(p, LAND) if self.shieldman(u)])
            if men < self.establishment(p)[0] and (men < 2 or self.lack.get((p, 0), 0) > 0):
                name = shield
            elif self.lack.get((p, 1), 0) > 0 or barracks or total > 0 and c["shields"] >= 2:
                name = attacker
            else:
                name = shield
            land = self.site_cache.get("sites") or []
            if self.colonies and land and c["size"] >= 2 and self.alarm.get(p, 0) < 0.3 and men >= 1 and settlers < min(self.colonies, len(land)) \
                    and (c["food"] >= 0 or c["size"] >= 4) and c["shields"] >= 1:
                name = "Settlers"
                settlers += 1
            name = self.commissions.get(p, name)
            b = c["building"]
            ways = self.field(LAND, p, through=True)[0] if any(getattr(self, "envoy_lack", {}).values()) else {}
            asked = [q for q, n in getattr(self, "envoy_lack", {}).items() if n > 0 and ways.get(q, 10 ** 6) <= 15 * self.parts]
            if p in self.commissions:
                pass
            elif asked and self.alarm.get(p, 0) < 0.5 and c["shields"] >= 1:
                name = "Diplomat"
                self.envoy_lack[asked[0]] -= 1
            elif b and b["name"] == "Diplomat" and envoys <= max(self.envoys_wanted, 3 if gone else 0):
                name = "Diplomat"
            elif envoys < max(self.envoys_wanted, 3 if gone else 0) and self.alarm.get(p, 0) < 0.3 and c["shields"] >= 1:
                name = "Diplomat"
                envoys += 1
            if (b and "unit_type" in b or not c["shield_box"]) and not (b and b["name"] == name):
                for t in c["can_build"]["units"]:
                    if self.kinds[t]["name"] == name:
                        c = self.act("build", city=c["index"], unit_type=t).get("city") or c
                        break
            price, alarm = c.get("price"), self.alarm.get(p, 0)
            if not price:
                continue
            if self.commissions.get(p) and price <= gold() - 5:
                self.act("buy", city=c["index"])
                continue
            if self.colonies and price <= min(gold() - 5, 90) and (name == "Settlers" or men == 0 and name == shield):
                self.act("buy", city=c["index"])
                continue
            if self.saving and not (alarm >= 1 and self.objectives().get(p, 0) >= 3 and men < 3) and name != "Diplomat":
                continue
            if alarm >= 0.5 and self.lack.get((p, 0), 0) + self.lack.get((p, 1), 0) > 0 and price <= min(gold() - 5, 170) \
                    or price <= 45 and gold() - price >= saved \
                    or name == "Diplomat" and price <= gold() - 5 and envoys <= 3:
                self.act("buy", city=c["index"])

    def hold(self):
        """A day of holding what we have."""
        self.blocked, self.front = set(), "hold"
        self.sally()
        self.raid()
        self.quiet()
        self.busy()
        self.win_back()
        self.front = "hold"
        self.garrisons()
        self.thrift()
        self.workshops()
        self.settle_down()
