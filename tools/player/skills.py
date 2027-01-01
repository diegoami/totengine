"""What a player can do in any scenario, on top of the seat (`seat.py`): judge a battle, find ways, strike from the air
and fly home, land and take a city, walk in, garrison, dock, keep order. The plan of a scenario says where and when.

Everything here knows only what the seat was told. Numbers a person would call judgement are in `DEFAULTS`; a plan may
replace them.
"""
import heapq
import math
import random
from functools import lru_cache

from seat import Seat

LAND, AIR, SEA = 0, 1, 2
OCEAN = 10
# Unit flags of the Rules.
AMPHIBIOUS, SUBMARINE, FIGHTER, HOWITZER, CARRIER, PARATROOPER, PIKEMEN, MISSILE, AEGIS = (
    0x4, 0x8, 0x10, 0x40, 0x80, 0x100, 0x400, 0x1000, 0x2000)

DEFAULTS = {
    "strike": 0.45,     # least chance to attack a city's garrison from the air
    "assault": 0.55,    # the same for soldiers
    "hunt": 0.75,       # the same for an enemy in the open
    "near": 4,          # an enemy so near one of our places is hunted
    "guards": 4,        # soldiers a place should have
    "expect": 4,        # defenders of a city nobody has looked into
    "force": 1.0,       # attackers an army needs for each defender
    "wear": 0.35,       # an army twice as strong as the garrison attacks at these odds too
    "money": 60,        # gold kept when buying
}


@lru_cache(None)
def round_chance(a, d):
    """The attacker wins a round when rand % a > rand % d."""
    if a <= 1:
        return 0.0
    d = max(d, 1)
    return sum(min(i, d) for i in range(a)) / (a * d)


@lru_cache(None)
def battle(a, d, wins, losses):
    """The attacker needs `wins` rounds before he loses `losses`."""
    p = round_chance(a, d)
    return sum(math.comb(wins - 1 + k, k) * p ** wins * (1 - p) ** k for k in range(losses))


def road_level(works):
    """0 none, 1 a road, 2 a railroad; a city is all of it."""
    city = works & 0xC2 == 0x02
    return 2 if works & 0x20 or city else 1 if works & 0x10 else 0


class Roads:
    """What the searches for ways remember: for each square the neighbours that can be entered, and what the step costs. It holds
    until something is other on one of the two squares. It is no knowledge of the player's: a copy begins empty."""

    def __init__(self):
        self.squares, self.steps = None, ({}, {})

    def __deepcopy__(self, memo):
        return Roads()

    def forget(self, place, around):
        for steps in self.steps:
            for p in (place, *around):
                steps.pop(p, None)

    def follow(self, squares, around):
        """The squares as they are now."""
        old = self.squares
        if old is squares:
            return
        self.squares = squares
        if old is None or len(old) != len(squares):
            self.steps = {}, {}
            return
        for p, q in squares.items():
            if old.get(p) != q:
                self.forget(p, around(p))


