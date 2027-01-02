import math

from fixes.common import board, healthy, uid, unit_of
from fixes.take_objectives import TakeObjectives
from skills import LAND, OCEAN, SEA
from tactics import at

TREATY = ("Peace", "CeaseFire", "Alliance")


class Landings(TakeObjectives):
    name = "landings"
    symptom = "all that can be reached on foot is ours, the points still missing lie across a little water, and a hundred units stand idle"
    does = ("When no enemy town with points can be reached by land any more, it chooses one across the sea that lies near a port of ours, draws an army and transports together there (and has transports built), takes the "
            "men aboard beside the port, lands all of them next to the town on one day and storms it on the next; then it goes on by land to the others on that island. `always`: also while there are targets on land.")
    numbers = {"least": 4, "most": 14, "far": 30, "days": 8, "setout": 0.75, "storm": 0.5, "unknown": 4, "guards": 1, "front": 2, "stack": 99, "patience": 20, "spend": 500, "reserve": 60, "leave": 2, "always": False,
               "against": ()}
    costs = "Up to `most` attackers and the transports for them, and up to `spend` gold a turn for the ships."
    harm = "Where an enemy fleet rules the sea: the transports sail without cover. Towns that no land touches, or only land held by the enemy, are left alone."
    nights = 99
    brazen = True

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.trip, self.tally = None, {"sailed": 0, "landed": 0, "won": 0}

    def enemy(self, view, place):
        c = view.away.get(place)
        return bool(c) and (c["owner"] in self.against or c["owner"] in self.kit.memory.foes or view.ties.get(c["owner"]) not in TREATY)

    def strikers(self, view, men):
        """Who attacks with 99 is a missile to the game: gone after one blow, and shot down where there is a defence against missiles."""
        return super().strikers(view, [u for u in men if view.kind(u)["attack"] < 99])

    def band(self, view, men, target):
        """At least three attackers: who lands has no second wave."""
        out = super().band(view, men, target)
        if out:
            more = [u for u in self.strikers(view, men) if u not in out]
            out += more[: max(0, self.least - len(self.strikers(view, out)))]
        return out if out and len(self.strikers(view, out)) >= self.least else None

    # Whither, and from where.

    def on_foot(self, view, target):
        """Does land lead there from a town of ours, whoever stands in the way?"""
        kept = view.__dict__.setdefault("_on_foot", {})
        if target not in kept:
            near = view.field(LAND, target, reverse=True, passage=True)[0]
            kept[target] = any(p in near for p in view.home)
        return kept[target]

    def shores(self, view, target):
        """(land beside the town, water beside that land), strong ground first, and ground beside fewer enemies."""
        out = []
        for s in view.around(target):
            if s not in view.squares or view.terrain(s) == OCEAN or view.ground(s).get("closed") or s in view.theirs or s in view.away:
                continue
            for w in view.around(s):
                if w in view.squares and view.terrain(w) == OCEAN and w not in view.theirs:
                    out.append((-(view.ground(s)["defense"] or 2), s, w))
        return [(s, w) for _, s, w in sorted(out)]

    def plan(self, view):
        now, rows = view.state["turn"], []
        foes = [p for p in view.points if self.enemy(view, p)]
        if not self.always and any(self.on_foot(view, p) for p in foes):
            return None
        for target in foes:
            crow = min((view.apart(target, h) for h in view.home), default=99)
            if crow <= self.far and now - self.given_up.get(target, -99) >= 12 and not self.on_foot(view, target):
                rows.append((view.points[target] / (crow + 6), target))
        for _, target in sorted(rows, reverse=True)[:6]:
            shores = self.shores(view, target)
            if not shores:
                continue
            sea = view.field(SEA, shores[0][1], reverse=True)[0]
            ports = sorted((sea[p], p) for p in view.home if p in sea)[:4]
            for cost, port in ports:
                if cost / view.parts > 2 * self.far:
                    continue
                land = view.field(LAND, port, reverse=True)[0]
                men = self.band(view, self.spare(view, land, None), target)
                if men:
                    return dict(target=target, port=port, men=[uid(u) for u in men], ships=[], phase="gathers", day=now)
        return None

    # The ships.

    def transport(self, view, u):
        k = view.kind(u)
        return k["domain"] == SEA and (k["hold"] or 0) >= 2

    def room(self, view, ships):
        return sum(view.kind(u)["hold"] for u in ships)

    def hire(self, seat, view, trip, ships):
        """More transports, as long as the men have no room: those that are empty and near, then new ones."""
        need = len(trip["men"])
        sea = view.field(SEA, trip["port"], reverse=True)[0]
        free = [u for u in view.units if self.transport(view, u) and uid(u) not in self.kit.memory.armies and at(u) in sea and healthy(u)
                and not (view.terrain(at(u)) == OCEAN and any(view.kind(m)["domain"] == LAND for m in view.ours[at(u)]))]
        for u in sorted(free, key=lambda u: (sea[at(u)] // max(view.kind(u)["move"], 1), -view.kind(u)["hold"], u["index"])):
            if self.room(view, ships) >= need:
                break
            if sea[at(u)] / max(view.kind(u)["move"], 1) <= self.days:
                ships.append(u)
                self.kit.memory.armies[uid(u)] = self.name
        trip["ships"] = [uid(u) for u in ships]
        missing = need - self.room(view, ships)
        if missing <= 0:
            return
        kinds = {k for c in view.home.values() for k in c["can_build"]["units"] if seat.kinds[k]["domain"] == SEA and (seat.kinds[k]["hold"] or 0) >= 2}
        kind = max(kinds, key=lambda k: (seat.kinds[k]["hold"] / (seat.kinds[k]["cost"] + 2), seat.kinds[k]["move"], k), default=None)
        if kind is None:
            return
        wharves = sorted((c for p, c in view.home.items() if p in sea and kind in c["can_build"]["units"] and not c["disorder"]),
                         key=lambda c: (sea[at(c)] / seat.kinds[kind]["move"] - (c["shields"] or 0) / 5, c["index"]))
        for c in wharves[: math.ceil(missing / seat.kinds[kind]["hold"])]:
            if (c["building"] or {}).get("unit_type") != kind:
                with seat.because(f"{c['name']} builds a ship for the landing."):
                    if not seat.act("build", city=c["index"], unit_type=kind).get("ok"):
                        continue
            self.buy(seat, c["index"], "The army waits for its ships.")

    def sail(self, seat, ident, goal, why):
        """As far as the day allows. True when it is there."""
        u, view = unit_of(seat, ident), board(seat)
        if not u or at(u) == goal:
            return bool(u)
        best, via = view.field(SEA, at(u), goal=goal)
        if goal not in best:
            return False
        steps = [goal]
        while steps[-1] != at(u):
            steps.append(via[steps[-1]])
        with seat.because(why):
            for p in steps[-2::-1]:
                u = unit_of(seat, ident)
                if not u or u["moves_left"] <= 0 or not seat.act("move", unit=u["index"], to=list(p)).get("ok"):
                    break
        seat.look()
        u = unit_of(seat, ident)
        return bool(u) and at(u) == goal

    # A day of it.

    def apply(self, seat):
        if not self.trip:
            self.trip = self.plan(board(seat))
            if not self.trip:
                return
            self.kit.memory.armies.update({i: self.name for i in self.trip["men"]})
        getattr(self, self.trip["phase"])(seat, self.trip)

    def over(self, seat, lost=True):
        for i in self.trip["men"] + self.trip["ships"]:
            self.kit.memory.armies.pop(i, None)
        if lost:
            self.given_up[self.trip["target"]] = seat.state["turn"]
        self.trip = None

    def here(self, seat, idents):
        return [u for u in (unit_of(seat, i) for i in idents) if u]

    def gathers(self, seat, trip):
        view, target, port = board(seat), trip["target"], trip["port"]
        men, ships = self.here(seat, trip["men"]), self.here(seat, trip["ships"])
        if port not in view.home or not self.enemy(view, target) or view.state["turn"] - trip["day"] > self.patience:
            return self.over(seat)
        land = view.field(LAND, port, reverse=True)[0]
        fit = [u for u in men if healthy(u) and at(u) in land]
        for u in men:
            if u not in fit:
                self.kit.memory.armies.pop(uid(u), None)
        if self.chance(view, [(u, view.parts) for u in fit], target) < self.setout:
            for u in self.strikers(view, self.spare(view, land, None)):
                if len(fit) >= self.most or self.chance(view, [(m, view.parts) for m in fit], target) >= self.setout:
                    break
                fit.append(u)
                self.kit.memory.armies[uid(u)] = self.name
        trip["men"] = [uid(u) for u in fit]
        self.hire(seat, view, trip, ships)
        for i in trip["ships"]:
            self.sail(seat, i, port, "The fleet for the landing gathers.")
        for i in trip["men"]:
            u, view = unit_of(seat, i), board(seat)
            if u and at(u) != port and u["moves_left"] > 0:
                best, via = view.field(LAND, at(u), view.kind(u)["flags"] or 0, goal=port, careful=True)
                if port in best:
                    self.follow(seat, u, via, port, f"The army for {view.away[target]['name']} gathers at {view.home[port]['name']}.")
            if seat.over:
                return
        view = board(seat)
        men = [u for u in self.here(seat, trip["men"]) if at(u) == port and u["moves_left"] > 0]
        ships = [u for u in self.here(seat, trip["ships"]) if at(u) == port and u["moves_left"] >= 2 * view.parts]
        aboard, room = [], self.room(view, ships)
        shield = max(men, key=view.shield, default=None)
        for u in ([shield] if shield else []) + [u for u in self.strikers(view, men) if u is not shield]:
            if len(aboard) < room:
                aboard.append(u)
        if len(aboard) < 2 or self.chance(view, [(u, view.parts) for u in aboard], target) < self.setout:
            return
        self.embarks(seat, trip, aboard, ships)

    def embarks(self, seat, trip, men, ships):
        """Each ship lies on a square of its own beside the port, and the men go aboard there."""
        view, port = board(seat), trip["port"]
        shores = self.shores(view, trip["target"])
        if not shores:
            return self.over(seat)
        sea = view.field(SEA, shores[0][1], reverse=True)[0]
        berths = sorted((sea[w], w) for w in view.around(port) if w in sea and view.terrain(w) == OCEAN and w not in view.ours and w not in view.theirs and w not in view.risk)
        queue, gone, used = [uid(u) for u in men], [], []
        for u, (_, berth) in zip(ships, berths):
            i, hold = uid(u), view.kind(u)["hold"]
            if not queue:
                break
            # Who sleeps in the port would be taken along in place of the army.
            for m in board(seat).ours.get(port, []):
                if m["orders"] == 3 and seat.kinds[m["type"]]["domain"] == LAND:
                    seat.act("wake", unit=m["index"])
            if not self.sail(seat, i, berth, "The transport takes the men aboard."):
                continue
            used.append(i)
            for m in queue[:hold]:
                u = unit_of(seat, m)
                with seat.because("The army goes aboard."):
                    if u and seat.act("move", unit=u["index"], to=list(berth)).get("ok"):
                        gone.append(m)
            queue = queue[hold:]
        seat.look()
        for i in trip["men"] + trip["ships"]:
            if i not in gone and i not in used:
                self.kit.memory.armies.pop(i, None)
        trip.update(men=gone, ships=used, phase="sails", day=seat.state["turn"])
        self.tally["sailed"] += 1
        if gone:
            self.sails(seat, trip)
        else:
            self.over(seat)

    def sails(self, seat, trip):
        view = board(seat)
        men, ships = self.here(seat, trip["men"]), self.here(seat, trip["ships"])
        trip["men"], trip["ships"] = [uid(u) for u in men], [uid(u) for u in ships]
        if not men or not ships:
            return self.over(seat)
        shores = self.shores(view, trip["target"])
        if not self.enemy(view, trip["target"]) or not shores or view.state["turn"] - trip["day"] > self.patience:
            return self.back(seat, trip)
        shore = shores[0][0]
        waters = [w for s, w in shores if s == shore]
        for i in trip["ships"]:
            u, view = unit_of(seat, i), board(seat)
            if not u or at(u) in waters:
                continue
            sea = view.field(SEA, at(u))[0]
            free = sorted((sea[w], w) for w in waters if w in sea and w not in view.ours) or sorted((sea[w], w) for w in waters if w in sea)
            if free:
                self.sail(seat, i, free[0][1], "The landing.")
            if seat.over:
                return
        ships = self.here(seat, trip["ships"])
        loaded = [u for u in ships if any(uid(m) in trip["men"] for m in board(seat).ours[at(u)])]
        if any(at(u) not in waters for u in loaded):
            return
        for i in sorted(trip["men"], key=lambda i: -(board(seat).shield(unit_of(seat, i)) if unit_of(seat, i) else 0)):
            u = unit_of(seat, i)
            if u and u["moves_left"] > 0:
                with seat.because(f"We land beside {view.away[trip['target']]['name']}."):
                    seat.act("move", unit=u["index"], to=list(shore))
        seat.look()
        view = board(seat)
        ashore = [u for u in self.here(seat, trip["men"]) if view.terrain(at(u)) != OCEAN]
        if len(ashore) == len(self.here(seat, trip["men"])):
            self.tally["landed"] += 1
            for i in trip["ships"]:
                self.kit.memory.armies.pop(i, None)
            trip.update(ships=[], phase="ashore", day=view.state["turn"])

    def back(self, seat, trip):
        """There is nothing to land at any more: into the nearest port of ours."""
        for i in trip["ships"]:
            u, view = unit_of(seat, i), board(seat)
            sea = view.field(SEA, at(u))[0] if u else {}
            ports = sorted((sea[p], p) for p in view.home if p in sea)
            if ports:
                self.sail(seat, i, ports[0][1], "The landing is called off.")
        view = board(seat)
        if all(at(u) in view.home for u in self.here(seat, trip["ships"])):
            self.over(seat)

    def ashore(self, seat, trip):
        view, target = board(seat), trip["target"]
        men = self.here(seat, trip["men"])
        trip["men"] = [uid(u) for u in men]
        if not men:
            return self.over(seat)
        if target in view.home or not self.enemy(view, target):
            return self.next(seat, trip)
        near = view.field(LAND, target, reverse=True)[0]
        war = dict(target=target, men=trip["men"], near=near, marching=True, best=math.inf, day=trip["day"])
        if not self.strike(seat, war, men) and not seat.over:
            men = self.here(seat, trip["men"])
            far = [u for u in men if target not in board(seat).around(at(u)) and at(u) in near]
            if far:
                self.advance(seat, war, far)
            elif view.state["turn"] - trip["day"] > 6:      # too few are left: whoever follows finds the town weaker
                return self.over(seat)
        if not seat.over and target in board(seat).home:
            self.tally["won"] += 1
            self.next(seat, trip)

    def next(self, seat, trip):
        """`leave` men stay, the most tired first, and the others go on to the next town on the same land."""
        view = board(seat)
        men = self.here(seat, trip["men"])
        place = trip["target"]
        inside = sorted((u for u in men if at(u) == place), key=lambda u: (-view.defender(view.kind(u)), u["hp"], u["index"]))
        for u in inside[: self.leave]:
            self.kit.memory.armies.pop(uid(u), None)
        men = [u for u in men if u not in inside[: self.leave]]
        trip["men"], rows = [uid(u) for u in men], []
        for target in [p for p in view.points if self.enemy(view, p)] if men else []:
            near = view.field(LAND, target, reverse=True)[0]
            if all(at(u) in near for u in men) and self.chance(view, [(u, view.parts) for u in men], target) >= self.storm:
                rows.append((max(near[at(u)] for u in men) / view.points[target], target))
        if not rows or len(men) < 2:
            return self.over(seat, lost=False)
        trip.update(target=min(rows)[1], day=view.state["turn"])

    def won(self, seat, war, men):
        """As in `take_objectives`, and the trip goes on."""
        ident = self.trip["men"]
        super().won(seat, war, men)
        self.kit.memory.armies.update({i: self.name for i in ident if unit_of(seat, i)})

    def before(self, seat, order):
        return None


FIX = Landings
