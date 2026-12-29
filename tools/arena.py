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

The bench of `https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/scenario-bench.md` is two commands: `bench OUT` plays every line-up of it (it goes on
where it was stopped) and `report OUT` prints its tables, with the engine commit they were played on.
"""

import argparse
import itertools
import json
import os
import random
import statistics
import subprocess
import sys
from pathlib import Path

ARENA = Path(__file__).resolve().parent.parent / "target/release/examples/arena"
CIVS = range(1, 8)
ORIGINAL, OWN = "original-units-1", "builtin-1"
FALL = "West Romans,Anglo-Saxons,Francs,Vandals,Visigoths,Byzantines,Huns".split(",")
# The bench: a key, the file, its civs by number, and the seats that play the odd bot out in it. The Fall of
# Rome has a version for each civ, and the odd seat is that civ's own.
BENCH = [
    (f"fall-{seat}", f"FallRome/SCN/ROMFALL_{short}.scn", dict(enumerate(FALL, 1)), [seat])
    for seat, short in enumerate("WRE SAX FRA VAN VIS ERE HUN".split(), 1)
] + [
    ("bronze", "Scenario/ToT_AE-1200BC/ae-1200b.scn",
     dict(enumerate("Sea Peoples,Babylonians,Hittites,Assyrians,Egyptians,Greeks,Minor Powers".split(","), 1)), list(CIVS)),
    ("hannibal", "Scenario/Hannibal/Hannibal.scn", {1: "Romans", 2: "The Tribes", 5: "Macedonians", 6: "Carthaginians"}, []),
    ("civil", "Scenario/Roman Civil Wars/RomCivWars.SCN", dict(enumerate("Roman Senate,Syrian Legions,Gauls,Egyptians,Parthians,Spanish Legions,Cisalpine Legions".split(","), 1)), []),
    ("constantine", "Scenario/ToT_Constantine/Const.scn", dict(enumerate("Romans,Persians,Germans,Eastern Dyarchy,Western Dyarchy,Armenians,Huns".split(","), 1)), []),
]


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


def command(args, seeds):
    """The arena's words for these seeds. A sheet of characters comes after the number of jobs; keep the games of
    another sheet in another file, for the line-up reads the same."""
    sheet = getattr(args, "characters", None)
    words = [args.binary, args.scenario, args.lineup, ",".join(map(str, seeds))]
    if args.jobs or sheet:
        words.append(str(args.jobs or os.cpu_count() or 1))
    return words + ([sheet] if sheet else [])


def run(args):
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    held = load(out) if out.exists() else {}
    if held and next(iter(held.values()))["lineup"] != args.lineup:
        raise SystemExit(f"{out} holds the line-up {next(iter(held.values()))['lineup']}")
    todo = [s for s in seeds_of(args.seeds) if s not in held]
    if not todo:
        return
    with open(out, "a") as file:
        env = dict(os.environ)
        # The arena opens a file inside an installation, as the clients do.
        if getattr(args, "home", None):
            env["CIVTOT_HOME"] = str(args.home)
        if getattr(args, "turns", None):
            env["ARENA_TURNS"] = str(args.turns)
        code = subprocess.run(command(args, todo), stdout=file, env=env).returncode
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


def chance(p):
    """The figure of the test; a small one is not shown as nothing."""
    return f"{p:.3f}" if p >= 0.001 else "under 0.001"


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
            f"| {c['better']}, {c['worse']} | {chance(c['p'])} | {sure(c['p'])} |"
        )
    print("\nWith seven civs in a table, one \"likely\" in three tables is to be expected by chance.")


def turns_of_fortune(game, civ):
    """How far a civ's objectives went up and down on the way."""
    way = [game["start"][civ]] + [step[civ] for step in game["way"]] + [game["end"][civ]]
    return sum(abs(b - a) for a, b in zip(way, way[1:])) - abs(way[-1] - way[0])


def fortunes(games, seat):
    """A row a game: seed, who leads at the end, by how much, the seat against its median, its ups and downs."""
    civs = civs_in(games)
    leaders = [max(civs, key=lambda c: g["end"][c]) for g in games.values()]
    usual = max(sorted(set(leaders)), key=leaders.count)
    seat = seat or usual
    middle = statistics.median(g["end"][seat] for g in games.values())
    rows = []
    for (seed, g), leader in zip(games.items(), leaders):
        order = sorted((g["end"][c] for c in civs), reverse=True)
        rows.append((seed, leader, order[0] - order[1], g["end"][seat] - middle, turns_of_fortune(g, seat)))
    return rows, seat, usual


