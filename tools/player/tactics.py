"""Read-only tactical estimates. No Seat object, pipe, player policy or game RNG is retained."""
import heapq
import math
import random
from collections import defaultdict

from fleet import Fleet
from seat import Seat
from skills import AIR, CARRIER, FIGHTER, LAND, OCEAN, SEA, SUBMARINE, Player, battle, road_level, round_chance

COMMANDS = frozenset("""defence garrisons reinforce reserves odds combat assault bombard counterattack
reach route distance eta targets operation assemble campaign opportunities fleet cargo transport landing supply""".split())


def at(u):
    return u["x"], u["y"]


def ids(units):
    return [u["index"] for u in units]


class LandSteps:
    """What a step on land costs from each square, kept from one View of a seat to the next until a square or the rules change. A seat that
    has one (`land_steps`) has its searches answered out of it: the same answers, sooner. It is no knowledge: a copy begins empty."""

    def __init__(self):
        self.view, self.squares, self.rules, self.steps = None, {}, None, {}

    def __deepcopy__(self, memo):
        return LandSteps()

    def follow(self, view):
        rules = [view.hello.get(k) for k in ("terrain", "terrain_of_maps", "ways")]
        same = self.rules is not None and self.parts == view.parts and all(a is b for a, b in zip(rules, self.rules))
        if not same or len(self.squares) != len(view.squares):
            self.steps = {}
        else:
            for p, q in view.squares.items():
                if self.squares.get(p) != q:
                    for steps in self.steps.values():
                        for near in (p, *view.around(p)):
                            steps.pop(near, None)
        self.view, self.squares, self.rules, self.parts = view, dict(view.squares), rules, view.parts

    def of(self, view, flags, reverse):
        """For each square already asked for its neighbours on land, each with the cost; `more` adds another."""
        if self.view is not view:
            self.follow(view)
        flags &= 0x200
        known = self.steps.setdefault((flags, reverse), {})

        def more(p):
            known[p] = [(q, view.cost(LAND, *((q, p) if reverse else (p, q)), flags)) for q in view.around(p)
                        if q in view.squares and not view.ground(q).get("closed") and view.terrain(q) != OCEAN]
            return known[p]
        return known, more


