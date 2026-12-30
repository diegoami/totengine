"""Macedonian development player. Assemble siege trains before landing."""
from alexander import (CIV, SCENARIO, ATHENS, THEBES, PELLA, SARDIS, EPHESUS,
                       MILETUS, HALICARNASSUS, ANCYRA, TYRE, GAZA, PELUSIUM, MEMPHIS)
from alexander_coast import Coast

__all__ = ["CIV", "SCENARIO", "PLAYER"]
GUN, SHIP, DIP, HORSE = 23, 32, 46, 20
HAL = HALICARNASSUS
PORTS = [THEBES, ATHENS, HAL, MILETUS, EPHESUS]
BEACH = {TYRE: ((27, 35), (28, 36)), PELUSIUM: ((16, 50), (15, 51))}


class Convoy(Coast):
    def play(self):
        self.rule.update(honest=False, tribute=0)
        self.last = set()
        self.sailing = {}
        self.jobs = {}
        return super().play()

    def group(self, p, *types):
        return [u for u in self.here(p) if u["type"] in types]

    def travel(self, u, p, step=False):
        if not u or not u["moves_left"] or self.at(u) == p:
            return False
        r = self.act("move" if step else "goto", unit=u["index"], to=list(p), sure=True)
        return r.get("ok")

    def rush(self, c, kind, reserve=99999, wall=False):
        i = c["index"]
        key = "improvement" if wall else "unit_type"
        if (c["building"] or {}).get(key) != kind:
            if not self.act("build", city=i, **{key: kind}).get("ok"):
                return
            c = self.city_at(self.at(c))
        if c and c["price"] and self.state["civ"]["gold"] >= c["price"] + reserve:
            self.act("buy", city=i)

    def envoys(self):
        goals = [p for p in (EPHESUS, MILETUS, HAL, SARDIS, GAZA, ANCYRA) if self.foreign_city_at(p)]
        for u in list(self.units):
            if u["type"] != DIP or not u["moves_left"] or not goals:
                continue
            p = self.at(u)
            if p[0] < 9:
                continue
            near = [q for q in goals if self.apart(p, q) <= 8]
            if not near:
                continue
            q = min(near, key=lambda x: self.apart(p, x) + (5 if x == ANCYRA else 0))
            if self.apart(p, q) > 1:
                self.travel(u, q)
                u = self.unit(u["index"])
            if u and self.apart(self.at(u), q) == 1 and u["moves_left"]:
                city = self.foreign_city_at(q)
                if city and self.act("incite", city=city["index"], unit=u["index"]).get("ok"):
                    self.look()
                    if self.city_at(q):
                        goals.remove(q)

    def economy(self, t):
        ships = sum(u["type"] == SHIP for u in self.units)
        for c in list(self.cities):
            p = self.at(c)
            imps = {i["id"] for i in c["improvements"]}
            guards = len(self.here(p, 0))
            if t < 25:
                for k in (3, 7, 2, 5):
                    if k == 5 and p not in (PELLA, MILETUS, THEBES, HAL):
                        continue
                    if k in imps and (k != 2 or p in (PELLA, EPHESUS, MILETUS)):
                        self.act("sell", city=c["index"], improvement=k)
                        break
            if p in (TYRE, GAZA, SARDIS, MEMPHIS, ANCYRA) and 8 not in imps:
                self.rush(c, 8, 0, True)
            elif p == TYRE and (guards < 4 or self.city_at(GAZA) or self.group(p, DIP)):
                self.rush(c, GUN, 0 if guards < 7 else 1100)
            elif p == GAZA:
                self.rush(c, GUN, 0 if guards < 5 else 600)
            elif p == SARDIS and guards < 4:
                self.rush(c, GUN, 0)
            elif p == PELLA:
                self.rush(c, 3)
            elif p in (EPHESUS, MILETUS, HAL, THEBES, ATHENS) and guards < 2:
                self.rush(c, 2, 0)
            elif p in (EPHESUS, MILETUS) and any(self.foreign_city_at(q) for q in (SARDIS, MILETUS, HAL)) and not self.group(p, DIP):
                self.rush(c, DIP, 600)
            elif p in PORTS:
                need = ships < 6 and len(self.group(p, GUN)) >= 2
                self.rush(c, SHIP if need else GUN, 550 if t < 30 else 1750)
                ships += need
            elif (p == TYRE
                  or p == SARDIS and self.foreign_city_at(ANCYRA)
                  ):
                if not self.group(p, DIP):
                    self.rush(c, DIP, 1250)
                else:
                    self.rush(c, GUN)
            else:
                self.rush(c, GUN if guards % 3 else 3, 0 if guards < 3 else 2100)

    @staticmethod
    def coast(p):
        for limit, waypoint in [(28, (12, 28)), (30, (16, 30)), (34, (26, 36)),
                                (39, (26, 40)), (44, (24, 46)), (47, (22, 48))]:
            if p[1] < limit and (limit != 28 or p[0] < 13):
                return waypoint
        return (16, 50)

    def sail(self, t):
        target = next((p for p in BEACH if self.foreign_city_at(p)), None)
        ships = [u for u in self.units if u["type"] == SHIP]
        for u in ships:
            i, p = u["index"], self.at(u)
            mission = self.sailing.get(u["id"])
            if mission:
                sea, land = BEACH[mission]
                if self.apart(p, land) == 1:
                    continue
                if mission == PELUSIUM and p[1] < 46:
                    sea = self.coast(p)
                self.travel(u, sea)
                continue
            if not target:
                continue
            if p in (THEBES, ATHENS) and self.group(p, DIP) and u["moves_left"] and self.city_at(EPHESUS):
                self.act("sentry", unit=self.group(p, DIP)[0]["index"])
                self.travel(u, EPHESUS)
                continue
            if p in PORTS and u["moves_left"]:
                guns = [g for g in self.group(p, GUN, HORSE) if g["moves_left"]]
                if len(guns) >= 2 and len(self.here(p, 0)) >= (4 if p in (ATHENS, THEBES, MILETUS, EPHESUS) else 3):
                    for g in guns[:2]:
                        self.act("sentry", unit=g["index"])
                    self.sailing[u["id"]] = target
                    self.travel(u, self.coast(p) if target == PELUSIUM else BEACH[target][0])
                    continue
            ports = [q for q in PORTS if self.city_at(q)]
            if not ports:
                continue
            dest = max(ports, key=lambda q: min(4, len(self.group(q, GUN, HORSE))) * 5
                       - self.apart(p, q) - 14 * len(self.group(q, SHIP)))
            if p not in ports or len(self.group(dest, GUN)) >= 2 or len(self.group(p, SHIP)) > 1:
                self.travel(u, dest)
        for goal, (sea, land) in BEACH.items():
            ready = [u for u in self.units if u["type"] == SHIP and self.sailing.get(u["id"]) == goal
                     and self.apart(self.at(u), land) == 1]
            cargo = [g for p in {self.at(u) for u in ready} for g in self.group(p, GUN, HORSE)]
            if len(cargo) >= (3 if goal == TYRE else 2) or self.city_at(goal) or t >= 138:
                for g in cargo:
                    if self.travel(g, land, True):
                        self.jobs[g["id"]] = goal
                for u in ready:
                    if not self.group(self.at(u), GUN, HORSE):
                        self.sailing.pop(u["id"], None)
        for u in list(self.units):
            q = self.jobs.get(u["id"])
            if not q or not u["moves_left"]:
                continue
            p = self.at(u)
            if q == PELUSIUM and self.city_at(q) and self.foreign_city_at(MEMPHIS):
                q = self.jobs[u["id"]] = MEMPHIS
            if p != q:
                if self.apart(p, q) == 1:
                    self.travel(u, q, True)
                elif q == PELUSIUM and p != GAZA:
                    self.travel(u, (18, 50))
                elif q == MEMPHIS:
                    self.travel(u, (15, 55))

    def turn(self):
        t = self.state["turn"]
        now = {c["name"] for c in self.cities}
        if now != self.last:
            self.began.setdefault("cities", []).append([t, sorted(now-self.last), sorted(self.last-now)])
            self.last = now
        if t <= 6:
            super().turn()
            if t == 1:
                for i in [3, 4, 5, 79, 80, 0, 1, 2]:
                    self.travel(self.unit(i), THEBES)
            if t == 4:
                self.rule.update(honest=True, tribute=50)
            return
        if t % 10 == 0:
            self.note(str((t, self.state["civ"]["gold"], [(u['index'],self.at(u), len(self.here(self.at(u),0)), self.sailing.get(u['id'])) for u in self.units if u['type']==SHIP], [(p,len(self.group(p,GUN))) for p in PORTS])))
        for u in self.group((12, 16), GUN):
            if self.foreign_city_at(SARDIS):
                self.travel(u, SARDIS, True)
        if self.city_at(GAZA) and self.foreign_city_at(PELUSIUM):
            force = self.group(GAZA, GUN)
            if len(force) >= 7:
                for u in force[3:]:
                    self.jobs[u["id"]] = PELUSIUM
                    self.travel(u, (18, 50))
        if self.city_at(PELUSIUM) and self.foreign_city_at(MEMPHIS):
            for u in self.group(PELUSIUM, GUN):
                self.jobs[u["id"]] = MEMPHIS
        self.sally()
        self.quiet()
        if t % 6 == 0:
            self.busy()
        self.envoys()
        self.sail(t)
        self.economy(t)
        for u in list(self.units):
            if self.city_at(self.at(u)) and u["type"] in (2, 3, 4):
                self.fortify(u)


PLAYER = Convoy
