"""Audit recorded orders, optionally observing a fresh stock replay. See docs/play/campaign-tools/diagnostics.md."""
import argparse
from collections import Counter, defaultdict
import json

from seat import replay
from skills import LAND


def xy(row):
    return row["x"], row["y"]


def coordinate(value):
    x, y = value.split(",")
    return int(x), int(y)


def slot_trails(orders, start, point):
    """What orders mention each slot after it was first directed to this destination?"""
    trails = {}
    turn = start
    for order in orders:
        action = order.get("action")
        if action == "end_turn":
            turn += 1
        if "unit" not in order:
            continue
        slot = order["unit"]
        if action in ("move", "goto") and tuple(order["to"]) == point:
            trails.setdefault(slot, [])
        if slot in trails:
            trails[slot].append(dict(turn=turn, action=action, to=order.get("to")))
    return trails


def requests(orders, points, start):
    """Orders alone carry destinations and slot numbers, never evidence of arrival."""
    destinations = defaultdict(list)
    last = {}
    turn = start
    for order in orders:
        action = order.get("action")
        if action == "end_turn":
            turn += 1
        if action in ("move", "goto"):
            slot, point = order["unit"], tuple(order["to"])
            repeated = last.get(slot) == (action, point)
            destinations[point].append((turn, slot, action, repeated))
            last[slot] = action, point

    def summary(point):
        events = destinations[point]
        by_turn = defaultdict(set)
        for t, i, _, _ in events:
            by_turn[t].add(i)
        return dict(to=point, orders=len(events), actions=Counter(e[2] for e in events),
                    slots=sorted({e[1] for e in events}), repeats=sum(e[3] for e in events),
                    first=events[0][0] if events else None, last=events[-1][0] if events else None,
                    max_slots_one_turn=max(map(len, by_turn.values()), default=0))

    return [summary(p) for p in points or sorted(destinations, key=lambda p: -len(destinations[p]))]


