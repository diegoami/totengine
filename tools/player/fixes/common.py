"""What the fixes share: the board at a glance, towns won lately, and soldiers on their way to a post."""
from city_care import approached, dearest_step, infantry
from skills import LAND, OCEAN
from tactics import View, at

ROAM = 40       # searches for ways over the whole map that a fix may make in a turn


class Glance:
    """The last view of the board. It is no memory of the player's: a copy of him begins without one (`beside.py` copies him each morning)."""

    def __init__(self, view=None, orders=None):
        self.view, self.orders = view, orders

    def __deepcopy__(self, memo):
        return Glance()


def board(seat):
    """The board as it is now. It is built again only after an order or a look."""
    kept = seat.__dict__.get("_glance")
    if not kept or not kept.view or kept.view.state is not seat.state or kept.orders != len(seat.orders):
        kept = seat._glance = Glance(View(seat), len(seat.orders))
    return kept.view


def uid(u):
    """Who a unit is from turn to turn. The number alone is no name: in the older scenario files all units can have the same."""
    return u["index"], u["id"]


def town(seat, place):
    return next((c for c in seat.state["cities"] if at(c) == place), None)


def last_turn(seat):
    return (seat.hello.get("scenario") or {}).get("last_turn")


def left(seat):
    """Turns still to be played after this one; many where nobody knows."""
    last = last_turn(seat)
    return last - seat.state["turn"] if last else 999


def healthy(u, share=0.6):
    return not u.get("hp_most") or u["hp"] >= share * u["hp_most"]


def soldier(view, u):
    """A land unit made for fighting; envoys, caravans and Settlers are none."""
    k = view.kind(u)
    return k["domain"] == LAND and k["role"] < 5 and (k["attack"] or k["defense"] or 0) > 0 and (k["move"] or 0) > 0


class Memory:
    """What the fixes of a game remember together."""

    def __init__(self):
        self.foes = set()       # with whom we have a treaty that is not to last (press_on)
        self.held, self.won = None, {}      # the towns of last evening; turn in which a town became ours
        self.posts = {}                     # unit: (place, the fix that sent it)
        self.armies = {}                    # unit: the fix whose army it marches with; nobody else sends it anywhere

    def since(self, seat, place):
        """Turns since the town was taken, None for one that was always ours."""
        if place in self.won:
            return seat.state["turn"] - self.won[place]
        if self.held is not None and place not in self.held and town(seat, place):
            return 0
        return None

    def morning(self, seat):
        """Before the fixes' orders: what was won today."""
        now = {at(c): c["id"] for c in seat.state["cities"]}
        if self.held is not None:
            self.won.update({p: seat.state["turn"] for p, i in now.items() if self.held.get(p) != i})
        self.won = {p: t for p, t in self.won.items() if p in now}
        self.held = now
        units = {uid(u): u for u in seat.state["units"]}
        self.armies = {i: who for i, who in self.armies.items() if i in units}
        self.posts = {i: v for i, v in self.posts.items() if i in units and v[0] in now and at(units[i]) != v[0]}

    def evening(self, seat):
        self.held = {at(c): c["id"] for c in seat.state["cities"]}

    def coming(self, place):
        return [i for i, (p, _) in self.posts.items() if p == place]

    # Soldiers sent from afar: each has a post and nobody else orders him about until he is there.

    def send(self, unit, place, by):
        self.posts[uid(unit)] = (place, by)

    def march(self, seat, by):
        """A day's march of all that this fix has sent, from town to town where the day allows it."""
        roads = {}
        for ident, (place, who) in list(self.posts.items()):
            u = next((u for u in seat.state["units"] if uid(u) == ident), None)
            if who != by or not u or u["moves_left"] <= 0 or seat.over:
                continue
            view = board(seat)
            flags = (view.kind(u)["flags"] or 0) & 0x202
            if (place, flags) not in roads:
                roads[place, flags] = view.field(LAND, place, flags, careful=True, reverse=True)
            way = steps_to(roads[place, flags][1], at(u), place)
            way = way and day_of(view, u, way)
            if not way:
                if way is None:
                    del self.posts[ident]   # no way there any more
                continue
            with seat.because(f"{view.home[place]['name']} has fewer men than it needs."):
                for step in way:
                    if not seat.act("move", unit=u["index"], to=list(step)).get("ok"):
                        break


