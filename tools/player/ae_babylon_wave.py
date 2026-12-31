"""Babylon development policy. Muster whole waves, protect the approach and rest after losses."""
from collections import Counter

from ae_babylon import (Babylon, CHARIOT, HERO, NINEVEH, MEMPHIS, HATTUSAS,
                        ECBATANA, ROUTES, CIV, SCENARIO)
from army import loss_sites

__all__ = ["CIV", "SCENARIO", "PLAYER"]


class Waves(Babylon):
    def play(self):
        self.keys, self.held_back, self.casualties = {}, set(), []
        self.west = set()
        self.seen_news = 0
        return super().play()

    def assign(self, t):
        for msg in self.messages[self.seen_news:]:
            if msg.get("section") == "ATTACKED" and msg.get("lost"):
                self.casualties.append((t, self.at(msg), len(msg["lost"])))
        self.seen_news = len(self.messages)
        self.danger = {site["at"] for site in loss_sites(self.casualties, t, window=6)}
        self.missions = {i: m for i, m in self.missions.items()
                         if self.unit(i) and self.unit(i)["id"] == self.keys[i]
                         and not self.city_at(m[0])}
        self.held_back.clear()
        troops = [u for u in self.units if u["type"] in (CHARIOT, HERO) and u["index"] not in self.missions
                  and u["hp"] >= 8 and u["moves_left"] >= self.parts]
        free = []
        for u in troops:
            p = self.at(u)
            if p in ROUTES:
                continue
            if self.city_at(p) and any(self.apart(p, self.at(e)) < 4 for e in self.enemies()):
                continue
            free.append(u)
        counts = Counter(m[0] for m in self.missions.values())
        for target, size in [(NINEVEH, 12), (HATTUSAS, 13), (MEMPHIS, 9), (ECBATANA, 10)]:
            if self.city_at(target) or (target == HATTUSAS and not self.city_at(NINEVEH)):
                continue
            need = size - counts[target]
            if need < 4:
                continue
            if len(free) < min(need, 7) and t < 335:
                break
            free.sort(key=lambda u: self.apart(self.at(u), NINEVEH if target == HATTUSAS else target))
            for u in free[:need]:
                i = u["index"]
                self.keys[i] = u["id"]
                self.missions[i] = [target, 0]
                self.sent[target] += 1
            free = free[need:]
        if self.city_at(NINEVEH) and not self.city_at(HATTUSAS):
            at_base = [u for u in self.here(NINEVEH) if u["type"] == CHARIOT and u["hp"] >= 8
                       and u["moves_left"] >= self.parts and u["id"] not in self.west]
            reserve = max(0, 3 - (len(self.here(NINEVEH)) - len(at_base)))
            ready = at_base[reserve:]
            if len(ready) >= 6 or (t >= 333 and len(ready) >= 3):
                for u in ready:
                    i = u["index"]
                    self.west.add(u["id"])
                    if i not in self.missions:
                        self.sent[HATTUSAS] += 1
                    self.keys[i] = u["id"]
                    self.missions[i] = [HATTUSAS, 1]
            for u in self.here(NINEVEH):
                if u["id"] not in self.west:
                    self.held_back.add(u["index"])
        self.began["sent"] = {str(k): v for k, v in self.sent.items()}
        self.began["released"] = len(self.west)

    def march(self, i, target, mission):
        if i in self.held_back:
            return
        if target != HATTUSAS:
            return super().march(i, target, mission)
        u = self.unit(i)
        if not u or self.apart(self.at(u), target) <= 1:
            return
        if u["id"] not in self.west:
            if not self.city_at(NINEVEH):
                return
            route = [NINEVEH]
        else:
            route = [NINEVEH, (103, 35), (93, 25), (75, 15), (73, 17)]
        for _ in range(6):
            u = self.unit(i)
            if not u or not u["moves_left"]:
                return
            p = self.at(u)
            while mission[1] < len(route)-1 and self.apart(p, route[mission[1]]) <= 1:
                mission[1] += 1
            goal = route[mission[1]]
            if p == goal or self.apart(p, target) <= 1:
                return
            if any(self.apart(p, site) <= 2 for site in self.danger):
                self.blocked = set(self.danger) - {goal, p}
                self.go(u, goal)
                self.blocked.clear()
                return
            if self.send(u, goal) and self.unit(i) and self.at(self.unit(i)) != p:
                continue
            self.clear([u])
            return


PLAYER = Waves
