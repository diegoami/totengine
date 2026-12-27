#!/usr/bin/env python3
"""Adds up what the example `bot_audit` counted: a table a line-up, a line a civ or one for all.

    python3 tools/bot_audit.py FILE... [--by-civ]

Shares are of the thing named: cities lost of cities lost, attacks of attacks, turns of army turns.
"""
import argparse
import collections
import json
from pathlib import Path

# The heading, the count above and the count below (None: a mean a game).
COLUMNS = [
    ("200 orders", "turns_at_cap", "turns"),
    ("cities lost", "cities_lost", None),
    ("empty", "cities_lost_empty", "cities_lost"),
    ("one guard", "cities_lost_one_guard", "cities_lost"),
    ("held by <=1", ("city_turns_empty", "city_turns_one_guard"), "city_turns"),
    ("attacks", "attacks", None),
    ("won", "attacks_won", "attacks"),
    ("bad odds", "attacks_at_bad_odds", "attacks"),
    ("steps back", "steps_back", "steps"),
    ("ships' back", "steps_back_ship", "steps_ship"),
    ("back into a city", "steps_back_into_city", "steps_into_city"),
    ("idle 10+", "army_turns_idle", "army_turns"),
    ("built", "army_built", None),
    ("never moved", "army_built_never_moved", "army_built"),
    ("ships laden", "ship_turns_with_cargo", "ship_turns"),
    ("in reach", "objectives_in_reach", None),
    ("never attacked", "objectives_in_reach_never_attacked", "objectives_in_reach"),
    ("gold", "gold_at_end", None),
]


def total(rows, names):
    names = (names,) if isinstance(names, str) else names
    return sum(r.get(n, 0) for r in rows for n in names)


def cell(rows, above, below):
    if below is None:
        return f"{total(rows, above) / len(rows):.1f}"
    base = total(rows, below)
    return f"{100 * total(rows, above) / base:.0f} %" if base else "-"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("files", nargs="+")
    p.add_argument("--by-civ", action="store_true")
    args = p.parse_args()
    print("| Games | " + " | ".join(c[0] for c in COLUMNS) + " |")
    print("| --- |" + " ---: |" * len(COLUMNS))
    for path in args.files:
        groups = collections.defaultdict(list)
        for line in Path(path).read_text().splitlines():
            row = json.loads(line)
            if row.get("turns") or row.get("cities_lost"):
                groups[row["civ"] if args.by_civ else 0].append(row)
        for civ, rows in sorted(groups.items()):
            name = Path(path).stem + (f", {civ}" if civ else "")
            print(f"| {name} | " + " | ".join(cell(rows, a, b) for _, a, b in COLUMNS) + " |")


if __name__ == "__main__":
    main()
