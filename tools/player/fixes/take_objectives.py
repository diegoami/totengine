import math
import random

from city_care import infantry
from fixes import Fix
from fixes.common import board, floors_of, healthy, left, soldier, storm, today, town, uid, unit_of, walk
from skills import LAND, OCEAN, Player
from tactics import at


class TakeObjectives(Fix):
    name = "take_objectives"
    symptom = "points that lie in reach are never attacked, or attacked by single men; what one has is held and nothing is won"
    does = ("Chooses the enemy's point town that brings most for the way there and that the men to spare can take, draws them together in the town of ours nearest to it, "
            "marches with all of them to one square a day and storms when the battles, played in the head, are won often enough; then the next. "
            "Each town of ours keeps its guards: nobody is taken below them.")
    numbers = {"armies": 1, "days": 8, "most": 12, "setout": 0.75, "storm": 0.6, "last": 0.25, "unknown": 3, "guards": 2, "front": 3, "patience": 8, "against": ()}
    costs = "Up to `most` men in each of `armies` armies, who do nothing else. No gold: let spend_gold buy attackers."
    harm = ("Where every man is needed at home, and across the sea: it knows no ships. It attacks only whom we are at war with, and whoever is named in `against` (by number), "
            "where it breaks a treaty.")

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.wars = []          # each: target, men, marching, near (cost to the target), best, day
        self.seen = {}          # target: (turn, defenders as last seen)
        self.given_up = {}      # target: turn
        self.dice = random.Random(7)

    # What is known of a target.

    def enemy(self, view, place):
        c = view.away.get(place)
        return bool(c) and (c["owner"] in self.against or view.ties.get(c["owner"], "War") == "War")

    def garrison(self, view, target):
        """As seen now, as seen in the last ten turns, or what such a town usually has: some of the best defenders seen of that side."""
        now, foes = view.state["turn"], view.foes_at(target)
        if foes:
            self.seen[target] = now, foes
            return foes
        turn, old = self.seen.get(target, (-99, []))
        if now - turn <= 10:
            return old
        owner = view.away[target]["owner"]
        theirs = [u for u in view.state["seen_units"] if u["owner"] == owner and view.defender(view.kind(u))]
        kind = max((u["type"] for u in theirs), key=lambda t: (view.kinds[t]["defense"], -t), default=None)
        if kind is None:
            kinds = [k for c in view.home.values() for k in c["can_build"]["units"] if view.defender(view.kinds[k])]
            kind = max(kinds, key=lambda t: (view.kinds[t]["defense"], -t), default=None)
        if kind is None:
            return []
        hp = view.kinds[kind]["hp"] * (1 if view.kinds[kind]["hp"] >= 10 else 10)
        man = dict(index=-1, id=-1, owner=owner, type=kind, name=view.kinds[kind]["name"], x=target[0], y=target[1], veteran=False, hp=hp, hp_most=hp)
        return [man] * (self.unknown + (view.points.get(target, 0) > 1))

    def chance(self, view, men, target):
        """How often these men empty the town; `men`: (unit, movement left there)."""
        foes = self.garrison(view, target)
        men = [(u, left) for u, left in men if view.kind(u)["attack"] and left > 0]
        if not foes:
            return 1.0 if men else 0.0
        if not men:
            return 0.0
        view.dice, view.expected = self.dice, lambda _: foes
        try:
            return Player.forecast(view, men, target, games=40)
        finally:
            del view.expected

    # Who can go.

    def spare(self, view, near, war):
        """Men above the garrisons who are in reach, the nearest first: attackers, and a shield for the nights."""
        floors, memory = self.floors(view), self.kit.memory
        kept = {uid(u) for p in view.home for u in sorted((u for u in infantry(view, p) if uid(u) not in memory.armies), key=view.shield, reverse=True)[: floors[p]]}
        out = []
        for u in view.units:
            if uid(u) in kept or uid(u) in memory.armies or uid(u) in memory.posts or not soldier(view, u) or not healthy(u) or view.terrain(at(u)) == OCEAN or at(u) not in near:
                continue
            days = near[at(u)] / view.kind(u)["move"]
            if days <= self.days:
                out.append((days, -view.kind(u)["attack"] * view.kind(u)["firepower"], u["index"], u))
        return [row[-1] for row in sorted(out, key=lambda r: r[:3])]

    def floors(self, view):
        return floors_of(None, view, self.guards, 2) if not view.points else {
            p: max(n, self.front if n > 1 and p in view.points and view.nearby(p) else 1) for p, n in floors_of(None, view, self.guards, 2).items()}

    def strikers(self, view, men):
        """The attackers worth their name, the strongest first."""
        strong = lambda u: view.kind(u)["attack"] * view.kind(u)["firepower"] * (1.5 if u["veteran"] else 1) * u["hp"]
        return sorted((u for u in men if view.kind(u)["attack"] >= max(2, view.kind(u)["defense"])), key=strong, reverse=True)

    def band(self, view, men, target):
        """As few of the men as are likely to take the town, and a shield with them; None where all of them are not enough."""
        out = []
        for u in self.strikers(view, men)[: self.most]:
            out.append(u)
            if len(out) >= 2 and self.chance(view, [(m, view.parts) for m in out], target) >= self.setout:
                shields = sorted((m for m in men if m not in out and view.defender(view.kind(m))), key=view.shield, reverse=True)
                return out + shields[:1]
        return None

    def choose(self, view):
        """The next target with its men."""
        now, taken, rows = view.state["turn"], {w["target"] for w in self.wars}, []
        for target in view.points:
            if target in taken or not self.enemy(view, target) or now - self.given_up.get(target, -99) < 12:
                continue
            near = view.field(LAND, target, reverse=True, passage=True)[0]
            home = min((near[p] for p in view.home if p in near), default=None)
            if home is None or home / view.parts > 3 * self.days:
                continue
            rows.append((view.points[target] / (home / view.parts + 3), target, near))
        for _, target, near in sorted(rows, key=lambda r: (-r[0], r[1]))[:6]:
            men = self.spare(view, near, None)
            men = self.band(view, men, target)
            if men and max(near[at(u)] / view.kind(u)["move"] for u in men) <= left(view):
                return dict(target=target, men=[uid(u) for u in men], near=near, marching=False, best=math.inf, day=now)
        return None

    # A day of it.

    def apply(self, seat):
        memory = self.kit.memory
        for war in list(self.wars):
            self.go_on(seat, war)
            if seat.over:
                return
        view = board(seat)
        while len(self.wars) < self.armies:
            war = self.choose(view)
            if not war:
                break
            self.wars.append(war)
            memory.armies.update({i: self.name for i in war["men"]})
            self.go_on(seat, war)
            if seat.over:
                return
            view = board(seat)

    def end(self, war, view=None):
        """The war is over: won, or given up. Its men are everybody's again."""
        if war in self.wars:
            self.wars.remove(war)
        for i in war["men"]:
            self.kit.memory.armies.pop(i, None)
        if view:
            self.given_up[war["target"]] = view.state["turn"]

    def go_on(self, seat, war):
        view, target, near = board(seat), war["target"], war["near"]
        men = [u for u in (unit_of(seat, i) for i in war["men"]) if u]
        if target in view.home:
            self.won(seat, war, men)
            return
        if not men or not self.enemy(view, target):
            self.end(war, view)
            return
        # Who is hurt goes home, and others come in their place as long as the army is at home.
        if not war["marching"]:
            fit = [u for u in men if healthy(u)]
            if self.chance(view, [(u, view.parts) for u in fit], target) < self.setout:
                for u in self.strikers(view, self.spare(view, near, war)):
                    if len(fit) >= self.most or self.chance(view, [(m, view.parts) for m in fit], target) >= self.setout:
                        break
                    fit.append(u)
            for i in war["men"]:
                self.kit.memory.armies.pop(i, None)
            war["men"] = [uid(u) for u in fit]
            self.kit.memory.armies.update({i: self.name for i in war["men"]})
            men = fit
        hope = self.chance(view, [(u, view.parts) for u in men], target)
        far = max((near.get(at(u), math.inf) for u in men), default=math.inf)
        if far < war["best"]:
            war["best"], war["day"] = far, view.state["turn"]
        if hope < self.storm / 2 or view.state["turn"] - war["day"] > self.patience:
            self.end(war, view)
            return
        if self.strike(seat, war, men):
            return
        men = [u for u in (unit_of(seat, i) for i in war["men"]) if u]
        if war["marching"]:
            self.advance(seat, war, men)
        else:
            self.gather(seat, war, men)

    def strike(self, seat, war, men):
        """Today, if those who can be beside the town with movement left are enough."""
        view, target = board(seat), war["target"]
        able = []
        for u in men:
            if u["moves_left"] <= 0:
                continue
            best, _ = today(view, u)
            spots = [best[p] for p in view.around(target) if p in best and view.terrain(p) != OCEAN]
            if spots:
                able.append((u, u["moves_left"] - min(spots)))
        if not able or self.chance(view, able, target) < self.storm:
            return False
        name = view.away[target]["name"]
        sure = view.ties.get(view.away[target]["owner"]) != "War"
        storm(seat, target, [u for u, _ in able], self.last, f"{name} counts for the victory, and there are enough of us.", sure)
        if not seat.over and town(seat, target):
            self.won(seat, war, [u for u in (unit_of(seat, i) for i in war["men"]) if u])
        return True

    def won(self, seat, war, men):
        """Whoever still can comes in; the town's guards are the fixes' and the program's from now on."""
        for u in men:
            view = board(seat)
            u = unit_of(seat, uid(u))
            if not u or u["moves_left"] <= 0 or at(u) == war["target"]:
                continue
            best, via = today(view, u)
            if war["target"] in best:
                with seat.because(f"{view.home[war['target']]['name']} is ours: it is to be held."):
                    walk(seat, uid(u), via, war["target"])
        self.end(war)

    def gather(self, seat, war, men):
        """To the town of ours nearest to the target; the army sets out when those who are there are enough."""
        view, near = board(seat), war["near"]
        rally = min((p for p in view.home if p in near), key=lambda p: (near[p], p))
        there = [u for u in men if near.get(at(u), math.inf) <= near[rally]]
        if self.chance(view, [(u, view.parts) for u in there], war["target"]) >= self.setout:
            war["marching"], war["men"] = True, [uid(u) for u in there]
            for u in men:
                if u not in there:
                    self.kit.memory.armies.pop(uid(u), None)
            self.advance(seat, war, there)
            return
        for u in men:
            if at(u) == rally or u["moves_left"] <= 0:
                continue
            view = board(seat)
            best, via = view.field(LAND, at(u), view.kind(u)["flags"] or 0, goal=rally, careful=True)
            if rally in best:
                self.follow(seat, u, via, rally, f"The army for {self.called(view, war)} gathers in {view.home[rally]['name']}.")

    def called(self, view, war):
        return view.away.get(war["target"], {"name": "the next town"})["name"]

    def follow(self, seat, u, via, goal, why):
        from fixes.common import day_of
        steps = [goal]
        while steps[-1] != at(u):
            steps.append(via[steps[-1]])
        with seat.because(why):
            for p in day_of(board(seat), u, steps[-2::-1]):
                if not seat.act("move", unit=u["index"], to=list(p)).get("ok"):
                    break

    def advance(self, seat, war, men):
        """All to one square: the nearest to the target that everybody reaches today, strong ground before weak."""
        view, near, target = board(seat), war["near"], war["target"]
        movers = [u for u in men if u["moves_left"] > 0]
        if not movers:
            return
        reach = []
        for u in movers:
            best = view.field(LAND, at(u), view.kind(u)["flags"] or 0, budget=u["moves_left"])[0]
            # A rested unit gets onto any ground beside it.
            beside = {p: u["moves_left"] for p in view.around(at(u)) if u["moves_left"] >= min(view.parts, view.kind(u)["move"]) and p in view.squares
                      and view.terrain(p) != OCEAN and not view.ground(p).get("closed")}
            reach.append({**beside, **best})
        fixed = {at(u) for u in men if u["moves_left"] <= 0}
        places = set(reach[0]).intersection(*reach[1:])
        places = [p for p in places if p in near and p not in view.theirs and p not in view.away]
        if not places:      # scattered: the hindmost first
            last = max(movers, key=lambda u: near.get(at(u), 0))
            places, movers, reach = [p for p in reach[movers.index(last)] if p in near and p not in view.theirs and p not in view.away], [last], [reach[movers.index(last)]]
        worth = lambda p: near[p] / view.parts - 0.15 * ((view.ground(p)["defense"] or 2) - 2) - 0.5 * (p in view.home) - 0.3 * (p in fixed)
        goal = min(places, key=lambda p: (worth(p), p), default=None)
        if goal is None:
            return
        for u in sorted(movers, key=lambda u: -board(seat).shield(u)):
            u, view = unit_of(seat, uid(u)), board(seat)
            if not u or at(u) == goal:
                continue
            best, via = view.field(LAND, at(u), view.kind(u)["flags"] or 0, goal=goal)
            if goal in best:
                with seat.because(f"All together toward {self.called(view, war)}."):
                    walk(seat, uid(u), via, goal)
            if seat.over:
                return


FIX = TakeObjectives
