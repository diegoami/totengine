"""What the fixes share: the board at a glance, towns won lately, and soldiers on their way to a post."""
from city_care import approached, dearest_step, infantry
from skills import LAND, OCEAN
from tactics import View, at

ROAM = 40       # searches for ways over the whole map that a fix may make in a turn


def board(seat):
    """The board as it is now. It is built again only after an order or a look."""
    mark = (id(seat.state), len(seat.orders))
    kept = seat.__dict__.get("_board")
    if not kept or kept[0] != mark:
        kept = seat._board = (mark, View(seat))
    return kept[1]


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
        self.held, self.won = None, {}      # the towns of last evening; turn in which a town became ours
        self.posts = {}                     # unit id: (place, the fix that sent it)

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
        units = {u["id"]: u for u in seat.state["units"]}
        self.posts = {i: v for i, v in self.posts.items() if i in units and v[0] in now and at(units[i]) != v[0]}

    def evening(self, seat):
        self.held = {at(c): c["id"] for c in seat.state["cities"]}

    def coming(self, place):
        return [i for i, (p, _) in self.posts.items() if p == place]

    # Soldiers sent from afar: each has a post and nobody else orders him about until he is there.

    def send(self, unit, place, by):
        self.posts[unit["id"]] = (place, by)

    def march(self, seat, by):
        """A day's march of all that this fix has sent, from town to town where the day allows it."""
        roads = {}
        for ident, (place, who) in list(self.posts.items()):
            u = next((u for u in seat.state["units"] if u["id"] == ident), None)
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
            with seat.because(f"{view.home[place]['name']} needs this soldier."):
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


def call_up(seat, fix, needs, spare, days=6):
    """Sends spare soldiers, the nearest first, to the places that need some. `needs`: {place: men}, the most important first;
    `spare`: units. Who is there sooner than `days` turns only."""
    memory, view = fix.kit.memory, board(seat)
    spare = [u for u in spare if u["id"] not in memory.posts]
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
        men = sorted((u for u in infantry(view, place) if u["id"] not in memory.posts), key=view.shield, reverse=True)
        out += [u for u in men[floors[place]:] if u["moves_left"] > 0 and healthy(u)]
    return out


def garrisoned(seat, fix, place, want, floors, walls=True):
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
        prepare_defense(seat, town(seat, place), infantry_needed=want if walls else max(want, len(have)), money=before - fix.purse(seat))
        fix.paid += before - seat.state["civ"]["gold"]
