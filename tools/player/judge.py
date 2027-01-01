"""Plays a scenario's program straight through on many seeds and counts what came of it.

judge.py MODULE SEEDS [OUT.jsonl] [--orders DIR] [--difficulty 0..5] [--barbarians 0..3] [--idle] [--log] [--use FIXES]     SEEDS as 1-8,20
--idle only ends its turns: what the seat is worth without a player. --use puts common fixes into the program (`fixes/`), a list as in a tweak file: --use '["rehome"]'.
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


def seeds(text):
    out = []
    for part in text.split(","):
        a, _, b = part.partition("-")
        out += range(int(a), int(b or a) + 1)
    return out


HOPELESS = 0.1


def counted(player):
    """The player with its attacks counted: how many, how many were lost, and how many of those had less than one chance in ten as far as the seat saw."""
    from tactics import View

    class Counted(player):
        def __init__(self, *a, **k):
            self.attacks = {"made": 0, "lost": 0, "hopeless": 0, "hopeless_lost": 0}
            super().__init__(*a, **k)

        def write(self, message):
            # Here every order passes, also what a fix has put in the place of another.
            self.odds_now = None
            if message.get("action") == "move" and any([u["x"], u["y"]] == list(message["to"]) for u in self.state["seen_units"]):
                u = next((u for u in self.state["units"] if u["index"] == message["unit"]), None)
                self.odds_now = u and View(self).duel(u, tuple(message["to"]))["win_estimate"]
            super().write(message)

        def apply(self, order, r):
            if r.get("won") is not None:
                hopeless, lost = self.odds_now is not None and self.odds_now < HOPELESS, not r["won"]
                for key, yes in (("made", True), ("lost", lost), ("hopeless", hopeless), ("hopeless_lost", hopeless and lost)):
                    self.attacks[key] += yes
            super().apply(order, r)

    Counted.__name__ = player.__name__
    return Counted


def game(job):
    module, seed, orders, levels, idle, log, use = job
    began = time.time()
    m = importlib.import_module(module)
    lines = []
    out = {"seed": seed}
    try:
        player = m.PLAYER
        if use:
            from fixes import fixed
            player = fixed(player, use)
        p = counted(player)(m.SCENARIO, m.CIV, seed, log=lines.append if log else None, **levels)
        out.update({k: p.hello.get(k) for k in ("difficulty", "barbarian_level")})
        if idle:
            while not p.over:
                p.end_turn()
            end = p.over
        else:
            end = p.play()
        out["cities"], out["attacks"] = len(p.cities), p.attacks
        if getattr(p, "began", None):
            out["parts"] = p.began
        out.update({k: end.get(k) for k in ("verdict", "won", "own", "deciding", "total", "turn", "reason", "board")})
        if use:
            out["fixes"] = p.kit.report()
        if orders:
            with open(f"{orders}/{module}-{seed}.orders", "w") as f:
                json.dump(p.recorded(), f)
        p.close()
    except Exception as e:  # a crash is a lost game, and is shown
        out.update({"verdict": "crash", "won": False, "error": f"{type(e).__name__} {e}", "where": traceback.format_exc()[-900:]})
    out["seconds"] = round(time.time() - began, 1)
    return out, lines


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("module")
    parser.add_argument("seeds", type=seeds)
    parser.add_argument("output", nargs="?")
    parser.add_argument("--orders")
    parser.add_argument("--difficulty", type=int)
    parser.add_argument("--barbarians", type=int)
    parser.add_argument("--idle", action="store_true")
    parser.add_argument("--log", action="store_true")
    parser.add_argument("--use", type=json.loads)
    args = parser.parse_intermixed_args()
    levels = {name: getattr(args, name) for name in ("difficulty", "barbarians") if getattr(args, name) is not None}
    if args.orders:
        os.makedirs(args.orders, exist_ok=True)
    jobs = [(args.module, s, args.orders, levels, args.idle, args.log, args.use) for s in args.seeds]
    results = []
    with ProcessPoolExecutor(int(os.environ.get("JOBS", os.cpu_count() or 1))) as pool:
        for out, lines in pool.map(game, jobs):
            results.append(out)
            print("\n".join(lines + [json.dumps(out)]), flush=True)
    if args.output:
        with open(args.output, "w") as f:
            f.writelines(json.dumps(r) + "\n" for r in results)
    count = {}
    for r in results:
        count[r["verdict"]] = count.get(r["verdict"], 0) + 1
    print(f"{sum(bool(r['won']) for r in results)} won of {len(results)}: {count}")


if __name__ == "__main__":
    main()