def steps_to(via, start, goal):
    """The steps out of a search that began at the goal; None without a way."""
    if start == goal:
        return []
    if start not in via:
        return None
    out = []
    while start != goal:
        start = via[start]
        out.append(start)
    return out


def day_of(view, u, way):
    """As much of the way as is wise today: no blow on the road, and no night beside an enemy unless it is in a town of ours."""
    moves, here, out = u["moves_left"], at(u), []
    for q in way:
        if moves <= 0 or q in view.theirs or q in view.away:
            break
        moves -= view.cost(LAND, here, q, view.kind(u)["flags"] or 0)
        out.append(q)
        here = q
    while out and out[-1] not in view.home and out[-1] in view.risk:
        out.pop()
    return out


def watched(view, but=()):
    """The land round the towns of those we have a treaty with: troops found there in the morning are to withdraw, all of them at once, or it is war."""
    far = lambda p, q: max(min(abs(p[0] - q[0]), view.width - abs(p[0] - q[0]) if not view.flat else view.width), abs(p[1] - q[1]))
    out = set()
    for town, c in view.away.items():
        if view.ties.get(c["owner"]) in ("Peace", "CeaseFire") and c["owner"] not in but:
            near = set(view.around(town))
            out |= {q for p in near for q in (p, *view.around(p)) if q != town and far(q, town) < 4}
    return out - set(view.home)


