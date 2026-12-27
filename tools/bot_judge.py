#!/usr/bin/env python3
"""Judges a bot against another over many seats, from the lines of the example `arena`.

    python3 tools/bot_judge.py WITHOUT WITH

Two directories of files KEY.sSEAT.jsonl, one a seat; WITHOUT may hold KEY.jsonl instead, games with one bot for all.
The seed is the unit: the difference in objectives is averaged over the seats first, a scenario's or all.
*Chance alone* is how often a mean at least as far from 0 comes about when the two of a seed are swapped at will.
"""
import collections
import itertools
import json
import statistics
import sys
from pathlib import Path


def games(path):
    lines = map(json.loads, Path(path).read_text().splitlines())
    return {g["seed"]: g for g in lines}


def chance(differences):
    """All ways to swap; the sums are of floats, hence the hair's breadth."""
    seen = abs(sum(differences)) - 1e-9
    ways = itertools.product((1, -1), repeat=len(differences))
    far = sum(abs(sum(s * d for s, d in zip(signs, differences))) >= seen for signs in ways)
    return far / 2 ** len(differences)


def seats(without, with_):
    """(key, seat) -> {seed: (objectives without, with)}"""
    out = {}
    for path in sorted(Path(with_).glob("*.s*.jsonl")):
        key, seat = path.stem.rsplit(".s", 1)
        base = Path(without) / path.name
        a, b = games(base if base.exists() else Path(without) / f"{key}.jsonl"), games(path)
        if set(a) != set(b):
            raise SystemExit(f"{path}: not the same seeds on both sides")
        out[key, int(seat)] = {s: (a[s]["end"][int(seat)], b[s]["end"][int(seat)]) for s in sorted(a)}
    return out


def line(name, table):
    seeds = sorted(set.intersection(*(set(t) for t in table)))
    by_seed = [statistics.mean(t[s][1] - t[s][0] for t in table) for s in seeds]
    a, b = (statistics.mean(t[s][i] for t in table for s in seeds) for i in (0, 1))
    p = chance(by_seed)
    up, down = sum(d > 0 for d in by_seed), sum(d < 0 for d in by_seed)
    return f"| {name} | {a:.1f} | {b:.1f} | {b - a:+.1f} | {up}, {down} | {'under 0.001' if p < 0.001 else f'{p:.3f}'} |"


def main():
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    table = seats(*sys.argv[1:])
    print("| Seats | Without | With | Difference | Seeds better, worse | Chance alone |\n| --- | ---: | ---: | ---: | :---: | ---: |")
    keys = collections.defaultdict(list)
    for (key, seat), t in table.items():
        keys[key].append(t)
        print(line(f"{key}, {seat}", [t]))
    for key, ts in keys.items():
        print(line(f"**{key}**", ts))
    print(line("**all**", list(table.values())))


if __name__ == "__main__":
    main()