class Trace:
    """Replay observer. Keep copies of coordinates because Seat.apply mutates the state."""
    def __init__(self, points):
        self.points = points
        self.enrol_by_destination = True
        self.positions, self.names, self.cities = {}, {}, {}
        self.ids = {}
        self.generations = Counter()
        self.cohort = {}
        self.events, self.samples = [], []
        self.messages = 0
        self.player = None

    def initial(self, player):
        self.player = player
        self.start = player.state["turn"]
        self.objectives = {xy(c) for c in player.hello["scenario"]["objectives"]}
        self.observe(player, {}, {})

    def event(self, kind, **data):
        self.events.append(dict(turn=self.turn, event=kind, **data))

    def assign(self, slot, target):
        """Optional explicit mission notice from a diagnostic program. No orders are issued."""
        name, origin = self.names[slot], self.positions[slot]
        self.event("assignment", unit=name, to=target, at=origin)
        self.track(name, origin)

    def track(self, name, origin):
        if name not in self.cohort:
            self.cohort[name] = dict(start=self.turn, origin=origin, departed=None, arrivals=[],
                                     last=origin, missing=None)

    def observe(self, player, order, result):
        state = player.state
        initial = not result
        action = result.get("action")
        self.turn = state["turn"]
        for message in player.messages[self.messages:]:
            if message.get("section") == "ATTACKED":
                self.event("attacked", at=xy(message), by=message["civ"], lost=message["lost"])
            if message.get("section") == "CITY" and message.get("text", "").endswith(" built a unit"):
                self.event("production", notice=message["text"])
        self.messages = len(player.messages)
        if player.over:
            return  # the previous turn's state is not the final board
        gold = state["civ"]["gold"]
        if not initial and action != "end_turn" and self.gold != gold:
            self.event("treasury", action=action, city=order.get("city"), delta=gold - self.gold)
        self.gold = gold
        units = {u["index"]: u for u in state["units"]}
        positions = {i: xy(u) for i, u in units.items()}
        ids = {i: u.get("id") for i, u in units.items()}
        replaced = {i for i in ids.keys() & self.ids.keys() if ids[i] != self.ids[i]}
        self.ids = ids
        if action in ("move", "goto"):
            i, target = order["unit"], tuple(order["to"])
            name, before, after = self.names[i], self.positions[i], None if i in replaced else positions.get(i)
            if self.enrol_by_destination and self.points and target == self.points[0]:
                self.track(name, before)
            self.event(action, unit=name, origin=before, to=target, observed=after, won=result.get("won"),
                       distance_delta=player.apart(after, target) - player.apart(before, target)
                       if after is not None and before[1] // 1024 == after[1] // 1024 == target[1] // 1024 else None)
        for i in sorted((self.positions.keys() - positions.keys()) | replaced):
            name = self.names.pop(i)
            self.event("disappeared", unit=name, last=self.positions[i], following=action)
            if name in self.cohort:
                self.cohort[name]["missing"] = self.turn
        for i in sorted((positions.keys() - self.positions.keys()) | replaced):
            self.generations[i] += 1
            self.names[i] = f"{i}.{self.generations[i]}" if ids[i] is None else f"{i}:{ids[i]}"
            if not initial:
                self.event("appeared", unit=self.names[i], at=positions[i], type=units[i]["type"])
        for i, p in positions.items():
            name = self.names[i]
            if name not in self.cohort:
                continue
            row = self.cohort[name]
            if p != row["last"]:
                self.event("relocated", unit=name, at=p)
                row["last"] = p
                if row["departed"] is None:
                    row["departed"] = self.turn
            if p in self.points and not any(a["at"] == p for a in row["arrivals"]):
                row["arrivals"].append(dict(at=p, turn=self.turn, elapsed=self.turn - row["start"]))
        cities = {xy(c): c["name"] for c in state["cities"]}
        if not initial:
            for p in sorted(cities.keys() ^ self.cities.keys()):
                self.event("gained" if p in cities else "lost", at=p, city=(cities | self.cities)[p],
                           objective=p in self.objectives)
        self.positions, self.cities = positions, cities
        if initial or action == "end_turn":
            self.sample(player, units)

    def sample(self, player, units):
        guards = Counter()
        stacks = Counter()
        contacts = {xy(u) for u in player.state["seen_units"]}
        adjacent = set()
        for i, p in self.positions.items():
            k = player.kinds[units[i]["type"]]
            if k["domain"] == LAND and k["role"] in (0, 1) and (k["defense"] or 0) > 0:
                guards[p] += 1
            if self.names[i] in self.cohort:
                stacks[p] += 1
                if any(q in contacts for q in player.around(p)):
                    adjacent.add(p)
        self.samples.append(dict(turn=self.turn, units=len(units), gold=self.gold,
                                 held=sorted(self.objectives.intersection(self.cities)),
                                 garrisons=[dict(at=p, guards=guards[p]) for p in sorted(self.cities)],
                                 cohort=[dict(at=p, count=n, guards=guards[p], foreign_adjacent=p in adjacent)
                                         for p, n in sorted(stacks.items())]))

    def report(self, game):
        seat = self.player
        return dict(start=self.start, difficulty=seat.hello["difficulty"],
                    barbarian_level=seat.hello["barbarian_level"], engine=seat.hello.get("commit"),
                    board_verified=bool(game.get("board")) and (seat.over or {}).get("board") == game["board"],
                    events=self.events, samples=self.samples, indicators=indicators(self.events, self.samples),
                    cohort=self.cohort, counts=Counter(e["event"] for e in self.events))


def indicators(events, samples):
    """Count observable outcomes. A stationary goto need not indicate a blocked route."""
    stationary = Counter()
    losses = 0
    spending = Counter()
    attacks = Counter()
    for e in events:
        if e["event"] == "goto" and e["observed"] == e["origin"]:
            stationary[e["unit"], e["origin"], e["to"]] += 1
        if e["event"] == "attacked":
            losses += len(e["lost"])
        if e["event"] == "treasury" and e["delta"] < 0:
            spending[e["action"]] -= e["delta"]
        if e.get("won") is not None:
            attacks["won" if e["won"] else "lost"] += 1
    return dict(stationary_gotos=sum(stationary.values()),
                repeated_stationary=[dict(unit=i, origin=p, to=q, count=n)
                                     for (i, p, q), n in stationary.most_common() if n > 1],
                reported_defensive_losses=losses, attacks=attacks, treasury_decreases=spending,
                unguarded_city_turns=sum(g["guards"] == 0 for s in samples for g in s["garrisons"]),
                peak_cohort_stack=max((c["count"] for s in samples for c in s["cohort"]), default=0))


def analyse(path, points=(), start=None, observe=False, anyway=False):
    with open(path) as f:
        game = json.load(f)
    data = {k: game.get(k) for k in ("scenario", "seed", "commit", "difficulty", "barbarian_level", "board")}
    if observe:
        if any(o.get("action") in ("save", "load", "state") for o in game["orders"]):
            raise ValueError("only stock play records are supported")
        trace = Trace(points)
        try:
            replay(path, trace.observe, initial=trace.initial, anyway=anyway)
            data["replay"] = trace.report(game)
            start = trace.start
        finally:
            if trace.player:
                trace.player.close()
    if points:
        data["slot_trails"] = slot_trails(game["orders"], start or 0, points[0])
    data["clock"] = "turn" if start is not None else "end_turn count"
    data["requests"] = requests(game["orders"], points, start or 0)
    return data


def human(data):
    levels = data.get("replay", data)
    yield (f"Seed {data['seed']}  difficulty {levels['difficulty']}  barbarians {levels['barbarian_level']}"
           f"  clock: {data['clock']}")
    yield "Destination  orders  slots  repeats  peak slots/turn  first..last  (requests only)"
    for row in data["requests"][:15]:
        yield (f"{str(row['to']):12} {row['orders']:6} {len(row['slots']):6} {row['repeats']:8}"
               f" {row['max_slots_one_turn']:16}  {row['first']}..{row['last']}")
    if len(data["requests"]) > 15:
        yield "Showing 15 destinations. Use --json for all."
    if "replay" not in data:
        yield "No state observations. Use --replay to measure movement."
        return
    r = data["replay"]
    yield f"Board verified: {r['board_verified']}. Events: {dict(r['counts'])}"
    summary = r["indicators"]
    yield (f"Stationary gotos {summary['stationary_gotos']}, reported defensive losses "
           f"{summary['reported_defensive_losses']}, unguarded city turns {summary['unguarded_city_turns']}.")
    cohort = list(r["cohort"].values())
    if cohort:
        yield (f"First destination cohort: {len(cohort)} tracked, "
               f"{sum(u['departed'] is not None for u in cohort)} changed position, "
               f"{sum(u['missing'] is not None for u in cohort)} disappeared.")
        for row in data["requests"]:
            n = sum(any(a["at"] == row["to"] for a in u["arrivals"]) for u in cohort)
            yield f"{row['to']} observed there: {n}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("record")
    parser.add_argument("points", type=coordinate, nargs="*", metavar="X,Y")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--start", type=int, help="known initial turn for offline records")
    mode.add_argument("--replay", action="store_true", help="observe a fresh stock replay")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--anyway", action="store_true", help="replay also with another edition of the scenario than the record's")
    args = parser.parse_args()
    data = analyse(args.record, args.points, args.start, args.replay, args.anyway)
    print(json.dumps(data) if args.json else "\n".join(human(data)))


if __name__ == "__main__":
    main()
