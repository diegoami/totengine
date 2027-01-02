"""Concentrate the African attackers while muster raises the army in Hispania."""

from standard import Targets, led


SCENARIO, CIV = "FallRome/SCN/ROMFALL_VAN.scn", 4


class AfricanObjectives(Targets):
    def spare(self, p, near, target):
        return [u for u in super().spare(p, near, target) if p.kind(u)["attack"] >= 5]


# The coordinate selects the Leptis Magna that scores an objective.
AFRICAN_ROUTE = ["Caesarea", "Hippo Regius", "Carthago", (51, 113)]
PLAYER = led(
    [AfricanObjectives(AFRICAN_ROUTE, reach=14, leave=2, force=1)],
    use=[{"muster": {"wait": 2, "reach": 10, "least": 5}}],
    governs=False,  # judged without
)
