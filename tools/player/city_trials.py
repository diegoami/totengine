"""Compare city-care changes from identical stock-seat orders at a fixed turn."""

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from city_care import CityCare, FIXES, cities, food_box, infantry
from seat import Seat, replay
from tactics import View, at


def point(text):
    x, y = map(int, text.split(","))
    return x, y


def state_digest(seat):
    return hashlib.sha256(json.dumps(seat.look(), sort_keys=True).encode()).hexdigest()


def snapshot(seat, watch):
    owned = {at(c): c for c in cities(seat).values()}
    view = View(seat)
    totals = {
        "turn": seat.state["turn"], "cities": len(owned), "units": len(view.units),
        "gold": seat.state["civ"]["gold"],
        "objectives": sum(points for place, points in view.points.items() if place in owned),
        "disorder": sum(bool(c["disorder"]) for c in owned.values()),
        "food_debt": sum(food_box(c) is not None and food_box(c) < 0 for c in owned.values()),
        "shield_deficit": sum(c["shields"] is not None and c["shields"] < 0 for c in owned.values()),
    }
    totals["watched"] = {}
    for place in watch:
        city = owned.get(place)
        totals["watched"][f"{place[0]},{place[1]}"] = None if city is None else {
            "name": city["name"], "size": city["size"], "food": city["food"],
            "food_box": food_box(city), "disorder": city["disorder"],
            "shields": city["shields"], "walls": view.walled(place), "infantry": len(infantry(view, place)),
        }
    return totals


def identities(seat):
    return ({u["id"] for u in seat.state["units"]}, {at(c) for c in seat.state["cities"]})


def branch(path, original, digest, until, fixes, watch, settings, orders_dir, care=None):
    opened = []
    try:
        seat = replay(path, initial=opened.append)
        if seat.over or seat.state["turn"] >= until:
            raise ValueError("An unfinished checkpoint earlier than --until is required")
        if any(seat.recorded().get(k) != original.get(k) for k in (
                "commit", "difficulty", "barbarian_level", "corrections", "policy")):
            raise ValueError("The replay engine or settings differ from the checkpoint")
        if seat.orders != original["orders"]:
            raise ValueError("Replayed orders differ from the checkpoint")
        start = state_digest(seat)
        if digest and digest != start:
            raise ValueError("Replayed state differs from the checkpoint")
        # Replay provides recorded answers. Both continuations now use the
        # stock defaults, so diplomacy and research follow the same method.
        seat.on_question = Seat.on_question.__get__(seat)
        care = care or CityCare(fixes=fixes, **settings)
        first = len(seat.orders)
        daily = [snapshot(seat, watch)]
        while not seat.over and seat.state["turn"] < until:
            units, towns = identities(seat)
            care.apply(seat)
            result = seat.end_turn()
            if not seat.over and not result.get("ok"):
                raise ValueError(result.get("error") or "End turn failed")
            if not seat.over:
                remaining, held = identities(seat)
                daily.append({**snapshot(seat, watch), "units_gone": len(units - remaining),
                              "cities_lost": sorted(towns - held)})
        name = "+".join(fixes) or "control"
        if orders_dir is not None:
            with (orders_dir / f"{name}.orders").open("x") as output:
                json.dump(seat.recorded(), output)
        actions = Counter(order["action"] for order in seat.orders[first:] if "action" in order)
        return {"fixes": fixes, "start_digest": start, "daily": daily,
                "orders": dict(actions), "terminal": seat.over}
    finally:
        if opened:
            opened[0].close()


def look_at(path, until, uses, jobs=2):
    """A quick look for `try_fixes.py`: from this position each fix of the library alone, beside a side that only ends its turns."""
    from fixes import Kit, parsed
    data = json.loads(Path(path).read_text())
    original = data.get("game", data)
    kits = [[], *([use] for use in uses)]
    with TemporaryDirectory() as temp:
        start = Path(temp) / "start.orders"
        start.write_text(json.dumps(original))

        def run(use):
            kit = Kit(use)
            return branch(start, original, data.get("visible_sha256"), until, tuple(n for n, _ in parsed(use)), [], {}, None, kit), kit.report()
        with ThreadPoolExecutor(jobs) as pool:
            arms = list(pool.map(run, kits))
    if len({arm["start_digest"] for arm, _ in arms}) > 1:
        raise ValueError("Trial arms started from different positions")
    print("| With | Points | Towns | Units | Gold | Units gone | Town-turns in disorder | Gold paid by the fix |\n| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")
    for use, (arm, report) in zip(kits, arms):
        days, end = arm["daily"], arm["daily"][-1]
        print(f"| {' + '.join(n for n, _ in parsed(use)) or 'nothing'} | {end['objectives']} | {end['cities']} | {end['units']} | {end['gold']} | "
              f"{sum(d.get('units_gone', 0) for d in days)} | {sum(d['disorder'] for d in days)} | {sum(r['gold'] for r in report.values())} |")
    print("One position, one game each: a look at what a fix does, and no measure of what it is worth.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkpoint", type=Path, help="stock .orders or a walkthrough practice JSON checkpoint")
    parser.add_argument("--until", type=int, required=True, help="absolute end turn of both arms")
    parser.add_argument("--try", dest="fixes", nargs="+", choices=FIXES, required=True)
    parser.add_argument("--watch", action="append", type=point, default=[])
    parser.add_argument("--defend", action="append", type=point, default=[])
    parser.add_argument("--food-rows", type=int)
    parser.add_argument("--slow-growth", action="store_true")
    parser.add_argument("--growth-city", action="append", type=point, help="limit preventive growth edits to this place")
    parser.add_argument("--guards", type=int, default=3)
    parser.add_argument("--money", type=int, default=50)
    parser.add_argument("--support-at-zero", action="store_true", help="also rebalance from towns with zero net shields")
    parser.add_argument("--orders-dir", type=Path)
    args = parser.parse_args()
    if args.slow_growth and not args.food_rows:
        parser.error("--slow-growth needs the scenario's --food-rows")
    if args.orders_dir:
        args.orders_dir.mkdir(parents=True, exist_ok=True)

    data = json.loads(args.checkpoint.read_text())
    game = data.get("game", data)
    for key in ("commit", "difficulty", "barbarian_level", "policy"):
        if key not in game:
            parser.error(f"checkpoint does not pin {key}")
    pinned = {key: game[key] for key in ("commit", "difficulty", "barbarian_level", "policy")}

    def run(fixes):
        return branch(path, game, data.get("visible_sha256"), args.until, fixes, watch, settings, args.orders_dir)

    watch = sorted(set(args.watch) | set(args.defend))
    settings = dict(defend=args.defend, guards=args.guards, money=args.money, support_at_zero=args.support_at_zero, food_rows=args.food_rows,
                    slow_growth=args.slow_growth, growth_cities=args.growth_city)
    fixes = tuple(dict.fromkeys(args.fixes))
    with TemporaryDirectory() as temp:
        path = Path(temp) / "start.orders"
        path.write_text(json.dumps(game))
        with ThreadPoolExecutor(2) as pool:
            control, treatment = pool.map(run, ((), fixes))
    if control["start_digest"] != treatment["start_digest"]:
        raise ValueError("Trial arms started from different positions")
    print(json.dumps({**pinned, "scenario": game["scenario"], "civ": game["civ"], "seed": game["seed"],
                      "until": args.until, "settings": settings, "control": control, "treatment": treatment}, indent=2))


if __name__ == "__main__":
    main()
