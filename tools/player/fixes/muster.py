import math

from city_care import approached, infantry
from fixes.common import board, enter, healthy, left, soldier, today, town, uid, unit_of, walk
from fixes.take_objectives import TakeObjectives
from skills import LAND, OCEAN
from tactics import at

TREATY = ("Peace", "CeaseFire", "Alliance")


class Muster(TakeObjectives):
    name = "muster"
    symptom = "a hundred units and no conquests: the attackers leave one by one and die one by one"
    does = ("Gathers the attackers of the whole side in one safe town near the front, and nobody leaves before `least` to `most` of them are whole, as many as the garrisons "
            "ask for. Meanwhile the busy quiet towns build the best attacker there is, and gold hurries it. Then all march together from town to town, storm at good odds, rest "
            "when half of them are hurt and leave `leave` men in each town they win, while the next army gathers. `shy`: so many steps of detour it takes not to sleep in the open beside an enemy. `swift`: the army builds only kinds with so many moves, where there are any. `bombs`: also kinds that attack with 99, which the game takes for missiles, gone after one blow. `plain`: what a town without points is worth to it, where one point is 1. `blind`: it marches also to towns with points that nobody has seen yet, by the place that the scenario names. It does not gather while the side wins `busy` towns in ten turns without it.")
    numbers = {"least": 6, "most": 15, "patience": 14, "works": 0.5, "setout": 0.75, "storm": 0.6, "unknown": 3, "guards": 1, "front": 2, "leave": 2, "stack": 4, "odds": 0.7,
               "reach": 12, "wait": 10, "strikes": 3, "spend": 300, "reserve": 60, "shy": 0, "plain": 0.5, "blind": False, "busy": 3, "swift": 0, "bombs": True, "against": ()}
    costs = "The work of `works` of the towns and up to `spend` gold a turn; no attacker does anything else until the army is full."
    harm = ("A side that is overrun while it gathers: give it guard_objectives as well. Across the sea: it knows no ships. Who is at peace with us is left alone unless named "
            "in `against` (by number).")
    days = property(lambda self: self.reach)
    nights = 99
    edge, crow, haul = 8, 30, 25     # so far from known land an unseen place may lie, so far a target as the crow flies, and by the way there
    shelter = 2.0       # a night in a town further on is worth so many steps

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.past, self.why, self.pace, self.seen_days = [], "first", 1, 0
        self.camp, self.field_armies, self.factories, self.won_at = None, [], set(), {}

    # Whom, and with what.

    def enemy(self, view, place):
        """Whoever has no treaty with us, met or not, and those who are named."""
        c = view.away.get(place)
        return self.unseen(view, place) or bool(c) and (c["owner"] in self.against or c["owner"] in self.kit.memory.foes or view.ties.get(c["owner"]) not in TREATY)

    def unseen(self, view, target):
        """A town with points that the scenario names, at a place that nobody has seen yet."""
        return self.blind and target in view.points and target not in view.away and target not in view.home and target not in view.squares

    def roads(self, view, target):
        """What the way to the target costs from everywhere; to an unseen place as far as the known land leads, and then as the crow flies."""
        if not self.unseen(view, target):
            return view.field(LAND, target, reverse=True)[0]
        kept = view.__dict__.setdefault("_blind", {})
        if target not in kept:
            kept[target] = {}
            known = [p for p in view.squares if view.apart(p, target) <= self.edge and view.terrain(p) != OCEAN and p not in view.theirs and not view.ground(p).get("closed")]
            for edge in sorted(known, key=lambda p: (view.apart(p, target), p))[:3]:
                near = view.field(LAND, edge, reverse=True)[0]
                if any(h in near for h in view.home):
                    rest = 2 * view.parts * view.apart(edge, target)
                    kept[target] = {p: n + rest for p, n in near.items()}
                    break
        return kept[target]

    def attacker(self, view, u):
        """Made for attack, and no slower than half of the best: who lags behind holds up all the others for a night in the open."""
        k = view.kind(u)
        return soldier(view, u) and k["attack"] >= max(3, k["defense"] + 1) and k["move"] >= self.pace / 2

    def best_kind(self, seat):
        """The attacker that brings most for its shields; speed counts, since the fast ones arrive whole and choose their hour."""
        kinds = {k for c in seat.state["cities"] for k in c["can_build"]["units"]}
        def worth(k):
            k = seat.kinds[k]
            return k["attack"] * k["firepower"] * k["hp"] ** 0.5 * (1 + 0.25 * min(k["move"] / seat.parts, 4)) / (k["cost"] + 2)
        able = [k for k in kinds if seat.kinds[k]["domain"] == LAND and seat.kinds[k]["role"] < 5 and seat.kinds[k]["attack"] >= max(3, seat.kinds[k]["defense"] + 1)
                and (seat.kinds[k]["move"] or 0) > 0]
        able = [k for k in able if self.bombs or seat.kinds[k]["attack"] < 99]
        able = [k for k in able if seat.kinds[k]["move"] >= self.swift * seat.parts] or able
        return max(able, key=lambda k: (worth(k), k), default=None)

    def need(self, view, target):
        foes = self.unknown if self.unseen(view, target) else len(self.garrison(view, target))
        return max(self.least, min(self.most, math.ceil(1.5 * foes) + 3))

    def value(self, view, target):
        return view.points.get(target, 0) + self.plain

    def heart(self, view):
        """Our towns that the main force can reach as things stand: where most of our attackers and workshops are, and what is joined to it by roads
        that no enemy bars."""
        weight = {h: (c["shields"] or 0) / 4 + sum(self.attacker(view, u) for u in view.ours.get(h, [])) for h, c in view.home.items()}
        left_over, best = set(view.home), (0, set())
        while left_over:
            first = max(left_over, key=lambda h: (weight[h], h))
            joined = {h for h in view.field(LAND, first)[0] if h in view.home} | {first}
            best = max(best, (sum(weight[h] for h in joined), joined), key=lambda b: b[0])
            left_over -= joined
        return best[1]

    def goals(self, view, start=None, among=None):
        """Towns to take, the best first, with the cost to each from everywhere: value for the way, from our towns or from the army."""
        rows = []
        for target in [p for p in [*view.away, *(q for q in view.points if self.unseen(view, q))] if self.enemy(view, p) and view.state["turn"] - self.given_up.get(p, -99) >= 8]:
            crow = min((view.apart(target, h) for h in ([start] if start else view.home) if h[1] // 1024 == target[1] // 1024), default=99)
            if crow <= self.crow:
                rows.append((self.value(view, target) / (crow + 4), target))
        out = []
        for _, target in sorted(rows, reverse=True)[:10]:
            near = self.roads(view, target)     # a town that bars the road comes before those behind it
            way = near.get(start) if start else min((near[h] for h in among or view.home if h in near), default=None)
            if way is not None and way / view.parts <= self.haul:
                # Each night in the open costs men: what is a day away comes before what is three, and a town on the way before those behind it.
                out.append((self.value(view, target) / (1 + way / max(self.pace, 1)) ** 2, target, near))
        return sorted(out, key=lambda r: (-r[0], r[1]))

    def pressed(self, view, place):
        """Enemies with arms within three squares on land."""
        return any(view.kind(e)["domain"] == LAND and view.apart(at(e), place) <= 3 for e in view.nearby(place))

    def sally(self, seat, men):
        """Who waits in camp or marches strikes at enemies in the open beside him, where he is likely to win; so the road is cleared as well."""
        for u in men:
            for _ in range(2):
                u, view = unit_of(seat, uid(u)), board(seat)
                if not u or u["moves_left"] < view.parts or not healthy(u, 0.6) or seat.over:
                    break
                odds = [(view.duel(u, q)["win_estimate"] or 0, q) for q in view.around(at(u)) if q in view.theirs and q not in view.away and view.terrain(q) != OCEAN
                        and all(view.ties.get(f["owner"]) not in TREATY for f in view.theirs[q])]
                if not odds or max(odds)[0] < self.odds:
                    break
                with seat.because("They stand beside the army: who is beaten today cannot attack tomorrow."):
                    if not seat.act("move", unit=u["index"], to=list(max(odds)[1])).get("ok"):
                        break

    # The camp.

    def pitch(self, view):
        """A new muster: the target, and the town where all come together, near it but not under attack."""
        heart = self.heart(view)
        goals = self.goals(view, among=heart)
        if not goals:
            return None
        _, target, near = goals[0]
        towns = [p for p in heart if p in near]
        if not towns:
            return None
        quiet = [p for p in towns if not approached(view, p)] or towns
        rally = min(quiet, key=lambda p: (near[p] - 2 * view.parts * (len(infantry(view, p)) >= 2), p))
        return dict(target=target, near=near, rally=rally, men=[], day=view.state["turn"], marching=False, best=math.inf)

    def recruit(self, seat, view):
        """Everybody who attacks and is not a town's last guard belongs to the camp from now on."""
        memory, camp = self.kit.memory, self.camp
        roads, _ = view.field(LAND, camp["rally"], reverse=True)
        floors = self.floors(view)
        kept = {uid(u) for p in view.home for u in sorted((u for u in infantry(view, p) if uid(u) not in memory.armies), key=view.shield, reverse=True)[: floors[p]]}
        bare = {p for p in view.home if not infantry(view, p)}
        pressed = {p for p in view.home if p != camp["rally"] and self.pressed(view, p)}
        for u in view.units:
            i = uid(u)
            if at(u) in pressed:    # he is needed where he is: whoever beats off a raid is not drafted
                continue
            if i in kept or i in memory.armies or i in memory.posts or not self.attacker(view, u) or view.terrain(at(u)) == OCEAN:
                continue
            if at(u) in bare:       # the only one in the town stays until there is a guard
                bare.discard(at(u))
                continue
            if roads.get(at(u), math.inf) / view.kind(u)["move"] <= self.reach:
                camp["men"].append(i)
                memory.armies[i] = self.name

    def gathers(self, seat):
        view, camp = board(seat), self.camp
        # The front moves: as long as few are there the camp may be pitched elsewhere.
        few = sum(1 for i in camp["men"] if (u := unit_of(seat, i)) and at(u) == camp["rally"]) < 3
        if camp["rally"] not in view.home or not self.enemy(view, camp["target"]) or few and view.state["turn"] - camp["day"] >= 4:
            fresh = self.pitch(view)
            if fresh is None:
                self.dissolve(camp)
                self.camp = None
                return
            fresh["men"], self.camp, camp = camp["men"], fresh, fresh
        self.recruit(seat, view)
        camp["men"] = [i for i in camp["men"] if unit_of(seat, i)]
        self.sally(seat, [unit_of(seat, i) for i in camp["men"]])
        if seat.over:
            return
        camp["men"] = [i for i in camp["men"] if unit_of(seat, i)]
        for i in camp["men"]:
            u, view = unit_of(seat, i), board(seat)
            if u["moves_left"] <= 0 or at(u) == camp["rally"]:
                continue
            best, via = view.field(LAND, at(u), view.kind(u)["flags"] or 0, goal=camp["rally"], careful=True)
            if camp["rally"] in best:
                self.follow(seat, u, via, camp["rally"], f"The army gathers in {view.home[camp['rally']]['name']}: nobody goes alone.")
            if seat.over:
                return
        view = board(seat)
        there = [u for u in (unit_of(seat, i) for i in camp["men"]) if u and at(u) == camp["rally"] and healthy(u, 0.7)]
        need, waited = self.need(view, camp["target"]), view.state["turn"] - camp["day"]
        # Who waits for ever for the last man gathers for the enemy: after some time, or near the end, fewer will do.
        enough = len(there) >= need or len(there) >= self.least and (waited >= self.patience or left(seat) < 20)
        if enough and self.chance(view, [(u, view.parts) for u in there], camp["target"]) >= self.setout:
            army = dict(camp, men=[uid(u) for u in there], marching=True, day=view.state["turn"], resting=False)
            self.field_armies.append(army)
            rest = [i for i in camp["men"] if i not in army["men"]]
            self.camp = self.pitch(view)
            if self.camp:
                self.camp["men"] = rest
            else:
                for i in rest:
                    self.kit.memory.armies.pop(i, None)
            self.goes(seat, army)

    def dissolve(self, army):
        for i in army["men"]:
            self.kit.memory.armies.pop(i, None)

    # The army in the field.

    def goes(self, seat, army):
        """A day of the army: storms as often as it can, rests when it must, else goes on."""
        self.sally(seat, [u for u in (unit_of(seat, i) for i in army["men"]) if u])
        if seat.over:
            return
        for _ in range(self.strikes):
            view = board(seat)
            men = [u for u in (unit_of(seat, i) for i in army["men"]) if u]
            army["men"] = [uid(u) for u in men]
            if len(men) < 4:
                self.comes_back(army)
                return
            hurt = sum(not healthy(u, 0.6) for u in men)
            if army["resting"]:
                army["resting"] = sum(healthy(u, 0.85) for u in men) < 0.75 * len(men) and view.state["turn"] - army["rested"] < 6
            elif 2 * hurt >= len(men):
                army["resting"], army["rested"] = True, view.state["turn"]
            if army["resting"]:
                self.rests(seat, men)
                return
            if not self.aims(view, army, men):
                self.comes_back(army)
                return
            if self.unseen(view, army["target"]):       # nobody can storm what he does not see
                break
            blind = not view.foes_at(army["target"])
            if not self.strike(seat, army, men) or seat.over:
                break
            if army["target"] in board(seat).away and not blind:    # beaten off for today; where nobody was to be seen, one has only gone to look
                return
        if not seat.over:
            men = [u for u in (unit_of(seat, i) for i in army["men"]) if u]
            if men and self.aims(board(seat), army, men):
                self.advance(seat, army, men)

    def aims(self, view, army, men):
        """Keeps its target as long as there is hope, else takes the best from where it stands."""
        now = view.state["turn"]
        where = max({at(u) for u in men}, key=lambda p: (sum(at(u) == p for u in men), p))
        hope = lambda target: self.chance(view, [(u, view.parts) for u in men], target)
        target = army["target"]
        if self.enemy(view, target) and hope(target) >= self.storm and now - army["day"] <= 8:
            army["near"] = self.roads(view, target)
            far = max((army["near"].get(at(u), math.inf) for u in men), default=math.inf)
            if far < army["best"]:
                army["best"], army["day"] = far, now
            if far < math.inf:
                return True
        if target in view.away:
            self.given_up[target] = now
        for _, target, _ in self.goals(view, where):
            near = self.roads(view, target)
            if where in near and hope(target) >= self.storm:
                army.update(target=target, near=near, best=math.inf, day=now)
                return True
        return False

    def comes_back(self, army):
        """Too few are left, or there is nothing they can take: they join the next muster."""
        if army in self.field_armies:
            self.field_armies.remove(army)
        if self.camp:
            self.camp["men"] += army["men"]
        else:
            self.dissolve(army)

    def rests(self, seat, men):
        for u in men:
            u, view = unit_of(seat, uid(u)), board(seat)
            if not u or at(u) in view.home or u["moves_left"] <= 0:
                continue
            best, via = view.field(LAND, at(u), view.kind(u)["flags"] or 0, careful=True)
            homes = [p for p in best if p in view.home]
            if homes:
                self.follow(seat, u, via, min(homes, key=lambda p: (best[p], p)), "Half of them are hurt: the army rests in a town.")
        for u in men:
            u = unit_of(seat, uid(u))
            if u and u["moves_left"] > 0 and u["orders"] not in (1, 2):
                seat.act("fortify", unit=u["index"])

    def won(self, seat, war, men):
        """`leave` men stay: those who are in it already, the most tired first. The others go on, today if they can."""
        place = war["target"]
        self.won_at[place] = seat.state["turn"]
        view = board(seat)
        inside = sorted((u for u in men if at(u) == place), key=lambda u: (u["moves_left"] > 0, u["hp"], u["index"]))
        short = self.leave - len([u for u in view.ours.get(place, []) if soldier(view, u) and uid(u) not in war["men"]])
        for u in sorted((u for u in men if at(u) != place and u["moves_left"] > 0), key=lambda u: (u["hp"], u["index"])):
            if len(inside) >= max(short, 1):
                break
            best, via = today(board(seat), u)
            if place in best and walk(seat, uid(u), via, place):
                inside.append(u)
        for u in inside[: max(short, 0)]:
            i = uid(u)
            self.kit.memory.armies.pop(i, None)
            if i in war["men"]:
                war["men"].remove(i)
            u = unit_of(seat, i)
            if u and u["moves_left"] > 0:
                with seat.because(f"{view.home[place]['name']} is ours: it is to be held."):
                    seat.act("fortify", unit=u["index"])

    def end(self, war, view=None):
        """`strike` and its kin of the smaller fix would disband an army that has won; this one goes on."""

    def before(self, seat, order):
        """The guards of a town that was won stay, and what a workshop builds for the army is the army's."""
        if order["action"] == "build" and order["city"] in self.factories:
            return False
        if order["action"] not in ("move", "goto", "paradrop", "airlift", "disband") or "unit" not in order:
            return None
        u = next((u for u in seat.state["units"] if u["index"] == order["unit"]), None)
        if not u or seat.state["turn"] - self.won_at.get(at(u), -99) > 15 or town(seat, at(u)) is None:
            return None
        view = board(seat)
        men = sorted((m for m in view.ours.get(at(u), []) if soldier(view, m) and uid(m) not in self.kit.memory.armies), key=view.shield, reverse=True)
        return False if u["index"] in [m["index"] for m in men[: self.leave]] else None

    # The workshops.

    def work(self, seat):
        view, self.factories = board(seat), set()
        kind = self.best_kind(seat)
        if kind is None or not self.camp or left(seat) < 8:
            return
        camp = self.camp
        under_way = sum((c["building"] or {}).get("unit_type") == kind for c in seat.state["cities"])
        wanted = 2 * self.need(view, camp["target"]) - len(camp["men"])
        if wanted <= 0:
            return
        quiet = [c for c in seat.state["cities"] if kind in c["can_build"]["units"] and not c["disorder"] and (c["shields"] or 0) >= 2 and at(c) in camp["near"]
                 and not self.pressed(view, at(c)) and len(infantry(view, at(c))) >= 1 + (at(c) in view.points)]
        quiet.sort(key=lambda c: (-c["shields"] / (1 + camp["near"][at(c)] / view.parts / 10), c["index"]))
        for c in quiet[: min(wanted, max(1, round(self.works * len(seat.state["cities"]))))]:
            now = c["building"] or {}
            if now.get("unit_type") != kind:
                # Half the shields are lost when a building becomes a unit.
                if "improvement" in now and (c["shield_box"] or 0) > 10:
                    continue
                with seat.because(f"{c['name']} arms for the army."):
                    if not seat.act("build", city=c["index"], unit_type=kind).get("ok"):
                        continue
            self.factories.add(c["index"])
        rows = []
        for c in seat.state["cities"]:
            missing = (c.get("required") or 0) - (c.get("shield_box") or 0)
            if c["index"] in self.factories and c.get("price") and missing > 0 and c["price"] <= 4 * missing:
                rows.append((camp["near"][at(c)] / view.parts + c["price"] / 20, c["index"]))
        for _, index in sorted(rows):
            self.buy(seat, index, "The army fills up sooner.")

    def mood(self, seat):
        """Is it the hour to gather? Not in the first turns, when everybody's armies stand as the author placed them; not while towns are being lost: then
        every man is needed where he is; and not while the side grows without it."""
        now, turn = {at(c) for c in seat.state["cities"]}, seat.state["turn"]
        self.past = [*self.past[-10:], now]
        lost = sum(len(a - b) for a, b in list(zip(self.past, self.past[1:]))[-8:])
        own = {p for p, t in self.won_at.items() if turn - t <= 10}
        grown = len(self.past[-1] - self.past[0] - own)
        self.seen_days += 1
        if self.seen_days < self.wait:
            return "first"
        if lost >= 2 and lost > len(self.past[-1] - self.past[0]):
            return "holds"
        return "grows" if grown >= self.busy and not self.field_armies else "gathers"

    def join(self, view):
        """Small armies that are near each other are one; each alone is too weak and waits for nothing."""
        place = lambda army: next((at(u) for u in view.units if uid(u) in army["men"]), None)
        for army in list(self.field_armies):
            for other in self.field_armies:
                if other is not army and army in self.field_armies and len(army["men"]) <= len(other["men"]) and len(army["men"]) < self.most:
                    a, b = place(army), place(other)
                    if a and b and view.apart(a, b) <= 5 and len(army["men"]) + len(other["men"]) <= 2 * self.most:
                        other["men"] += army["men"]
                        self.field_armies.remove(army)
                        break

    def apply(self, seat):
        self.why = self.mood(seat)
        kind = self.best_kind(seat)
        self.pace = seat.kinds[kind]["move"] if kind is not None else 1
        self.join(board(seat))
        for army in list(self.field_armies):
            self.goes(seat, army)
            if seat.over:
                return
        if self.why != "gathers":
            if self.camp:
                self.dissolve(self.camp)
            self.camp, self.factories = None, set()
            return
        if not self.camp:
            self.camp = self.pitch(board(seat))
        if self.camp:
            self.gathers(seat)
        if not seat.over:
            self.work(seat)


FIX = Muster