class View:
    """Borrow pure seat geometry and skill calculations only, without inheriting action methods."""
    step, around, apart, ground = Seat.step, Seat.around, Seat.apart, Seat.ground
    kind, flag, terrain, defence = Player.kind, Player.flag, Player.terrain, Player.defence
    at, rivers = staticmethod(at), True

    def __init__(self, seat):
        self.hello, self.state, self.squares = seat.hello, seat.state, seat.squares
        self.land_steps = getattr(seat, "land_steps", None)
        self.kinds, self.parts, self.width, self.flat = seat.kinds, seat.parts, seat.width, seat.flat
        self.units = self.state["units"]
        self.home = {at(c): c for c in self.state["cities"]}
        self.away = {at(c): c for c in self.state["seen_cities"]}
        self.points = {at(c): c["points"] for c in (self.hello.get("scenario") or {}).get("objectives", [])}
        # Where wonders are points, a town is worth those in it as well; of a town nobody has seen one does not know where it lies.
        places = {c["index"]: p for p, c in [*self.away.items(), *self.home.items()]}
        for wonder in self.state.get("wonders") or []:
            p = places.get((wonder["in"] or {}).get("index"))
            if p:
                self.points[p] = self.points.get(p, 0) + 1
        self.ties = {c["civ"]: c["relation"] for c in self.state["others"]}
        self.ours, self.theirs = defaultdict(list), defaultdict(list)
        self.zones, self.risk = set(), set()
        self.hostiles = []
        self.carriers = {at(u) for u in self.units if self.flag(u, CARRIER)}
        for u in self.units:
            self.ours[at(u)].append(u)
        for u in self.state["seen_units"]:
            self.theirs[at(u)].append(u)
            relation = self.ties.get(u["owner"])
            if relation == "Alliance":
                continue
            near = self.around(at(u))
            if self.terrain(at(u)) not in (None, OCEAN):
                self.zones.update(p for p in near if p not in self.home and p not in self.away
                                  and self.terrain(p) not in (None, OCEAN))
            if relation not in ("Peace", "CeaseFire") and self.kind(u)["attack"]:
                self.hostiles.append(u)
                self.risk.update(near)

    def city_at(self, p):
        return self.home.get(p)

    def foreign_city_at(self, p):
        return self.away.get(p)

    def foes_at(self, p):
        return self.theirs.get(p, [])

    def walled(self, p):
        if p in self.home:
            return any(i["id"] == 8 for i in self.home[p].get("improvements", []))
        return self.away.get(p, {}).get("walled")

    def place(self, text):
        if "," in text:
            x, y = map(int, text.split(","))
            if (x + y) % 2 == 0 and 0 <= x < self.width and 0 <= y // 1024 < self.hello["map"].get("maps", 1) \
                    and y % 1024 < self.hello["map"]["height"]:
                return x, y
        cities = [p for p, c in {**self.home, **self.away}.items()
                  if text.casefold() == c["name"].casefold() or text == str(c["index"])]
        if len(cities) != 1:
            raise ValueError("use a unique known city, city index or X,Y")
        return cities[0]

    def defender(self, k):
        return k["domain"] == LAND and k["role"] in (0, 1) and (k["defense"] or 0) > 0 and not k.get("hold")

    def nearby(self, target):
        return [u for u in self.hostiles if u["y"] // 1024 == target[1] // 1024
                and self.apart(at(u), target) <= max(5, (self.kind(u)["move"] or 0) // self.parts)]

    def danger(self, target, routes=False):
        rows = []
        # For a requested city, also screen distant units connected by roads.
        # Price terrain in the direction of attack. Enemy movement remaining,
        # passage and enemy-specific zones are unknown, so assume free passage.
        fields = {}
        near = self.nearby(target)
        for u in self.hostiles if routes else near:
            if at(u)[1] // 1024 != target[1] // 1024:
                continue
            k = self.kind(u)
            steps = self.apart(at(u), target)
            turns = math.ceil(steps * self.parts / k["move"]) if k["move"] else None
            estimate = None
            if routes and k["domain"] == LAND and target in self.squares and k["move"]:
                flags = (k["flags"] or 0) & 0x200
                if flags not in fields:
                    fields[flags] = self.field(LAND, target, flags, reverse=True, passage=True)[0]
                cost = fields[flags].get(at(u))
                if cost is not None:
                    estimate = max(1, math.ceil(cost / k["move"]))
            if u not in near and (estimate is None or estimate > 2):
                continue
            rows.append(dict(unit=u["index"], attack=k["attack"], steps=steps, full_moves_plain_estimate=turns,
                             known_land_moves_estimate=estimate,
                             relation=self.ties.get(u["owner"], "unknown")))
        return rows

    def shield(self, u):
        hp = u["hp"] / u["hp_most"] if u.get("hp") and u.get("hp_most") else 0
        return self.kind(u)["defense"] * (1.5 if u["veteran"] else 1) * (0.3 + 0.7 * hp)

    def guard(self, p):
        c = self.home[p]
        here = self.ours.get(p, [])
        guards = sorted((u for u in here if self.defender(self.kind(u))), key=self.shield, reverse=True)
        threats, points = self.nearby(p), self.points.get(p, 0)
        need = 1 + bool(points) + bool(threats) + len(threats) // 3
        return dict(city=c["name"], index=c["index"], points=points, defenders=ids(guards),
                    need=need, short=max(0, need - len(guards)), threats=ids(threats),
                    spare=ids(guards[need:]), shield_estimate=round(sum(map(self.shield, guards)), 2),
                    other=ids(u for u in here if u not in guards),
                    counterattack=ids(u for u in here if self.kind(u)["attack"] and u["moves_left"] > 0))

    def garrisons(self):
        return sorted(map(self.guard, self.home), key=lambda g: (
            -bool(g["short"]), -bool(g["threats"]), -g["points"], -g["short"], g["index"]))

    def reserves(self):
        spare = {i for p in self.home for i in self.guard(p)["spare"]}
        return [u for u in self.units if self.defender(self.kind(u)) and self.terrain(at(u)) != OCEAN
                and (at(u) not in self.home or u["index"] in spare)]

    def cost(self, domain, p, q, flags):
        if domain == LAND and flags & 0x200 and min(road_level(self.squares[t][5]) for t in (p, q)) < 2:
            return (self.hello.get("ways") or {}).get("road", 1) or 1
        return Player.cost(self, domain, p, q)

    def field(self, domain, start, flags=0, goal=None, budget=None, careful=False, reverse=False, passage=False):
        """Known squares only. Reverse search prices each forward edge, including its destination."""
        if start not in self.squares:   # a town one has only heard of: no way is known to lead there
            return {start: 0}, {}
        if domain == LAND and self.land_steps is not None:
            return self.land_field(start, flags, goal, budget, careful, reverse, passage)
        best, via, heap = {start: 0}, {}, [(0, start)]
        while heap:
            d, p = heapq.heappop(heap)
            if d != best[p]:
                continue
            if p == goal:
                break
            if not passage and p != start and (p in self.away or p in self.theirs or domain == SEA and p in self.home):
                continue
            if budget is not None and (d >= budget or domain == AIR and p != start and self.airbase(p)):
                continue
            for q in self.around(p):
                if q not in self.squares or domain != AIR and self.ground(q).get("closed"):
                    continue
                water = self.terrain(q) == OCEAN
                if domain == LAND and water or domain == SEA and not water and q not in self.home:
                    continue
                a, b = (q, p) if reverse else (p, q)
                if not passage and domain == LAND and not flags & 2 and a in self.zones and b in self.zones \
                        and b not in self.ours and b not in self.theirs:
                    continue
                n = d + self.cost(domain, a, b, flags) + (self.parts * 3 if careful and b in self.risk else 0)
                if (budget is None or n <= budget) and n < best.get(q, math.inf):
                    via[q], best[q] = p, n
                    heapq.heappush(heap, (n, q))
        return best, via

    def land_field(self, start, flags, goal, budget, careful, reverse, passage):
        """`field` on land out of the kept steps, square for square in the same order."""
        known, more = self.land_steps.of(self, flags, reverse)
        best, via, heap = {start: 0}, {}, [(0, start)]
        away, theirs, ours, zones, risk = self.away, self.theirs, self.ours, self.zones, self.risk
        barred, fear, pop, push = not passage and not flags & 2, self.parts * 3 if careful else 0, heapq.heappop, heapq.heappush
        while heap:
            d, p = pop(heap)
            if d != best[p]:
                continue
            if p == goal:
                break
            if not passage and p != start and (p in away or p in theirs) or budget is not None and d >= budget:
                continue
            zone = barred and p in zones
            for q, cost in known.get(p) or more(p):
                b = p if reverse else q
                if zone and q in zones and b not in ours and b not in theirs:
                    continue
                n = d + cost + (fear if fear and b in risk else 0)
                if (budget is None or n <= budget) and n < best.get(q, math.inf):
                    via[q], best[q] = p, n
                    push(heap, (n, q))
        return best, via

    def path(self, u, target, careful=False):
        k, start = self.kind(u), at(u)
        if target not in self.squares or start not in self.squares or start[1] // 1024 != target[1] // 1024:
            return None
        best, via = self.field(k["domain"], start, k["flags"] or 0, target, careful=careful)
        if target not in best:
            return None
        steps = [target]
        while steps[-1] != start:
            steps.append(via[steps[-1]])
        steps.reverse()
        return self.journey(u, steps)

    def airbase(self, p):
        return p in self.home or p in self.carriers or self.squares[p][5] & 0x42 == 0x42

    def journey(self, u, steps):
        k, left = self.kind(u), u["moves_left"]
        rate, turns, cost = k["move"], 0, 0
        for a, b in zip(steps, steps[1:]):
            n = self.cost(k["domain"], a, b, k["flags"] or 0)
            if left <= 0 or left < n and left < rate:
                if not rate:
                    return None
                turns += 1
                left = rate
            left, cost = max(0, left - n), cost + n
            if k["domain"] == AIR and self.airbase(b):
                left = 0
        end = steps[-1]
        contact = end in self.away or end in self.theirs
        owners = {u["owner"] for u in self.foes_at(end)}
        if end in self.away:
            owners.add(self.away[end]["owner"])
        return dict(steps=steps, fragments=cost, turns_estimate=turns, left=left,
                    exposed_steps=[q for q in steps[1:] if q in self.risk],
                    contact=contact, relations={str(o): self.ties.get(o, "unknown") for o in sorted(owners)})

    def arrive(self, target, units):
        # One reverse search per distinct land movement class, not one search per soldier.
        paths, result = {}, []
        if target not in self.squares or self.terrain(target) == OCEAN or self.ground(target).get("closed"):
            return []
        for u in units:
            if at(u) == target:
                continue
            flags = (self.kind(u)["flags"] or 0) & 0x202
            if flags not in paths:
                paths[flags] = self.field(LAND, target, flags, reverse=True)[1]
            via = paths[flags]
            if at(u) not in via:
                continue
            path = [at(u)]
            while path[-1] != target:
                path.append(via[path[-1]])
            trip = self.journey(u, path)
            if trip:
                result.append(dict(unit=u["index"], origin=at(u), turns_estimate=trip["turns_estimate"],
                                   order=u.get("orders"), exposed_steps=len(trip["exposed_steps"])))
        return sorted(result, key=lambda x: (x["turns_estimate"], x["exposed_steps"], x["unit"]))

    def duel(self, u, target):
        defenders = self.foes_at(target)
        k = self.kind(u)
        info = dict(unit=u["index"], target=target, seen=ids(defenders), win_estimate=None,
                    adjacent=target in self.around(at(u)), moves_left=u["moves_left"],
                    stack_mates=ids(f for f in self.ours[at(u)] if f != u), walls=self.walled(target))
        if not defenders or target not in self.squares or any(not v.get("hp") for v in [u, *defenders]):
            return dict(info, reason="defenders, terrain or HP unknown")
        if any(not self.kind(v).get("firepower") or self.kind(v).get("defense") is None for v in [u, *defenders]):
            return dict(info, reason="combat rules incomplete")
        if not k["attack"] or u["moves_left"] <= 0:
            return dict(info, reason="no attack or movement")
        if target not in self.away and any(self.kind(d)["domain"] == AIR for d in defenders) and not self.flag(u, FIGHTER):
            return dict(info, reason="air defender, cannot assume attack possible")
        d = max(defenders, key=lambda v: self.defence(v, target, u))
        e = self.kind(d)
        a = k["attack"] * (12 if u["veteran"] else 8) * min(self.parts, u["moves_left"]) // self.parts
        # engine::combat::attack_in_context applies this in real combat,
        # after scaling by the movement left. This view is the human seat.
        if self.hello.get("difficulty") == 0:
            a *= 2
        b = self.defence(d, target, u)
        fire, back = max(1, k["firepower"]), max(1, e["firepower"])
        if k["domain"] == SEA and e["domain"] == LAND:
            fire = back = 1
        if self.flag(d, SUBMARINE):
            back = 1
        if e["domain"] == SEA and self.terrain(target) != OCEAN and k["domain"] != SEA:
            fire, back = fire * 2, 1
        wins, losses = math.ceil(d["hp"] / fire), math.ceil(u["hp"] / back)
        p = round_chance(a, b)
        chance = battle(a, b, wins, losses)
        # Win on the last hit with exactly j losses; a dead attacker contributes zero HP.
        hp = sum((u["hp"] - j * back) * math.comb(wins + j - 1, j) * p**wins * (1-p)**j
                 for j in range(losses))
        return dict(info, defender_estimate=d["index"], attack=a, defence=b, firepower=[fire, back],
                    win_estimate=round(chance, 4), mean_hp_if_won=round(hp / chance, 2) if chance else None,
                    mean_hp_lost=round(u["hp"] - hp, 2), veteran=u["veteran"], defender_veteran=d["veteran"],
                    terrain_defence=self.ground(target)["defense"], river=bool(self.squares[target][4]),
                    assumption="visible duel, city defenders assumed fortified, current movement; legality and unseen modifiers unknown")

    def assault(self, target, bombard):
        adjacent = [u for u in self.units if at(u) in self.around(target) and u["moves_left"] > 0
                    and self.kind(u)["attack"] and (self.kind(u)["domain"] != LAND) == bombard
                    and (bombard or self.terrain(at(u)) != OCEAN)]
        foes = self.foes_at(target)
        result = dict(visible_defenders=ids(foes), duels=[self.duel(u, target) for u in adjacent],
                      clear_visible_estimate=None, occupation_candidates=ids(u for u in adjacent if not bombard),
                      nearby_rivals=ids(self.nearby(target)), size=self.away.get(target, {}).get("size"),
                      risk="check legality, retaliation, population loss and occupation separately")
        if adjacent and foes and not bombard and all(d["win_estimate"] is not None for d in result["duels"]) \
                and all(self.kind(d)["domain"] == LAND for d in foes):
            # The existing forecast mutates only these local fields. Never ask it to fabricate unseen defenders.
            self.dice = random.Random(0)
            result["clear_visible_estimate"] = round(Player.forecast(
                self, [(u, u["moves_left"]) for u in adjacent], target, games=256), 3)
        return result

    def expected(self, target):
        return self.foes_at(target)

    def footing(self, p):
        return self.ground(p)["defense"] or 2

    def fleet(self, target=None):
        ships = [u for u in self.units if self.kind(u)["domain"] == SEA]
        rows = []
        for u in ships:
            p, hold = at(u), self.kind(u)["hold"] or 0
            row = dict(ship=u["index"], at=p, capacity=hold, moves_left=u["moves_left"],
                       special_cargo=self.flag(u, CARRIER | SUBMARINE),
                       adjacent_danger=p in self.risk, escorts=ids(s for s in ships if s != u and self.kind(s)["attack"]
                                                                and self.apart(at(s), p) <= 1))
            if hold and not self.flag(u, CARRIER | SUBMARINE):
                row["co_located_land"] = ids(v for v in self.ours[p] if self.kind(v)["domain"] == LAND)
                if target:
                    row["landings"] = []
                    for _, cost, land, water in Fleet.landings(self, u, target):
                        if self.ground(land).get("closed"):
                            continue
                        # Ships pay one point per step; reuse the distances from Fleet's single search.
                        remaining = max(0, cost - u["moves_left"])
                        rate = self.kind(u)["move"]
                        turns = 0 if not remaining else math.ceil(remaining / rate) if rate else None
                        row["landings"].append(dict(land=land, water=water, sail_turns=turns))
                        if len(row["landings"]) == 3:
                            break
            rows.append(row)
        return dict(ships=rows, cargo="assignment to individual ships unknown",
                    ports=[p for p in self.home if any(self.terrain(q) == OCEAN for q in self.around(p))],
                    no_visible_lift=ids(u for u in self.units if self.kind(u)["domain"] == LAND
                                        and self.terrain(at(u)) == OCEAN
                                        and not any(self.kind(s)["domain"] == SEA and self.kind(s)["hold"] and not self.flag(s, CARRIER | SUBMARINE)
                                                    for s in self.ours[at(u)])))

    def targets(self):
        def row(p, c):
            return dict(city=c["name"], index=c["index"], at=p, points=self.points.get(p, 0),
                        steps_from_city=min((self.apart(q, p) for q in self.home if q[1] // 1024 == p[1] // 1024),
                                            default=None),
                        visible=ids(self.foes_at(p)), walls=self.walled(p),
                        relation=self.ties.get(c["owner"], "unknown"))
        return sorted((row(p, c) for p, c in self.away.items()),
                      key=lambda x: (-x["points"], x["steps_from_city"] if x["steps_from_city"] is not None
                                     else math.inf, len(x["visible"]), x["index"]))

    def operation(self, p):
        forces = [u for u in self.reserves() if self.kind(u)["attack"]]
        arrivals = self.arrive(p, forces)
        need = len(self.foes_at(p)) + 1
        eta = arrivals[need-1]["turns_estimate"] if len(arrivals) >= need else None
        deadline = (self.hello.get("scenario") or {}).get("last_turn")
        return dict(points=self.points.get(p, 0), seen=ids(self.foes_at(p)),
                    contact_estimates=arrivals, visible_plus_one=need, short=max(0, need-len(arrivals)),
                    assembly_turns_estimate=eta, before_deadline=(
                        self.state["turn"] + eta < deadline if deadline and eta is not None else None),
                    adjacent=self.assault(p, False), note="arrival at contact only; unseen garrison unknown")


def garrisons(seat):
    return View(seat).garrisons()


def query(seat, command, args):
    v = View(seat)
    if command not in COMMANDS:
        raise ValueError("unknown tactical command")
    if command in ("targets", "opportunities", "campaign"):
        return v.targets()
    if command == "garrisons":
        return v.garrisons()
    if command == "reserves":
        return [dict(unit=u["index"], at=at(u), order=u.get("orders")) for u in v.reserves()]
    if command in ("fleet", "cargo", "transport", "supply"):
        return v.fleet()
    if command == "distance":
        if len(args) != 2:
            raise ValueError("distance A B (city indexes or X,Y)")
        a, b = map(v.place, args)
        return dict(straight_steps=v.apart(a, b) if a[1] // 1024 == b[1] // 1024 else None)
    if command in ("reach", "route", "eta", "odds", "combat"):
        if not args:
            raise ValueError("expected unit index")
        u = next((u for u in v.units if str(u["index"]) == args[0]), None)
        if not u:
            raise ValueError("unknown own unit")
        k = v.kind(u)
        if command == "reach":
            best, _ = v.field(k["domain"], at(u), k["flags"] or 0, budget=u["moves_left"])
            return dict(moves_left=u["moves_left"], parts=v.parts,
                        tiles=[q for q in best if q != at(u) and q not in v.theirs and q not in v.away],
                        contacts=[q for q in best if q in v.theirs or q in v.away],
                        note="estimated; excludes partial-move rolls, check aircraft fuel")
        p = v.place(" ".join(args[1:]))
        if command in ("odds", "combat"):
            return v.duel(u, p)
        trip = v.path(u, p)
        alt = v.path(u, p, True) if trip and trip["exposed_steps"] else None
        return dict(route=trip, alternative=alt if alt != trip else None, moves_left=u["moves_left"],
                    parts=v.parts, fuel=u.get("fuel"), note="known terrain, visible zones; contact stops travel, "
                    "fuel and incidents unchecked" if trip else "no known direct route in domain with visible zones")
    p = v.place(" ".join(args))
    if command == "landing":
        return v.fleet(p)
    if command in ("operation", "assemble", "assault", "bombard"):
        if p not in v.away:
            raise ValueError("expected known foreign city")
        return v.assault(p, command == "bombard") if command in ("assault", "bombard") else v.operation(p)
    if p not in v.home:
        raise ValueError("expected own city")
    if command == "counterattack":
        return [v.duel(u, q) for q in v.around(p) if q in v.theirs for u in v.ours.get(p, [])
                if v.kind(u)["attack"] and u["moves_left"] > 0]
    if command == "reinforce":
        return v.arrive(p, v.reserves())
    c = v.home[p]
    return dict(**v.guard(p), nearby_estimates=v.danger(p, routes=True), walls=v.walled(p), terrain_defence=v.footing(p) if p in v.squares else None,
                fortified=ids(u for u in v.ours.get(p, []) if u.get("orders") == 2),
                veteran=ids(u for u in v.ours.get(p, []) if u["veteran"]),
                buildable_defenders=[v.kinds[i]["name"] for i in c.get("can_build", {}).get("units", [])
                                      if v.defender(v.kinds[i])],
                building=c.get("building"), price_current=c.get("price"), turns=c.get("turns"))
