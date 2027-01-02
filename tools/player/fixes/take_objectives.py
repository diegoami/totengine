import math
import random

from city_care import infantry
from fixes import Fix
from fixes.common import beside, board, enter, floors_of, healthy, left, soldier, today, town, uid, unit_of, walk, watched
from skills import LAND, OCEAN, Player
from tactics import at


class TakeObjectives(Fix):
    name = "take_objectives"
    symptom = "points that lie in reach are never attacked, or attacked by single men; what one has is held and nothing is won"
    does = ("Chooses the enemy's point town that brings most for the way there and that the men to spare can take, draws them together in the town of ours nearest to it, "
            "marches in groups of `stack` that stay abreast, and storms when the battles, played in the head, are won often enough; then the next. "
            "Each town of ours keeps its guards: nobody is taken below them.")
    numbers = {"armies": 2, "days": 8, "most": 12, "setout": 0.75, "storm": 0.6, "unknown": 3, "stack": 3, "nights": 2, "guards": 2, "front": 3, "patience": 8, "against": ()}
    costs = "Up to `most` men in each of `armies` armies, who do nothing else. No gold: let spend_gold buy attackers."
    harm = ("Where every man is needed at home, and across the sea: it knows no ships. It attacks only whom we are at war with, and whoever is named in `against` (by number), "
            "where it breaks a treaty.")

    stay, bare = 0.6, 0.8       # a night in any other town of ours, and the price of one without a guard, in steps
    brazen = False      # does it break a treaty also to walk into a town where nobody is seen?
    shelter = 0.6       # so many steps is a night in a town on the way worth

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.wars = []          # each: target, men, marching, near (cost to the target), best, day
        self.seen = {}          # target: (turn, defenders as last seen)
        self.given_up = {}      # target: turn
        self.sizes = {}         # side: {town: how many were in it when one of ours stood beside it}
        self.dice = random.Random(7)

    # What is known of a target.

    def enemy(self, view, place):
        c = view.away.get(place)
        return bool(c) and (c["owner"] in self.against or view.ties.get(c["owner"], "War") == "War")

    def garrison(self, view, target):
        """As seen now, as seen in the last ten turns, or what such a town usually has: some of the best defenders seen of that side."""
        now, foes = view.state["turn"], view.foes_at(target)
        if target not in view.away:     # another army has taken it today
            return foes
        if foes:
            self.seen[target] = now, foes
            if any(p in view.ours for p in view.around(target)):
                self.sizes.setdefault(view.away[target]["owner"], {})[target] = len(foes)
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
        known = list(self.sizes.get(owner, {}).values())      # what its other towns have had teaches what this one has
        return [man] * max(self.unknown + (view.points.get(target, 0) > 1), round(sum(known) / len(known)) if known else 0)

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
            near = view.field(LAND, target, reverse=True)[0]    # round their towns, men and zones, as they are known today
            home = min((near[p] for p in view.home if p in near), default=None)
            if home is None or home / view.parts > 3 * self.days:
                continue
            rows.append((view.points[target] / (home / view.parts + 3), target, near))
        for _, target, near in sorted(rows, key=lambda r: (-r[0], r[1]))[:6]:
            men = self.spare(view, near, None)
            men = self.band(view, men, target)
            home = min(near[p] for p in view.home if p in near)
            # Each night in the open costs men: what lies farther from our towns waits until one nearer is ours.
            if men and max((home - view.parts) / view.kind(u)["move"] for u in men) > self.nights + 1:
                continue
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
        view, target = board(seat), war["target"]
        near = war["near"] = view.field(LAND, target, reverse=True)[0]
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

    def beside(self, view, men, target):
        """Who can be beside the town today: (man, movement left there)."""
        out = []
        for u in men:
            spot = beside(view, u, target, 999) if u["moves_left"] > 0 and view.kind(u)["attack"] else None     # by rail from anywhere
            if spot:
                out.append((u, u["moves_left"] - (today(view, u)[0][spot[0]] if spot[1] else 0)))
        return out

    def strike(self, seat, war, men):
        """Today, if those who can be beside the town with movement left are enough. They wear it down together: what counts is the chance of all who
        are left, before each blow, and not that of a single man."""
        view, target = board(seat), war["target"]
        if self.chance(view, self.beside(view, men, target), target) < self.storm:
            return False
        name, tired = view.away[target]["name"], set()
        sure = {"sure": True} if view.ties.get(view.away[target]["owner"]) != "War" else {}
        why = f"{name} counts for the victory, and there are enough of us."
        while not seat.over:
            view = board(seat)
            if target not in view.away or not view.foes_at(target):
                break
            able = self.beside(view, [u for u in (unit_of(seat, i) for i in war["men"]) if u and uid(u) not in tired], target)
            if not able or self.chance(view, able, target) < self.storm / 2:
                return True
            u, _ = max(able, key=lambda a: (view.kind(a[0])["attack"] * view.kind(a[0])["firepower"] * (1.5 if a[0]["veteran"] else 1) * a[0]["hp"] * min(a[1], view.parts), -a[0]["index"]))
            tired.add(uid(u))
            spot, via = beside(view, u, target, 999)
            with seat.because(why):
                if spot != at(u) and not walk(seat, uid(u), via, spot):
                    continue
                seat.act("move", unit=unit_of(seat, uid(u))["index"], to=list(target), **sure)
        if not seat.over and target in board(seat).away:
            enter(seat, target, [u for u in (unit_of(seat, i) for i in war["men"]) if u], why, **(sure if self.brazen else {}))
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
        rally = min((p for p in view.home if p in near), key=lambda p: (near[p], p), default=None)
        if rally is None:       # since yesterday no way leads there from any town of ours
            self.end(war, view)
            return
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

    def follow(self, seat, u, via, goal, why, again=2):
        from fixes.common import day_of
        steps = [goal]
        while steps[-1] != at(u):
            steps.append(via[steps[-1]])
        with seat.because(why):
            for p in day_of(board(seat), u, steps[-2::-1]):
                if seat.act("move", unit=u["index"], to=list(p)).get("ok"):
                    continue
                # Somebody stands there who was not to be seen before: round him, if there is a way.
                now = unit_of(seat, uid(u))
                if again and now and now["moves_left"] > 0 and not seat.over:
                    view = board(seat)
                    there, via = view.field(LAND, at(now), view.kind(now)["flags"] or 0, goal=goal)
                    if goal in there and goal != at(now):
                        self.follow(seat, now, via, goal, why, again - 1)
                break

    def advance(self, seat, war, men):
        """Nearer by a day, in groups of `stack` at most, each with a shield on a square of its own, strong ground before weak. Nobody goes farther
        ahead than the hindmost can follow, so that all are there on the same day; they may come from several sides."""
        view, near, parts = board(seat), war["near"], board(seat).parts
        reach, best, foreign = {}, {}, watched(view, self.kit.memory.foes)
        for u in men:
            i, here = uid(u), at(u)
            places = {here: 0}
            if u["moves_left"] > 0:
                places.update(view.field(LAND, here, view.kind(u)["flags"] or 0, budget=u["moves_left"])[0])
                if u["moves_left"] >= min(parts, view.kind(u)["move"]):     # a rested unit gets onto any ground beside it
                    places.update({p: u["moves_left"] for p in view.around(here) if p not in places and p in view.squares and view.terrain(p) != OCEAN
                                   and not view.ground(p).get("closed") and not (here in view.zones and p in view.zones and p not in view.ours)})
            reach[i] = [p for p in places if p in near and p not in view.theirs and p not in view.away and (p not in foreign or p == here)]
            best[i] = min((near[p] for p in reach[i]), default=math.inf)
        line = sorted(best.values())[len(best) * 3 // 4]
        for u in list(men):     # who is days behind is no part of it any more
            if best[uid(u)] > line + 3 * max(parts, view.kind(u)["move"]):
                men.remove(u)
                war["men"].remove(uid(u))
                self.kit.memory.armies.pop(uid(u), None)
        line, nights = max((best[uid(u)] for u in men), default=0), {}
        for u in sorted(men, key=lambda u: (-view.shield(u), u["index"])):
            strong = view.defender(view.kind(u)) or view.shield(u) >= 2

            shy = self.set.get("shy", 0)        # so many steps is it worth not to spend the night in the open beside an enemy

            def worth(p):
                asleep = nights.get(p, [0, False])
                inside = p in view.home
                if shy and p in view.risk and not inside:      # a night beside an enemy
                    return shy + near[p] / parts
                if p in foreign:        # he is there already: away, as soon as there is another square
                    return 99 + near[p] / parts
                return (near[p] / parts - 0.15 * ((view.ground(p)["defense"] or 2) - 2) - (self.shelter if near[p] < near.get(at(u), math.inf) else self.stay) * inside
                        - 0.3 * (0 < asleep[0]) + (0 if strong or inside or asleep[1] else self.bare))
            free = [p for p in reach[uid(u)] if near[p] >= line - parts and (p in view.home or nights.get(p, [0])[0] < self.stack)]
            goal = min(free, key=lambda p: (worth(p), p), default=at(u))
            sleepers = nights.setdefault(goal, [0, False])
            sleepers[0], sleepers[1] = sleepers[0] + 1, sleepers[1] or strong
            if goal == at(u):
                continue
            now = board(seat)
            there, via = now.field(LAND, at(u), view.kind(u)["flags"] or 0, goal=goal)
            if goal in there:
                with seat.because(f"Together toward {self.called(now, war)}."):
                    walk(seat, uid(u), via, goal)
            if seat.over:
                return


FIX = TakeObjectives
