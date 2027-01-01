"""Prince practice for The Rise of Rome using standard-AI corrections."""

import os

from city_care import prepare_defense
from standard import Build, Garrison, Keep, Led, Only, Targets, Tweak
from wonder_points import WonderPoints


SCENARIO = "Scenario/ROME/ROME.SCN"
# The seat that was judged. Only judge.py asks for another one in this way: whoever begins a game tells PLAYER its side.
CIV = int({n: n for n in "1234567"}.get(os.environ.get("RISE_OF_ROME_CIV"), "4"))


class StartingWalls(Tweak):
    reason = "This town is attacked early: a guard and walls come first."

    def __init__(self, names):
        self.names = names

    def morning(self, player):
        if player.state["turn"] < 30:
            for city in player.cities:
                if city["name"] in self.names:
                    prepare_defense(player, city, infantry_needed=1, money=50)


class TradeResearch(Tweak):
    reason = "Trade and what leads to it open the wonders."
    priorities = ("Trade", "Currency", "Code of Laws", "Map Making", "Seafaring", "Construction", "Monotheism")

    def question(self, player, question):
        if question["ask"] != "research":
            return None
        options = {choice.get("text"): choice["id"] for choice in question["options"]}
        for advance in self.priorities:
            if advance in options:
                return {"answer": options[advance]}
        return None


LAND_TARGETS = {
    1: (["Milan", "La Tene", "Taras"], ["Pisae", "Heraclea"]),
    3: (["Delphi", "Pella", "Sparta"], ["Pella", "Demetrias"]),
    6: (["Heraclea", "Rome", "Pisae", "Athens"], ["Taras", "Syracuse"]),
    7: (["Pella", "Pisae", "Rome", "Athens"], ["Milan", "Braunsberg"]),
}


def land(civ):
    targets, workshops = LAND_TARGETS[civ]
    return (Targets(targets, reach=22, leave=2, start=4, force=1.25, treaties=False),
            Only(Build(["Catapult", "Elephant", "Legion", "Chariot"], workshops), last=55))


class RiseOfRome(Led):
    GOVERNS = False  # judged without

    def __init__(self, scenario, civ, seed, **kwargs):
        economy = (WonderPoints(), Keep(150, but=["City Walls"]))
        if civ == 4:
            self.TWEAKS = (StartingWalls(("Raphia", "Cyrene")),
                           Garrison(2, ("Alexandria", "Cyrene", "Memphis", "Raphia")), *economy)
            self.USE = ("guard_objectives", "calm_cities", "rehome")
        elif civ in (2, 5):
            self.TWEAKS = economy
            self.USE = ("guard_objectives",)
        else:
            self.TWEAKS = (*economy, *land(civ))
            if civ in (6, 7):
                self.TWEAKS = (TradeResearch(), *self.TWEAKS)
            self.USE = ("guard_objectives", "hold_conquered", "calm_cities", "rehome")
        kwargs.setdefault("difficulty", 2)
        super().__init__(scenario, civ, seed, **kwargs)

    def read(self):
        """Without the list of wonders, which the seat has told since the judgement: with it the common fixes guard other towns, and
        that is a program nobody has judged."""
        told = super().read()
        told.pop("wonders", None)
        return told


PLAYER = RiseOfRome