def picks(rows):
    """The three closest games and the three furthest from the median."""
    return sorted(rows, key=lambda r: (r[2], r[0]))[:3], sorted(rows, key=lambda r: (-abs(r[3]), r[0]))[:3]


def watch(args):
    """Close games: the two leaders end level. Upsets: far from the seat's median, or a leader nobody expected."""
    names = names_of(args.names)
    games = load(args.file)
    rows, seat, usual = fortunes(games, args.seat)
    print("| Seed | Leads at the end | Ahead by | " + names[seat] + ", against its median | Up and down on the way |")
    print("| ---: | --- | ---: | ---: | ---: |")
    for seed, leader, lead, off, swing in rows:
        mark = " (not the usual one)" if leader != usual else ""
        print(f"| {seed} | {names[leader]}{mark} | {number(lead)} | {off:+g} | {number(swing)} |")
    close, upset = picks(rows)
    print("\nClosest: " + ", ".join(f"{r[0]}" for r in close) + f". Furthest from {names[seat]}'s median: " + ", ".join(f"{r[0]} ({r[3]:+g})" for r in upset) + ".")


def line_ups(seats):
    """The bench's line-ups for a scenario: a name and the text."""
    yield "original", ORIGINAL
    yield "own", OWN
    for seat in seats:
        yield f"odd-own-{seat}", f"{ORIGINAL},{seat}={OWN}"
        yield f"odd-original-{seat}", f"{OWN},{seat}={ORIGINAL}"


def passes(seeds, only=""):
    """The bench in the order it is played: the line-ups people ask for first with half of the seeds, then with the
    others, then the rest. So `report` has something to say early, and nothing is left out in the end."""
    half = (len(seeds) + 1) // 2
    core, rest = [], []
    for key, file, _, odd in BENCH:
        for name, lineup in line_ups(odd):
            if key.startswith(only or ""):
                # The odd bot in the seat the version is about; the Bronze Age has no such seat.
                first = key.startswith("fall-") or key == "bronze" and lineup in (ORIGINAL, OWN)
                (core if first else rest).append((key, file, name, lineup))
    for part, some in ((core, seeds[:half]), (core, seeds[half:]), (rest, seeds)):
        if some:
            yield from ((*job, some) for job in part)


def git(*words):
    return subprocess.run(["git", *words], cwd=ARENA.parents[3], capture_output=True, text=True, check=True).stdout.strip()


def bench(args):
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    # One series, one engine: the commit is noted once, and another one is refused.
    if git("status", "--porcelain", "--", "crates"):
        raise SystemExit("crates/ has changes that no commit names")
    commit, note = git("rev-parse", "HEAD:crates") + " " + git("rev-parse", "HEAD"), out / "engine"
    if note.exists() and note.read_text().split()[0] != commit.split()[0]:
        raise SystemExit(f"{out} was begun with another engine: {note.read_text()}")
    if not note.exists():
        note.write_text(commit)
    subprocess.run(["cargo", "build", "--release", "-p", "totui", "--example", "arena"], cwd=ARENA.parents[3], check=True)
    for key, file, name, lineup, seeds in passes(seeds_of(args.seeds), args.only):
        run(argparse.Namespace(scenario=str(Path(args.home) / file), lineup=lineup, seeds=",".join(map(str, seeds)),
                               out=out / f"{key}.{name}.jsonl", jobs=args.jobs, binary=str(ARENA), home=args.home))
        print(key, name, f"to seed {seeds[-1]}", flush=True)


def named(names, civ):
    return names.get(civ, f"civ {civ}")


def verdicts(s):
    v = s["verdicts"]
    return f"{v[0] + v[1]}, {v[2]}, {v[3] + v[4]}" if any(v) else ""


