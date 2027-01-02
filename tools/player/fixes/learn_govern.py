from fixes import Fix
from fixes.land import number, player

ANARCHY, DESPOTISM, MONARCHY, COMMUNISM, FUNDAMENTALISM, REPUBLIC, DEMOCRACY = range(7)
ORDER = ("Monarchy", "Pottery", "Writing", "Trade", "Mysticism", "Philosophy", "Republic", "Monotheism", "Astronomy", "University", "Construction", "Invention", "Sanitation", "Theory of Gravity", "Navigation",
         "Railroad", "Gunpowder", "Corporation", "Electronics", "Conscription", "Refining", "Computers", "Superconductor", "Plastics", "Space Flight", "Labor Union")


class LearnGovern(Fix):
    name = "learn_govern"
    symptom = "Despotism for ever, and no Library before turn 250"
    does = ("Sets the goals of research one after another (`order`), makes a revolution for the first government of `rule` that is known, and looks each turn for the most science that the upkeep "
            "and the calm of the towns allow, with `save` gold a turn to spare. Republic and Democracy only from turn `free` on, when the land is settled and has roads.")
    numbers = {"order": ORDER, "rule": (REPUBLIC, MONARCHY), "free": 150, "save": 2, "riot": 7}
    costs = "Two turns of anarchy for each change."
    harm = "A scenario whose government is part of the plan."

    def __init__(self, **numbers):
        super().__init__(**numbers)
        self.goal, self.changed = None, -99

    def goals(self, seat):
        names = {a["name"]: a["id"] for a in (seat.hello.get("advances") or [])}
        have = set((seat.state["civ"].get("advances") or []))
        return [names[n] for n in self.order if n in names and names[n] not in have]

    def apply(self, seat):
        seat = player(seat)
        goals = self.goals(seat)
        if goals and self.goal != goals[0]:
            with seat.because("The next step of the plan for research."):
                seat.act("research_goal", advance=goals[0])
            self.goal = goals[0]
        self.revolt(seat)
        self.rates(seat)
        self.soothe(seat)

    KNOWN = {MONARCHY: 54, COMMUNISM: 15, FUNDAMENTALISM: 31, REPUBLIC: 71, DEMOCRACY: 21}

    def best(self, seat):
        have = set((seat.state["civ"].get("advances") or []))
        early = seat.state["turn"] < self.free
        return next((g for g in self.rule if self.KNOWN[g] in have and not (early and g in (REPUBLIC, DEMOCRACY))), None)

    def revolt(self, seat):
        now, best = seat.state["civ"]["government"], self.best(seat)
        if best is None or now in (ANARCHY, best) or now in self.rule and self.rule.index(now) < self.rule.index(best):
            return
        if seat.state["turn"] - self.changed < 15 or not seat.state["cities"]:
            return
        self.changed = seat.state["turn"]
        with seat.because("Another government feeds and teaches the towns better."):
            seat.act("revolution")
        seat.look()

    def standing(self, seat):
        cities = seat.state["cities"]
        gold = sum(number(c, "tax") - number(c, "upkeep") for c in cities)
        return gold, sum(bool(c["disorder"]) for c in cities), sum(number(c, "science") for c in cities)

    def rates(self, seat):
        civ = seat.state["civ"]
        if civ["government"] == ANARCHY or not seat.state["cities"] or civ["tax"] is None:
            return
        most, spare = civ["max_rate"], max(0, civ["gold"] - 60) // 15
        least = (self.save if sum(number(c, "upkeep") for c in seat.state["cities"]) else 0) - spare

        def given(tax, science):
            if (seat.state["civ"]["tax"], seat.state["civ"]["science"]) != (tax, science):
                if not seat.act("rates", tax=tax, science=science).get("ok"):
                    return False
                seat.look()
            return True

        with seat.because("As much science as the upkeep and the calm of the towns allow."):
            best, fly = None, next((f for f in self.kit.fixes if f.name == "fly_home"), None)
            if fly and fly.ready(seat) and not fly.flying:  # there is nothing more to learn: gold hurries the parts
                for luxury in range(0, most + 1):
                    tax = min(most, 10 - luxury)
                    if given(tax, 10 - luxury - tax) and not self.standing(seat)[1]:
                        return
                return
            for luxury in range(0, min(most, 4) + 1):
                for tax in range(max(0, 10 - luxury - most), min(most, 10 - luxury) + 1):
                    if not given(tax, 10 - luxury - tax):
                        continue
                    gold, angry, science = self.standing(seat)
                    # A few towns that riot are calmed by entertainers (`soothe`); luxuries cost all of them.
                    score = (min(gold - least, 0), science - self.riot * angry, gold)
                    if best is None or score > best[0]:
                        best = (score, (tax, 10 - luxury - tax))
                    if gold >= least:
                        break   # more taxes only cost science
            if best:
                given(*best[1])

    def soothe(self, seat):
        """Where a town riots all the same, one citizen after another leaves the field and entertains; Democracy falls by a riot."""
        for _ in range(4):
            angry = [c for c in seat.state["cities"] if c["disorder"] and len(c["worked"]) > 1]
            if not angry or seat.over:
                return
            for c in angry:
                offsets = seat.hello["city_squares"]
                rows = []
                for i in c["worked"]:
                    p = (c["x"] + offsets[i][0] if seat.flat else (c["x"] + offsets[i][0]) % seat.width, c["y"] + offsets[i][1])
                    if i != 20 and p in seat.squares:
                        ground = seat.ground(p)
                        rows.append((2 * number(ground, "food") + 2 * number(ground, "shields") + (ground["trade"] or 0) + bool(seat.squares[p][5] & 0x10), i))
                if rows:
                    with seat.because(f"{c['name']} would riot."):
                        seat.act("work", city=c["index"], square=min(rows)[1])
            seat.look()

    def answer(self, seat, q):
        seat = player(seat)
        if q["ask"] == "research":
            return {"answer": q["default"]} if "default" in q else None
        if q["ask"] == "government":
            best = self.best(seat)
            return {"answer": best} if best in [o["id"] for o in q["options"]] else None
        return None

    def before(self, seat, order):
        seat = player(seat)
        return False if order["action"] in ("rates", "revolution", "research_goal") else None


FIX = LearnGovern
