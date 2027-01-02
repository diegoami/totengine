"""Plays standard games, each on a new generated world, and shows how the seat stood beside the others.

world_games.py PLAYER SEEDS [--game new:original:normal:5] [--civ 1..7] --out DIR [--use FIXES] [--difficulty N] [--barbarians N] [--until TURN] [--pack MODPACK] [--policy POLICY]     SEEDS as 1-12

PLAYER is `idle` (only ends its turns), `standard` (the standard AI with the seat's own sight) or a module with a PLAYER, as for
judge.py. Without --civ the side goes with the seed, so that all are tried alike: 1 + seed mod 5 among five. In the word of the game stand its kind, the size of the map and how many play (crates/totui/src/seat/world.rs); the
levels are Prince and Restless Tribes without the words for others. DIR gets a file of each game with its result and how all
stood after each round, and its record, which seat.py replays; a game that is there is not played again. `--until` stops a game
that is not over by then: for a look at an opening. `--pack` plays with that modpack (docs/play/modpacks.md), and `--policy` names who plays the others, where the original's AI cannot.

The figures of the others come from the judge's file (`tally=`), which the player is never told of.
"""
import argparse
import importlib
import json
import os
import sys
import time
import traceback
from concurrent.futures import ProcessPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from judge import seeds

TURNS = (50, 100, 150, 200, 300)
SHOWN = ("cities", "citizens", "advances", "wonders", "gold", "soldiers", "score")
USUAL = "new:original:normal:5"


def player_of(name):
    if name in ("idle", "standard"):
        from standard import led
        return led(sees="seat")
    return importlib.import_module(name).PLAYER


def side(word, seed):
    """The side that goes with a seed."""
    parts = word.split(":")
    return 1 + seed % (int(parts[3]) if len(parts) > 3 else 5)


def place(row, civ):
    """The seat's place by score, 1 for the best; None when it is gone."""
    mine = next((c["score"] for c in row["civs"] if c["civ"] == civ), None)
    return None if mine is None else 1 + sum(c["score"] > mine for c in row["civs"])


def play(job):
    name, word, civ, seed, out, levels, use, until, pack, policy = job
    path = os.path.join(out, f"{name}-{seed}".replace("/", "-"))
    if os.path.exists(path + ".json"):
        with open(path + ".json") as f:
            return json.load(f)
    began, tally = time.time(), path + ".tally"
    more = {**levels, **({"policy": policy} if policy else {})}
    result = {"seed": seed, "civ": civ, "game": word, "player": name, "use": use, **more, **({"pack": pack} if pack else {})}
    try:
        player = player_of(name)
        if use:
            from fixes import fixed
            player = fixed(player, use)
        log = open(path + ".log", "w")
        p = player(word, civ, seed, more=([f"pack={pack}"] if pack else []) + [f"tally={tally}"], log=lambda line: print(line, file=log), **more)
        while not p.over and (not until or p.state["turn"] < until):
            if name != "idle":
                p.turn()
            if not p.over:
                p.end_turn()
        end = p.over or {"verdict": "stopped", "turn": p.state["turn"]}
        result.update({k: end.get(k) for k in ("verdict", "won", "turn", "board", "ending")})
        if use:
            result["fixes"] = p.kit.report()
        with open(path + ".orders", "w") as f:
            json.dump(p.recorded(), f)
        log.close()
        p.close()
    except Exception as e:  # a crash is a lost game, and is shown
        result.update({"verdict": "crash", "won": False, "error": f"{type(e).__name__} {e}", "where": traceback.format_exc()[-1500:]})
    result["seconds"] = round(time.time() - began, 1)
    if os.path.exists(tally):
        with open(tally) as f:
            result["rounds"] = [json.loads(line) for line in f]
        os.remove(tally)
    with open(path + ".json.part", "w") as f:
        json.dump(result, f)
    os.replace(path + ".json.part", path + ".json")
    return result


def at_turn(r, turn):
    """How all stood at the start of this turn, or None."""
    return next((x for x in r.get("rounds", ()) if x["turn"] == turn), None)


def line(r):
    last = (r.get("rounds") or [None])[-1]
    spot = last and place(last, r["civ"])
    return f"seed {r['seed']}, side {r['civ']}: {r['verdict']} on turn {r.get('turn')}, place {spot or 'gone'} of {len(last['civs']) if last else '?'}, {r['seconds']} s" \
        + (f"  {r['error']}" if r.get("error") else "")


def table(results):
    """The means over the games in which the seat was still there; beside each figure the best of the others."""
    def mean(rows):
        return sum(rows) / len(rows)

    out = ["| turn | games | place | " + " | ".join(SHOWN) + " |", "|---" * (len(SHOWN) + 3) + "|"]
    for turn in (*TURNS, "end"):
        rows = [(r["civ"], (r["rounds"][-1:] or [None])[0] if turn == "end" else at_turn(r, turn)) for r in results if r.get("rounds")]
        rows = [(civ, row) for civ, row in rows if row and place(row, civ)]
        if not rows:
            continue
        cells = []
        for key in SHOWN:
            mine = mean([next(c[key] for c in row["civs"] if c["civ"] == civ) for civ, row in rows])
            best = mean([max((c[key] for c in row["civs"] if c["civ"] != civ), default=0) for civ, row in rows])
            cells.append(f"{mine:.1f} ({best:.1f})" if max(mine, best) < 100 else f"{mine:.0f} ({best:.0f})")
        out.append(f"| {turn} | {len(rows)} | {mean([place(row, civ) for civ, row in rows]):.1f} | " + " | ".join(cells) + " |")
    return "\n".join(out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("player")
    parser.add_argument("seeds", type=seeds)
    parser.add_argument("--game", default=USUAL)
    parser.add_argument("--civ", type=int)
    parser.add_argument("--out", required=True)
    parser.add_argument("--use", type=json.loads)
    parser.add_argument("--difficulty", type=int)
    parser.add_argument("--barbarians", type=int)
    parser.add_argument("--until", type=int)
    parser.add_argument("--pack")
    parser.add_argument("--policy")
    args = parser.parse_args()
    levels = {n: getattr(args, n) for n in ("difficulty", "barbarians") if getattr(args, n) is not None}
    os.makedirs(args.out, exist_ok=True)
    jobs = [(args.player, args.game, args.civ or side(args.game, s), s, args.out, levels, args.use, args.until, args.pack, args.policy) for s in args.seeds]
    results = []
    with ProcessPoolExecutor(int(os.environ.get("JOBS", os.cpu_count() or 1))) as pool:
        for r in pool.map(play, jobs):
            results.append(r)
            print(line(r), flush=True)
    print(table(results))
    sides = sorted({r["civ"] for r in results})
    by_side = ", ".join(f"side {c}: {sum(bool(r.get('won')) for r in results if r['civ'] == c)} of {sum(r['civ'] == c for r in results)}" for c in sides)
    print(f"{sum(bool(r.get('won')) for r in results)} won of {len(results)} ({by_side})")


if __name__ == "__main__":
    main()
