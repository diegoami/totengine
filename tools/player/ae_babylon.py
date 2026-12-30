"""Babylon on Prince and Roving Bands. See docs/play/ae3500-hand/strategy.md.

Use the separate staged copy, including the Babylonian events, for all arms.
Run with judge.py ae_babylon SEEDS. All decisions use the public player seat.
"""
from collections import Counter

from landwar import LandWar
from skills import LAND

SCENARIO = "Scenario/AE3500 Babylon Prince Roving/AE-3500B.SCN"
CIV = 2
UR, KISH, NIPPUR, URUK = (142, 76), (146, 76), (139, 75), (143, 79)
CORE = [UR, KISH, NIPPUR, URUK]
RIVER = [(135, 75), (139, 71), (140, 78), (147, 79)]
BELT = [(138, 68), (132, 72), (146, 72), (131, 75),
        (136, 78), (141, 81), (135, 69), (143, 71)]
EDGE = [(140, 66), (131, 69), (128, 74), (132, 78),
        (138, 82), (143, 67), (146, 68), (149, 77)]
NINEVEH, MEMPHIS, HATTUSAS, ECBATANA = (113, 35), (55, 87), (73, 15), (146, 44)
CAPITALS = (UR, NINEVEH, MEMPHIS, HATTUSAS, ECBATANA)
ROUTES = {
    NINEVEH: [(113, 37)],
    MEMPHIS: [(79, 79), (56, 86)],
    HATTUSAS: [NINEVEH, (93, 25), (72, 20), (73, 17)],
    ECBATANA: [(143, 57), (146, 46)],
}
RESEARCH = (0, 1, 65, 22, 86, 11, 9, 88, 13, 12, 54, 41, 27, 16, 8, 29,
            30, 87, 36, 33, 83, 51, 50, 15, 17, 58)
FARM, SPEAR, SCOUT, BRONZE, CHARIOT, HERO = 0, 3, 5, 6, 56, 59
WALLS, BARRACKS = 8, 2


