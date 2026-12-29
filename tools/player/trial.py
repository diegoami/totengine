"""Does another setting play better? The same seeds with each setting, side by side: practice, never a judgement.

trial.py MODULE SETTINGS FIRST N [OUT.jsonl]     e.g. trial.py independence '[{}, {"STACK": 3}]' 41 24

SETTINGS is a Python list of dicts of the player class's own attributes; the first is what the others are measured against. Each game has a
class of its own: settings that stayed from one line to the next once spoiled a day of comparisons.
"""
import ast
import importlib
import json
import os
import statistics
import sys
import time
from concurrent.futures import ProcessPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))


def game(job):
    module, settings, seed = job
    m, began = importlib.import_module(module), time.time()
    p = type("Trial", (m.PLAYER,), dict(settings))(m.SCENARIO, m.CIV, seed)
    try:
        end = p.play()
        p.close()
        return {"seed": seed, "won": bool(end.get("won")), "own": end.get("own"), "turn": end.get("turn"), "seconds": round(time.time() - began)}
    except Exception as e:  # a crash is a lost game, and is shown
        return {"seed": seed, "won": False, "own": 0, "error": f"{type(e).__name__} {e}"}


def main():
    module, settings, first, n = sys.argv[1], ast.literal_eval(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
    out, base = open(sys.argv[5], "a") if len(sys.argv) > 5 else None, None
    with ProcessPoolExecutor(os.cpu_count()) as pool:
        for s in settings:
            games = list(pool.map(game, [(module, s, seed) for seed in range(first, first + n)]))
            points = [g["own"] or 0 for g in games]
            base = base or points
            d = [a - b for a, b in zip(points, base)]
            print(f"{s}  won {sum(g['won'] for g in games)} of {n}, mean {statistics.mean(points):.2f}, against the first "
                  f"{statistics.mean(d):+.2f} ± {statistics.pstdev(d) / n ** .5:.2f}", flush=True)
            if out:
                print(json.dumps({"settings": repr(s), "games": games}), file=out, flush=True)


if __name__ == "__main__":
    main()
