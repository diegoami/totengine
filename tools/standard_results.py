#!/usr/bin/env python3
"""How the standard AI fares in every scenario: plays them and makes docs/play/standard.json and docs/play/standard.md of it.

standard_results.py play HOME GAMES [--seat computer|person] [--level 2] [--seeds 1-4] [--jobs 4] [--only WORD] [--not WORD]
standard_results.py table GAMES

HOME is an installation of Test of Time with the scenarios in it (docs/scenarios.md). GAMES is a folder outside the repository: a file of lines a
scenario, a game a line, so that a run goes on where it was stopped. The first seed of all scenarios is played before the second of any. A scenario whose first
game takes longer than 15 minutes is played twice only, and a game is stopped after an hour.

In the computer's seat the standard AI plays every side (`cargo build --release -p totui --example results`), and a game is a result for all of them. In the
person's seat it leads the side that the author means to be played by a person's rules, against itself.
"""
import argparse
import hashlib
import json
import os
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from statistics import mean

ROOT = Path(__file__).resolve().parent.parent
TABLE, PAGE = ROOT / "docs/play/standard.json", ROOT / "docs/play/standard.md"
LONG, MOST = 900, 3600
LEVELS = "Chieftain Warlord Prince King Emperor Deity".split()


def seeds_of(text):
    a, _, b = text.partition("-")
    return range(int(a), int(b or a) + 1)


def scenarios(home):
    """Files of the installation, each once: one that lies in two places with the same texts beside it is the same scenario."""
    seen, out = set(), []
    found = [p for p in Path(home).rglob("*") if p.suffix.lower() == ".scn"]
    for path in sorted(found, key=lambda p: (len(p.parts), str(p))):
        beside = [path, *sorted(p for p in path.parent.iterdir() if p.suffix.lower() == ".txt" and p.stem.lower() in ("rules", "events"))]
        mark = hashlib.sha256(b"".join(p.read_bytes() for p in beside)).hexdigest()
        if mark not in seen:
            seen.add(mark)
            out.append(str(path.relative_to(home)))
    return out


def file_of(games, seat, level, scenario):
    name = "".join(c if c.isalnum() or c in "-_." else "_" for c in scenario)
    return Path(games) / f"{seat}-{level}" / f"{name}.jsonl"


def load(path):
    return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []


def one(home, scenario, seat, level, seed):
    began = time.time()
    program = os.environ.get("RESULTS", str(ROOT / "target/release/examples/results"))
    command = [program, str(Path(home) / scenario), "original-units-1", str(seed), f"difficulty={level}"]
    if seat == "person":
        command.append("seat=person")
    env = {**os.environ, "CIVTOT_HOME": str(home), "RESULTS_SECONDS": str(MOST)}
    try:
        done = subprocess.run(command, capture_output=True, text=True, env=env, timeout=MOST + 900)
        lines = [line for line in done.stdout.splitlines() if line.startswith("{")]
        if done.returncode == 0 and lines:
            return {**json.loads(lines[-1]), "scenario": scenario}
        # The last line says it; a crash has more.
        fault = (done.stderr.strip().splitlines() or [f"ended with {done.returncode}"])
        panic = next((line for line in fault if "panicked" in line), None)
        fault = f"{panic}: {fault[fault.index(panic) + 1]}" if panic and fault[-1] != panic else fault[-1]
    except subprocess.TimeoutExpired:
        fault = "no answer after an hour and a quarter"
    return {"scenario": scenario, "seed": seed, "fault": fault[-400:], "seconds": round(time.time() - began)}


def play(a):
    todo = [s for s in scenarios(a.home) if (not a.only or a.only.lower() in s.lower()) and not any(w.lower() in s.lower() for w in a.without)]
    print(f"{len(todo)} scenarios", flush=True)
    commit = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short=8", "HEAD"], capture_output=True, text=True).stdout.strip()

    def game(job):
        scenario, seed = job
        path = file_of(a.games, a.seat, a.level, scenario)
        there = load(path)
        if any(g["seed"] == seed or g.get("fault") for g in there) or len(there) >= 2 and there[0]["seconds"] > LONG:
            return
        g = {**one(a.home, scenario, a.seat, a.level, seed), "build": commit}
        path.parent.mkdir(parents=True, exist_ok=True)
        with open(path, "a") as f:
            f.write(json.dumps(g) + "\n")
        said = g.get("fault") or f"{g['ended']} on turn {g['turn']}, " + " ".join(f"{s['civ']}:{s['points'] if s['points'] is not None else s['cities'][1]}" for s in g["sides"])
        print(f"{scenario} {seed}: {g['seconds']:.0f} s, {said}"[:230], flush=True)

    with ThreadPoolExecutor(a.jobs) as pool:
        list(pool.map(game, [(s, seed) for seed in seeds_of(a.seeds) for s in todo]))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    does = p.add_subparsers(dest="does", required=True)
    q = does.add_parser("play")
    q.add_argument("home")
    q.add_argument("games")
    q.add_argument("--seat", choices=("computer", "person"), default="computer")
    q.add_argument("--level", type=int, default=2)
    q.add_argument("--seeds", default="1-4")
    q.add_argument("--jobs", type=int, default=4)
    q.add_argument("--only")
    q.add_argument("--not", dest="without", action="append", default=[])
    a = p.parse_args()
    play(a)


if __name__ == "__main__":
    main()
