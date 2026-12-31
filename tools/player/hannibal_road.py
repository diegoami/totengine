"""Hannibal on the author's road: his five parts in his order (Placentia, Hadria, Croton, Lilybaeum, Rome).

The author's events begin a part when its city falls while the part before it is played. So a city is not taken before its time,
and Hannibal himself, whose death loses the war from part 2 on, never fights and is never left alone.
"""
import re

import hannibal
from seat import why
from hannibal import LAND, LILYBAEUM, MESSANA, OCEAN, RHEGIUM, ROME

SCENARIO, CIV = hannibal.SCENARIO, hannibal.CIV
PLACENTIA, HADRIA, CROTON = (87, 25), (104, 52), (118, 82)
STEPS = {PLACENTIA: 1, HADRIA: 2, CROTON: 3, LILYBAEUM: 4, ROME: 5}    # the part in which the city's fall counts
HERO, CASTRUM = "Hannibal", (26, 80)


class Road(hannibal.Carthage):
    beach = (91, 97), (91, 95)    # beside Heraclea, for Lilybaeum's time has not come
    part, crowned = 1, False
    refuge = None   # the town where they all live
    began = None    # on which turn each part began

    def due(self, q):
        return super().due(q) and STEPS.get(q, 1) <= self.part

    def act(self, action, **k):
        r = super().act(action, **k)
        self.hear((r or {}).get("messages") or [])
        return r

    def hear(self, messages):
        """The author's events say which part is played, and when it is won."""
        for m in messages:
            text = m.get("text", "")
            n = re.match(r"Part (\d) of 5", text)
            if n:
                self.part = int(n[1])
                self.began = {**(self.began or {}), self.part: self.state["turn"]}
            if m.get("section") == "EVENT":
                self.crowned = self.crowned or "You have won" in text
                self.note("  EVENT " + " ".join(text.replace("^", " ").split())[:400])

    def bridge(self):
        for q in (LILYBAEUM, (92, 96), (97, 99), (92, 88)):
            if self.city_at(q):
                return q
        return None

    def sure(self, q, least=0.4):
        """Nobody storms a town from aboard a ship; an order refused for that would be given for ever."""
        dry = {u["index"] for u in self.units if self.terrain(self.at(u)) != OCEAN or self.city_at(self.at(u))}
        return [x for x in super().sure(q, least) if x[1] in dry]

    def last_storm(self, ids, fighters):
        """Forts and soldiers beside the hill before Rome bar the way to it (their zones of control): they are beaten first."""
        hill = (97, 57)
        for q in self.around(hill):
            for _ in range(12):
                men = [i for i in fighters if self.unit(i) and self.apart(self.at(self.unit(i)), q) == 1 and self.unit(i)["moves_left"] >= self.parts]
                if self.over or not men or not self.foes_at(q) or self.foreign_city_at(q):
                    break
                best = max(men, key=lambda i: self.odds(self.unit(i), q) or 0)
                if (self.odds(self.unit(best), q) or 0) < 0.3:
                    break
                self.attack(self.unit(best), q)
                self.look()
        super().last_storm([i for i in ids if self.unit(i)], [i for i in fighters if self.unit(i)])

    # Lilybaeum's men.

    def islanders(self):
        return [u for u in self.units if self.zone(u) == "sicily" and self.fighter(u)]

    def shipping(self):
        """Lilybaeum's time comes late. When nobody has taken it eight turns after that, ships fetch ten men back from Italy.
        (Keeping eight men in Sicily from the start was tried: 16 games of 18 won, where the program without it won all 36.)"""
        super().shipping()
        if not self.due(LILYBAEUM) or self.part < 4 or self.state["turn"] < (self.began or {}).get(4, 0) + 8 or len(self.islanders()) >= 8 or not self.city_at(MESSANA) or not self.city_at(RHEGIUM):
            return
        for u in sorted((u for u in self.units if self.zone(u) == "italy" and self.fighter(u) and self.fit(u) and u["moves_left"] > 0),
                        key=lambda u: self.apart(self.at(u), RHEGIUM))[:10]:
            if self.at(u) != RHEGIUM:
                self.travel(u, RHEGIUM)
        for s in [u["index"] for u in self.fleet() if self.apart(self.at(u), MESSANA) <= 6 and u["moves_left"] > 0]:
            ship = self.unit(s)
            if self.at(ship) != RHEGIUM and not self.here(self.at(ship), LAND) or self.at(ship) == MESSANA:
                ship = self.go(ship, RHEGIUM)
            men = [u for u in self.here(RHEGIUM, LAND) if self.fighter(u) and self.fit(u)][:3]
            if ship and self.at(ship) == RHEGIUM and men and ship["moves_left"] > 0:
                self.board(ship, men)
                self.go(self.unit(s), MESSANA)
                self.look()

    # The man himself.

    def heroes(self):
        """Every capture of Saguntum brings another one, and the death of any of them ends the war."""
        return [u for u in self.units if u["name"].startswith(HERO)]

    def hero(self):
        return next(iter(self.heroes()), None)

    def fighter(self, u):
        return super().fighter(u) and not u["name"].startswith(HERO)

    @why("Hannibal's death loses the war: he stays behind a strong garrison.")
    def shelter(self):
        """They live in the south of Spain behind a garrison, before the Romans land there. Once the enemy is near nobody leaves a town
        for the road: he moves only if he sleeps in another town of ours the same day."""
        for i in [u["index"] for u in self.heroes()]:
            u = self.unit(i)
            if not u or u["moves_left"] <= 0:
                continue
            here = self.at(u)
            near = lambda q: min((self.apart(self.at(e), q) for e in self.enemies() if self.kind(e)["attack"]), default=99)
            home = lambda q: min(near(q), 9) + 2 * min(sum(self.shieldman(x) or x["name"] == "Garrison" for x in self.here(q, LAND)), 4) + (3 if q[1] >= 76 else 0)
            way, _ = self.field(LAND, here)
            towns = [self.at(c) for c in self.cities if self.at(c) in way]
            today = [q for q in towns if way[q] <= u["moves_left"]]
            south = [q for q in towns if q[0] < 34 and q[1] >= 70]
            quiet = self.state["turn"] < 20 and near(here) > 5
            if self.refuge not in map(self.at, self.cities):
                others = [self.at(x) for x in self.heroes() if self.city_at(self.at(x)) and self.at(x)[1] >= 70 and self.at(x)[0] < 34]
                self.refuge = CASTRUM if self.city_at(CASTRUM) else next(iter(others), max(south, key=home, default=None))
            if here == self.refuge:
                continue
            if self.city_at(here) and not quiet and (near(here) > 2 or here[0] > 60) and self.refuge not in today:
                continue  # here he stays
            if self.refuge in today or quiet and self.refuge in towns:
                self.go(u, self.refuge)
                continue
            choice = today if self.city_at(here) or today else south or towns
            if not choice:
                continue
            to = max(choice, key=lambda q: home(q) - way[q] / self.parts)
            if to != here and (not self.city_at(here) or home(to) > home(here) + 1):
                self.go(u, to)
            self.look()
        self.escort()

    @why("Four guards stand with Hannibal.")
    def escort(self):
        """Four garrison soldiers stand with him: the spare ones of the towns around, and the town itself makes the rest."""
        homes = {self.at(u) for u in self.heroes() if self.city_at(self.at(u))} | ({self.refuge} if self.refuge else set())
        for q in sorted(homes, key=lambda q: q != self.refuge):
            short = 4 - len(self.guards(q))
            spare = [u for u in self.units if u["name"] == "Garrison" and u["moves_left"] > 0 and self.at(u) != q and self.apart(self.at(u), q) <= 12 and self.at(u) not in homes
                     and self.city_at(self.at(u)) and len(self.guards(self.at(u))) > 1]
            for u in sorted(spare, key=lambda u: self.apart(self.at(u), q))[:max(short, 0)]:
                self.go(u, q)
        self.look()

    def wanted(self, c):
        """A town he lives in makes garrison soldiers until four stand there."""
        p = self.at(c)
        if len(self.guards(p)) < 4 and (p == self.refuge and self.heroes() or any(self.at(u) == p for u in self.heroes())):
            return hannibal.GUARD
        return super().wanted(c)

    def play(self):
        """The author's event ends the war and says that it is won; the engine only knows that the game is over."""
        end = dict(super().play())
        end.update(won=self.crowned, own=self.points(), verdict="Author's victory" if self.crowned else end.get("verdict") or "Ended by an event")
        return end

    def day(self):
        self.shelter()
        super().day()


PLAYER = Road
