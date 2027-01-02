from city_care import approached
from fixes import Fix
from fixes.land import number, player
from fixes.common import board
from skills import LAND, OCEAN

PALACE, BARRACKS, GRANARY, TEMPLE, MARKET, LIBRARY, COURT, WALLS, AQUEDUCT, BANK, CATHEDRAL, UNIVERSITY, COLOSSEUM, FACTORY = 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15
POWER, HYDRO, NUCLEAR, EXCHANGE, SEWER, SUPERMARKET, HIGHWAYS, LAB, HARBOR, COINS = 19, 20, 21, 22, 23, 24, 25, 26, 30, 39
SETTLER = 5


def at(u):
    return (u["x"], u["y"])


class BuildUp(Fix):
    name = "build_up"
    symptom = "small towns without Temple, Library or Marketplace, and soldiers made for nobody"
    does = ("Decides what the towns build in place of the program: a guard, Settlers while `grow_cities` knows a place for them, then what feeds, calms and teaches, "
            "in the order of what it brings there, and wonders in the strongest towns. What is above `reserve` gold buys the nearest to done.")
    numbers = {"reserve": 40, "young": 80, "spend": 400, "dear": 3.2, "second": 60, "guards": 1, "late": 200, "two": 120, "wonders": 3, "traders": 1, "brave": 3, "granary": 0, "walls": 120, "trade": 150, "college": 8, "books": False}
    costs = "The program's own soldiers are not built: a side that is attacked needs more guards."
    harm = "War. A short scenario: a Library pays after fifty turns."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.plan, self.kept, self.near, self.alarm = {}, None, None, {}

    def purse(self, seat):
        """A young side has nothing to save for."""
        kept = 2 if seat.state["turn"] < self.young else self.reserve
        return max(0, min(self.spend - self.paid, seat.state["civ"]["gold"] - kept))

    def guards(self, seat, p):
        return [u for u in seat.state["units"] if at(u) == p and seat.kinds[u["type"]]["domain"] == LAND and seat.kinds[u["type"]]["role"] < SETTLER
                and seat.kinds[u["type"]]["defense"] and seat.kinds[u["type"]]["attack"]]

    def guard(self, seat, c, cheap):
        """The cheapest or the best that holds a town."""
        rows = [seat.kinds[k] for k in c["can_build"]["units"] if seat.kinds[k]["domain"] == LAND and seat.kinds[k]["role"] == 1 and seat.kinds[k]["defense"]]
        if not rows:
            return None
        if cheap:
            return min(rows, key=lambda k: (k["cost"], -k["defense"], k["id"]))["id"]
        return max(rows, key=lambda k: (k["defense"] * k["hp"], -k["cost"], k["id"]))["id"]

    def wanted(self, seat, c, state):
        """What this town builds next: {"unit_type"} or {"improvement"}."""
        can, here, turn = c["can_build"], self.guards(seat, at(c)), seat.state["turn"]
        have = {b["id"] for b in c["improvements"]}
        size, shields = c["size"], max(number(c, "shields"), 1)
        trade = number(c, "tax") + number(c, "science") + number(c, "luxury")

        def improve(i, when=True):
            return {"improvement": i} if when and i in can["improvements"] else None

        def man(cheap=False):
            k = self.guard(seat, c, cheap)
            return None if k is None else {"unit_type": k}

        if not here:
            return man(cheap=turn < self.set["second"])
        if at(c) in self.threatened(seat):   # a second man, walls, and then as many as `brave`
            order = man() if len(here) < 2 else improve(WALLS) or man() if len(here) < self.brave else improve(WALLS)
            if order:
                return order
        if state["palace"] == c["index"] and PALACE in can["improvements"]:
            return {"improvement": PALACE}      # without a capital nearly all trade is lost
        if state["scouts"] > 0 and turn < self.second and shields >= 2:
            state["scouts"] -= 1    # the land beyond has to be seen before anybody can settle it
            return man(cheap=True)
        grown = size >= 2 or number(c, "food") > 0 and (20 - number(c, "food_box")) / c["food"] <= 40 / shields
        if state["room"] > 0 and grown and number(c, "food") >= 0:
            state["room"] -= 1
            return {"unit_type": state["settler"]}
        strong = [u for u in here if seat.kinds[u["type"]]["defense"] >= 2]
        need = self.need(seat, at(c))
        if state["workers"] > 0 and size >= 3 and number(c, "food") >= 1:
            state["workers"] -= 1
            return {"unit_type": state["settler"]}
        if len(strong) < need:
            order = man()
            if order and seat.kinds[order["unit_type"]]["defense"] >= 2:
                return order
        if turn > self.late and shields >= 4 and here and self.modern(seat, c, here):
            return self.modern(seat, c, here)
        angry = number(c, "unhappy") >= number(c, "happy") and number(c, "unhappy") > 0 or c["disorder"]
        wet = sum(seat.terrain((c["x"] + dx, c["y"] + dy)) == OCEAN for dx, dy in state["radius"])
        great = self.wonder(seat, c, state, self.GREAT) if size >= 3 else None
        caravan = next((k for k in can["units"] if seat.kinds[k]["role"] == 7), None)
        if not great and caravan is not None and TEMPLE in have and state["begun"] & set(self.GREAT) and state["carts"] > 0:
            state["carts"] -= 1
            return {"unit_type": caravan}
        trader = None
        if caravan is not None and state["traders"] > 0 and shields >= 4 and turn >= self.set["trade"]:
            trader = {"unit_type": caravan}
        steps = (
            great,
            improve(LIBRARY, self.books and trade >= 3 and not angry),
            improve(TEMPLE, size >= 3 or angry),
            improve(GRANARY, 0 < self.granary <= size),
            improve(LIBRARY, trade >= 3),
            improve(MARKET, trade >= 6),
            improve(COLOSSEUM, TEMPLE in have and (angry or size >= 6 and state["luxury"] >= 2)),
            improve(CATHEDRAL, TEMPLE in have and not state["angelo"] and (angry or size >= 8 and state["luxury"] >= 2)),
            improve(HARBOR, wet >= 5 and size >= 4),
            improve(AQUEDUCT, size >= 7),
            improve(UNIVERSITY, trade >= self.college),
            improve(SEWER, size >= 11),
            self.wonder(seat, c, state),
            trader,
            improve(BANK, number(c, "tax") >= 10),
            improve(FACTORY, shields >= 9),
            improve(COURT, trade >= 14 and not state["near"](at(c))),
            improve(SUPERMARKET, size >= 12 and trade >= 20),
            improve(LAB, number(c, "science") >= 16),
            improve(EXCHANGE, number(c, "tax") >= 20),
            improve(HYDRO) or improve(POWER) or improve(NUCLEAR) if FACTORY in have and shields >= 18 and not have & {HYDRO, POWER, NUCLEAR} else None,
            improve(HIGHWAYS, trade >= 30),
            improve(TEMPLE),
            improve(WALLS, turn > self.walls),
            improve(COINS),
        )
        first = next((s for s in steps if s), None)
        if first is trader and trader:
            state["traders"] -= 1
        if first:
            return first
        # Nothing that it needs: what helps another, or what may still come to use. Never a soldier whom nobody asked for.
        if caravan is not None and state["begun"] & set(self.WISHES) and state["carts"] > 0:
            state["carts"] -= 1
            return {"unit_type": caravan}
        return next((s for s in map(improve, (LIBRARY, MARKET, WALLS)) if s), None) or (
            {"unit_type": state["settler"]} if state["idle"] else improve(BARRACKS) or man())

    def dismiss(self, seat):
        """A newer guard takes the place of the oldest, and where nothing threatens nobody is kept beyond the need: each costs a shield a turn."""
        if seat.state["civ"]["government"] < 5 and seat.state["turn"] < self.late:
            return
        hold = lambda u: seat.kinds[u["type"]]["defense"] * seat.kinds[u["type"]]["hp"]
        for c in list(seat.state["cities"]):
            men, need = sorted(self.guards(seat, at(c)), key=lambda u: (hold(u), u["hp"], u["index"])), max(1, self.need(seat, at(c)))
            for u in men[:max(0, len(men) - need)]:
                if hold(u) * 2 <= hold(men[-1]) or len(men) > need + 1 or not number(c, "shields") > 5:
                    with seat.because("There are enough men here, and each costs a shield a turn."):
                        seat.act("disband", unit=u["index"])

    def modern(self, seat, c, here):
        """A better guard, where the best there is holds less than half of what one could."""
        best = self.guard(seat, c, False)
        if best is None:
            return None
        hold = lambda k: k["defense"] * k["hp"]
        now = max((hold(seat.kinds[u["type"]]) for u in here), default=0)
        return {"unit_type": best} if hold(seat.kinds[best]) >= 2 * now else None

    def need(self, seat, p):
        """Real guards that the town is to have: more where an enemy in sight can come, and as the years go by."""
        turn = seat.state["turn"]
        danger = self.brave if p in self.threatened(seat) else 0
        return max(danger, 0 if turn < self.second else self.guards_wanted(turn))

    def threatened(self, seat):
        """Towns that an enemy in sight could come to, today or within the last turns."""
        turn = seat.state["turn"]
        if self.near is None or self.near[0] != turn:
            view = board(seat)
            for q in view.home:
                if approached(view, q):
                    self.alarm[q] = turn
            self.near = (turn, {q for q in view.home if turn - self.alarm.get(q, -99) < 12})
        return self.near[1]

    def guards_wanted(self, turn):
        return self.set["guards"] + (turn > self.two)

    def wonder(self, seat, c, state, which=None):
        if c["index"] not in state["makers"]:
            return None
        return next(({"improvement": w} for w in which or state["wishes"] if (w != self.APOLLO or state["apollo"]) and w in c["can_build"]["improvements"] and w not in state["begun"]), None)

    # What the ship needs, those that calm every town at once (Hanging Gardens, Michelangelo, the Oracle, Bach), Leonardo who arms
    # the guards anew, and those that teach. The others are not worth their shields here.
    APOLLO = 65
    WISHES = (APOLLO, 41, 50, 45, 54, 55, 51, 56, 40, 58, 44, 57, 66, 62)
    GREAT = (APOLLO, 41, 50, 45, 54, 55)

    def caravans(self, seat):
        """Each goes to the town that builds the wonder wanted most and is spent there; else it trades with a far town."""
        for u in [u for u in seat.state["units"] if seat.kinds[u["type"]]["role"] == 7]:
            used = False
            goals = [c for c in seat.state["cities"] if (c["building"] or {}).get("improvement") in self.WISHES and number(c, "required") > number(c, "shield_box")]
            goals.sort(key=lambda c: self.WISHES.index(c["building"]["improvement"]))
            fly = next((f for f in self.kit.fixes if f.name == "fly_home"), None)
            if fly and fly.stocking:    # into what is to be a part of the ship, the nearest first
                goals += sorted((c for c in seat.state["cities"] if c["index"] in fly.at_work and (c["building"] or {}).get("improvement", 0) > 39 and number(c, "shield_box") < 270),
                                key=lambda c: (number(c, "shield_box") // 80, seat.apart(at(u), at(c)), c["index"]))[:4]
            for c in goals:
                way = seat.way(LAND, at(u), at(c)) if at(u) != at(c) else [at(c)]
                if not way:
                    continue
                used = True
                with seat.because(f"For {c['building']['name'].rstrip('.')}."):
                    for step in way:
                        if not u or u["moves_left"] <= 0:
                            break
                        if step == at(c):   # it is handed over at the gate
                            seat.act("help_wonder", unit=u["index"], city=c["index"])
                            seat.look()
                            break
                        if not seat.act("move", unit=u["index"], to=list(step), **({"plain": True} if seat.city_at(step) else {})).get("ok"):
                            break
                        u = seat.unit(u["index"])
                break
            if not used and self.traders:
                self.trade(seat, u)
            if seat.over:
                return

    def trade(self, seat, u):
        """To the town where it brings most gold and research: the farther and the busier both are the more; one of our own pays half."""
        home = next((c for c in seat.state["cities"] if c["index"] == u.get("home_city")), None)
        busy = lambda c: number(c, "tax") + number(c, "science") + number(c, "luxury") if "tax" in c else 1.6 * c["size"]
        cost, back = seat.field(LAND, at(u), 30 * seat.parts, None, True)
        quiet, rows, here = seat.peaceful(), [], at(home) if home else at(u)
        for c, share in [(c, 0.5) for c in seat.state["cities"]] + [(c, 1.0) for c in seat.state["seen_cities"] if c["owner"] in quiet]:
            p = at(c)
            near = [q for q in seat.around(p) if q in cost]
            if p == here or not near:
                continue
            days = min(cost[q] for q in near) / seat.kind(u)["move"]
            pays = ((busy(home) if home else 4) + busy(c)) * (seat.apart(here, p) + 10) / 24 * share
            rows.append((pays / (days + 6), p, c["index"]))
        if not rows:
            return
        _, goal, index = max(rows)
        with seat.because("A caravan brings gold and knowledge from a far town."):
            for step in seat.way(LAND, at(u), goal) or []:
                if not u or u["moves_left"] <= 0:
                    return
                if step == goal:
                    # Into a town of ours by the menu, into another's by the step itself.
                    done = seat.act("trade_route", unit=u["index"], city=index) if seat.city_at(goal) else seat.act("move", unit=u["index"], to=list(goal))
                    if done.get("ok"):
                        seat.look()
                    return
                if not seat.act("move", unit=u["index"], to=list(step), **({"plain": True} if seat.city_at(step) else {})).get("ok"):
                    return
                u = seat.unit(u["index"])

    def apply(self, seat):
        seat = player(seat)
        cities = seat.state["cities"]
        grow = next((f for f in self.kit.fixes if f.name == "grow_cities"), None)
        fly = next((f for f in self.kit.fixes if f.name == "fly_home"), None)
        settler = [k["id"] for k in seat.kinds.values() if k["role"] == SETTLER and any(k["id"] in c["can_build"]["units"] for c in cities)]
        being = sum((c["building"] or {}).get("unit_type") in settler for c in cities)
        from fixes.grow_cities import RADIUS
        towns = {at(c) for c in cities}
        arming = sum("unit_type" in (c["building"] or {}) and c["building"]["unit_type"] not in settler for c in cities)
        capital = next((at(c) for c in cities if any(b["id"] == PALACE for b in c["improvements"])), None)
        makers = sorted((c for c in cities if number(c, "shields") >= 4), key=lambda c: (-number(c, "shields"), c["index"]))[:self.wonders]
        state = {
            "carts": 1 + len(cities) // 4 - sum(seat.kinds[u["type"]]["role"] == 7 for u in seat.state["units"]) - sum(seat.kinds[(c["building"] or {}).get("unit_type", 0)]["role"] == 7 for c in cities),
            "traders": int(self.traders * len(cities) / 2) - sum(seat.kinds[u["type"]]["role"] == 7 for u in seat.state["units"]),
            "scouts": 2 - sum(at(u) not in towns and seat.kinds[u["type"]]["role"] < SETTLER for u in seat.state["units"]) - arming,
            "room": grow.room(seat) - being if grow and settler else 0, "settler": max(settler, default=0), "radius": RADIUS,
            "idle": being + sum(seat.kinds[u["type"]]["role"] == SETTLER for u in seat.state["units"]) < len(cities),
            "workers": self.workers(seat, grow, being), "palace": None, "luxury": seat.state["civ"]["luxury"] or 0, "angelo": any(b["id"] == 50 for c in cities for b in c["improvements"]), "makers": {c["index"] for c in makers}, "wishes": self.WISHES,
            "begun": {(c["building"] or {}).get("improvement") for c in cities}, "apollo": self.time_for_apollo(fly, seat, cities), "near": lambda p: capital is None or seat.apart(p, capital) < 7,
        }
        first = max(cities, key=lambda c: (number(c, "shields"), -c["index"]), default={"index": None})["index"]
        if not any(b["id"] == PALACE for c in cities for b in c["improvements"]):
            state["palace"] = self.seat_of_government(seat, cities)
        for c in sorted(cities, key=lambda c: (-number(c, "shields"), c["index"])):
            now, box = c["building"] or {}, number(c, "shield_box")
            mine = self.plan.get(c["index"])
            lone = not self.guards(seat, at(c))
            if fly and c["index"] in fly.at_work:
                continue
            # The strongest town leaves whatever it does for the wonder that opens the ship.
            if c["index"] == state["palace"] and now.get("improvement") != PALACE and PALACE in c["can_build"]["improvements"]:
                mine = None
            if state["apollo"] and c["index"] == first and self.APOLLO in c["can_build"]["improvements"] and now.get("improvement") != self.APOLLO:
                mine = None
            busy = mine and {k: now.get(k) for k in mine} == mine and box > max(number(c, "shields"), 1) and not (lone and "improvement" in now)
            if busy:
                continue
            if now.get("unit_type") in settler:
                state["room"] += 1  # its own is no reason against it
            order = self.wanted(seat, c, state)
            if not order:
                continue
            if order.get("improvement", 0) > COINS:
                state["begun"].add(order["improvement"])
            self.plan[c["index"]] = order
            if any(now.get(k) != v for k, v in order.items()):
                with seat.because("What this town needs most now."):
                    seat.act("build", city=c["index"], **order)
        seat.look()
        self.dismiss(seat)
        self.caravans(seat)
        self.hurry(seat, settler)

    def time_for_apollo(self, fly, seat, cities):
        """The Apollo Program opens the race for everybody, so it is to be done when our own parts can be built, and not before."""
        return fly is None  # else `fly_home` sees to it

    def seat_of_government(self, seat, cities):
        """Where a new Palace is to stand: soon done, and not far from the others."""
        if not cities:
            return None
        far = lambda c: sum(seat.apart(at(c), at(d)) for d in cities) / len(cities)
        return min(cities, key=lambda c: (100 / max(1, number(c, "shields")) + 2 * far(c), c["index"]))["index"]

    def workers(self, seat, grow, being):
        """How many more are to work the land than do."""
        land = next((f for f in self.kit.fixes if f.name == "work_land"), None)
        if not land or len(seat.state["cities"]) < 4:
            return 0
        there = sum(seat.kinds[u["type"]]["role"] == SETTLER and not (grow and u["id"] in grow.goals) for u in seat.state["units"])
        return int(len(seat.state["cities"]) * land.each) - there - being

    def hurry(self, seat, settler):
        """Gold that lies still brings nothing: the nearest to done first, Settlers and guards before buildings."""
        rows = []
        for c in seat.state["cities"]:
            now, missing = c["building"] or {}, number(c, "required") - number(c, "shield_box")
            if not c["price"] or missing <= 0 or not c["shield_box"] or now.get("improvement") == COINS or missing <= number(c, "shields"):
                continue
            first = not self.guards(seat, at(c)) or now.get("unit_type") in settler and c["size"] >= 2
            if c["price"] <= self.dear * missing:
                rows.append((not first, c["price"] / missing, c["price"], c["index"]))
        for _, _, price, index in sorted(rows):
            if price <= self.purse(seat):
                self.buy(seat, index, "Gold that lies still brings nothing.")

    def before(self, seat, order):
        seat = player(seat)
        if order["action"] in ("build", "buy", "sell"):
            return False
        if "unit" in order and order["unit"] in {u["index"] for u in seat.state["units"] if seat.kinds[u["type"]]["role"] == 7}:
            return False
        if order["action"] in ("move", "goto", "occupy", "disband", "fortress", "airlift", "paradrop"):
            return False if order.get("unit") in self.posted(seat) else None
        return None

    def posted(self, seat):
        """Who holds a town and stays there: the strongest of each, as many as it is to have."""
        key = (seat.state["turn"], len(seat.orders))
        if self.kept and self.kept[0] == key:
            return self.kept[1]
        out = set()
        for c in seat.state["cities"]:
            here = sorted(self.guards(seat, at(c)), key=lambda u: (-seat.kinds[u["type"]]["defense"] * u["hp"], u["index"]))
            out |= {u["index"] for u in here[:max(1, self.need(seat, at(c)))]}
        self.kept = (key, out)
        return out


FIX = BuildUp
