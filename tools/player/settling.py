"""Settling: where a city would live well, who goes there, and what the hinterland builds."""
from skills import LAND, OCEAN, Player

GRASS_LIKE = (1, 2)  # plains and grassland: a city on them feeds its first citizen
RADIUS = [(dx, dy) for dx in range(-4, 5) for dy in range(-4, 5)
          if (dx + dy) % 2 == 0 and abs(dx) + abs(dy) <= 4 and (dx, dy) not in ((4, 0), (-4, 0), (0, 4), (0, -4), (0, 0))]


class Settling(Player):
    room = 3        # squares between two cities of ours
    berth = 4       # and to a stranger's

    def yields(self, p):
        q = self.squares.get(p)
        if not q:
            return 0
        t = self.hello["terrain"][q[2]]
        food, shields, trade = (t["food"] or 0) + (1 if q[3] else 0), (t["shields"] or 0) + (1 if q[3] else 0), t["trade"] or 0
        return 2 * food + 1.5 * shields + 0.5 * (trade + q[4])

    def worth_of_site(self, p):
        tiles = sorted((self.yields((p[0] + dx, p[1] + dy)) for dx, dy in RADIUS), reverse=True)
        return sum(tiles[:5]) + (2 if self.terrain(p) == 2 else 0)

    def sites(self, inside):
        """Good places for cities in the region, the best first."""
        if self.site_cache.get("turn") == self.state["turn"]:
            return self.site_cache["sites"]
        ours = [self.at(c) for c in self.cities]
        theirs = [self.at(c) for c in self.state["seen_cities"]]
        out = []
        for p in self.squares:
            if self.terrain(p) in GRASS_LIKE and inside(p) and all(self.apart(p, c) >= self.room for c in ours) \
                    and all(self.apart(p, c) >= self.berth for c in theirs):
                out.append((self.worth_of_site(p), p))
        out = [p for _, p in sorted(out, reverse=True)]
        self.site_cache = {"turn": self.state["turn"], "sites": out}
        return out

    site_cache = {}

    def settlers(self):
        return [u for u in self.units if self.kind(u)["role"] == 5]

    def settle(self, inside):
        """Every Settlers goes to the best near place that no other has chosen, and founds a city there."""
        sites = self.sites(inside)
        chosen = []
        for u in self.settlers():
            if u["moves_left"] <= 0:
                chosen.append(self.goals.get(u["index"]))
                continue
            cost, _ = self.field(LAND, self.at(u))
            free = [p for p in sites if p in cost and not self.foes_at(p) and all(not c or self.apart(p, c) >= self.room for c in chosen)]
            best, day = self.wanderers.get(u["index"], (None, self.state["turn"]))
            if best is None or free and min(cost[p] for p in free) < best:
                best, day = min((cost[p] for p in free), default=10 ** 6), self.state["turn"]
            self.wanderers[u["index"]] = best, day
            if self.state["turn"] - day >= 4 or not free:  # no way there: a poorer place near by will do
                ours, theirs = [self.at(c) for c in self.cities], [self.at(c) for c in self.state["seen_cities"]]
                free = [p for p in cost if cost[p] <= 4 * self.parts and self.terrain(p) in (1, 2, 3, 4) and inside(p) and not self.foes_at(p)
                        and all(self.apart(p, c) >= 2 for c in ours) and all(self.apart(p, c) >= 3 for c in theirs)]
            if not free:
                continue
            old = self.goals.get(u["index"])
            goal = old if old in free else max(free, key=lambda p: self.worth_of_site(p) - 0.8 * cost[p] / self.parts)
            self.goals[u["index"]] = goal
            chosen.append(goal)
            if self.at(u) != goal:
                u = self.go(u, goal)
            if u and self.at(u) == goal and u["moves_left"] > 0:
                r = self.act("found_city", unit=u["index"])
                self.look()
                city = self.city_at(goal)
                self.note(f"{city['name']} is founded at {goal}" if city else f"no city at {goal}: {r.get('error')}")

    goals, wanderers = {}, {}