def call_up(seat, fix, needs, spare, days=6):
    """Sends spare soldiers, the nearest first, to the places that need some. `needs`: {place: men}, the most important first;
    `spare`: units. Who is there sooner than `days` turns only."""
    memory, view = fix.kit.memory, board(seat)
    spare = [u for u in spare if uid(u) not in memory.posts and uid(u) not in memory.armies]
    for place, n in list(needs.items())[:ROAM // 4]:
        n -= len(memory.coming(place))
        if n <= 0 or not spare:
            continue
        for row in view.arrive(place, spare):
            if n <= 0 or row["turns_estimate"] > days:
                break
            u = next(u for u in spare if u["index"] == row["unit"])
            memory.send(u, place, fix.name)
            spare.remove(u)
            n -= 1
    memory.march(seat, fix.name)


def floors_of(seat, view, points=2, front=2):
    """How many guards each town keeps whatever is asked of it."""
    out = {}
    for place in view.home:
        out[place] = max(1, points if place in view.points else 1, front if approached(view, place) else 1)
    return out


def spare_guards(view, floors, memory):
    """Healthy foot above what each town keeps, and those who stand in the open."""
    out = []
    for place in view.home:
        men = sorted((u for u in infantry(view, place) if uid(u) not in memory.posts and uid(u) not in memory.armies), key=view.shield, reverse=True)
        out += [u for u in men[floors[place]:] if u["moves_left"] > 0 and healthy(u)]
    return out


def garrisoned(seat, fix, place, want, floors, walls=True, best=False):
    """Up to `want` guards in the town by the means of today: men from beside it, digging in, then a guard or walls for money."""
    from city_care import prepare_defense, reinforce
    if len(infantry(board(seat), place)) < want:
        reinforce(seat, place, floors, want)
    view = board(seat)
    if place not in view.home:
        return
    for u in infantry(view, place):
        if u["moves_left"] > 0 and u["orders"] not in (1, 2):
            with seat.because(f"It guards {view.home[place]['name']}."):
                seat.act("fortify", unit=u["index"])
    have = infantry(board(seat), place)
    if len(have) < want or walls:
        before = seat.state["civ"]["gold"]
        # It pays whatever leaves so much gold as the fix may not touch.
        prepare_defense(seat, town(seat, place), infantry_needed=want if walls else max(want, len(have)), money=before - fix.purse(seat), best=best)
        fix.paid += before - seat.state["civ"]["gold"]


def at_war(view, place):
    """Is it a town of somebody we are at war with?"""
    c = view.away.get(place)
    return bool(c) and view.ties.get(c["owner"], "War") == "War"


def unit_of(seat, ident):
    return next((u for u in seat.state["units"] if uid(u) == ident), None)


def today(view, u):
    """Where a land unit can be today with something of its movement left, and how it gets there."""
    flags = view.kind(u)["flags"] or 0
    mark, kept = (at(u), flags & 0x202, u["moves_left"]), view.__dict__.setdefault("_today", {})
    if mark not in kept:
        best, via = view.field(LAND, at(u), flags, budget=u["moves_left"])
        kept[mark] = {p: d for p, d in best.items() if p == at(u) or d < u["moves_left"] and p not in view.theirs and p not in view.away}, via
    return kept[mark]


def walk(seat, ident, via, goal):
    """Steps along a search that began where the unit stands; True when it is there."""
    u = unit_of(seat, ident)
    steps = [goal]
    while steps[-1] != at(u):
        steps.append(via[steps[-1]])
    for p in steps[-2::-1]:
        if not seat.act("move", unit=u["index"], to=list(p)).get("ok"):
            return False
    u = unit_of(seat, ident)
    return bool(u) and at(u) == goal


def beside(view, u, target, far=12):
    """(square, search) beside the target that the unit reaches today with movement left, on the best ground; None without one."""
    if target in view.around(at(u)) and view.terrain(at(u)) != OCEAN:
        return at(u), {}
    if view.apart(at(u), target) > far or view.terrain(at(u)) == OCEAN:
        return None
    best, via = today(view, u)
    spots = [p for p in view.around(target) if p in best and view.terrain(p) != OCEAN]
    return (min(spots, key=lambda p: (best[p], -(view.ground(p)["defense"] or 2))), via) if spots else None


def enter(seat, target, men, why, **sure):
    """One of the men walks into a town where nobody is seen from beside it; `sure=True`: even if it breaks a treaty."""
    for u in sorted(men, key=lambda u: board(seat).kind(u)["cost"] or 0):
        u, view = unit_of(seat, uid(u)), board(seat)
        if not u or u["moves_left"] <= 0 or view.foes_at(target) or target not in view.away:
            continue
        spot = beside(view, u, target)
        if not spot:
            continue
        with seat.because(why):
            if spot[0] != at(u) and not walk(seat, uid(u), spot[1], spot[0]):
                continue
            if board(seat).foes_at(target):
                return False    # from near by somebody is seen
            if seat.act("move", unit=u["index"], to=list(target), **sure).get("ok"):
                seat.look()
                if town(seat, target):
                    return True
    return False


def storm(seat, target, men, least, why):
    """The men attack one after another, the surest first, as long as one has the odds; then somebody walks in."""
    tired = set()
    while not seat.over:
        view = board(seat)
        if target not in view.away or not view.foes_at(target):
            break
        able = []
        for u in men:
            u = unit_of(seat, uid(u))
            if not u or uid(u) in tired or u["moves_left"] <= 0 or not view.kind(u)["attack"]:
                continue
            spot = beside(view, u, target)
            odds = spot and view.duel({**u, "moves_left": u["moves_left"]}, target)["win_estimate"]
            if odds is not None and odds and odds >= least:
                able.append((odds, uid(u), spot))
        if not able:
            return False
        _, ident, (spot, via) = max(able, key=lambda a: a[:2])
        tired.add(ident)
        with seat.because(why):
            if at(unit_of(seat, ident)) != spot and not walk(seat, ident, via, spot):
                continue
            seat.act("move", unit=unit_of(seat, ident)["index"], to=list(target))
    return enter(seat, target, men, why)
