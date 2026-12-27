#!/usr/bin/env python3
"""The arena: a scenario played many times with a bot in each seat, and two line-ups compared.

`run` has the example `arena` (built in release mode) play the seeds that a file does not hold yet and
adds a line of JSON a game to it. `table` counts one file up: for each civ its objectives at the start and
at the deadline, the spread, cities, and how often it won. `compare` holds two files against each
other over the seeds both have. `watch` names the games worth looking at. Civs are numbers;
`--names "1=West Rome,2=..."` puts names to them. Nothing of an installation is in the files.

    python3 tools/arena.py run SCENARIO original-units-1 1-12 out/all.jsonl
    python3 tools/arena.py run SCENARIO original-units-1,7=builtin-1 1-12 out/odd7.jsonl
    python3 tools/arena.py table out/all.jsonl
    python3 tools/arena.py compare out/all.jsonl out/odd7.jsonl
    python3 tools/arena.py watch out/all.jsonl --seat 7
"""

import argparse
import itertools
import json
import random
import statistics
import subprocess
import sys
from pathlib import Path

ARENA = Path(__file__).resolve().parent.parent / "target/release/examples/arena"
CIVS = range(1, 8)


def seeds_of(text):
    out = []
    for part in text.split(","):
        first, _, last = part.partition("-")
        out.extend(range(int(first), int(last or first) + 1))
    return out


def load(path):
    """The games of a file, by seed."""
    games = {}
    for number, line in enumerate(Path(path).read_text().splitlines(), 1):
        game = json.loads(line)
        if game["seed"] in games:
            raise SystemExit(f"{path}:{number}: seed {game['seed']} twice")
        games[game["seed"]] = game
    if len({g["lineup"] for g in games.values()}) > 1:
        raise SystemExit(f"{path}: more than one line-up")
    return dict(sorted(games.items()))


def run(args):
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    held = load(out) if out.exists() else {}
    if held and next(iter(held.values()))["lineup"] != args.lineup:
        raise SystemExit(f"{out} holds the line-up {next(iter(held.values()))['lineup']}")
    todo = [s for s in seeds_of(args.seeds) if s not in held]
    if not todo:
        return
    command = [args.binary, args.scenario, args.lineup, ",".join(map(str, todo))]
    if args.jobs:
        command.append(str(args.jobs))
    with open(out, "a") as file:
        code = subprocess.run(command, stdout=file).returncode
    out.write_text("".join(json.dumps(g, separators=(",", ":")) + "\n" for g in load(out).values()))
    if code:
        raise SystemExit(f"{out}: some games failed")


def flips(differences, rounds=20000):
    """How often a mean at least as far from 0 comes about when each pair could as well have been the other
    way round: exact up to 16 pairs, drawn beyond."""
    n, seen = len(differences), abs(sum(differences))
    if n <= 16:
        signs = itertools.product((1, -1), repeat=n)
        total = 2**n
    else:
        rng = random.Random(1)
        signs = (tuple(rng.choice((1, -1)) for _ in range(n)) for _ in range(rounds))
        total = rounds
    return sum(abs(sum(s * d for s, d in zip(row, differences))) >= seen for row in signs) / total


def interval(differences, rounds=4000):
    """Between what the mean difference lies, 95 in 100 (percentile bootstrap)."""
    rng, n = random.Random(1), len(differences)
    means = sorted(sum(rng.choices(differences, k=n)) / n for _ in range(rounds))
    return means[int(rounds * 0.025)], means[int(rounds * 0.975) - 1]


def sure(p):
    return "sure" if p < 0.01 else "likely" if p < 0.05 else "not shown"


def names_of(text):
    names = {civ: f"civ {civ}" for civ in range(8)}
    names[0] = "barbarians"
    for part in filter(None, (text or "").split(",")):
        civ, _, name = part.partition("=")
        names[int(civ)] = name
    return names


def civs_in(games):
    return [c for c in CIVS if any(g["start_cities"][c] or g["end_cities"][c] for g in games.values())]


def summary(games, civ):
    end = [g["end"][civ] for g in games.values()]
    # With a protagonist everybody else only has the opposite of its verdict.
    decides = [g for g in games.values() if g["protagonist"] in (0, civ)]
    verdicts = [g["verdict"][civ] for g in decides if g["verdict"][civ] is not None]
    quarters = statistics.quantiles(end, n=4, method="inclusive") if len(end) > 1 else [end[0]] * 3
    return {
        "start": statistics.median(g["start"][civ] for g in games.values()),
        "median": statistics.median(end),
        "quarters": (quarters[0], quarters[2]),
        "range": (min(end), max(end)),
        "cities": (
            statistics.median(g["start_cities"][civ] for g in games.values()),
            statistics.median(g["end_cities"][civ] for g in games.values()),
        ),
        "gone": sum(g["end_cities"][civ] == 0 for g in games.values()),
        "verdicts": [verdicts.count(k) for k in range(5)],
    }


def number(x):
    return f"{x:g}"


