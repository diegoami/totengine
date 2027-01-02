from city_care import approached
from fixes import Fix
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
    numbers = {"reserve": 40, "young": 80, "spend": 400, "dear": 3.2, "second": 60, "guards": 1, "late": 160, "wonders": 3}
    costs = "The program's own soldiers are not built: a side that is attacked needs more guards."
    harm = "War. A short scenario: a Library pays after fifty turns."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.plan, self.kept, self.near = {}, None, None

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
        size, shields = c["size"], max(c["shields"] or 0, 1)
        trade = (c["tax"] or 0) + (c["science"] or 0) + (c["luxury"] or 0)

        def improve(i, when=True):
            return {"improvement": i} if when and i in can["improvements"] else None

        def man(cheap=False):
            k = self.guard(seat, c, cheap)
            return None if k is None else {"unit_type": k}

        if not here:
            return man(cheap=turn < self.set["second"])
        if state["scouts"] > 0 and turn < self.second and shields >= 2:
            state["scouts"] -= 1    # the land beyond has to be seen before anybody can settle it
            return man(cheap=True)
        grown = size >= 2 or (c["food"] or 0) > 0 and (20 - (c["food_box"] or 0)) / c["food"] <= 40 / shields
        if state["room"] > 0 and grown and (c["food"] or 0) >= 0:
            state["room"] -= 1
            return {"unit_type": state["settler"]}
        strong = [u for u in here if seat.kinds[u["type"]]["defense"] >= 2]
        need = self.need(seat, at(c))
        if state["workers"] > 0 and size >= 3 and (c["food"] or 0) >= 1:
            state["workers"] -= 1
            return {"unit_type": state["settler"]}
        if len(strong) < need:
            order = man()
            if order and seat.kinds[order["unit_type"]]["defense"] >= 2:
                return order
        angry = (c["unhappy"] or 0) >= (c["happy"] or 0) and (c["unhappy"] or 0) > 0 or c["disorder"]
        wet = sum(seat.terrain((c["x"] + dx, c["y"] + dy)) == OCEAN for dx, dy in state["radius"])
        great = self.wonder(seat, c, state, self.GREAT) if size >= 3 else None
        caravan = next((k for k in can["units"] if seat.kinds[k]["role"] == 7), None)
        if not great and caravan is not None and TEMPLE in have and state["begun"] & set(self.GREAT) and state["carts"] > 0:
            state["carts"] -= 1
            return {"unit_type": caravan}
        steps = (
            great,
            improve(TEMPLE, size >= 3 or angry),
            improve(LIBRARY, trade >= 3),
            improve(MARKET, trade >= 6),
            improve(COLOSSEUM, angry and TEMPLE in have),
            improve(CATHEDRAL, angry and TEMPLE in have and not state["angelo"]),
            improve(HARBOR, wet >= 5 and size >= 4),
            improve(AQUEDUCT, size >= 7),
            improve(UNIVERSITY, trade >= 8),
            improve(SEWER, size >= 11),
            self.wonder(seat, c, state),
            improve(BANK, trade >= 12),
            improve(FACTORY, shields >= 8),
            improve(COURT, trade >= 8 and not state["near"](at(c))),
            improve(SUPERMARKET, size >= 10),
            improve(LAB, trade >= 12),
            improve(EXCHANGE, trade >= 20),
            improve(HYDRO) or improve(POWER) or improve(NUCLEAR) if FACTORY in have and not have & {HYDRO, POWER, NUCLEAR} else None,
            improve(HIGHWAYS, trade >= 20),
            improve(TEMPLE),
            improve(WALLS, turn > self.late or self.need(seat, at(c)) > 1),
            improve(COINS),
        )
        first = next((s for s in steps if s), None)
        if first:
            return first
        # Nothing that it needs: what helps another, or what may still come to use. Never a soldier whom nobody asked for.
        if caravan is not None and state["begun"] & set(self.WISHES):
            return {"unit_type": caravan}
        return next((s for s in map(improve, (LIBRARY, MARKET, GRANARY, AQUEDUCT, COLOSSEUM, WALLS, COURT, UNIVERSITY, BARRACKS)) if s), None) or {"unit_type": state["settler"]}

    def need(self, seat, p):
        """Real guards that the town is to have: more where an enemy in sight can come, and as the years go by."""
        turn = seat.state["turn"]
        if self.near is None or self.near[0] != turn:
            view = board(seat)
            self.near = (turn, {q for q in view.home if approached(view, q)})
        danger = 2 if p in self.near[1] else 0
        return max(danger, 0 if turn < self.second else self.guards_wanted(turn))

    def guards_wanted(self, turn):
        return self.set["guards"] + (turn > self.late) + (turn > 2.5 * self.late)

    def wonder(self, seat, c, state, which=None):
        if c["index"] not in state["makers"]:
            return None
        return next(({"improvement": w} for w in which or state["wishes"] if w in c["can_build"]["improvements"] and w not in state["begun"]), None)

    # Those that calm every town at once come first: Hanging Gardens, Michelangelo, the Oracle, Bach; then those that teach.
    WISHES = (41, 50, 45, 55, 51, 56, 40, 54, 57, 44, 58, 61, 66, 62, 42, 53, 49, 48, 59, 60, 47, 43)
    GREAT = (41, 50, 45, 55)

    def caravans(self, seat):
        """Each goes to the town that builds the wonder wanted most and is spent there."""
        for u in [u for u in seat.state["units"] if seat.kinds[u["type"]]["role"] == 7]:
            goals = [c for c in seat.state["cities"] if (c["building"] or {}).get("improvement") in self.WISHES and (c["required"] or 0) > (c["shield_box"] or 0)]
            goals.sort(key=lambda c: self.WISHES.index(c["building"]["improvement"]))
            for c in goals:
                way = seat.way(LAND, at(u), at(c)) if at(u) != at(c) else [at(c)]
                if not way:
                    continue
                with seat.because(f"For {c['building']['name']}."):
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
            if seat.over:
                return

    def apply(self, seat):
        cities = seat.state["cities"]
        grow = next((f for f in self.kit.fixes if f.name == "grow_cities"), None)
        settler = [k["id"] for k in seat.kinds.values() if k["role"] == SETTLER and any(k["id"] in c["can_build"]["units"] for c in cities)]
        being = sum((c["building"] or {}).get("unit_type") in settler for c in cities)
        from fixes.grow_cities import RADIUS
        towns = {at(c) for c in cities}
        arming = sum("unit_type" in (c["building"] or {}) and c["building"]["unit_type"] not in settler for c in cities)
        capital = next((at(c) for c in cities if any(b["id"] == PALACE for b in c["improvements"])), None)
        makers = sorted((c for c in cities if (c["shields"] or 0) >= 4), key=lambda c: (-(c["shields"] or 0), c["index"]))[:self.wonders]
        state = {
            "carts": 1 + len(cities) // 4 - sum(seat.kinds[(c["building"] or {}).get("unit_type", 0)]["role"] == 7 for c in cities),
            "scouts": 2 - sum(at(u) not in towns and seat.kinds[u["type"]]["role"] < SETTLER for u in seat.state["units"]) - arming,
            "room": grow.room(seat) - being if grow and settler else 0, "settler": max(settler, default=0), "radius": RADIUS,
            "workers": self.workers(seat, grow, being), "angelo": any(b["id"] == 50 for c in cities for b in c["improvements"]), "makers": {c["index"] for c in makers}, "wishes": self.WISHES,
            "begun": {(c["building"] or {}).get("improvement") for c in cities}, "near": lambda p: capital is None or seat.apart(p, capital) < 7,
        }
        for c in sorted(cities, key=lambda c: (-(c["shields"] or 0), c["index"])):
            now, box = c["building"] or {}, c["shield_box"] or 0
            mine = self.plan.get(c["index"])
            lone = not self.guards(seat, at(c))
            busy = mine and {k: now.get(k) for k in mine} == mine and box > max(c["shields"] or 0, 1) and not (lone and "improvement" in now)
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
        self.caravans(seat)
        self.hurry(seat, settler)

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
            now, missing = c["building"] or {}, (c["required"] or 0) - (c["shield_box"] or 0)
            if not c["price"] or missing <= 0 or not c["shield_box"] or now.get("improvement") == COINS or missing <= (c["shields"] or 0):
                continue
            first = not self.guards(seat, at(c)) or now.get("unit_type") in settler and c["size"] >= 2
            if c["price"] <= self.dear * missing:
                rows.append((not first, c["price"] / missing, c["price"], c["index"]))
        for _, _, price, index in sorted(rows):
            if price <= self.purse(seat):
                self.buy(seat, index, "Gold that lies still brings nothing.")

    def before(self, seat, order):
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
