"""Alexander the Great as the Macedonian Greeks: the plan of `docs/play/alexander/strategy.md` as orders for the skills."""
from landwar import LandWar
from skills import LAND, OCEAN, SEA

SCENARIO, CIV = "Scenario/ALEXANDR/Alexandr.scn", 1
PELLA, THEBES, ATHENS, SPARTA = (2, 4), (2, 14), (4, 20), (0, 26)
SARDIS, EPHESUS, MILETUS, HALICARNASSUS, ANCYRA = (14, 16), (12, 20), (13, 23), (12, 28), (21, 15)
ARADUS, TYRE, GAZA, PELUSIUM, MEMPHIS = (28, 32), (28, 38), (25, 47), (17, 51), (15, 57)
NISIBUS, BABYLON, SUSA, PERSEPOLIS, ECBATANA, BACTRA, SAGALA = (
    (38, 26), (43, 33), (54, 36), (61, 35), (49, 29), (77, 13), (98, 16))
MARKET, GRANARY, COURTHOUSE = 5, 3, 7
EGYPTIANS = 5


class Macedon(LandWar):
    ASIA = [SARDIS, EPHESUS, MILETUS, HALICARNASSUS, ANCYRA, ARADUS, TYRE, GAZA, PELUSIUM, MEMPHIS,
            NISIBUS, BABYLON, ECBATANA, SUSA, PERSEPOLIS, BACTRA, SAGALA]

    def __init__(self, *a, **k):
        plan = {"rules": {"precious": ("Companions",), "truce": (2, 3, 6), "cheap": 100, "bribe": 800, "front": 3, "envoys": 2},
                "guards": {PELLA: 1, THEBES: 1, SPARTA: 2, HALICARNASSUS: 3, SARDIS: 3, ANCYRA: 3, EPHESUS: 2, MILETUS: 2, ATHENS: 2, TYRE: 4, MEMPHIS: 4, GAZA: 3},
                "setout": {SARDIS: 0}}
        super().__init__(*a, plan=plan, **k)

    def play(self):
        while not self.over:
            self.turn()
            if not self.over:
                self.end_turn()
        return self.over

    @staticmethod
    def hellas(u):
        """South of the mountains; the way to Asia is by ship."""
        return u["x"] <= 5 and u["y"] >= 10

    def europe(self, u):
        """After the first army has gone, the north too: the Thracians close the narrow way."""
        return self.hellas(u) or self.state["turn"] > 6 and u["y"] <= 8 and u["x"] <= 10 \
            and u["index"] not in self.fronts.get("asia", {}).get("army", ())

    def turn(self):
        t = self.state["turn"]
        self.tally()
        for m in self.messages:
            if m.get("section") in ("ATTACKED", "CITYCAPTURE"):
                self.note("  * " + m["text"])
        self.messages.clear()
        if t == 1:
            self.offer_peace(EGYPTIANS)
        self.sell([MARKET, COURTHOUSE, GRANARY])
        self.sally()
        self.raid()
        self.envoy_by_sea(EPHESUS)
        self.dash([(SARDIS, 460), (EPHESUS, 410), (MILETUS, 410), (ANCYRA, 640), (HALICARNASSUS, 740)])
        if self.foreign_city_at(SPARTA):
            self.campaign([SPARTA], "hellas", self.hellas)
        else:
            self.fronts.get("hellas", {}).pop("army", None)
        self.campaign(self.ASIA, "asia", lambda u: not self.europe(u))
        self.crossing()
        self.hide_alexander()
        self.settle(self.home_land)
        self.quiet()
        self.busy()
        self.economy()
        self.settle_down()

    def home_land(self, p):
        """Where Macedon settles: Greece and Thrace, and the west of Asia behind the cities it holds."""
        x, y = p
        if y > 34 or x > 22:
            return False
        if x <= 6:
            return True
        return any(self.city_at(c) and self.apart(p, c) <= 6 for c in (PELLA, SARDIS, EPHESUS, MILETUS, HALICARNASSUS, ANCYRA))

    def offer_peace(self, civ):
        self.replies = getattr(self, "replies", [])
        talk = iter([1, 2, 0])
        old, self.on_question = self.on_question, lambda q: {"answer": next(talk, 0)} if q["ask"] == "talks" else old(q)
        self.act("talk", civ=civ)
        self.on_question = old

    def envoy_by_sea(self, target):
        """The Diplomat of Thebes sails with a soldier to a coastal city and asks its price from the ship."""
        self.front = "sea"
        if not self.foreign_city_at(target):
            return
        ship = next((u for u in self.units if u["index"] in self.state_of("ship", set())), None)
        if ship is None:
            ships = [u for u in self.here(THEBES, SEA) if self.kind(u)["hold"]]
            envoys = [u for u in self.here(THEBES, LAND) if self.envoy(u)]
            if self.state_of("sent", set()) or not ships or not envoys:
                return
            ship = ships[0]
            self.state_of("ship", set()).add(ship["index"])
            self.state_of("sent", set()).add(1)
            self.fronts.setdefault("asia", {}).setdefault("busy", set()).add(ship["index"])
            self.embark(ship, envoys[:1])
        beside = [p for p in self.around(target) if self.terrain(p) == OCEAN]
        if self.apart(self.at(ship), target) != 1:
            sea, _ = self.field(SEA, self.at(ship))
            goal = min((p for p in beside if p in sea and not self.foes_at(p)), key=lambda p: sea[p], default=None)
            if goal:
                ship = self.hug(ship, goal)
                self.look()
        if ship and self.apart(self.at(ship), target) == 1:
            if self.bribe(target):
                self.act("wake", unit=ship["index"])
                self.go(self.unit(ship["index"]), target)
                self.state_of("ship", set()).clear()
                self.fronts["asia"]["busy"].clear()

    def crossing(self):
        """Greece sends what it makes over the sea once Sparta is ours or Asia needs it."""
        self.front = "asia"
        port = next((p for p in (EPHESUS, MILETUS) if self.city_at(p)), None)
        if not port:
            return
        done = self.city_at(SPARTA) is not None
        army = self.fronts.get("hellas", {}).get("army", set())

        def waiting(u):
            guard = {g["index"] for g in self.guards(ATHENS)}
            return done and u["index"] not in guard | army and not self.precious(u) and (self.fighter(u) or self.envoy(u))
        if done:
            for home in (PELLA, THEBES, SPARTA):
                if self.city_at(home):
                    stay = {g["index"] for g in self.guards(home)}
                    for u in self.here(home, LAND):
                        if (self.fighter(u) or self.envoy(u)) and u["index"] not in stay and not self.precious(u):
                            self.go(u, ATHENS)
            for u in list(self.units):
                if self.europe(u) and (self.fighter(u) or self.envoy(u)) and not self.city_at(self.at(u)) and self.terrain(self.at(u)) != OCEAN:
                    self.go(self.unit(u["index"]), ATHENS)
        self.ferry(ATHENS, port, waiting)

    def hide_alexander(self):
        """The Companions stay in Pella: if they fall, the scenario grants no more than a marginal victory."""
        for u in self.units:
            if u["name"] == "Companions" and self.at(u) != PELLA and u["moves_left"] > 0:
                self.go(u, PELLA)


PLAYER = Macedon
