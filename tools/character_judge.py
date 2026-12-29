#!/usr/bin/env python3
"""A character of ours held against the original's AI in the same seat, on the same seeds.

    python3 tools/character_judge.py HOME SCENARIO CIV SEEDS OUT [--sheet FILE] [--counts CIV] [--ending SLOTS] [--jobs N]

SCENARIO as a path inside HOME, CIV the seat's number, SEEDS as 1-24,30. OUT gets `character.jsonl` and `original.jsonl`, a line
a game; seeds that are there are not played again, so use a new OUT for each commit and each sheet.

`--sheet` a sheet that is not shipped yet. `--counts` the civ whose objectives decide, where that is another one: then fewer of
them are better (the Falklands: seat 6, `--counts 5`). `--ending 27,37,49,58,0`: the game is won when an event of the author ends
it and the last of these cities, by slot, is the seat's (Hannibal); otherwise by the scenario's verdict, and whoever is left
alone has conquered all.

*Chance alone* is how often a sum of differences at least as far from 0 comes about when the two sides of each seed are swapped at
will: counted out over all ways, not drawn.
"""
import argparse
import collections
import json
import statistics
from pathlib import Path

import arena



def chance(differences):
    """All ways to swap, by their sums; the differences are whole numbers."""
    ways = collections.Counter({0: 1})
    for d in differences:
        ways, before = collections.Counter(), ways
        for total, n in before.items():
            ways[total + d] += n
            ways[total - d] += n
    seen = abs(sum(differences))
    return sum(n for total, n in ways.items() if abs(total) >= seen) / 2 ** len(differences)


def won(game, civ, ending=None):
    if ending:
        return game["event"] and game["owners"][-1] == civ
    if game["verdict"][civ] is None:
        return [c for c in range(1, 8) if game["end_cities"][c]] == [civ]
    return game["verdict"][civ] < 2


def report(sides, civ, counts=None, ending=None):
    """The table's lines. `sides` is the games of the character and of the original's AI, each by seed."""
    ours, theirs = sides["character"], sides["original"]
    seeds = sorted(set(ours) & set(theirs))
    points = lambda games: [games[s]["end"][counts or civ] for s in seeds]
    better = [(b - a if counts else a - b) for a, b in zip(points(ours), points(theirs))]
    gained = [won(ours[s], civ, ending) - won(theirs[s], civ, ending) for s in seeds]
    out = [f"| Seat {civ} played by | Won of {len(seeds)} | Ended early | Points{f' of civ {counts}' if counts else ''}, mean |", "| --- | ---: | ---: | ---: |"]
    for name, games in (("the character", ours), (f"`{arena.ORIGINAL}`", theirs)):
        early = sum(games[s]["deadline"] is None for s in seeds)
        out.append(f"| {name} | {sum(won(games[s], civ, ending) for s in seeds)} | {early} | {statistics.fmean(points(games)):.2f} |")
    for what, d in (("points", better), ("wins", gained)):
        out.append(f"\nBy {what}: {statistics.fmean(d):+.2f} a game, better in {sum(x > 0 for x in d)} and worse in {sum(x < 0 for x in d)} of {len(d)}, chance alone {chance(d):.2g}")
    lost = [s for s in seeds if not won(ours[s], civ, ending)]
    return out + [f"\nNot won by the character: seeds {lost}" if lost else "\nThe character won them all."]


def belongs(out, commit):
    """Games of one commit in a folder: it is noted before the first is played."""
    note = out / "commit"
    if note.exists() and note.read_text().strip() != commit:
        raise SystemExit(f"{out} has games of {note.read_text().strip()[:8]}; this checkout is at {commit[:8]}. Take a new folder")
    out.mkdir(parents=True, exist_ok=True)
    note.write_text(commit + "\n")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("home", type=Path)
    p.add_argument("scenario")
    p.add_argument("civ", type=int)
    p.add_argument("seeds")
    p.add_argument("out", type=Path)
    p.add_argument("--sheet")
    p.add_argument("--counts", type=int)
    p.add_argument("--ending")
    p.add_argument("--jobs", type=int)
    args = p.parse_args()
    if args.ending:
        arena.os.environ["ARENA_OWNERS"] = args.ending
    belongs(args.out, arena.git("rev-parse", "HEAD"))
    sides = {}
    for side, lineup in (("character", f"{arena.ORIGINAL},{args.civ}=character-1"), ("original", arena.ORIGINAL)):
        file = args.out / f"{side}.jsonl"
        arena.run(argparse.Namespace(scenario=str(args.home / args.scenario), lineup=lineup, seeds=args.seeds, jobs=args.jobs, out=file,
                                     binary=str(arena.ARENA), home=args.home, characters=args.sheet if side == "character" else None))
        sides[side] = arena.load(file)
    print("\n".join(report(sides, args.civ, args.counts, args.ending)))


if __name__ == "__main__":
    main()
