"""The Falklands War as the British: the plan of `docs/play/falklands/strategy.md` as orders for the skills."""
from seat import why
from skills import AIR, LAND, OCEAN, SEA, CARRIER, Player

STANLEY, DARWIN, GOOSE = (33, 43), (26, 50), (21, 55)
SCENARIO, CIV = "Scenario/Falklands/falkland.scn", 6


class British(Player):
    order = (STANLEY, DARWIN, GOOSE)

    def __init__(self, *a, **k):
        # Nobody needs an aircraft after turn 12.
        super().__init__(*a, plan={"rules": {"strike": 0.3, "guards": 3}}, **k)

    def play(self):
        self.walls = {STANLEY, DARWIN, GOOSE}
        while not self.over:
            self.turn()
            if not self.over:
                self.end_turn()
        return self.over

    def turn(self):
        self.blocked = set()
        turn = self.state["turn"]
        if turn == 0:
            self.sail_near()
            return
        self.calm()
        hold = lambda: [p for p in self.order if self.city_at(p)]
        for p in self.order:
            if self.foreign_city_at(p):
                self.haven = {q for q in hold() if self.city_at(q)["size"] > 2}
                with self.because(f"Everything against {self.named(p)}, one town after the other."):
                    if not self.take(p):
                        self.march(p, hold())
        with self.because("They are near our towns, and the odds are good."):
            self.hunt([p for p in self.order])
        self.unload(hold())
        self.approach()
        with self.because("Each town needs three soldiers at least."):
            self.guard(sorted(hold(), key=lambda p: len(self.soldiers(p))))
        if self.wanted():
            with self.because(f"They come within reach of {self.named(self.wanted()[0])}, to take it."):
                self.takers(self.wanted()[0])
            self.carriers(self.wanted()[0])
        self.rebase(hold())
        self.keep_house(hold())

    @why("Three groups sail to within one move of the islands, each transport under a frigate.")
    def sail_near(self):
        """Turn 0: three groups, each a transport under a missile frigate, one move from the islands."""
        london = self.city_at((96, 4))
        self.buy(london, ["(Capitalization)"])
        ships = sorted(self.transports(), key=lambda u: u["y"])
        meet = {s["index"]: (45, 45 + 2 * i) for i, s in enumerate(ships)}
        strong = {"Msl. Frigate": [], "Cruiser": [], "Destroyer": []}
        for u in self.units:
            strong.get(u["name"], []).append(u)
        for name, pool in strong.items():
            for i, u in enumerate(sorted(pool, key=lambda u: (u["y"], u["x"]))):
                self.go(u, (45, 45 + 2 * (i * len(ships) // max(len(pool), 1))))
        for s in ships:
            self.go(s, meet[s["index"]])

    @why("Soldiers go ashore where the fewest stand.")
    def unload(self, held):
        """Loaded transports go into the held port that has the fewest soldiers."""
        for ship in self.transports():
            sea, _ = self.field(SEA, self.at(ship))
            ports = [p for p in held if p in sea]
            if not ports or any(self.foreign_city_at(p) for p in self.order) and len(ports) and \
                    min(sea[p] for p in ports) > ship["moves_left"] and self.wanted():
                continue
            near = [p for p in ports if sea[p] <= ship["moves_left"]] or ports
            self.sail(ship, min(near, key=lambda p: (self.city_at(p)["size"] < 2, len(self.soldiers(p)))))

    def wanted(self):
        return [p for p in self.order if self.foreign_city_at(p)]

    @why("The transport comes within one move of the next town that is to be taken.")
    def approach(self):
        """Transports with nowhere to dock come within one move of the next city that is to be taken."""
        goals = self.wanted()
        for ship in self.transports():
            if not goals or ship["moves_left"] <= 0:
                continue
            sea, _ = self.field(SEA, self.at(ship))
            spot = self.landing(goals[0], sea)
            if not spot:
                continue
            way = self.way(SEA, self.at(ship), spot[0]) or []
            free = len(way) - self.kind(ship)["move"] // self.parts
            if free > 0:
                self.sail(ship, way[min(free, len(way)) - 1])

    @why("The aircraft go into a town that will stand; at sea nobody needs them any more.")
    def rebase(self, held):
        """Aircraft fly from the carriers into the cities that will stand, a few to each."""
        good = [p for p in held if self.city_at(p)["size"] > 1 and len(self.soldiers(p)) > 1]
        for u in list(self.units):
            u = self.unit(u["index"])
            if not u or self.kind(u)["domain"] != AIR or u["moves_left"] <= 0 or not good:
                continue
            if self.wanted() and self.flag_ship(self.at(u)):
                continue  # still needed out there
            if self.at(u) in good:
                continue
            p = min(good, key=lambda p: (len(self.here(p, AIR)), self.apart(self.at(u), p)))
            moves = u["moves_left"] // self.parts
            if self.apart(self.at(u), p) <= moves:
                way = self.way(AIR, self.at(u), p, moves * self.parts)
                if way:
                    self.walk(u, way)
                    continue
            self.fly_home(u)

    def flag_ship(self, p):
        return any(self.flag(s, CARRIER) for s in self.here(p, SEA))

    @why(lambda self, target: f"The carrier brings its aircraft within reach of {self.named(target)}.")
    def carriers(self, target):
        """A carrier too far for its Fighters comes nearer, with those who sail with it."""
        for ship in [u for u in self.units if self.kind(u)["domain"] == SEA and self.flag(u, CARRIER)]:
            far = self.apart(self.at(ship), target)
            if far <= 4 or not self.here(self.at(ship), AIR) or ship["moves_left"] <= 0:
                continue
            sea, _ = self.field(SEA, self.at(ship), ship["moves_left"])
            spots = [p for p in sea if 3 <= self.apart(p, target) <= 5 and not self.enemies_at(p)]
            spot = min(spots, key=lambda p: sea[p]) if spots else min(sea, key=lambda p: (self.apart(p, target), sea[p]))
            if self.apart(spot, target) < far:
                self.sail(ship, spot)

    @why("A town that is held is made strong, and the ships go into port.")
    def keep_house(self, held):
        for p in held:
            city = self.city_at(p)
            have = {i["name"] for i in city["improvements"]}
            if len(self.soldiers(p)) < self.rule["guards"]:
                self.buy(city, ["Br. Infantery"])
            elif "Coastal Fortress" not in have:
                self.buy(city, ["Coastal Fortress"])
            else:
                self.buy(city, ["Mech. Inf."])
        loaded = {self.at(s) for s in self.transports()}
        safe = [p for p in held if self.city_at(p)["size"] > 1 and self.soldiers(p)]
        if safe and not self.wanted():
            self.dock(safe)
        elif safe:
            for u in list(self.units):
                u = self.unit(u["index"])
                if u and self.kind(u)["domain"] == SEA and self.at(u) not in loaded and not self.flag_ship(self.at(u)):
                    sea, _ = self.field(SEA, self.at(u))
                    near = [p for p in safe if sea.get(p, 10 ** 6) <= 2 * self.kind(u)["move"]]
                    if near:
                        self.go(u, min(near, key=lambda p: sea[p]))


PLAYER = British