class Babylon(LandWar):
    def on_question(self, q):
        if q["ask"] in ("research", "government"):
            choices = {x["id"] for x in q["options"]}
            for n in RESEARCH if q["ask"] == "research" else (2, 1):
                if n in choices:
                    return {"answer": n}
        return super().on_question(q)

    def carries(self, order):
        if order["action"] in ("build", "buy", "work"):
            return False
        return super().carries(order)

    def produce(self, c, unit=None, improvement=None, rush=False):
        if not c:
            return
        key, value = ("unit_type", unit) if unit is not None else ("improvement", improvement)
        if (c["building"] or {}).get(key) != value:
            if value not in c["can_build"]["units" if unit is not None else "improvements"]:
                return
            result = self.act("build", city=c["index"], **{key: value})
            if not result.get("ok"):
                return
            c = result["city"]
        if rush and c["price"] and c["price"] <= self.state["civ"]["gold"]:
            self.act("buy", city=c["index"])

    def tax(self, t):
        civ = self.state["civ"]
        if t >= 81 and civ["government"] == 1 and 54 in civ["advances"]:
            self.act("revolution")
        ceiling = self.state["civ"]["max_rate"]
        if not ceiling:
            return
        if 58 in civ["advances"]:
            tax, sci = (6 if civ["gold"] < 300 else 5), 0
        elif 17 in civ["advances"]:
            tax, sci = 5, 3
        else:
            sci = min(ceiling, 6 if t < 85 else 7)
            if t > 135 and civ["gold"] < 110:
                sci = 5
            tax = 10 - sci
        if (tax, sci) != (civ["tax"], civ["science"]):
            self.act("rates", tax=tax, science=sci)

    def send(self, u, p):
        if u and self.at(u) != p and u["moves_left"]:
            return self.act("goto", unit=u["index"], to=list(p)).get("ok")

    def move(self, u, p):
        if u and self.at(u) != p and u["moves_left"]:
            return self.act("move", unit=u["index"], to=list(p), sure=True).get("ok")

    def expand(self, t):
        # Match farmers to guards by location. Unit indices vary with every seed.
        if t == 17:
            self.produce(self.city_at(UR), FARM)
        if t == 55:
            for p in (UR, NIPPUR, KISH, URUK):
                self.produce(self.city_at(p), SCOUT, rush=p in (UR, NIPPUR))
        if t in (63, 91, 100):
            for p in CORE + RIVER:
                self.produce(self.city_at(p), SPEAR if t == 91 else FARM)
        if t == 81:
            self.produce(self.city_at(UR), FARM, rush=True)

        # A guard stays with its town. Take only surplus escorts after Kish.
        waves = [(2, 2, 4, [KISH]), (31, 31, 34, [NIPPUR, URUK]),
                 (55, 63, 65, RIVER), (91, 100, 103, BELT), (113, 113, 121, EDGE)]
        for leave, escort, settle, sites in waves:
            if t < leave or t > settle + 18:
                continue
            for site in sites:
                if self.city_at(site) or self.foreign_city_at(site):
                    continue
                pair = self.pairs.setdefault(site, {})
                for role, start in (("farmer", leave), ("guard", escort)):
                    if t < start:
                        continue
                    u = self.unit(pair.get(role))
                    if not u or (u["type"] == FARM) != (role == "farmer"):
                        taken = {i for q in self.pairs.values() for i in q.values()}
                        options = []
                        for v in self.units:
                            if v["index"] in taken or v["orders"] in (1, 2):
                                continue
                            if role == "farmer":
                                if v["type"] != FARM:
                                    continue
                            elif v["type"] not in (SCOUT, SPEAR) or (
                                    self.city_at(self.at(v)) and len(self.here(self.at(v))) < 2):
                                continue
                            options.append(v)
                        if not options:
                            continue
                        u = min(options, key=lambda v: self.apart(self.at(v), site))
                        pair[role] = u["index"]
                    if u["orders"] != 12:
                        self.send(u, site)
                group = self.here(site)
                farmers = [u for u in group if u["type"] == FARM and u["moves_left"]]
                guards = [u for u in group if self.kind(u)["attack"]]
                if t >= settle and farmers and guards:
                    if self.act("found_city", unit=farmers[0]["index"]).get("ok"):
                        self.fortify(guards[0])
                        self.pairs.pop(site, None)

    def towns(self, t):
        if t < 113:
            return
        self.quiet()
        civ = self.state["civ"]
        ready = 17 in civ["advances"]
        bronze = 58 in civ["advances"]
        for c in sorted(self.cities, key=lambda c: self.at(c) not in CAPITALS):
            p = self.at(c)
            captured = p in ROUTES
            garrison = len(self.here(p))
            have = {b["id"] for b in c["improvements"]}
            if not garrison and not captured:
                self.produce(c, BRONZE if bronze else SPEAR, rush=True)
            elif WALLS not in have and (captured or p not in CORE) and t >= 113:
                self.produce(c, improvement=WALLS, rush=captured or (
                    p in EDGE and civ["gold"] > 160 and c["shield_box"] > 0))
            elif BARRACKS not in have and (captured or t >= 130):
                self.produce(c, improvement=BARRACKS, rush=captured)
            elif ready:
                defend = bronze and (p in CAPITALS or p in EDGE + BELT and garrison < 3)
                want = BRONZE if defend else CHARIOT
                rush = captured and garrison < 6 and (garrison < 3 or c["shield_box"] > 0)
                rush |= not defend and civ["gold"] > 150 and c["shield_box"] >= 50
                self.produce(c, want, rush=rush)
            elif t >= 113 and p in CORE and t < 130:
                self.produce(c, SPEAR)

    def defend(self):
        for c in list(self.cities):
            p = self.at(c)
            guards = [u for u in self.here(p) if u["index"] not in self.missions]
            for u in guards:
                if u["type"] in (BRONZE, SPEAR, SCOUT):
                    self.fortify(u)
            # Attack from behind walls, or take one step out and return.
            for u in sorted(guards, key=lambda v: -v["hp"]):
                if u["type"] not in (CHARIOT, HERO) or u["orders"] in (1, 2):
                    continue
                for _ in range(4):
                    u = self.unit(u["index"])
                    if not u or not u["moves_left"] or self.at(u) != p:
                        break
                    threats = [e for e in self.enemies() if self.kind(e)["domain"] == LAND
                               and self.apart(p, self.at(e)) <= 2 and self.kind(e)["attack"]]
                    if not threats:
                        break
                    e = max(threats, key=lambda v: (self.kind(v)["attack"], -v["hp"]))
                    target = self.at(e)
                    if self.apart(p, target) == 2:
                        if u["moves_left"] < 3 * self.parts:
                            break
                        step = next((s for s in self.around(p) if self.apart(s, target) == 1
                                     and not self.foes_at(s) and self.terrain(s) != 10), None)
                        if not step or not self.move(u, step):
                            break
                    if not self.move(self.unit(u["index"]), target):
                        break
                    self.move(self.unit(u["index"]), p)

    def assign(self, t):
        # First army north. Six more cross the desert. Stage the Hittite
        # expedition at Nineveh and reserve its original guards.
        self.missions = {
            i: m for i, m in self.missions.items()
            if self.unit(i) and self.unit(i)["type"] in (CHARIOT, HERO)
            and self.at(self.unit(i)) != m[0]
            and (not self.city_at(m[0]) or len(self.here(m[0])) < 8)
        }
        count = Counter(m[0] for m in self.missions.values())
        quotas = {NINEVEH: 9, MEMPHIS: 7, HATTUSAS: 8, ECBATANA: 10}
        for u in self.units:
            i, p = u["index"], self.at(u)
            if i in self.missions or u["type"] not in (CHARIOT, HERO):
                continue
            if p in ROUTES:
                if p != NINEVEH or self.city_at(HATTUSAS) or count[HATTUSAS] >= 9:
                    continue
                if sum(v["type"] == CHARIOT and v["index"] not in self.missions
                       for v in self.here(p)) <= 3:
                    continue
                target = HATTUSAS
            else:
                if t > 225 and self.city_at(p) and any(
                        self.apart(p, self.at(e)) < 4 for e in self.enemies()):
                    continue
                # A failed expedition must not consume every future recruit.
                choices = [q for q in ROUTES if not self.city_at(q) and count[q] < quotas[q]
                           and (q != HATTUSAS or self.city_at(NINEVEH))]
                if not choices:
                    continue
                target = min(choices, key=lambda q: self.sent[q] // quotas[q])
            self.missions[i] = [target, int(p == NINEVEH)]
            count[target] += 1
            self.sent[target] += 1
        self.began["sent"] = {str(k): v for k, v in self.sent.items()}

    def march(self, i, target, mission):
        for _ in range(5):
            u = self.unit(i)
            if not u or not u["moves_left"]:
                return
            p = self.at(u)
            if self.city_at(target):
                self.send(u, target)
                return
            if self.apart(p, target) <= 1:
                return
            path = ROUTES[target]
            while mission[1] < len(path)-1 and self.apart(p, path[mission[1]]) <= 1:
                mission[1] += 1
            goal = path[mission[1]]
            if p == goal:
                return
            if self.send(u, goal) and self.unit(i) and self.at(self.unit(i)) != p:
                continue
            # A zone of control can stop the automatic road movement.
            blocks = [self.at(e) for e in self.state["seen_units"]
                      if self.apart(p, self.at(e)) == 1 and self.kind(e)["domain"] == LAND]
            if blocks and self.move(u, min(blocks, key=lambda q: self.apart(q, goal))):
                continue
            for s in sorted(self.around(p), key=lambda q: self.apart(q, goal)):
                if self.apart(s, goal) <= self.apart(p, goal) and self.move(u, s):
                    break
            else:
                return

    def assault(self, target, army, t):
        near = [self.unit(i) for i in army if self.unit(i) and self.apart(self.at(self.unit(i)), target) == 1]
        if not near:
            self.waiting.pop(target, None)
            return
        self.waiting.setdefault(target, t)
        if len(near) < 6 and t - self.waiting[target] < 5 and t < 345 and self.foes_at(target):
            return
        for u in sorted(near, key=lambda v: (-v["hp"], -v["moves_left"])):
            for _ in range(5):
                v = self.unit(u["index"])
                if not v or not v["moves_left"] or self.at(v) == target or not self.move(v, target):
                    break
        if self.city_at(target):
            c = self.city_at(target)
            if WALLS not in {b["id"] for b in c["improvements"]}:
                self.produce(c, improvement=WALLS, rush=True)
            self.waiting.pop(target, None)

    def play(self):
        self.pairs, self.missions, self.waiting, self.sent = {}, {}, {}, Counter()
        self.began = {"first": {}, "towns": 0, "peak": 0, "samples": []}
        while not self.over:
            t = self.state["turn"]
            self.tax(t)
            if t < 145:
                self.expand(t)
            self.towns(t)
            if t >= 140:
                self.defend()
                self.assign(t)
                for i, mission in list(self.missions.items()):
                    self.march(i, mission[0], mission)
                for target in ROUTES:
                    self.assault(target, [i for i, m in self.missions.items() if m[0] == target], t)
            held = [p for p in CAPITALS if self.city_at(p)]
            for p in held:
                self.began["first"].setdefault(str(p), t)
            self.began["peak"] = max(len(held), self.began["peak"])
            self.began["towns"] = max(len(self.cities), self.began["towns"])
            if t % 20 == 0:
                sample = [t, len(self.cities), len(held), sum(u["type"] == CHARIOT for u in self.units)]
                self.began["samples"].append(sample)
                self.note(str(sample))
            self.end_turn()
        return self.over


PLAYER = Babylon
