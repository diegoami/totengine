"""Unjudged experiment. Keep the frozen player and its routes unchanged."""
from ae_babylon import Babylon, CIV, HATTUSAS, NINEVEH, SCENARIO
from army import Checkpoint, Column

__all__ = ["CIV", "SCENARIO", "PLAYER"]


class Expedition(Babylon):
    def prepare(self):
        self.column = Column([
            Checkpoint(NINEVEH, muster=6, wait=8),
            Checkpoint((103, 35), radius=1),
            Checkpoint((93, 25), radius=1, muster=3, wait=2),
            Checkpoint((75, 15), radius=1),
            Checkpoint(HATTUSAS, radius=1),
        ])
        self.identities = {}

    def play(self):
        self.prepare()
        return super().play()

    def assign(self, t):
        # A replacement in the same slot must earn its own assignment.
        self.missions = {i: m for i, m in self.missions.items()
                         if self.unit(i) and self.unit(i)["id"] == self.identities.get(i)}
        super().assign(t)
        self.identities = {i: self.unit(i)["id"] for i in self.missions}
        army = [self.unit(i) for i, m in self.missions.items() if m[0] == HATTUSAS]
        # Hold the strongest available guards back even as replacements arrive.
        mine = {u["index"] for u in army}
        defenders = [u for u in self.here(NINEVEH) if self.fighter(u)]
        reserve = max(0, 3 - sum(u["index"] not in self.missions for u in defenders))
        keep = sorted((u for u in defenders if u["index"] in mine), key=self.shield, reverse=True)
        stay = {u["index"] for u in keep[:reserve]}

        def ready(u):
            return (u["index"] not in stay and u["moves_left"] >= self.parts
                    and (self.at(u) != NINEVEH or u["hp"] >= self.rule["stay"] * u["hp_most"]))

        self.goals = self.column.observe(t, army, self.apart, ready)
        for i in stay:
            self.goals.pop(i, None)
        self.began["column"] = self.column.events
        self.blocked.clear()

    def march(self, i, target, mission):
        if target != HATTUSAS or self.city_at(target):
            return super().march(i, target, mission)
        u = self.unit(i)
        if not u or i not in self.goals or not u["moves_left"] or self.apart(self.at(u), target) <= 1:
            return
        r = self.column.members[u["id"]]
        if r.stage == 0 and not self.city_at(NINEVEH):
            return
        goal = self.goals[i]
        # The capital itself is reserved for the inherited coordinated assault.
        if goal == target:
            goal = (73, 17)
        if r.stalled:
            self.clear([u])
            u = self.unit(i)
            if u and u["moves_left"] and not self.over:
                before = self.at(u)
                u = self.go(u, goal)
                if u and not self.over and self.at(u) == before:
                    self.send(u, goal)
        else:
            self.send(u, goal)


PLAYER = Expedition