class Player(Seat):
    roads = None  # begins with the first search

    def __init__(self, scenario, civ, seed, plan=None, log=None, **more):
        self.plan = plan or {}
        self.rule = {**DEFAULTS, **self.plan.get("rules", {})}
        self.log, self.blocked, self.walls = log, set(), set()
        self.known, self.dice = {}, random.Random(seed)  # garrisons last seen; the player's own dice
        self.garrison, self.armies = {}, {}  # by the city's place: defenders last counted; the army sent there
        super().__init__(scenario, civ, seed, **more)
        self.parts = self.hello["move_fragments"]

    # Talks: hear everybody, sign nothing for nothing, take money. A cease-fire that was paid for is one we may end.

    ACCEPT = ("EMISSARY", "GIVECASH", "CASHFORPEACE", "GROVEL")

    def on_question(self, q):
        if q["ask"] == "emissary" and q["section"].startswith("VIOLATOR"):  # our troops near a city of theirs: no is war
            self.note(f"civ {q['civ']}: our troops leave")
            return {"answer": 1}
        if q["ask"] == "emissary":
            if self.rule.get("honest"):  # one who means to keep what he has makes peace, and pays a little for it
                gold = self.state["civ"]["gold"] if self.state else 0
                tribute = q["section"].startswith("TRIBUTE") and q["gold"] <= min(self.rule.get("tribute", 0), gold - 20)
                if q["section"] in ("PROPOSECEASE", "WALLCEASE", "GRANTCEASE", "PROPOSEPEACE") or tribute:
                    self.note(f"civ {q['civ']}: {q['section']} {q['gold']} -> yes, honestly")
                    return {"answer": 1}
            truce = q["section"] in ("PROPOSECEASE", "WALLCEASE", "GRANTCEASE") and q["civ"] in self.rule.get("truce", ())
            yes = truce or q["section"] in self.rule.get("accept", self.ACCEPT)
            if q["section"] != "EMISSARY":
                self.note(f"civ {q['civ']}: {q['section']} {q['gold']} -> {'yes' if yes else 'no'}")
            return {"answer": int(yes)}
        if q["ask"] == "ransom":
            return {"answer": int(self.state is not None and q["gold"] * 3 < self.state["civ"]["gold"])}
        return super().on_question(q)

    def note(self, text):
        if self.log:
            self.log(f"[{self.state['turn'] if self.state else '-'}] {text}")

    # What stands where.

    def kind(self, u):
        return self.kinds[u["type"]]

    def flag(self, u, bit):
        return bool((self.kind(u)["flags"] or 0) & bit)

    def at(self, u):
        return (u["x"], u["y"])

    @property
    def units(self):
        return self.state["units"]

    @property
    def cities(self):
        return self.state["cities"]

    def unit(self, index):
        return next((u for u in self.units if u["index"] == index), None)

    def named(self, p):
        """What a town at this place is called, for a reason."""
        return (self.city_at(p) or self.foreign_city_at(p) or {"name": "the town"})["name"]

    def city_at(self, p):
        return next((c for c in self.cities if self.at(c) == p), None)

    def foreign_city_at(self, p):
        return next((c for c in self.state["seen_cities"] if self.at(c) == p), None)

    def peaceful(self):
        return {o["civ"] for o in self.state["others"] if o["relation"] in ("Peace", "Alliance", "CeaseFire")}

    quarry = frozenset()  # civs whose city our army is about to storm, whatever was signed

    def enemies(self):
        quiet = self.peaceful() - self.quarry
        return [u for u in self.state["seen_units"] if u["owner"] not in quiet]

    def enemies_at(self, p):
        return [u for u in self.enemies() if self.at(u) == p]

    def foes_at(self, p):
        """Whoever holds the place, truce or not."""
        return [u for u in self.state["seen_units"] if self.at(u) == p]

    def here(self, p, *domains):
        return [u for u in self.units if self.at(u) == p and (not domains or self.kind(u)["domain"] in domains)]

    def terrain(self, p):
        q = self.squares.get(p)
        return q[2] if q else None

    def objectives(self):
        return {(o["x"], o["y"]): o["points"] for o in self.hello["scenario"]["objectives"]}

    # The odds of a battle (crates/engine/src/combat.rs): strengths, firepower, then round by round.

    def walled(self, p):
        city = self.foreign_city_at(p)
        return city["walled"] if city else p in self.walls

    rivers = False  # a river adds half to the defence; off where the program was judged without knowing it (Rome, Hannibal, Alexander)

    def defence(self, d, p, attacker):
        k, a = self.kind(d), self.kind(attacker)
        ground = 2
        t = self.terrain(p)
        if t is not None:
            ground = self.ground(p)["defense"] or 2
            if self.rivers and self.squares[p][4]:
                ground += 1
        strength = k["defense"] * 4 * ground
        city = self.foreign_city_at(p) or self.city_at(p)
        half = 2
        if k["domain"] == LAND:
            half = 3 if city or d.get("orders") == 2 else 2
            if city and self.walled(p) and a["domain"] == LAND and not self.flag(attacker, HOWITZER):
                half = 6
        strength = strength * half // 2
        if d["veteran"]:
            strength += strength // 2
        if self.flag(d, PIKEMEN) and a["domain"] == LAND and a["move"] >= 2 * self.parts:
            strength += strength // 2  # against horsemen
        if self.flag(d, AEGIS) and a["domain"] == AIR:
            strength *= 2
        return strength

    def chance(self, u, d, p, left=None):
        """`left`: the movement he will have there, when he is not there yet."""
        k, e = self.kind(u), self.kind(d)
        left = u["moves_left"] if left is None else left
        a = k["attack"] * 8
        if u["veteran"]:
            a += a // 2
        a = a * min(left, self.parts) // self.parts
        fire, back = k["firepower"], e["firepower"]
        if k["domain"] == SEA and e["domain"] == LAND:
            fire = back = 1
        elif e["domain"] == SEA and self.terrain(p) != OCEAN and k["domain"] != SEA:
            fire, back = fire * 2, 1
        fire, back = max(fire, 1), max(back, 1)
        return battle(a, self.defence(d, p, u), -(-(d["hp"] or 10) // fire), -(-(u["hp"] or 10) // back))

    def expected(self, target):
        """The garrison: as seen now, as seen last, or what such a city usually has."""
        foes = [u for u in self.state["seen_units"] if self.at(u) == target]
        if foes:
            self.known[target] = foes
        if target in self.known:
            return self.known[target]
        kind = next((i for i, k in self.kinds.items() if k["name"] == self.rule.get("shield", "Infantry")), 2)
        hp = self.kinds[kind]["hp"]
        hp = hp if hp >= 10 else hp * 10
        return [{"type": kind, "name": self.kinds[kind]["name"], "hp": hp, "hp_most": hp, "veteran": True,
                 "x": target[0], "y": target[1]}] * self.rule.get("unknown", 3)

    def forecast(self, army, target, games=60):
        """How often the army, (unit, movement left there) each, empties the city: the battles played in the head."""
        foes = self.expected(target)
        order = sorted(army, key=lambda a: -self.kind(a[0])["attack"] * self.kind(a[0])["firepower"])
        table = {}
        for i, (u, left) in enumerate(order):
            for j, d in enumerate(foes):
                k, e = self.kind(u), self.kind(d)
                a = k["attack"] * 8 * (3 if u["veteran"] else 2) // 2 * min(left, self.parts) // self.parts
                strength = self.defence(d, target, u)
                table[i, j] = (round_chance(a, strength), max(k["firepower"], 1), max(e["firepower"], 1), strength)
        wins = 0
        for _ in range(games):
            alive = [d["hp"] for d in foes]
            for i, (u, _) in enumerate(order):
                j = max((j for j in range(len(foes)) if alive[j] > 0),
                        key=lambda j: table[i, j][3] * alive[j], default=None)
                if j is None:
                    break
                p, fire, back, _ = table[i, j]
                hp = u["hp"]
                while hp > 0 and alive[j] > 0:
                    if self.dice.random() < p:
                        alive[j] -= fire
                    else:
                        hp -= back
            wins += all(a <= 0 for a in alive)
        return wins / games

    def odds(self, u, p):
        """Against the best defender in sight there; None when nobody is seen."""
        foes = [u for u in self.state["seen_units"] if self.at(u) == p]
        if any(self.kind(f)["domain"] == AIR for f in foes) and not self.foreign_city_at(p) \
                and not self.flag(u, FIGHTER):
            return 0.0
        return min((self.chance(u, f, p) for f in foes), default=None)

    # Ways.

    def enters(self, domain, p, goal):
        if p in self.blocked:
            return False
        if domain == AIR:
            return p == goal or not self.base(p)
        t = self.terrain(p)
        if t is None or self.ground(p).get("closed"):
            return False
        if domain == SEA:
            return t == OCEAN or self.city_at(p) is not None
        return t != OCEAN

    def cost(self, domain, a, b):
        if domain != LAND:
            return self.parts
        qa, qb = self.squares.get(a), self.squares.get(b)
        if qa and qb:
            ways = self.hello.get("ways") or {"road": 1, "rail": 0, "river": 1}
            level = min(road_level(qa[5]), road_level(qb[5]))
            way = "rail" if level == 2 else "road" if level == 1 else "river" if qa[4] and qb[4] and a[1] != b[1] and a[0] != b[0] else None
            if way and ways[way] is not None:
                return ways[way]
        return (self.ground(b)["move_cost"] or 1) * self.parts

    def learn(self):
        super().learn()
        self.roads = None  # the rules say what a step costs

    def apply(self, order, r):
        super().apply(order, r)
        for q in self.roads and r.get("squares") or []:
            self.roads.forget((q[0], q[1]), self.around((q[0], q[1])))

    def steps(self, domain, p):
        """The neighbours that `enters` lets in, whatever is blocked today and wherever ports are, each with its `cost`."""
        known = self.roads.steps[domain == SEA]
        if p not in known:
            out = []
            for q in self.around(p):
                t = self.terrain(q)
                if t is not None and (t == OCEAN) == (domain == SEA) and not self.ground(q).get("closed"):
                    out.append((q, self.cost(domain, p, q)))
            known[p] = out
        return known[p]

    def field(self, domain, start, most=10 ** 6, goal=None, through=False):
        """The least cost to every place within `most`, and where each is come from. An enemy's place can only be the end,
        unless `through`: for a long way ahead, where he will not stand for ever."""
        foes = set() if through else {self.at(u) for u in self.state["seen_units"]}
        hers = {self.at(c) for c in self.state["seen_cities"]}
        if domain == AIR:
            return self.plain_field(domain, start, most, goal, foes | hers)
        return self.ground_field(domain, start, most, goal, foes | hers)

    def plain_field(self, domain, start, most, goal, theirs):
        """`field`, asking anew at every step."""
        best, back, heap = {start: 0}, {}, [(0, start)]
        while heap:
            d, p = heapq.heappop(heap)
            if d > best[p] or (p != start and p in theirs):
                continue
            if domain == SEA and p != start and self.city_at(p):
                continue  # a ship that calls at a port wakes its cargo there
            if p == goal:
                break
            for q in self.around(p):
                if not self.enters(domain, q, goal) and not (domain == LAND and q == goal):
                    continue
                n = d + self.cost(domain, p, q) if self.terrain(q) is not None else d + self.parts
                if p == start and most < n:
                    n = max(most, 0)  # a rested unit gets onto any ground beside it, and is tired then
                    if most < self.parts:
                        continue
                if n <= most and n < best.get(q, 10 ** 9):
                    best[q], back[q] = n, p
                    heapq.heappush(heap, (n, q))
        return best, back

    def ground_field(self, domain, start, most, goal, theirs):
        """`plain_field` on land and water, where most of a day's thinking goes: the same answer out of `steps`. What changes from
        hour to hour is looked at here: what is blocked, the ports, and the goal, which may be a place that cannot be entered."""
        self.roads = self.roads or Roads()
        self.roads.follow(self.squares, self.around)
        ports = {self.at(c) for c in self.cities} if domain == SEA else frozenset()
        odd = {q for q in ports if self.terrain(q) not in (None, OCEAN) and not self.ground(q).get("closed")}
        if domain == LAND and goal is not None:
            odd = {goal}
        beside = {p for q in odd for p in self.around(q)}
        best, back, heap = {start: 0}, {}, [(0, start)]
        known, blocked, pop, push = self.roads.steps[domain == SEA], self.blocked, heapq.heappop, heapq.heappush
        while heap:
            d, p = pop(heap)
            if d > best[p] or p != start and (p in theirs or p in ports):
                continue
            if p == goal:
                break
            steps = known.get(p)
            if steps is None:
                steps = self.steps(domain, p)
            if p in beside:
                more = [q for q in self.around(p) if q in odd]
                steps = [s for s in steps if s[0] not in odd] + [
                    (q, self.cost(domain, p, q) if self.terrain(q) is not None else self.parts) for q in more]
            for q, step in steps:
                if q in blocked and not (domain == LAND and q == goal):
                    continue
                n = d + step
                if p == start and most < n:
                    n = max(most, 0)  # as in `plain_field`
                    if most < self.parts:
                        continue
                if n <= most and n < best.get(q, 10 ** 9):
                    best[q], back[q] = n, p
                    push(heap, (n, q))
        return best, back

    def way(self, domain, start, goal, most=10 ** 6):
        best, back = self.field(domain, start, most, goal)
        if goal not in best:
            return None
        out = [goal]
        while out[-1] != start:
            out.append(back[out[-1]])
        return out[-2::-1]

    def base(self, p):
        """A place an aircraft may stay: a city of ours, an airbase, a carrier."""
        if self.city_at(p):
            return True
        q = self.squares.get(p)
        if q and q[5] & 0x42 == 0x42 and not self.foreign_city_at(p):
            return True
        return any(self.flag(u, CARRIER) for u in self.here(p, SEA))

    def bases(self):
        out = {self.at(c) for c in self.cities}
        return out | {self.at(u) for u in self.units if self.flag(u, CARRIER) and self.kind(u)["domain"] == SEA}

    # Orders with a judgement of what came of them.

    def walk(self, u, way):
        """Steps along the way as long as it goes; the unit as it is then, None when it is lost."""
        i = u["index"]
        for p in way:
            u = self.unit(i)
            if not u or u["moves_left"] <= 0 or self.over:
                break
            r = self.act("move", unit=i, to=list(p))
            if r["type"] == "game_over":
                return None
            if not r["ok"]:
                if "move refused" in r["error"]:
                    self.blocked.add(p)
                elif "zone of control" in r["error"]:
                    # Where one of ours stands others may follow, and an envoy may go anywhere.
                    here = self.at(self.unit(i))
                    envoy = next((e for e in self.here(here) if self.kind(e)["role"] in (6, 7) and e["moves_left"] > 0), None)
                    if envoy and envoy["index"] != i and self.act("move", unit=envoy["index"], to=list(p))["ok"] \
                            and self.act("move", unit=i, to=list(p))["ok"]:
                        continue
                    self.blocked.add(p)
                break
        return self.unit(i)

    def go(self, u, goal):
        for _ in range(4):
            if not u or self.at(u) == goal or u["moves_left"] <= 0:
                break
            before = self.at(u)
            way = self.way(self.kind(u)["domain"], before, goal)
            if not way:
                break
            u = self.walk(u, way)
            if u and self.at(u) == before:
                continue
        return u

    def attack(self, u, p, sure=False):
        """One attack on the neighbour `p`; True when it was won."""
        i, name, foes = u["index"], self.kind(u)["name"], self.foes_at(p)
        r = self.act("move", unit=i, to=list(p))
        if not r.get("ok") and (sure or p == getattr(self, "goal", None) or foes and foes[0]["owner"] in self.quarry):
            r = self.act("move", unit=i, to=list(p), sure=True)  # the truce ends here
        won = r.get("won")
        self.note(f"  {name} {i} hits {foes[0]['name'] if foes else '?'} at {p}: {'won' if won else r.get('error') or 'lost'}")
        return won

    def fortify(self, u):
        if u and u["moves_left"] > 0 and u["orders"] not in (1, 2):
            self.act("fortify", unit=u["index"])

    # From the air.

    def sortie(self, u, target):
        """The way to a neighbour of the target from which the aircraft can still get home, or None."""
        moves, ranged = u["moves_left"] // self.parts, self.kind(u)["range"]
        best, back = self.field(AIR, self.at(u), moves * self.parts, target)
        homes = self.bases()
        found = None
        for s in self.around(target):
            if s not in best or self.enemies_at(s) or self.foreign_city_at(s):
                continue
            there = best[s] // self.parts
            home = min((self.apart(s, h) for h in homes), default=99) if ranged == 1 else 0
            if s in homes and s != self.at(u):
                continue
            if there + 1 + home <= moves and (found is None or there + home < found[0]):
                found = (there + home, s)
        if not found:
            return None
        way, p = [], found[1]
        while p != self.at(u):
            way.append(p)
            p = back[p]
        return way[::-1]

    def fly_home(self, u, prefer=None):
        """To the nearest base in reach; `prefer` a set of places if one of them is."""
        if not u or self.kind(u)["domain"] != AIR or self.base(self.at(u)):
            return
        moves = u["moves_left"] // self.parts
        homes = sorted(self.bases(), key=lambda h: (h not in (prefer or ()), self.apart(self.at(u), h)))
        for h in homes:
            if self.apart(self.at(u), h) <= moves:
                way = self.way(AIR, self.at(u), h, moves * self.parts)
                if way:
                    self.walk(u, way)
                    return
        self.note(f"  {u['name']} {u['index']} cannot get home")

    def aircraft(self, healthy=0.5):
        out = [u for u in self.units if self.kind(u)["domain"] == AIR and u["moves_left"] > 0
               and self.kind(u)["attack"] and u["hp"] >= healthy * u["hp_most"]]
        return sorted(out, key=lambda u: (self.kind(u)["range"] != 1, -u["hp"]))

    def strike(self, target, least, keep=0):
        """Aircraft in reach attack the target one after another; True when nobody is seen there any more."""
        done = set()
        while not self.over:
            flyers = [u for u in self.aircraft() if u["index"] not in done and not self.flag(u, MISSILE)]
            helicopters = [u for u in flyers if self.kind(u)["range"] != 1]
            if keep and len(helicopters) <= keep:
                flyers = [u for u in flyers if self.kind(u)["range"] == 1]
            for u in flyers:
                done.add(u["index"])
                way = self.sortie(u, target)
                if way is not None:
                    break
            else:
                return False
            u = self.walk(u, way)
            if not u:
                continue
            chance = self.odds(u, target)
            if chance is None:
                self.fly_home(u, self.haven)
                return True
            if self.foreign_city_at(target):
                self.garrison[target] = len(self.enemies_at(target))
            if chance < least:
                self.note(f"  {u['name']} {u['index']} declines {target}: {chance:.2f}, {self.garrison.get(target)} there")
            if chance >= least and self.apart(self.at(u), target) == 1:
                self.attack(u, target)
                u = self.unit(u["index"])
                if u and not self.enemies_at(target):
                    self.fly_home(u, self.haven)
                    return True
            self.fly_home(u, self.haven) if u else None
        return False

    haven = ()

    def takers(self, target):
        """Helicopters, which can take a city, wait where the next one is in reach: at a base, else over the sea."""
        for u in list(self.units):
            k = self.kind(u)
            if k["domain"] != AIR or k["range"] != 0 or u["moves_left"] < self.parts or u["hp"] < u["hp_most"] // 2:
                continue
            reach, moves = k["move"] // self.parts - 1, u["moves_left"] // self.parts
            if self.apart(self.at(u), target) <= reach and self.base(self.at(u)):
                continue
            best, _ = self.field(AIR, self.at(u), moves * self.parts)
            homes = {h: self.apart(self.at(u), h) for h in self.bases() if self.apart(self.at(u), h) <= moves}
            spots = [p for p in homes if self.apart(p, target) <= reach]
            if not spots:
                spots = [p for p in best if self.here(p, SEA) and self.apart(p, target) < self.apart(self.at(u), target)]
            if spots:
                spot = min(spots, key=lambda p: self.apart(p, target))
                way = self.way(AIR, self.at(u), spot, moves * self.parts)
                if way:
                    self.walk(u, way)

    # Taking a city.

    def walk_in(self, target):
        """Somebody goes into the empty city: a soldier in reach, from a ship if he can, else a helicopter."""
        for u in sorted(self.units, key=lambda u: (self.kind(u)["domain"], self.kind(u)["cost"])):
            k = self.kind(u)
            if u["moves_left"] <= 0 or not k["attack"] or k["domain"] == SEA or self.flag(u, FIGHTER) or k["role"] > 4:
                continue
            if k["domain"] == LAND and self.terrain(self.at(u)) == OCEAN:
                beside = self.apart(self.at(u), target) == 1
                if beside and self.flag(u, AMPHIBIOUS):
                    way = [target]
                else:
                    way = self.ashore(u, target)
            else:
                if self.apart(self.at(u), target) > 12:
                    continue
                way = self.way(k["domain"], self.at(u), target, u["moves_left"])
            if not way:
                continue
            self.walk(u, way)
            if self.city_at(target):
                self.note(f"{k['name']} takes {self.city_at(target)['name']}, size {self.city_at(target)['size']}")
                return True
        return False

    def ashore(self, u, target):
        """From the ship over one land square into the city, all in one turn."""
        for p in self.around(self.at(u)):
            if self.terrain(p) in (None, OCEAN) or self.enemies_at(p) or self.foreign_city_at(p):
                continue
            if self.cost(LAND, self.at(u), p) < u["moves_left"] and self.apart(p, target) == 1:
                return [p, target]
        return None

    def cargo(self, ship):
        return [u for u in self.here(self.at(ship), LAND)] if self.kind(ship)["hold"] else []

    def transports(self, loaded=True):
        out = [u for u in self.units if self.kind(u)["domain"] == SEA and (self.kind(u)["hold"] or 0) > 1]
        return [u for u in out if not loaded or (self.terrain(self.at(u)) == OCEAN and self.cargo(u))]

    def landing(self, target, sea):
        """Water beside a land square beside the city, water beside the city too if there is such: (water, land)."""
        found = []
        for p in self.around(target):
            t = self.terrain(p)
            if t in (None, OCEAN) or self.enemies_at(p) or self.foreign_city_at(p):
                continue
            if (self.ground(p)["move_cost"] or 1) > 1:
                continue
            for w in self.around(p):
                if self.terrain(w) == OCEAN and not self.enemies_at(w) and w in sea:
                    ground = self.ground(p)["defense"]
                    found.append((self.apart(w, target) != 1, sea[w], -ground, w, p))
        return min(found)[3:] if found else None

    def escorts(self, p):
        return [u for u in self.here(p, SEA) if not self.kind(u)["hold"] and self.kind(u)["defense"]]

    def sail(self, ship, goal):
        """A ship with everybody who sailed with it."""
        start = self.at(ship)
        group = [u["index"] for u in self.escorts(start)]
        ship = self.go(ship, goal)
        if ship:
            for i in group:
                if self.unit(i):
                    self.go(self.unit(i), self.at(ship))
        return ship

    def assault(self, target):
        """From the ships and the land around: artillery first, then whoever has the odds; then somebody walks in."""
        for ship in self.transports():
            sea, _ = self.field(SEA, self.at(ship), ship["moves_left"])
            spot = self.landing(target, sea)
            if not spot:
                continue
            water, land = spot
            ship = self.sail(ship, water)
            if not ship or self.at(ship) != water:
                continue
            guns = [u for u in self.cargo(ship) if u["moves_left"] >= 2 * self.parts and self.kind(u)["attack"]]
            for u in sorted(guns, key=lambda u: -self.kind(u)["attack"]):
                if self.over or not self.enemies_at(target):
                    break
                if self.odds(u, target) >= self.rule["assault"] * 0.8 and not self.enemies_at(land):
                    u = self.walk(u, [land])
                    if u and self.at(u) == land and u["moves_left"] and self.enemies_at(target) \
                            and self.odds(u, target) >= self.rule["assault"]:
                        self.attack(u, target)
            marines = [u for u in self.cargo(ship) if self.flag(u, AMPHIBIOUS) and u["moves_left"]]
            for u in marines:
                if self.enemies_at(target) and self.apart(self.at(u), target) == 1 \
                        and self.odds(u, target) >= self.rule["assault"]:
                    self.attack(u, target)
            if not self.enemies_at(target):
                break
        for u in list(self.units):
            u = self.unit(u["index"])
            if not self.enemies_at(target) or not u or self.kind(u)["domain"] != LAND or u["moves_left"] <= 0:
                continue
            if self.apart(self.at(u), target) == 1 and self.terrain(self.at(u)) != OCEAN and self.kind(u)["attack"] \
                    and self.odds(u, target) >= self.rule["assault"]:
                self.attack(u, target)
        beside = any(self.apart(self.at(u), target) == 1 for u in self.units)
        return beside and not self.enemies_at(target) and self.walk_in(target)

    def take(self, target):
        """Everything against one city this turn; True when it is ours."""
        name = (self.foreign_city_at(target) or {"name": "?"})["name"]
        self.note(f"against {name} {target}")
        empty = self.strike(target, self.rule["strike"], keep=1)
        if (empty and self.walk_in(target)) or self.city_at(target):
            return True
        if self.assault(target):
            return True
        if self.strike(target, self.rule["strike"]):
            return self.walk_in(target)
        return False

    # By land: gather, march together, attack together.

    def gather(self, target, places):
        """The army for the target: the attackers that the places can spare and one or two to cover them."""
        army = [i for i in self.armies.get(target, []) if self.unit(i)]
        taken = {i for t, a in self.armies.items() if t != target for i in a}
        known = max(self.garrison.get(target, self.rule["expect"]), self.rule["expect"] // 2)
        need = math.ceil(known * self.rule["force"]) + 1
        free = []
        for p in places:
            here = [u for u in self.here(p, LAND) if self.kind(u)["role"] < 5 and u["index"] not in taken]
            keep = sorted(here, key=lambda u: -self.kind(u)["defense"])[: self.rule["guards"]]
            free += [u for u in here if u not in keep and u["index"] not in army]
        strong = lambda u: self.kind(u)["attack"] * self.kind(u)["hp"] * self.kind(u)["firepower"]
        covers = lambda: [u for u in map(self.unit, army) if self.kind(u)["defense"] > 3]
        by_guard = sorted(free, key=lambda u: -self.kind(u)["defense"])
        for u in by_guard[: max(0, 2 - len(covers()))] + sorted(free, key=lambda u: -strong(u)):
            if len(army) >= need + 2:
                break
            if u["index"] not in army and self.way(LAND, self.at(u), target):
                army.append(u["index"])
        self.armies[target] = army if len(army) > need // 2 and covers() else []
        return [self.unit(i) for i in self.armies[target]]

    def march(self, target, places):
        """The army goes on toward the target, all to one place each turn, and attacks when all can. True when it is taken."""
        army = self.gather(target, places)
        if not army:
            return False
        head = max({self.at(u) for u in army}, key=lambda p: (sum(self.at(u) == p for u in army), -self.apart(p, target)))
        way = self.way(LAND, head, target)
        if not way:
            return False
        reach = []  # how far along the way each can be this turn, and still have a move to attack
        for u in army:
            own = self.way(LAND, self.at(u), target) if self.at(u) != head else way
            left, last, p = u["moves_left"], 0, head
            if self.at(u) != head:
                reach.append(0)
                continue
            for k, q in enumerate(own):
                left -= self.cost(LAND, p, q)
                p, last = q, k + 1
                if left <= 0:
                    break
            reach.append(last)
        if len(way) > 1 and sorted(reach)[len(reach) // 3] >= len(way):
            stop = len(way) - 1  # beside it, and most can attack today
        else:
            together = [r for r in reach if r]
            stop = min(min(together, default=0), max(len(way) - 2, 0) or len(way) - 1)
        self.note(f"  army of {len(army)} from {head} toward {target}, {len(way)} squares, {stop} today")
        for u in sorted(army, key=lambda u: -self.kind(u)["defense"]):
            u = self.unit(u["index"])
            if not u:
                continue
            if self.at(u) == head:
                self.walk(u, way[:stop])
            elif stop:
                own = self.way(LAND, self.at(u), way[stop - 1])
                self.walk(u, own or [])
        return self.storm(target)

    def storm(self, target):
        """Whoever stands beside the city attacks: by the odds, or to wear it down when we are many."""
        while not self.over:
            beside = [u for u in self.units if self.apart(self.at(u), target) == 1 and self.kind(u)["domain"] == LAND
                      and self.kind(u)["attack"] and u["moves_left"] > 0 and self.terrain(self.at(u)) != OCEAN]
            foes = self.enemies_at(target)
            if not beside or not foes:
                return bool(beside) and self.walk_in(target)
            self.garrison[target] = len(foes)
            least = self.rule["wear"] if len(beside) >= 2 * len(foes) else self.rule["assault"]
            u = max(beside, key=lambda u: self.odds(u, target))
            if self.odds(u, target) < least:
                self.note(f"  {u['name']} waits before {target}: {self.odds(u, target):.2f}, {len(foes)} there")
                return False
            self.attack(u, target)

    # In between.

    def hunt(self, places):
        """Enemies in the open near our places, the most dangerous first, by whoever has the odds."""
        tried = set()
        while not self.over:
            near = [f for f in self.enemies() if self.at(f) not in tried and not self.foreign_city_at(self.at(f))
                    and any(self.apart(self.at(f), p) <= self.rule["near"] for p in places)]
            if not near:
                return
            f = max(near, key=lambda f: (self.kind(f)["hold"] or 0, self.kind(f)["attack"], -f["hp"]))
            p = self.at(f)
            tried.add(p)
            for u in list(self.units):
                u = self.unit(u["index"])
                if not self.enemies_at(p) or self.over:
                    break
                if not u or u["moves_left"] < self.parts or self.apart(self.at(u), p) != 1:
                    continue
                k = self.kind(u)
                same = k["domain"] == SEA or self.terrain(self.at(u)) != OCEAN or self.flag(u, AMPHIBIOUS)
                if k["attack"] and k["domain"] != AIR and same and not self.flag(u, MISSILE) \
                        and (self.odds(u, p) or 0) >= self.rule["hunt"]:
                    self.attack(u, p)
            if self.enemies_at(p):
                self.strike(p, self.rule["hunt"])

    def soldiers(self, p):
        return [u for u in self.here(p, LAND) if self.kind(u)["defense"] > 1 and self.kind(u)["role"] < 5]

    def guard(self, places):
        """Soldiers from a place with too many go to one with too few, by parachute or by road; the rest dig in."""
        want = self.rule["guards"]
        for p in places:
            for q in sorted(places, key=lambda q: -len(self.soldiers(q))):
                for u in self.soldiers(q):
                    if p == q or len(self.soldiers(p)) >= want or len(self.soldiers(q)) <= want:
                        break
                    if u["moves_left"] < self.parts:
                        continue
                    if self.flag(u, PARATROOPER) and self.apart(p, q) <= self.rule.get("drop", 10):
                        if self.act("paradrop", unit=u["index"], to=list(p)).get("ok"):
                            continue
                    way = self.way(LAND, q, p)
                    if way:
                        self.walk(u, way)
        for p in places:
            for u in self.here(p, LAND):
                self.fortify(u)

    def calm(self):
        """Luxuries up while a city of ours riots, down again when none would."""
        c = self.state["civ"]
        for _ in range(3):
            if not any(k["disorder"] for k in self.cities) or c["luxury"] >= c["max_rate"]:
                return
            tax = max(c["tax"] - 1, 0)
            science = c["science"] if c["tax"] else max(c["science"] - 1, 0)
            if not self.act("rates", tax=tax, science=science).get("ok"):
                return
            self.look()
            c = self.state["civ"]

    def buy(self, city, wanted):
        """Builds the first of `wanted` the city can, and pays for it when it is worth it."""
        for name in wanted:
            for t in city["can_build"]["units"]:
                if self.kinds[t]["name"] == name:
                    order = {"unit_type": t}
                    break
            else:
                ids = {i["name"]: i["id"] for i in self.hello["improvements"]}
                if ids.get(name) not in city["can_build"]["improvements"]:
                    continue
                order = {"improvement": ids[name]}
            if not city["building"] or city["building"]["name"] != name:
                r = self.act("build", city=city["index"], **order)
                city = r.get("city") or city
            price = city.get("price")
            if price and self.state["civ"]["gold"] - price >= self.rule["money"]:
                self.note(f"buys {name} in {city['name']} for {price}")
                self.act("buy", city=city["index"])
            return

    def dock(self, places):
        """Ships go into the nearest of the places they reach; the others keep together."""
        ports = [p for p in places if any(self.terrain(q) == OCEAN for q in self.around(p))]
        for u in list(self.units):
            u = self.unit(u["index"])
            if not u or self.kind(u)["domain"] != SEA or u["moves_left"] <= 0 or self.at(u) in ports:
                continue
            sea, _ = self.field(SEA, self.at(u))
            near = [p for p in ports if p in sea]
            if near:
                self.go(u, min(near, key=lambda p: sea[p]))
