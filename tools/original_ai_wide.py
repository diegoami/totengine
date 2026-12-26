#!/usr/bin/env python3
"""The wide comparison of goal row 8: many long games of `original-units-1` and `builtin-1` on the same seeds.

`run` plays `original_ai_games` (built in release mode) under the installed Original rules, seeds 1 to 32 at
difficulties 0 (Chieftain), 3 (King) and 5 (Deity), 520 rounds, both policies, and keeps every output file in DIR;
a game whose `.ok` file is there is not played again. `time` plays a sample one game at a time, both policies in
turn, for the speed comparison: run it on an idle machine. `collect` reads both folders into one JSON file with a
row for each game, and `table` prints the report's tables from that file. The rows are engine runs of this engine;
nothing of the installation is in them.
"""

import argparse
import json
import os
import re
import statistics
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

POLICIES = ("original-units-1", "builtin-1")
DIFFICULTIES = {0: "Chieftain", 3: "King", 5: "Deity"}
KINDS = ("fighters", "ships", "aircraft", "settlers", "envoys", "other")
STANDS = ("strangers", "contact", "cease-fire", "peace", "alliance", "war")
ROUNDS = 520


def play(binary, rules, folder, policy, difficulty, seed):
    name = folder / f"{policy}-d{difficulty}-s{seed}"
    done, failed = name.with_suffix(".ok"), name.with_suffix(".fail")
    if done.exists():
        return True
    with open(name.with_suffix(".out"), "w") as out, open(name.with_suffix(".err"), "w") as err:
        code = subprocess.run(
            [binary, rules, str(seed), policy, str(ROUNDS), "romans", str(difficulty)], stdout=out, stderr=err
        ).returncode
    if code:
        failed.write_text(f"{code}\n")
        return False
    failed.unlink(missing_ok=True)
    done.touch()
    return True


def numbers(text):
    """`name 12, other name 3` as a dictionary."""
    return {k: int(v) for k, v in (part.rsplit(" ", 1) for part in text.split(", "))}


def read_game(path):
    policy, difficulty, seed = re.fullmatch(r"(.+)-d(\d)-s(\d+)", path.stem).groups()
    row = {"policy": policy, "difficulty": int(difficulty), "seed": int(seed), "outcome": "520 rounds played"}
    out, err = path.with_suffix(".out").read_text(), path.with_suffix(".err").read_text()
    pairs = dict.fromkeys(STANDS, 0)
    for line in out.splitlines():
        if line.startswith(f"{policy} seed {seed} round "):
            last = line
        elif line.startswith("civs seed "):
            row["government_changes"] = int(re.search(r" changes (\d+) ", line)[1])
        elif line.startswith("pairs seed "):
            for part in line.split(": ", 1)[1].split(", "):
                stand, summed, _ = part.rsplit(" ", 2)
                pairs[stand] += int(summed)
        elif line.startswith(f"seed {seed} ended after round "):
            row["outcome"] = line.split(": ", 1)[1]
        elif line.startswith(f"seed {seed} Tally "):
            tally = {k: int(v) for k, v in re.findall(r"(\w+): (\d+)\b", line)}
            row["tally"] = {
                k: tally[k]
                for k in (
                    "visits", "cut_offs", "missing", "off_the_map", "attacks", "captures", "bribes",
                    "wars", "wars_ended", "peaces", "alliances", "diplomat_missions", "caravan_routes",
                    "settler_foundings",
                )
            }
    row["rounds"] = int(re.search(r" round (\d+): ", last)[1])
    body = last.split(": ", 1)[1]
    units = re.findall(r"(\w+) (\d+) \(still (\d+)\)", body)
    row["units"] = {k: int(n) for k, n, _ in units}
    row["still"] = {k: int(s) for k, _, s in units}
    for key in ("civs", "cities", "population", "buildings", "wonders", "advances", "hands", "empty"):
        row[key] = int(re.search(rf"\b{key} (\d+)", body)[1])
    row["pair_rounds"] = pairs
    row["civ_rows"] = []
    for line in err.splitlines():
        head, _, body = line.partition(": ")
        if head.startswith("time "):
            row["seconds_in_batch"] = float(body.split(" ")[0])
        elif head.startswith("begun "):
            row["begun"] = numbers(body)
        elif head.startswith("units "):
            old, never, outside = map(int, re.match(r"old (\d+), never moved (\d+), outside a city (\d+)", body).groups())
            stack = re.search(r"stack Some\(\(\((\d+), (\d+)\), (\d+)\)\)", body)
            row["never_moved"] = {"old": old, "never": never, "outside_a_city": outside}
            row["still_stack"] = dict(zip(("x", "y", "units"), map(int, stack.groups()))) if stack else None
        elif head.startswith("civ "):
            row["civ_rows"].append({"civ": int(head.rsplit(" ", 1)[1]), **numbers(body)})
    return row


def timing(folder):
    times = {}
    for ok in sorted(folder.glob("*.ok")):
        row = read_game(ok)
        key = (row["difficulty"], row["seed"])
        times.setdefault(key, {})[row["policy"]] = (row["seconds_in_batch"], row["rounds"])
    return [
        {"difficulty": d, "seed": s, **{p: {"seconds": v[0], "rounds": v[1]} for p, v in both.items()}}
        for (d, s), both in sorted(times.items())
    ]


