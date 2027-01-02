import math

from city_care import infantry
from fixes.common import board, healthy, soldier, uid
from fixes.muster import Muster
from skills import HOWITZER, LAND, round_chance
from tactics import at


class Siege(Muster):
    name = "siege"
    symptom = "a few walled towns decide, far away and never seen; armies gather for ever or break on the walls, and siege engines stand idle"
    does = ("As `muster`, but for towns with points before all others, wherever the scenario says that they are. The weapon is chosen against the garrison to be expected there, walls and all: the kind that takes the town for the "
            "fewest shields, be it slow. Who would only be wasted on those walls is left at home. One guard goes along for every `escort` attackers and keeps the camps.")
    numbers = {**Muster.numbers, "least": 4, "most": 40, "patience": 25, "reach": 25, "blind": True, "busy": 99, "plain": 0.02, "escort": 4, "stack": 7, "margin": 1.4}
    costs = "The work of `works` of the towns, and up to `spend` gold a turn, for a long time before the first town falls."
    harm = "A side that is attacked at home: give it guard_objectives and sortie. Across the sea it knows no ships."
    edge, crow, haul = 40, 60, 80
    shelter, stay, bare = 0.5, 0, 0.3       # who makes one step a day would never leave a town that is worth more than a step
    palace = 2          # so many of the best guards of our own capital are expected in a town with points

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.arms = {}

    # Whom we shall meet, and what it takes.

    def expected_there(self, view, target):
        """The garrison as far as it is known; of a town with points nobody has looked into, guards like those of our own capital besides."""
        foes = list(self.garrison(view, target))
        if view.points.get(target) and not view.foes_at(target):
            still = [u for u in view.units if view.kind(u)["domain"] == LAND and not view.kind(u)["move"] and view.kind(u)["defense"]]
            best = max(still or [u for u in view.units if view.defender(view.kind(u))], key=lambda u: view.kind(u)["defense"] * view.kind(u)["hp"], default=None)
            if best:
                foes += [dict(best, index=-1, id=-1, veteran=False, x=target[0], y=target[1])] * self.palace
        return foes

    def dealt(self, view, kind, foe, target):
        """What one of this kind costs the guard before he falls, in hit points; more than the guard has counts as that."""
        k, e = view.kinds[kind], view.kind(foe)
        walls = view.walled(target) if target in view.away else True
        hold = e["defense"] * 8 * (3 if k["flags"] and k["flags"] & HOWITZER or not walls else 6) // 2 * (3 if foe.get("veteran") else 2) // 2
        q = round_chance(k["attack"] * 8, hold)
        blows = k["hp"] * (1 if k["hp"] >= 10 else 10) / max(e["firepower"], 1)
        life = e["hp"] * (1 if e["hp"] >= 10 else 10)
        return min(life, q / max(1 - q, 0.02) * blows * max(k["firepower"], 1)), life

    def weapon(self, view, target):
        """(kind, how many, what one of them does) for the fewest shields; kept for the day."""
        mark = (view.state["turn"], target)
        if mark not in self.arms:
            foes, rows = self.expected_there(view, target), []
            kinds = {t for c in view.home.values() for t in c["can_build"]["units"]} | {u["type"] for u in view.units}
            for t in kinds:
                k = view.kinds[t]
                if k["domain"] != LAND or k["role"] >= 5 or not k["move"] or k["attack"] < max(3, k["defense"] + 1) or not any(t in c["can_build"]["units"] for c in view.home.values()):
                    continue
                done = [self.dealt(view, t, f, target) for f in foes]
                n = max(self.least, math.ceil(self.margin * sum(life / max(d, 0.01) for d, life in done)))
                rows.append((n * k["cost"], n, -k["move"], t, sum(d for d, _ in done) / max(len(done), 1)))
            best = min(rows, default=None)
            self.arms = {mark: best and (best[3], min(best[1], self.most), best[4])}
        return self.arms[mark]

    def need(self, view, target):
        arm = self.weapon(view, target)
        return arm[1] if arm else self.most

    def best_kind(self, seat):
        if self.camp:
            view = board(seat)
            if self.enemy(view, self.camp["target"]):
                arm = self.weapon(view, self.camp["target"])
                return arm and arm[0]
        return super().best_kind(seat)

    def attacker(self, view, u):
        """Whoever does half as much there as the chosen weapon, slow or not."""
        k = view.kind(u)
        if not soldier(view, u) or not k["move"] or k["attack"] < max(3, k["defense"] + 1):
            return False
        arm = self.camp and self.enemy(view, self.camp["target"]) and self.weapon(view, self.camp["target"])
        if not arm:
            return True
        foes = self.expected_there(view, self.camp["target"])
        return not foes or sum(self.dealt(view, u["type"], f, self.camp["target"])[0] for f in foes) / len(foes) >= arm[2] / 2

    def recruit(self, seat, view):
        super().recruit(seat, view)
        memory, camp = self.kit.memory, self.camp
        men = [u for u in view.units if uid(u) in camp["men"]]
        guards = [u for u in men if not self.strikes_there(view, u)]
        want = math.ceil((len(men) - len(guards)) / self.escort) - len(guards)
        if want <= 0:
            return
        roads, floors, spare = view.field(LAND, camp["rally"], reverse=True)[0], self.floors(view), []
        for p in view.home:
            here = sorted((u for u in infantry(view, p) if uid(u) not in memory.armies and uid(u) not in memory.posts), key=view.shield, reverse=True)
            if not self.pressed(view, p):
                spare += [u for u in here[max(1, floors[p]):] if view.kind(u)["move"] and healthy(u) and roads.get(at(u), math.inf) / view.kind(u)["move"] <= self.reach]
        for u in sorted(spare, key=lambda u: (-view.shield(u), roads[at(u)], u["index"]))[:want]:
            camp["men"].append(uid(u))
            memory.armies[uid(u)] = self.name

    def strikes_there(self, view, u):
        return view.kind(u)["attack"] > view.kind(u)["defense"]

    def beside(self, view, men, target):
        """The guards do not storm: they keep those who do."""
        return super().beside(view, [u for u in men if self.strikes_there(view, u)], target)


FIX = Siege
