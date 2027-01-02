"""Muster four or more British guns for Philadelphia."""

from fixes.muster import Muster
from standard import Led, Use


SCENARIO, CIV = "Scenario/INDEPEND/independ.scn", 6
PHILADELPHIA = (48, 50)


class PhiladelphiaMuster(Muster):
    def enemy(self, view, place):
        return place == PHILADELPHIA and super().enemy(view, place)

    def heart(self, view):
        if PHILADELPHIA not in view.away:
            return set()
        return view.home.keys() & self.roads(view, PHILADELPHIA).keys()

    def attacker(self, view, unit):
        return view.kind(unit)["name"] == "Artillery" and super().attacker(view, unit)

    def best_kind(self, seat):
        return next((kind for c in seat.state["cities"] for kind in c["can_build"]["units"]
                     if seat.kinds[kind]["name"] == "Artillery"), None)


class BritishPlayer(Led):
    def __init__(self, *args, **kwargs):
        fixes = Use(["muster"])
        fixes.reason = "Four guns gather to take Philadelphia"
        siege = PhiladelphiaMuster(least=4, most=8, wait=5, reach=14, setout=0.55, storm=0.5)
        siege.kit = fixes.kit
        fixes.kit.fixes[0] = siege
        self.TWEAKS = (fixes,)
        super().__init__(*args, **kwargs)


PLAYER = BritishPlayer