def collect(args):
    games = [read_game(ok) for ok in args.runs.glob("*.ok")]
    games.sort(key=lambda g: (g["difficulty"], g["seed"], g["policy"]))
    failed = sorted(f.stem for f in args.runs.glob("*.fail"))
    for row in games:
        del row["seconds_in_batch"]  # games ran side by side; speed is `timing`
    head = json.dumps(
        {"label": "engine run", "engine": args.engine, "rules": "installed Original", "rounds": ROUNDS, "failed": failed},
    )[1:-1]
    rows = lambda items: "[\n" + ",\n".join(json.dumps(i, separators=(",", ":")) for i in items) + "\n]"
    args.out.write_text(f'{{{head},\n"timing": {rows(timing(args.timed))},\n"games": {rows(games)}}}\n')
    print(f"{len(games)} games, {len(failed)} failed, {args.out}")


def spread(values):
    q = statistics.quantiles(values, n=4, method="inclusive")
    return f"{statistics.median(values):g} [{q[0]:g}–{q[2]:g}] ({min(values):g}–{max(values):g})"


METRICS = (
    ("civs alive", lambda g: g["civs"]),
    ("games ended before 520", lambda g: int(g["rounds"] < ROUNDS)),
    ("round reached", lambda g: g["rounds"]),
    ("cities", lambda g: g["cities"]),
    ("population", lambda g: g["population"]),
    *((k, lambda g, k=k: g["units"][k]) for k in KINDS),
    ("buildings", lambda g: g["buildings"]),
    ("wonders", lambda g: g["wonders"]),
    ("advances (living civs)", lambda g: g["advances"]),
    ("cities that changed hands", lambda g: g["hands"]),
    ("wars begun", lambda g: g["begun"]["war"]),
    ("peaces begun", lambda g: g["begun"]["peace"]),
    ("alliances begun", lambda g: g["begun"]["alliance"]),
    ("cease-fires begun", lambda g: g["begun"]["cease-fire"]),
    ("units bribed", lambda g: g.get("tally", {}).get("bribes", 0)),
    ("share of old units never moved, %", lambda g: round(100 * g["never_moved"]["never"] / max(1, g["never_moved"]["old"]), 1)),
    ("never moved, outside a city", lambda g: g["never_moved"]["outside_a_city"]),
)


def table(args):
    data = json.loads(args.data.read_text())
    games = data["games"]
    for d, name in DIFFICULTIES.items():
        print(f"\n**{name}** (difficulty {d}): median [quartiles] (lowest–highest) over the seeds\n")
        print("| | " + " | ".join(f"`{p}`" for p in POLICIES) + " |\n| --- | ---: | ---: |")
        for label, value in METRICS:
            cells = []
            for p in POLICIES:
                values = [value(g) for g in games if g["difficulty"] == d and g["policy"] == p]
                if label == "games ended before 520":
                    cells.append(f"{sum(values)} of {len(values)}")
                else:
                    cells.append(spread(values))
            print(f"| {label} | {cells[0]} | {cells[1]} |")
    ours = [g for g in games if g["policy"] == "original-units-1"]
    print("\nCut off, missing locals, off the map, per difficulty:")
    for d in DIFFICULTIES:
        rows = [g["tally"] for g in ours if g["difficulty"] == d]
        cut, visits = sum(r["cut_offs"] for r in rows), sum(r["visits"] for r in rows)
        shares = [round(100 * r["cut_offs"] / r["visits"], 2) for r in rows]
        print(
            f"d{d}: {cut} of {visits} visits ({100 * cut / visits:.2f}%), per game {spread(shares)} %; "
            f"missing {sum(r['missing'] for r in rows)}, off the map {sum(r['off_the_map'] for r in rows)}"
        )
    print("\nTime, one game at a time:")
    for d in [*DIFFICULTIES, None]:
        rows = [t for t in data["timing"] if d is None or t["difficulty"] == d]
        ratios = [t[POLICIES[0]]["seconds"] / t[POLICIES[1]]["seconds"] for t in rows]
        per_round = [
            (t[POLICIES[0]]["seconds"] / t[POLICIES[0]]["rounds"]) / (t[POLICIES[1]]["seconds"] / t[POLICIES[1]]["rounds"])
            for t in rows
        ]
        sums = [sum(t[p]["seconds"] for t in rows) for p in POLICIES]
        print(
            f"d{d}: {len(rows)} pairs, seconds {sums[0]:.0f} against {sums[1]:.0f} (ratio {sums[0] / sums[1]:.2f}), "
            f"per pair {min(ratios):.2f}–{max(ratios):.2f}, per round played {min(per_round):.2f}–{max(per_round):.2f}"
        )


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    for name in ("run", "time"):
        p = sub.add_parser(name)
        p.add_argument("folder", type=Path)
        p.add_argument("--binary", default="target/release/examples/original_ai_games")
        p.add_argument("--rules", default=f"{os.environ.get('CIVTOT_HOME', '')}/Original/Rules.txt")
        p.add_argument("--seeds", type=int, nargs="+", default=list(range(1, 33 if name == "run" else 7)))
        p.add_argument("--jobs", type=int, default=os.cpu_count() if name == "run" else 1)
    p = sub.add_parser("collect")
    p.add_argument("runs", type=Path)
    p.add_argument("timed", type=Path)
    p.add_argument("out", type=Path)
    p.add_argument("--engine", required=True, help="the commit the games ran on")
    p = sub.add_parser("table")
    p.add_argument("data", type=Path)
    args = parser.parse_args()
    if args.command == "collect":
        collect(args)
    elif args.command == "table":
        table(args)
    else:
        args.folder.mkdir(parents=True, exist_ok=True)
        jobs = [(d, s, p) for s in args.seeds for d in DIFFICULTIES for p in POLICIES]
        with ThreadPoolExecutor(args.jobs) as pool:
            good = list(pool.map(lambda j: play(args.binary, args.rules, args.folder, j[2], j[0], j[1]), jobs))
        print(f"{sum(good)} of {len(jobs)} games finished")
        sys.exit(not all(good))


if __name__ == "__main__":
    main()
