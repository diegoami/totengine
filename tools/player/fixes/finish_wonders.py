from city_care import infantry
from fixes import Fix
from fixes.common import board, left, steps_to, uid
from skills import LAND, OCEAN
from tactics import at

TRADER, FIRST = 7, 40        # the role of caravans; the improvement that is wonder 0
# The advances by number, as the Rules' other tables call them (`tot_kit::rules`).
CODES = ("AFl Alp Amp Ast Ato Aut Ban Bri Bro Cer Che Chi CoL CA Cmb Cmn Cmp Csc Cst Cor Cur Dem Eco E1 E2 Eng Env Esp Exp Feu Fli Fun FP Gen Gue Gun "
         "Hor Ind Inv Iro Lab Las Ldr Lit Too Mag Map Mas MP Mat Med Met Min Mob Mon MT Mys Nav NF NP Phi Phy Pla Plu PT Pot Rad RR Rec Ref Rfg Rep "
         "Rob Roc San Sea SFl Sth SE Stl Sup Tac The ToG Tra Uni War Whe Wri FT U1 U2 U3 X1 X2 X3 X4 X5 X6 X7").split()


class FinishWonders(Fix):
    name = "finish_wonders"
    symptom = "each wonder is a point here (why_lost.py says so), and nobody builds any"
    does = ("One wonder at a time: the calm town with `guards` men that finishes one soonest builds it, caravans within `days` turns go there and add their shields, the next "
            "best town makes more of them, and the last shields are bought. Of advances it prefers those that open a wonder. `carts` towns make caravans for each project, and `hurry`: gold buys them. `gate`: caravans from other towns hand over their shields at the gate; without it they stand there for ever (the programs judged before 2 January 2027 are so). It does nothing in a scenario where wonders are no points.")
    numbers = {"projects": 1, "guards": 2, "days": 8, "late": 12, "research": True, "reserve": 150, "spend": 1000, "carts": 1, "hurry": False, "gate": False}
    costs = "The work of two towns for each project, the caravans, and up to `spend` gold a turn."
    harm = "A side that fights for its life; towns too small to finish one in time; advances that the war needs more."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.goal = None
        self.sites, self.suppliers = {}, set()      # town: the wonder it builds; towns that make caravans

    def count(self, seat):
        return seat.state.get("wonders") is not None

    def before(self, seat, order):
        """What the towns of a project build is not for others to change or to buy away."""
        if order["action"] == "build" and order["city"] in self.sites.keys() | self.suppliers:
            return False
        return None

    def answer(self, seat, q):
        if not self.research or q["ask"] != "research" or not self.count(seat):
            return None
        opens = self.opens(seat)
        found = [o["id"] for o in q["options"] if o["id"] in opens]
        if found:
            return {"answer": min(found, key=lambda o: (opens[o], o))}
        return {"answer": q["default"]} if self.goal is not None else None     # the step to the goal that `apply` has set

    def opens(self, seat):
        """Advances still unknown that open a wonder nobody has built, each with the number of the first such wonder."""
        built, known, out = {w["wonder"] for w in seat.state["wonders"]}, set(seat.state["civ"]["advances"]), {}
        for i in seat.hello["improvements"]:
            if i["wonder"] and i["cost"] and i["id"] - FIRST not in built and i["requires"] in CODES:
                out.setdefault(CODES.index(i["requires"]), i["id"])
        return {a: w for a, w in out.items() if a not in known}

    def aim(self, seat):
        """The goal of research is the first wonder, in the order of the Rules, that one cannot build yet."""
        opens = self.opens(seat)
        goal = min(opens, key=opens.get, default=None)
        if goal != self.goal and (goal is None or seat.act("research_goal", advance=goal).get("ok")):
            self.goal = goal

    def cost(self, seat, wonder):
        return next((i["cost"] or 0) * 10 for i in seat.hello["improvements"] if i["id"] == wonder)

    def days_for(self, seat, c, wonder):
        mine = (c["building"] or {}).get("improvement") == wonder
        missing = (c["required"] if mine and c["required"] else self.cost(seat, wonder)) - (c["shield_box"] if mine else 0)
        return max(missing, 0) / c["shields"]

    def fit(self, seat, view, c):
        return not c["disorder"] and (c["shields"] or 0) > 0 and len(infantry(view, at(c))) >= self.guards

    def apply(self, seat):
        if not self.count(seat):
            return
        if self.research:
            self.aim(seat)
        for i in [i for i, who in self.kit.memory.armies.items() if who == self.name]:
            del self.kit.memory.armies[i]
        view = board(seat)
        wonders = {i["id"] for i in seat.hello["improvements"] if i["wonder"] and i["cost"]}
        old, self.sites, self.suppliers = self.sites, {}, set()
        rows = []
        for c in seat.state["cities"]:
            for w in wonders & set(c["can_build"]["improvements"]):
                begun = old.get(c["index"]) == w        # half the shields are lost by a change: what is begun goes on, guards or no
                if (c["shields"] or 0) > 0 and (begun or self.fit(seat, view, c)):
                    rows.append((not begun, self.days_for(seat, c, w), c["index"], w))
        for _, days, index, wonder in sorted(rows):
            if len(self.sites) >= self.projects:
                break
            if index in self.sites or wonder in self.sites.values() or days > 3 * max(left(seat), 1):
                continue
            c = next(c for c in seat.state["cities"] if c["index"] == index)
            if (c["building"] or {}).get("improvement") != wonder:
                with seat.because(f"{c['name']} builds a wonder: here each is a point."):
                    if not seat.act("build", city=index, improvement=wonder).get("ok"):
                        continue
            self.sites[index] = wonder
        for index in list(self.sites):
            self.deliver(seat, index)
            if seat.over:
                return
            c = next((c for c in seat.state["cities"] if c["index"] == index), None)
            if c and c["shield_box"] and left(seat) >= 1:       # an empty box costs double
                self.buy(seat, index, f"The last shields of a wonder in {c['name']}.")
        if left(seat) >= self.late:
            for index in list(self.sites):
                for _ in range(self.carts):
                    self.supply(seat, index)
            if self.hurry:
                self.hurries(seat)

    def hurries(self, seat):
        """What gold is left pays for caravans, the cheapest to finish first: gold becomes shields for the wonder."""
        for c in sorted((c for c in seat.state["cities"] if c["index"] in self.suppliers and c["shield_box"] and c.get("price")), key=lambda c: (c["price"], c["index"])):
            self.buy(seat, c["index"], "A caravan for the wonder.")
            if seat.over:
                return

    def deliver(self, seat, index):
        """Caravans on their way to the town are the fix's own; who is there adds his shields, as long as some are missing."""
        view = board(seat)
        c = next(c for c in seat.state["cities"] if c["index"] == index)
        place, roads = at(c), {}
        for u in [u for u in view.units if view.kind(u)["role"] == TRADER and view.terrain(at(u)) != OCEAN and uid(u) not in self.kit.memory.armies]:
            flags = (view.kind(u)["flags"] or 0) & 0x202
            if flags not in roads:
                roads[flags] = view.field(LAND, place, flags, reverse=True)
            cost, via = roads[flags]
            if cost.get(at(u), 10 ** 6) > self.days * view.kind(u)["move"]:
                continue
            self.kit.memory.armies[uid(u)] = self.name
            with seat.because(f"Its shields are for the wonder in {c['name']}."):
                for p in steps_to(via, at(u), place):
                    now = next((m for m in seat.state["units"] if uid(m) == uid(u)), None)
                    if self.gate and p == place and now and now["moves_left"] > 0:
                        # At the gate the game asks what he brings, and refuses a plain step: there he hands it over.
                        town = next((t for t in seat.state["cities"] if t["index"] == index), None)
                        if town and town["required"] and town["shield_box"] < town["required"] and seat.act("help_wonder", unit=u["index"], city=index).get("ok"):
                            seat.look()
                        break
                    if not now or now["moves_left"] <= 0 or not seat.act("move", unit=u["index"], to=list(p), **({"plain": True} if self.gate and p in view.home else {})).get("ok"):
                        break
                now = next((m for m in seat.state["units"] if uid(m) == uid(u)), None)
                town = next((t for t in seat.state["cities"] if t["index"] == index), None)
                if now and town and at(now) == place and town["required"] and town["shield_box"] < town["required"]:
                    if seat.act("help_wonder", unit=now["index"], city=index).get("ok"):
                        seat.look()
            if seat.over:
                return

    def supply(self, seat, index):
        """The town from which a caravan is there soonest makes one."""
        view = board(seat)
        place = next(at(c) for c in seat.state["cities"] if c["index"] == index)
        road, rows = view.field(LAND, place, reverse=True)[0], []
        for c in seat.state["cities"]:
            kinds = [k for k in c["can_build"]["units"] if seat.kinds[k]["role"] == TRADER]
            if not kinds or c["index"] in self.sites or c["index"] in self.suppliers or at(c) not in road or not self.fit(seat, view, c):
                continue
            kind = min(kinds, key=lambda k: (seat.kinds[k]["cost"], k))
            way = road[at(c)] / (seat.kinds[kind]["move"] or 1)
            if way <= self.days:
                rows.append((seat.kinds[kind]["cost"] * 10 / c["shields"] + way, c["index"], kind, c))
        if rows:
            _, supplier, kind, c = min(rows, key=lambda r: r[:3])
            if (c["building"] or {}).get("unit_type") == kind or seat.act("build", city=supplier, unit_type=kind).get("ok"):
                self.suppliers.add(supplier)


FIX = FinishWonders
