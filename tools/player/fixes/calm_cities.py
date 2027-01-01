from city_care import food_box, infantry, reinforce
from fixes import Fix
from fixes.common import board, floors_of, left, town
from tactics import at

MARTIAL = (0, 1, 2, 3)      # Anarchy, Despotism, Monarchy, Communism: soldiers in a town quiet it
TROUBLED = (5, 6)           # Republic, Democracy: soldiers abroad anger their home
TEMPLE = 4


class CalmCities(Fix):
    name = "calm_cities"
    symptom = "towns in disorder: they build nothing and pay no taxes"
    does = ("For each town that would riot: a soldier from a neighbour where martial law holds, then citizens off the poorest squares as "
            "entertainers, and a temple if it riots again and again. If many towns riot, ten per cent more luxuries, taken back when it is quiet. "
            "Under Republic and Democracy its soldiers who can step into a town of ours today do so.")
    numbers = {"entertainers": 3, "many": 4, "again": 3, "size": 4, "spend": 100, "reserve": 100}
    costs = "Food, shields and taxes of the squares that nobody works; up to `spend` gold a turn for temples; 10% of the taxes for each step of luxuries."
    harm = "With luxuries a small empire pays for the calm of one town; in the last turns a temple never pays (none within 15 turns of the end)."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.riots, self.freed, self.raised, self.quiet = {}, {}, 0, 0

    def rioting(self, seat):
        return [c["index"] for c in seat.state["cities"] if c["disorder"]]

    def city(self, seat, index):
        return next((c for c in seat.state["cities"] if c["index"] == index), None)

    def apply(self, seat):
        self.back_to_work(seat)
        first = self.rioting(seat)
        for i in first:
            self.riots[i] = [t for t in self.riots.get(i, []) if seat.state["turn"] - t < 10] + [seat.state["turn"]]
        government = seat.state["civ"]["government"]
        if first and government in MARTIAL:
            self.martial(seat, first)
        if first and government in TROUBLED:
            self.come_home(seat, first)
        for i in self.rioting(seat):
            self.entertain(seat, i)
        self.luxuries(seat)
        for i in first:
            self.temple(seat, i)

    def martial(self, seat, towns):
        view = board(seat)
        floors = floors_of(seat, view)
        for i in towns:
            place = at(self.city(seat, i))
            men = len(infantry(board(seat), place))
            if men < 3:
                reinforce(seat, place, floors, men + 1)
        seat.look()

    def come_home(self, seat, towns):
        moved = False
        for u in list(seat.state["units"]):
            view = board(seat)
            if u.get("home_city") not in towns or at(u) in view.home or u["moves_left"] <= 0 or not view.kind(u)["attack"]:
                continue
            if view.kind(u)["domain"] != 0:
                continue
            near = [p for p in view.around(at(u)) if p in view.home]
            if near:
                with seat.because("Its home riots as long as it is abroad."):
                    moved |= bool(seat.act("move", unit=u["index"], to=list(near[0])).get("ok"))
        if moved:
            seat.look()

    def yields(self, seat, c, k):
        """What a square brings, food first."""
        dx, dy = seat.hello["city_squares"][k]
        p = (c["x"] + dx, c["y"] + dy)
        if p not in seat.squares:
            p = ((c["x"] + dx) % seat.width, c["y"] + dy)
        if p not in seat.squares:
            return 0
        t = seat.ground(p)
        return 2 * (t["food"] or 0) + 2 * (t["shields"] or 0) + (t["trade"] or 0) + 2 * bool(seat.squares[p][3])

    def entertain(self, seat, index):
        """One square less after another until it is calm; if that does not help, all as it was."""
        c, taken = self.city(seat, index), []
        if any(s != 1 for s in c["specialists"] or []):
            return
        for k in sorted((k for k in c["worked"] if k != 20), key=lambda k: self.yields(seat, c, k))[: self.entertainers]:
            with seat.because(f"{c['name']} would riot: one square less, one entertainer more."):
                r = seat.act("work", city=index, square=k)
            if not r.get("ok"):
                continue
            taken.append(k)
            now = self.city(seat, index)
            box = food_box(now)
            if (now["food"] or 0) < 0 and box is not None and box + 2 * now["food"] < 0:
                break
            if not now["disorder"]:
                self.freed[index] = self.freed.get(index, []) + taken
                return
        for k in taken:     # in vain
            with seat.because("That does not calm it: back to work."):
                seat.act("work", city=index, square=k)

    def back_to_work(self, seat):
        """Whom we took off his square goes back when the town stays calm without him."""
        for index, squares in list(self.freed.items()):
            c = self.city(seat, index)
            squares = [k for k in squares if c and k not in c["worked"]]
            if not c or not squares or not c["specialists"]:
                del self.freed[index]
                continue
            self.freed[index] = squares
            if c["disorder"] or c["happy"] <= c["unhappy"]:
                continue
            k = max(squares, key=lambda k: self.yields(seat, c, k))
            with seat.because(f"{c['name']} is calm: an entertainer goes back to work."):
                r = seat.act("work", city=index, square=k)
            if r.get("ok") and self.city(seat, index)["disorder"]:
                with seat.because("Too early."):
                    seat.act("work", city=index, square=k)

    def luxuries(self, seat):
        c, bad = seat.state["civ"], len(self.rioting(seat))
        if c["luxury"] is None:
            return
        if bad >= self.many and c["luxury"] < c["max_rate"]:
            tax, science = (c["tax"], c["science"] - 1) if c["science"] else (c["tax"] - 1, 0)
            if tax >= 0 and self.rates(seat, tax, science, f"{bad} towns would riot."):
                if len(self.rioting(seat)) > bad // 2:
                    self.rates(seat, c["tax"], c["science"], "More luxuries do not calm them.")
                else:
                    self.raised, self.quiet = self.raised + 1, 0
            return
        self.quiet = 0 if bad else self.quiet + 1
        if self.raised and self.quiet >= 3 and c["luxury"] > 0 and c["tax"] < c["max_rate"]:
            if self.rates(seat, c["tax"] + 1, c["science"], "It has been quiet for three turns: less luxuries."):
                if self.rioting(seat):
                    self.rates(seat, c["tax"], c["science"], "Too early.")
                else:
                    self.raised -= 1
            self.quiet = 0

    def rates(self, seat, tax, science, why):
        with seat.because(why):
            done = seat.act("rates", tax=tax, science=science).get("ok")
        if done:
            seat.look()
        return done

    def temple(self, seat, index):
        c = self.city(seat, index)
        if not c or len(self.riots[index]) < self.again or c["size"] < self.size or left(seat) < 15 or TEMPLE not in c["can_build"]["improvements"]:
            return
        b = c["building"] or {}
        if b.get("improvement") != TEMPLE:
            if "unit_type" in b and (c["shield_box"] or 0) > 10 or len(infantry(board(seat), at(c))) < 1:
                return
            with seat.because(f"{c['name']} riots again and again: a temple."):
                if not seat.act("build", city=index, improvement=TEMPLE).get("ok"):
                    return
        self.buy(seat, index, f"{c['name']} riots again and again: a temple.")


FIX = CalmCities
