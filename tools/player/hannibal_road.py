"""Hannibal on the author's road: his five parts in his order (Placentia, Hadria, Croton, Lilybaeum, Rome).

The author's events begin a part when its city falls while the part before it is played. So a city is not taken before its time,
and Hannibal himself, whose death loses the war from part 2 on, never fights and is never left alone.
"""
import re

import hannibal
from hannibal import LAND, LILYBAEUM, OCEAN, ROME

SCENARIO, CIV = hannibal.SCENARIO, hannibal.CIV
PLACENTIA, HADRIA, CROTON = (87, 25), (104, 52), (118, 82)
STEPS = {PLACENTIA: 1, HADRIA: 2, CROTON: 3, LILYBAEUM: 4, ROME: 5}    # the part in which the city's fall counts
HERO = "Hannibal"


class Road(hannibal.Carthage):
    beach = (91, 97), (91, 95)    # beside Heraclea, for Lilybaeum's time has not come
    part, crowned = 1, False
    began = None    # on which turn each part began

    def due(self, q):
        return super().due(q) and STEPS.get(q, 1) <= self.part

    def act(self, action, **k):
        r = super().act(action, **k)
        for m in (r or {}).get("messages") or []:
            text = m.get("text", "")
            n = re.match(r"Part (\d) of 5", text)
            if n:
                self.part = int(n[1])
                self.began = {**(self.began or {}), self.part: self.state["turn"]}
            if m.get("section") == "EVENT":
                self.crowned = self.crowned or "You have won" in text
                self.note("  EVENT " + " ".join(text.replace("^", " ").split())[:400])
        return r

    def bridge(self):
        for q in (LILYBAEUM, (92, 96), (97, 99), (92, 88)):
            if self.city_at(q):
                return q
        return None

    def sure(self, q, least=0.4):
        """Nobody storms a town from aboard a ship; an order refused for that would be given for ever."""
        dry = {u["index"] for u in self.units if self.terrain(self.at(u)) != OCEAN or self.city_at(self.at(u))}
        return [x for x in super().sure(q, least) if x[1] in dry]

    # The man himself.

    def hero(self):
        return next((u for u in self.units if u["name"].startswith(HERO)), None)

    def fighter(self, u):
        return super().fighter(u) and not u["name"].startswith(HERO)

    def shelter(self):
        """He lives in the nearest of our towns that is far from every enemy, and does not move from there."""
        u = self.hero()
        if not u or u["moves_left"] <= 0:
            return
        here = self.at(u)
        near = lambda q: min((self.apart(self.at(e), q) for e in self.enemies() if self.kind(e)["attack"]), default=99)
        if self.city_at(here) and near(here) > 4 and len(self.here(here, LAND)) >= 3:
            return
        way, _ = self.field(LAND, here, through=False)
        homes = [self.at(c) for c in self.cities if self.at(c) in way]
        if homes:
            to = min(homes, key=lambda q: (way[q] / self.parts) - 3 * min(near(q), 5) - 2 * min(len(self.here(q, LAND)), 4))
            if to != here:
                self.go(u, to)
        self.look()

    def play(self):
        """The author's event ends the war and says that it is won; the engine only knows that the game is over."""
        end = dict(super().play())
        end.update(won=self.crowned, own=self.points(), verdict="Author's victory" if self.crowned else end.get("verdict") or "Ended by an event")
        return end

    def day(self):
        self.shelter()
        super().day()


PLAYER = Road