def report(args):
    out = Path(args.out)
    held = {}
    for key, _, _, seats in BENCH:
        for name, _ in line_ups(seats):
            path = out / f"{key}.{name}.jsonl"
            if path.exists() and path.stat().st_size:
                held[key, name] = load(path)
    if not held:
        raise SystemExit(f"{out} holds no games")
    fewest = min(map(len, held.values()))
    print(f"Engine commit `{(out / 'engine').read_text().split()[1][:12]}`; {sum(map(len, held.values()))} games, at least {fewest} for each line-up.")
    gaps = sum(g["gaps"] for games in held.values() for g in games.values())
    print("No reads of anything unwritten.\n" if not gaps else f"UNSOUND: {gaps} reads of something unwritten.\n")
    head = "| Civ | Start | Original: median | half | all | gone | won, stalemate, lost | Own: median | half | all | gone | won, stalemate, lost |"
    rule = "| --- | ---: | ---: | :---: | :---: | ---: | :---: | ---: | :---: | :---: | ---: | :---: |"

    def row(key, civ, names):
        cells, start = [], ""
        for name in ("original", "own"):
            games = held.get((key, name))
            if not games:
                cells += [""] * 5
                continue
            s = summary(games, civ)
            start = number(s["start"])
            cells += [number(s["median"]), *(" to ".join(map(number, s[k])) for k in ("quarters", "range")), str(s["gone"]), verdicts(s)]
        print(f"| {named(names, civ)} | {start} | " + " | ".join(cells) + " |")

    falls = [b for b in BENCH if b[0].startswith("fall-") and (b[0], "original") in held]
    if falls:
        print("### The Fall of Rome, each civ in its own version\n\n" + head + "\n" + rule)
        for key, _, names, seats in falls:
            row(key, seats[0], names)
        print()
    titles = {"bronze": "The Bronze Age (AE 1200 BC)", "hannibal": "Hannibal", "civil": "Roman Civil Wars", "constantine": "Constantine"}
    for key, _, names, _ in BENCH:
        if key in titles and (key, "original") in held:
            print(f"### {titles[key]}\n\n{head}\n{rule}")
            for civ in civs_in(held[key, "original"]):
                row(key, civ, names)
            print()
    odd = "| Seat | Median among its like | Median as the odd one | Mean difference | 95 in 100 | Better, worse | Chance alone | Difference |\n| --- | ---: | ---: | ---: | :---: | :---: | ---: | --- |"
    for base, name, title in (("original", "odd-own", "ToTEngine's own AI alone among the original's"), ("own", "odd-original", "The original's AI alone among ToTEngine's own")):
        for keys, scenario in (([b for b in BENCH if b[0].startswith("fall-")], "Fall of Rome"), ([b for b in BENCH if b[0] == "bronze"], "Bronze Age")):
            rows = [(k, n, s) for k, _, n, seats in keys for s in seats if (k, f"{name}-{s}") in held and (k, base) in held]
            if rows:
                print(f"### {title}: {scenario}\n\n{odd}")
            for key, names, seat in rows:
                c = compared(held[key, base], held[key, f"{name}-{seat}"], seat)
                low, high = c["interval"]
                print(f"| {named(names, seat)} | {number(c['medians'][0])} | {number(c['medians'][1])} | {c['mean']:+.1f} | {low:+.1f} to {high:+.1f} | {c['better']}, {c['worse']} | {chance(c['p'])} | {sure(c['p'])} |")
            if rows:
                print()
    print("### Worth watching (the original's AI in every seat)\n\n| Scenario | Closest seeds | Furthest from the median | Most up and down |\n| --- | --- | --- | --- |")
    for key, file, names, seats in BENCH:
        games = held.get((key, "original"))
        if not games:
            continue
        rows, seat, _ = fortunes(games, seats[0] if len(seats) == 1 else None)
        close, upset = picks(rows)
        swing = max(rows, key=lambda r: (r[4], -r[0]))
        print(f"| `{file}`, {named(names, seat)} | " + ", ".join(f"{r[0]} (by {number(r[2])})" for r in close) + " | " + ", ".join(f"{r[0]} ({r[3]:+g})" for r in upset) + f" | {swing[0]} |")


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
    p.add_argument("--characters", help="a sheet for the seats of character-1, in place of the engine's own")
    p.add_argument("--turns", type=int, help="stop after so many rounds; for scenarios without a limit of turns")
    p.set_defaults(go=run)
    p = parts.add_parser("bench")
    p.add_argument("out")
    p.add_argument("--seeds", default="1-12")
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME", "."))
    p.add_argument("--only", help="scenarios whose key begins so: fall, fall-7, bronze, hannibal, civil, constantine")
    p.add_argument("--jobs", type=int)
    p.set_defaults(go=bench)
    p = parts.add_parser("report")
    p.add_argument("out")
    p.set_defaults(go=report)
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
        if p.prog.split()[-1] in ("table", "compare", "watch"):
            p.add_argument("--names")
    args = parser.parse_args()
    args.go(args)


if __name__ == "__main__":
    try:
        code = main()
        sys.stdout.flush()
    except BrokenPipeError:
        # `| head` has read enough; nothing is left to be said at the exit either.
        os.dup2(os.open(os.devnull, os.O_WRONLY), sys.stdout.fileno())
        code = 0
    sys.exit(code)
