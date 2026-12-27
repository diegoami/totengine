"""Alexander the Great as the Macedonian Greeks: the plan of `docs/play/alexander/strategy.md` as orders for the skills."""
from fleet import Fleet
from skills import LAND, OCEAN, SEA

SCENARIO, CIV = "Scenario/ALEXANDR/Alexandr.scn", 1
PELLA, THEBES, ATHENS, SPARTA = (2, 4), (2, 14), (4, 20), (0, 26)
SARDIS, EPHESUS, MILETUS, HALICARNASSUS, ANCYRA = (14, 16), (12, 20), (13, 23), (12, 28), (21, 15)
ARADUS, TYRE, GAZA, PELUSIUM, MEMPHIS = (28, 32), (28, 38), (25, 47), (17, 51), (15, 57)
NISIBUS, BABYLON, SUSA, PERSEPOLIS, ECBATANA, BACTRA, SAGALA = (
    (38, 26), (43, 33), (54, 36), (61, 35), (49, 29), (77, 13), (98, 16))
MARKET, GRANARY, COURTHOUSE = 5, 3, 7
EGYPTIANS = 5


class Macedon(Fleet):
    ASIA = [SARDIS, EPHESUS, MILETUS, HALICARNASSUS, ANCYRA, ARADUS, TYRE, GAZA, PELUSIUM, MEMPHIS,
            NISIBUS, BABYLON, ECBATANA, SUSA, PERSEPOLIS, BACTRA, SAGALA]

    WEST = [SARDIS, EPHESUS, MILETUS, HALICARNASSUS, ANCYRA]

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

    GROW, ARM, STRIKE, LAST = 1, 92, 112, 138    # the turns the phases begin

    def turn(self):
        t = self.state["turn"]
        self.tally()
        for m in self.messages:
            if m.get("section") in ("ATTACKED", "CITYCAPTURE"):
                self.note("  * " + m["text"])
        self.messages.clear()
        if t < self.GROW:
            self.opening(t)
        else:
            self.realm(t)
        if t % 6 == 0:
            self.note("  cities: " + "; ".join(
                f"{c['name'][:5]} {c['size']} food {c['food']} sh {c['shields']}-{c['support']} {c['building'] and c['building']['name'][:7]} "
                f"{c['shield_box']}/{c['required']} m{len(self.here(self.at(c), 0))} a{self.alarm.get(self.at(c), 0):.1f}" for c in self.cities)
                      + f" | sites {(self.site_cache.get('sites') or [])[:6]} settlers {[self.at(u) for u in self.settlers()]}")
        self.hide_alexander()
        self.settle_down()

    def opening(self, t):
        """The west by purse and catapult before anybody is ready."""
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
        self.campaign(self.WEST, "asia", lambda u: not self.europe(u))
        self.crossing()
        self.settle(self.home_land)
        self.quiet()
        self.busy()
        self.economy()

    def realm(self, t):
        """Grow behind the walls, then arm, then strike; gold buys what is cheap all the time."""
        if t == 1:
            self.offer_peace(EGYPTIANS)
            self.prices.update({EPHESUS: 300, MILETUS: 420, SARDIS: 440, HALICARNASSUS: 740, ANCYRA: 640})
        if self.state["civ"]["science"]:
            self.act("rates", tax=7, science=0)
        self.rule["counting_house"] = self.saving = True
        self.plan["hold"] = {ANCYRA: (3, 3), HALICARNASSUS: (2, 2), TYRE: (3, 2), MEMPHIS: (2, 2), GAZA: (2, 2)}
        self.plan["posts"] = [ANCYRA, TYRE, GAZA]
        self.colonies = 5 if t < 85 else 2 if t < 115 else 0
        self.engines = 6 if t < 30 else 14 if t < self.ARM else 34
        self.envoys_wanted = 4 if t < 100 else 8
        self.rule["errand"] = 2.5 if t < 30 else 30  # the land way to Asia is closed at first
        self.settle(self.home_land)
        self.envoy_by_sea(EPHESUS)
        west = [q for q in self.WEST if self.foreign_city_at(q)]
        if 20 < t < self.STRIKE and west:
            self.campaign(west[:1], "asia", lambda u: not self.hellas(u) and (self.striker(u) or self.envoy(u)) and u["index"] not in self.orders_out)
        if t >= self.STRIKE:
            self.invade(HALICARNASSUS, [TYRE, GAZA, PELUSIUM, MEMPHIS], ships=4)
        if t >= 146:
            self.sell_out(150 - t)
        points = [q for q in self.objectives() if self.foreign_city_at(q)]
        near = self.neighbours()
        want = self.lost() + [q for q in near if q in points]
        self.commissions = {}
        if t < 60:  # the west first; the money is for nothing else
            easy = [q for q in (EPHESUS, MILETUS, SARDIS) if q in west] or [q for q in (ANCYRA, HALICARNASSUS) if q in west]
            # The envoys for Asia are hired in Asia: the sea and Thrace kill those who travel.
            here = sum(self.envoy(u) and u["x"] >= 11 and u["y"] >= 14 for u in self.units)
            rich = self.state["civ"]["gold"] >= 60 + min([self.guess(q) for q in easy if self.foreign_city_at(q)], default=10 ** 6)
            office = next((q for q in (EPHESUS, SARDIS, MILETUS) if self.city_at(q)), None)
            self.commissions = {office: "Diplomat"} if office and rich and here < 2 else {}
            self.treasure = 100 + min([self.guess(q) for q in (easy or near) if self.foreign_city_at(q)], default=0) * (t > 2)
            self.market(easy or near)
            self.wares()
            self.hold()
            return
        if t >= 100 and self.state["civ"]["gold"] > 300:
            want += [BACTRA, ECBATANA]
        want += points if t >= self.LAST else near
        self.treasure = 400 if t < 130 else 700
        self.market(list(dict.fromkeys(want)))
        self.wares()
        self.hold()

    def neighbours(self, far=11):
        ours = [self.at(c) for c in self.cities]
        return [self.at(c) for c in self.state["seen_cities"] if any(self.apart(self.at(c), o) <= far for o in ours)]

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
            if self.bribe(target, next((u for u in self.cargo(ship) if self.envoy(u)), None)):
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
