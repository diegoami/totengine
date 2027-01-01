"""Concentrate Japanese land and air attacks on one Chinese objective."""

from standard import Targets, led


SCENARIO, CIV = "Scenario/EASTWIND/EASTWIND.SCN", 2


class MainlandOffensive(Targets):
    reason = "The mainland army and nearby aircraft attack one objective together"

    def __init__(self):
        route = ["Peking", "Tsingtao", "Shanghai", "Nanking", "Nanning", "Kunming", "Chankiang"]
        super().__init__(route, reach=14, leave=2, force=2)
        self.reason = type(self).reason

    def march(self, p, army, target, distances):
        if p.enemies_at(target) and any(p.apart(p.at(unit), target) == 1 for unit in army):
            p.strike(target, least=0.5)
        if not p.over:
            super().march(p, army, target, distances)


PLAYER = led([MainlandOffensive()], use=[{"hold_conquered": {"turns": 45}}])
