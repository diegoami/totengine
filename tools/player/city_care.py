"""Optional city orders for custom players using the stock seat protocol."""

from collections import defaultdict

from skills import LAND
from tactics import View, at

FIXES = ("garrisons", "support", "citizens")


def cities(seat):
    return {c["index"]: c for c in seat.state["cities"]}


def rehome_stationed(seat, spare=1, *, at_zero=False):
    """Shift support to a unit's current town when it can absorb a paid shield."""
    seat.look()
    for unit in sorted(seat.state["units"], key=lambda u: u["index"]):
        kind = seat.kinds[unit["type"]]
        if kind["role"] >= 5 or unit.get("home_city") is None:
            continue  # settlers also change food obligations
        owned = cities(seat)
        source = owned.get(unit["home_city"])
        target = next((c for c in owned.values() if at(c) == at(unit)), None)
        if not source or not target or source == target:
            continue
        if (source["shields"] is None or source["shields"] >= int(at_zero) or not source["support"]
                or target["shields"] is None or target["shields"] < spare + 1 or target["disorder"]):
            continue
        with seat.because(f"{target['name']} can share support for this unit already there."):
            result = seat.act("home_city", unit=unit["index"])
        if result.get("ok"):
            seat.look()  # home city changes affect two budgets, only one unit was returned


def food_box(city):
    food = city.get("food_box")
    return food - 65536 if food is not None and food >= 32768 else food


def attempt_entertainer(seat, city, square):
    """Try one worker edit and keep it only with a safe food and shield preview."""
    why = f"Give {city['name']} a happiness margin before its next city phase."
    with seat.because(why):
        result = seat.act("work", city=city["index"], square=square)
    if not result.get("ok"):
        return False
    seat.look()
    after = cities(seat)[city["index"]]
    better = (after["happy"] - after["unhappy"] > city["happy"] - city["unhappy"]
              and not after["disorder"])
    if better and after["food"] >= 0 and after["shields"] >= 0:
        return True
    with seat.because("Restore the worker assignment after checking food and shields."):
        # A normal toggle only changes the selected square. If the engine also
        # reconciled assignments (e.g. just after capture), restore by set difference.
        original = set(city["worked"])
        adjusted = set(after["worked"])
        for tile in sorted(adjusted - original) + sorted(original - adjusted):
            if tile != 20:
                seat.act("work", city=city["index"], square=tile)
        seat.look()
        restored = cities(seat)[city["index"]]
    keys = ("specialists", "food_box", "food", "shields", "happy", "unhappy", "disorder")
    if set(restored["worked"]) != original or any(restored[k] != city[k] for k in keys):
        raise RuntimeError(f"Review {city['name']}: worker assignment did not restore after the trial")
    return False


def manage_citizens(seat, *, food_rows=None, slow_growth=False, growth_cities=None):
    """Use local entertainers for riots or risky growth; preserve food and shield output.

    A full box is already eligible for growth. Slowing surplus only helps while
    the box is below its threshold. Pass the campaign's actual food-box rows.
    """
    seat.look()
    for index in sorted(cities(seat)):
        city = cities(seat)[index]
        if any(city.get(key) is None for key in ("food", "shields", "happy", "unhappy")):
            continue
        # Keep the specialist roles assigned by the caller. Trials here can be
        # restored on cities with no specialists or with entertainers only.
        if any(role != 1 for role in city.get("specialists", [])):
            continue
        stores = food_box(city)
        risk = ((growth_cities is None or at(city) in growth_cities)
                and food_rows is not None and stores is not None and stores >= 0
                and city["happy"] <= city["unhappy"]
                and stores + 2 * max(city["food"], 0) >= (city["size"] + 1) * food_rows)
        if not city["disorder"] and not (slow_growth and risk):
            continue
        for square in sorted(set(city["worked"]) - {20}):
            if attempt_entertainer(seat, city, square):
                break


def infantry(view, place):
    return [u for u in view.ours[place] if view.defender(view.kind(u)) and view.kind(u)["defense"] >= 2]


def dearest_step(view):
    grounds = [t for rows in view.hello.get("terrain_of_maps") or [view.hello["terrain"]] for t in rows]
    return max((t["move_cost"] or 1 for t in grounds), default=1) * view.parts


def nearby_costs(view, place):
    """Can this unit be at the place today at all? One bounded search from the place answers for all units of a kind, where a
    search for each unit took nearly all the time of a large empire. It only leaves out what the route search refuses anyway."""
    fields, over = {}, dearest_step(view)
    most = max((u["moves_left"] for u in view.units), default=0) + over

    def near(unit, source):
        flags = (view.kind(unit)["flags"] or 0) & 0x202
        if flags not in fields:
            fields[flags] = view.field(LAND, place, flags, budget=most, reverse=True)[0]
        return fields[flags].get(source, most + 1) <= unit["moves_left"] + over
    return near


def approached(view, place):
    """Is a seen hostile land unit within one of its turns of the place, by the prices of `View.danger`?"""
    kept = view.__dict__.setdefault("_approached", {})
    if place not in kept:
        kept[place] = comes_near(view, place)
    return kept[place]


def comes_near(view, place):
    if place not in view.squares:
        return False
    fields = {}
    for u in view.hostiles:
        kind = view.kind(u)
        if kind["domain"] != LAND or not kind["move"] or at(u)[1] // 1024 != place[1] // 1024:
            continue
        flags = (kind["flags"] or 0) & 0x200
        if flags not in fields:
            most = max(view.kind(h)["move"] or 0 for h in view.hostiles if view.kind(h)["domain"] == LAND)
            fields[flags] = view.field(LAND, place, flags, budget=most, reverse=True, passage=True)[0]
        if fields[flags].get(at(u), kind["move"] + 1) <= kind["move"]:
            return True
    return False