def table(args):
    names = names_of(args.names)
    for path in args.files:
        games = load(path)
        first = next(iter(games.values()))
        print(f"{path}: {first['lineup']}, {len(games)} games, deadline {first['deadline']}\n")
        print("| Civ | Start | Median at the end | Half of the games | All | Cities, start to end | Gone | Won, stalemate, lost |")
        print("| --- | ---: | ---: | :---: | :---: | :---: | ---: | :---: |")
        for civ in civs_in(games):
            s = summary(games, civ)
            v = s["verdicts"]
            ends = " to ".join(map(number, s["quarters"])), " to ".join(map(number, s["range"]))
            cities = " to ".join(map(number, s["cities"]))
            verdicts = f"{v[0] + v[1]}, {v[2]}, {v[3] + v[4]}" if any(v) else ""
            print(
                f"| {names[civ]} | {number(s['start'])} | {number(s['median'])} | {ends[0]} | {ends[1]} | {cities} "
                f"| {s['gone']} | {verdicts} |"
            )
        gaps = sum(g["gaps"] for g in games.values())
        print(f"\n{'No reads of anything unwritten.' if not gaps else f'UNSOUND: {gaps} reads of something unwritten.'}\n")


def compared(a, b, civ, what="end"):
    seeds = sorted(set(a) & set(b))
    differences = [b[s][what][civ] - a[s][what][civ] for s in seeds]
    low, high = interval(differences)
    return {
        "pairs": len(seeds),
        "medians": tuple(statistics.median(g[s][what][civ] for s in seeds) for g in (a, b)),
        "mean": statistics.fmean(differences),
        "interval": (low, high),
        "better": sum(d > 0 for d in differences),
        "worse": sum(d < 0 for d in differences),
        "p": flips(differences),
    }


def compare(args):
    names = names_of(args.names)
    a, b = load(args.a), load(args.b)
    both = sorted(set(a) & set(b))
    if len(both) < 2:
        raise SystemExit("fewer than two seeds in common")
    print(f"A = {a[both[0]]['lineup']}\nB = {b[both[0]]['lineup']}\n{len(both)} seeds in common; objectives at the deadline\n")
    print("| Civ | Median A | Median B | B minus A, mean | 95 in 100 | B better, worse | Chance alone | Difference |")
    print("| --- | ---: | ---: | ---: | :---: | :---: | ---: | --- |")
    for civ in civs_in(a | b):
        c = compared(a, b, civ)
        low, high = c["interval"]
        print(
            f"| {names[civ]} | {number(c['medians'][0])} | {number(c['medians'][1])} | {c['mean']:+.1f} | {low:+.1f} to {high:+.1f} "
            f"| {c['better']}, {c['worse']} | {c['p']:.3f} | {sure(c['p'])} |"
        )
    print("\nWith seven civs in a table, one \"likely\" in three tables is to be expected by chance.")


def turns_of_fortune(game, civ):
    """How far a civ's objectives went up and down on the way."""
    way = [game["start"][civ]] + [step[civ] for step in game["way"]] + [game["end"][civ]]
    return sum(abs(b - a) for a, b in zip(way, way[1:])) - abs(way[-1] - way[0])


def watch(args):
    """Close games: the two leaders end level. Upsets: far from the seat's median, or a leader nobody expected."""
    names = names_of(args.names)
    games = load(args.file)
    civs = civs_in(games)
    leaders = [max(civs, key=lambda c: g["end"][c]) for g in games.values()]
    usual = max(set(leaders), key=leaders.count)
    seat = args.seat or usual
    middle = statistics.median(g["end"][seat] for g in games.values())
    rows = []
    for (seed, g), leader in zip(games.items(), leaders):
        order = sorted((g["end"][c] for c in civs), reverse=True)
        rows.append((seed, leader, order[0] - order[1], g["end"][seat] - middle, turns_of_fortune(g, seat)))
    print("| Seed | Leads at the end | Ahead by | " + names[seat] + ", against its median | Up and down on the way |")
    print("| ---: | --- | ---: | ---: | ---: |")
    for seed, leader, lead, off, swing in rows:
        mark = " (not the usual one)" if leader != usual else ""
        print(f"| {seed} | {names[leader]}{mark} | {number(lead)} | {off:+g} | {number(swing)} |")
    close = sorted(rows, key=lambda r: (r[2], r[0]))[:3]
    upset = sorted(rows, key=lambda r: (-abs(r[3]), r[0]))[:3]
    print("\nClosest: " + ", ".join(f"{r[0]}" for r in close) + f". Furthest from {names[seat]}'s median: " + ", ".join(f"{r[0]} ({r[3]:+g})" for r in upset) + ".")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parts = parser.add_subparsers(required=True)
    p = parts.add_parser("run")
    p.add_argument("scenario")
    p.add_argument("lineup")
    p.add_argument("seeds")
    p.add_argument("out")
    p.add_argument("--jobs", type=int)
    p.add_argument("--binary", default=str(ARENA))
    p.set_defaults(go=run)
    p = parts.add_parser("table")
    p.add_argument("files", nargs="+")
    p.set_defaults(go=table)
    p = parts.add_parser("compare")
    p.add_argument("a")
    p.add_argument("b")
    p.set_defaults(go=compare)
    p = parts.add_parser("watch")
    p.add_argument("file")
    p.add_argument("--seat", type=int)
    p.set_defaults(go=watch)
    for p in parts.choices.values():
        if p.prog.split()[-1] != "run":
            p.add_argument("--names")
    args = parser.parse_args()
    args.go(args)


if __name__ == "__main__":
    sys.exit(main())
