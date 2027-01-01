"""Measure conditions in stock seat recordings, without issuing new player orders."""
import argparse
from collections import Counter
import json
from pathlib import Path

from seat import replay


def snapshot(seat):
    """What can the player actually hold and produce now?"""
    state = seat.state
    cities = {}
    sentries = Counter()
    types = Counter()
    for u in state["units"]:
        kind = seat.kinds[u["type"]]
        types[u["name"]] += 1
        if kind["domain"] == 0 and kind["defense"] > 0:
            sentries[u["x"], u["y"]] += 1
    for c in state["cities"]:
        p = (c["x"], c["y"])
        cities[f"{p[0]},{p[1]}"] = {
            "name": c["name"], "guards": sentries[p], "size": c["size"],
            "disorder": c["disorder"], "food": c["food"], "shields": c["shields"],
            "production": (c.get("building") or {}).get("name"),
            "funded": bool(c["required"] and c["shield_box"] >= c["required"]),
            "nearby": sum(seat.apart(p, (u["x"], u["y"])) <= 2 for u in state["seen_units"]),
        }
    return dict(turn=state["turn"], gold=state["civ"]["gold"], units=dict(types), cities=cities)


def compare(rows, turn, required):
    """Count all inputs and report unknown outcomes separately from failures."""
    if not required:
        raise ValueError("specify at least one city coordinate")
    counts = dict(records=0, missing=0, passed=0, failed=0)
    losses = Counter()
    seen = set()
    for row in rows:
        key = (row["scenario"], row["civ"], row["difficulty"], row["barbarians"], row["seed"])
        if key in seen:
            raise ValueError(f"duplicate recording: {key}")
        seen.add(key)
        counts["records"] += 1
        checkpoints = row["checkpoints"]
        point = checkpoints.get(str(turn), checkpoints.get(turn))
        if point is None:
            counts["missing"] += 1
            continue
        absent = set(required) - point["cities"].keys()
        losses.update(absent)
        counts["failed" if absent else "passed"] += 1
    return dict(**counts, absent_by_city=dict(losses))


def measure(path, turns, anyway=False):
    record = json.loads(Path(path).read_text())
    points, seen = {}, []
    active = None

    def observe(seat, order=None, result=None):
        nonlocal active
        active = seat
        if seat.over:
            return
        t = seat.state["turn"]
        if not seen or seen[-1] != t:
            seen.append(t)
            if t in turns:
                points[t] = snapshot(seat)

    try:
        s = replay(path, show=observe, initial=observe, anyway=anyway)
        return dict(seed=record["seed"], scenario=record["scenario"], civ=record["civ"],
                    difficulty=s.hello["difficulty"], barbarians=s.hello["barbarian_level"],
                    engine=s.hello["commit"], board_verified=bool(record.get("board")),
                    end=s.over, checkpoints=points, missing=sorted(set(turns)-points.keys()))
    finally:
        if active:
            active.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("records", nargs="+")
    parser.add_argument("--turns", default="5,10,20,40,60,90,120,140")
    parser.add_argument("--require", nargs="+", help="city coordinates X,Y to hold together")
    parser.add_argument("--anyway", action="store_true", help="also with another edition of the scenario than the records'")
    args = parser.parse_args()
    turns = list(map(int, args.turns.split(",")))
    rows = []
    for path in args.records:
        row = measure(path, turns, args.anyway)
        if args.require:
            rows.append(row)
        else:
            print(json.dumps(row), flush=True)
    if args.require:
        print(json.dumps({t: compare(rows, t, args.require) for t in turns}))