def reinforce(seat, place, floors, wanted):
    """Move spare infantry that can reach the target on this turn by a visible safe route."""
    view = View(seat)
    routes = []
    near = nearby_costs(view, place)
    for source in sorted(view.home):
        if source == place or len(infantry(view, source)) <= floors[source]:
            continue
        for unit in infantry(view, source):
            if unit["moves_left"] <= 0 or not near(unit, source):
                continue
            route = view.path(unit, place, careful=True)
            if (route and route["turns_estimate"] == 0 and not route["contact"]
                    and all(step in view.home for step in route["exposed_steps"])):
                routes.append((route["fragments"], -view.shield(unit), unit["index"], source, route["steps"][1:]))
    for _, _, index, source, steps in sorted(routes):
        view = View(seat)
        if len(infantry(view, place)) >= wanted:
            break
        if len(infantry(view, source)) <= floors[source]:
            continue
        with seat.because(f"Reinforce {view.home[place]['name']} from a town with spare infantry."):
            for step in steps:
                if not seat.act("move", unit=index, to=list(step)).get("ok"):
                    break  # the engine may see zones or treaties that a route estimate misses
        seat.look()


def prepare_defense(seat, city, *, infantry_needed, money, best=False):
    """Fund a guard first in an empty town, then consider walls and more infantry. `best`: the strongest in defence, not the cheapest."""
    view = View(seat)
    ready = infantry(view, at(city))
    available = city["can_build"]
    walls = next((i["id"] for i in view.hello["improvements"] if i["id"] == 8), None)
    infantry_types = [i for i in available["units"]
                      if view.defender(view.kinds[i]) and view.kinds[i]["defense"] >= 2]
    if ready and len(ready) >= infantry_needed and walls not in available["improvements"]:
        return
    build = city.get("building") or {}
    if ready and walls in available["improvements"] and (
            len(ready) >= (min(2, infantry_needed) if best else infantry_needed) or build.get("improvement") == walls):
        item = {"improvement": walls}
    elif build.get("unit_type") in infantry_types and not best:
        item = {"unit_type": build["unit_type"]}
    elif len(ready) < infantry_needed and infantry_types:
        hold = lambda i: view.kinds[i]["defense"] * view.kinds[i]["hp"]
        unit = min(infantry_types, key=lambda i: (-hold(i) if best else 0, view.kinds[i]["cost"], -view.kinds[i]["defense"], i))
        item = {"unit_type": unit}
    else:
        return
    with seat.because(f"Prepare the garrison and fortifications of {city['name']}."):
        if any(build.get(k) != v for k, v in item.items()):
            if not seat.act("build", city=city["index"], **item).get("ok"):
                return
            seat.look()
            city = cities(seat)[city["index"]]
        price = city.get("price")
        if price is not None and seat.state["civ"]["gold"] - price >= money:
            seat.act("buy", city=city["index"])
            seat.look()


class CityCare:
    """Apply named checks after combat, before the player's end-turn order."""

    def __init__(self, *, fixes=FIXES, defend=(), guards=3, money=50, spare=1, support_at_zero=False,
                 food_rows=None, slow_growth=False, growth_cities=None):
        if set(fixes) - set(FIXES):
            raise ValueError(f"Choose improvements from {FIXES}")
        if guards < 1 or money < 0 or spare < 1 or (food_rows is not None and food_rows < 1):
            raise ValueError("Invalid city care limits")
        self.fixes, self.defend = frozenset(fixes), frozenset(defend)
        self.guards, self.money, self.spare = guards, money, spare
        self.support_at_zero = support_at_zero
        self.food_rows, self.slow_growth = food_rows, slow_growth
        self.growth_cities = None if growth_cities is None else frozenset(growth_cities)
        self.held, self.recent = None, {}

    def apply(self, seat, *, captured=()):
        """Pass captures made this turn when the player knows them explicitly."""
        if seat.over:
            return
        seat.look()
        view = View(seat)
        now = seat.state["turn"]
        held = {place: c["id"] for place, c in view.home.items()}
        if self.held is not None:
            self.recent.update({place: now for place, ident in held.items() if self.held.get(place) != ident})
        self.recent.update((place, now) for place in captured if place in held)
        self.held = held
        self.recent = {place: turn for place, turn in self.recent.items() if place in held and now - turn < 5}
        if "garrisons" in self.fixes:
            self.guard_cities(seat, view)
        if "support" in self.fixes:
            rehome_stationed(seat, self.spare, at_zero=self.support_at_zero)
        if "citizens" in self.fixes:
            manage_citizens(seat, food_rows=self.food_rows, slow_growth=self.slow_growth, growth_cities=self.growth_cities)

    def guard_cities(self, seat, view):
        priorities = set(view.home) & (self.defend | self.recent.keys())
        floors = defaultdict(lambda: 1)
        # Keep two infantry in a scoring town, or where a seen land unit can
        # approach on the next turn. Sea and weather contacts are not infantry.
        for place in view.home:
            approaching = approached(view, place)
            if approaching or place in view.points:
                floors[place] = 2
            if approaching:
                priorities.add(place)
        for place in priorities:
            floors[place] = max(floors[place], self.guards if place in self.defend else 3)
        for place in sorted(priorities, key=lambda p: (p not in self.defend, p not in self.recent, p)):
            reinforce(seat, place, floors, floors[place])
            view = View(seat)
            for unit in infantry(view, place):
                if unit["moves_left"] > 0 and unit["orders"] not in (1, 2):
                    with seat.because(f"Fortify the garrison of {view.home[place]['name']}."):
                        seat.act("fortify", unit=unit["index"])
            seat.look()
            view = View(seat)
            prepare_defense(seat, view.home[place], infantry_needed=floors[place], money=self.money)
