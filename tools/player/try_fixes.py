"""Which of the common fixes helps this program in this scenario? Each is tried on the same seeds as the program alone.

try_fixes.py SCENARIO CIV SEEDS [--player MODULE] [--fixes a,b] [--keep DIR] [--jobs N]          SEEDS as 1-12,20
try_fixes.py --from GAME.orders --until TURN [--fixes a,b]                     a quick look from a position, without the program

SCENARIO and CIV may be `-`: those of the program. MODULE is a program of tools/player (`PLAYER` in it), or `idle`, which only ends its turns.
A fix may have numbers: --fixes '["rehome", {"hold_conquered": {"guards": 3}}]'. Several in one pair of braces
are tried as one: '[{"use_idle": {}, "spend_gold": {}}]'. First every fix alone; then the best one is kept and the
others are tried on top of it, until none helps (--rounds N for fewer). A fix helps if it gains more points a game than --least standard errors.

It can be stopped at any time. Finished games lie in --keep (default /tmp/totengine-tries), and the same command goes on from there; a game counts
again only if neither the engine nor the files of the program and its fixes have changed.

These are PRACTICE seeds. The best of many tries looks better than it is: part of its lead is luck. Judge it once, on fresh seeds (judge.py --use).
"""
import argparse
import ast
import hashlib
import importlib
import json
import math
import os
import statistics
import sys
import time
from concurrent.futures import ProcessPoolExecutor, as_completed

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
ROOT = os.path.dirname(os.path.dirname(HERE))

from fixes import fixed, names, parsed
from judge import counted, seeds
from skills import Player


class Idle(Player):
    """Only ends its turns: what the fixes are worth alone."""

    def play(self):
        while not self.over:
            self.end_turn()
        return self.over


def player_of(module):
    if module == "idle":
        return Idle, None, None
    m = importlib.import_module(module)
    return m.PLAYER, getattr(m, "SCENARIO", None), getattr(m, "CIV", None)


# What a game depends on, so that an old one is not taken for a new one.

def files_of(name, seen=None):
    """The file of a module of ours and all that it imports of ours."""
    seen = set() if seen is None else seen
    path = os.path.join(HERE, *name.split(".")) + ".py"
    path = path if os.path.exists(path) else os.path.join(HERE, *name.split("."), "__init__.py")
    if path in seen or not os.path.exists(path):
        return seen
    seen.add(path)
    with open(path) as f:
        tree = ast.parse(f.read())
    for node in ast.walk(tree):
        for name in [a.name for a in node.names] if isinstance(node, ast.Import) else [node.module] if isinstance(node, ast.ImportFrom) and node.module else []:
            files_of(name, seen)
    return seen


def digest(paths):
    h = hashlib.sha256()
    for p in sorted(paths):
        with open(p, "rb") as f:
            h.update(os.path.basename(p).encode() + f.read())
    return h.hexdigest()[:12]


def marks(module, uses, program):
    """A mark for the engine and the program's text, and one for the fixes."""
    base = {program} | (files_of(module) if module != "idle" else {os.path.join(HERE, "skills.py"), os.path.join(HERE, "seat.py")})
    more = set().union(*(files_of(f"fixes.{n}") for n, _ in parsed(uses))) if uses else set()
    return digest(base), digest(more) if uses else "alone"


def called(uses):
    return " + ".join(n + (f" {json.dumps(k, sort_keys=True)}" if k else "") for n, k in parsed(uses)) or "the program alone"


def score(end, hello, civ):
    """What the game brought, more being better: our points, or, where another side's objectives decide for everybody, those points against us."""
    scenario = hello.get("scenario") or {}
    decides = (scenario.get("thresholds") or {}).get("protagonist")
    if decides in (None, 0, civ):
        return end.get("own") or 0
    worst = sum(o["points"] for o in scenario.get("objectives") or [])
    return -(end["deciding"] if end.get("deciding") is not None else 0 if end.get("won") else worst)


def worth(g):
    """Of a kept game; a crash is worth what it says."""
    return g.get("score", g.get("own") or 0)


def game(job):
    module, scenario, civ, seed, uses, levels, path = job
    began = time.time()
    base, _, _ = player_of(module)
    bad = []

    class Watched(counted(fixed(base, uses))):
        def end_turn(self):
            if not self.over:
                bad.append(sum(bool(c["disorder"]) for c in self.state["cities"]))
            return super().end_turn()
    out = {"seed": seed, "use": uses}
    try:
        p = Watched(scenario, civ, seed, **levels)
        out["score"] = score({}, p.hello, civ)      # for a crash
        end = p.play()
        out.update({k: end.get(k) for k in ("won", "own", "deciding", "verdict", "turn", "reason", "board")})
        # A game that ended otherwise than at the deadline counts no points; a victory of the author's own says so in `ending`.
        out["won"], out["score"] = bool(end.get("won")), score(end, p.hello, civ)
        out.update(gold=p.state["civ"]["gold"], cities=len(p.state["cities"]), fixes=p.kit.report(), attacks=p.attacks)
        with open(path + ".orders", "w") as f:
            json.dump(p.recorded(), f)
        p.close()
    except Exception as e:  # a crash is a lost game, and is shown
        out.update(won=False, own=0, error=f"{type(e).__name__} {e}")
    out.update(disorder=round(statistics.mean(bad), 2) if bad else 0, seconds=round(time.time() - began, 1))
    with open(path + ".part", "w") as f:
        json.dump(out, f)
    os.replace(path + ".part", path)
    return out


class Trials:
    def __init__(self, a):
        self.a = a
        self.levels = {k: v for k, v in (("difficulty", a.difficulty), ("barbarians", a.barbarians)) if v is not None}
        self.program = os.environ.get("SEAT", f"{ROOT}/target/release/examples/seat")
        os.makedirs(a.keep, exist_ok=True)

    def path(self, uses, seed):
        mark = marks(self.a.player, uses, self.program)
        key = json.dumps([self.a.scenario, self.a.civ, self.levels, parsed(uses), mark], sort_keys=True)
        return os.path.join(self.a.keep, f"{self.a.player}-{'+'.join(n for n, _ in parsed(uses)) or 'alone'}-{hashlib.sha256(key.encode()).hexdigest()[:8]}-{seed}.json")

    def play(self, kits):
        """The games of these lists of fixes, the results by list. The first is what the others are measured against: a list that leaves the games of
        the first --idle seeds as they were, order for order, has nothing to do here, and the rest of its games are not played."""
        first = self.a.seeds[: self.a.idle] if 0 < self.a.idle < len(self.a.seeds) else []
        if not first:
            return self.games(kits, self.a.seeds)
        out = self.games(kits, first)
        busy = [i for i, games in enumerate(out) if i == 0 or any(not g.get("board") or g["board"] != b.get("board") for g, b in zip(games, out[0]))]
        for i, games in zip(busy, self.games([kits[i] for i in busy], self.a.seeds[len(first):])):
            out[i] += games
        for i in set(range(len(kits))) - set(busy):
            out[i] += [{**g, "use": kits[i], "fixes": {}, "not_played": True} for g in out[0][len(first):]]
        return out

    def games(self, kits, seeds):
        """All of these games that are not kept yet."""
        out, jobs = [[None] * len(seeds) for _ in kits], {}
        for j, seed in enumerate(seeds):        # seed by seed, so that a stop leaves pairs
            for i, uses in enumerate(kits):
                path = self.path(uses, seed)
                if os.path.exists(path):
                    with open(path) as f:
                        out[i][j] = json.load(f)
                else:
                    jobs[i, j] = (self.a.player, self.a.scenario, self.a.civ, seed, uses, self.levels, path)
        began, n = time.time(), 0
        with ProcessPoolExecutor(self.a.jobs) as pool:
            running = {pool.submit(game, job): key for key, job in jobs.items()}
            for done in as_completed(running):
                i, j = running[done]
                out[i][j], n = done.result(), n + 1
                if n % 10 == 0 or n == len(jobs):
                    spent = time.time() - began
                    print(f"  {n} of {len(jobs)} games, {spent / 60:.0f} min, about {spent / n * (len(jobs) - n) / 60:.0f} to go", file=sys.stderr, flush=True)
        return out


def compared(games, base):
    """What a list of fixes is worth against the other games on the same seeds."""
    d = [worth(g) - worth(b) for g, b in zip(games, base)]
    told = lambda key: statistics.mean(sum(f[key] for f in g.get("fixes", {}).values()) for g in games)
    return {"gain": statistics.mean(d), "error": statistics.stdev(d) / len(d) ** 0.5 if len(d) > 1 else float("inf"), "better": sum(x > 0 for x in d), "same": sum(x == 0 for x in d),
            "worse": sum(x < 0 for x in d), "won": sum(g["won"] for g in games), "points": statistics.mean(map(worth, games)),
            "disorder": statistics.mean(g["disorder"] for g in games), "seconds": statistics.mean(g["seconds"] for g in games),
            "gold": told("gold"), "hopeless": statistics.mean((g.get("attacks") or {}).get("hopeless_lost", 0) for g in games), "orders": told("orders"), "refused": told("refused"), "crashes": sum("error" in g for g in games),
            "not_played": sum("not_played" in g for g in games)}


def seeds_for(gain, error, n):
    """So many seeds would show a difference of this size four times in five (two-sided, 5%), if the games go on to differ as much as these."""
    return math.ceil((2.8 * error * n ** 0.5 / gain) ** 2) if gain and 0 < error < math.inf else 0


def power(rows, n):
    """What these seeds can show at all, in words."""
    errors = sorted(c["error"] for c in rows if 0 < c["error"] < float("inf"))
    if not errors:
        return "No fix changed any game's points: nothing can be said of their worth here."
    return (f"What {n} seeds can show: with the usual spread of these games only a difference of about {2.8 * errors[len(errors) // 2]:.1f} points a game or more. A smaller gain or loss in the table is not proved, nor is it disproved.")


def luck(tries):
    """So many standard errors the best of this many tries is ahead on average when none of them does anything."""
    return statistics.NormalDist().inv_cdf((tries - 0.375) / (tries + 0.25)) if tries > 1 else 0.0


def helps(c, least):
    """More points than luck of `least` standard errors would bring. All games the same is no help."""
    return c["gain"] > 0 and c["gain"] > least * c["error"]


HEAD = "| With | Points a game | Gained | Better / same / worse | Won | Towns in disorder | Hopeless attacks lost | Gold paid by fixes | Their orders / refusals | Seconds | Seeds to prove it |\n| --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | --- | ---: | ---: |"


def row(name, c, n):
    crash = f" **{c['crashes']} crashed**" if c["crashes"] else ""
    crash += f" (nothing to do on {n - c['not_played']} seeds, no more played)" if c["not_played"] else ""
    return (f"| {name}{crash} | {c['points']:.2f} | {c['gain']:+.2f} ± {c['error']:.2f} | {c['better']} / {c['same']} / {c['worse']} | {c['won']} of {n} | {c['disorder']:.2f} | {c['hopeless']:.1f} | "
            f"{c['gold']:.0f} | {c['orders']:.0f} / {c['refused']:.0f} | {c['seconds']:.0f} | {seeds_for(c['gain'], c['error'], n) or '-'} |")


def climb(trials, uses, least, rounds, say=print):
    """The rounds; returns the list of fixes that is left at the end."""
    kept, left, n, tries, k = [], list(uses), len(trials.a.seeds), 0, 0
    while left and k < rounds:
        k += 1
        kits = [kept] + [kept + [u] for u in left]
        played = trials.play(kits)
        rows = [compared(g, played[0]) for g in played]
        tries += len(left)
        say(f"\nRound {k}: {'each fix alone' if not kept else 'on top of ' + called(kept)}, seeds {trials.a.seeds_text}"
            + ("\n\nAnother side's points decide here: they are counted against us, so -38 is better than -40." if rows[0]["points"] < 0 else "") + f"\n\n{HEAD}")
        say(row(called(kept), rows[0], n).replace("+0.00 ± 0.00", "-"))
        order = sorted(range(len(left)), key=lambda i: (-rows[i + 1]["gain"], -rows[i + 1]["won"]))
        for i in order:
            say(row(called([left[i]]), rows[i + 1], n))
        for games in played:
            for g in games:
                if "error" in g:
                    say(f"\ncrash: {called(g['use'])}, seed {g['seed']}: {g['error']}")
        say("\n" + power(rows[1:], n))
        best = order[0]
        if not helps(rows[best + 1], least):
            say(f"\nNothing {'more ' if kept else ''}helps by more than {least} standard errors.")
            break
        ahead = rows[best + 1]["gain"] / rows[best + 1]["error"] if rows[best + 1]["error"] else math.inf
        say(f"\nThe best is {ahead:.1f} standard errors ahead. Of {tries} tries that do nothing at all the best would be about {luck(tries):.1f} ahead, by luck.")
        kept = kept + [left.pop(best)]
        say(f"\nKept: {called(kept)}")
    say(f"\nAfter {tries} tries on {n} seeds: {called(kept)}.")
    if kept:
        t = trials.a
        seat = f"STANDARD_SEAT='{json.dumps([t.scenario, t.civ])}' " if t.player == "standard" else ""
        levels = "".join(f" --{k} {v}" for k, v in (("difficulty", getattr(t, "difficulty", None)), ("barbarians", getattr(t, "barbarians", None))) if v is not None)
        judge = f"{seat}python3 tools/player/judge.py {t.player} FRESH-SEEDS{levels}"
        say("This is practice. The best of many tries looks better than it is, for part of its lead is luck on these seeds. Write down the criterion now, "
            f"then judge once on at least 24 seeds that nobody has played, with the fixes and without:\n  {judge} --use '{json.dumps(kept)}'\n  {judge}")
    return kept


def listed(text):
    return json.loads(text) if text.lstrip().startswith("[") else [t for t in text.split(",") if t]


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("scenario", nargs="?")
    p.add_argument("civ", nargs="?")
    p.add_argument("seeds_text", nargs="?", metavar="seeds")
    p.add_argument("--player", default="standard")
    p.add_argument("--fixes", type=listed, default=names())
    p.add_argument("--keep", default="/tmp/totengine-tries")
    p.add_argument("--jobs", type=int, default=os.cpu_count() or 1)
    p.add_argument("--idle", type=int, default=3, help="a fix that changes nothing on so many seeds is not played on (0: always all)")
    p.add_argument("--rounds", type=int, default=99)
    p.add_argument("--least", type=float, default=1.0, help="standard errors that a gain must exceed")
    p.add_argument("--difficulty", type=int)
    p.add_argument("--barbarians", type=int)
    p.add_argument("--from", dest="start", help="a record or checkpoint: a quick look from there")
    p.add_argument("--until", type=int, help="with --from: the turn to stop at")
    a = p.parse_args()
    for use in a.fixes:
        importlib.import_module("fixes").Kit([use])     # a wrong name is told now, and every fix is read before a file changes
    if a.start:
        if not a.until:
            p.error("--from needs --until")
        from city_trials import look_at
        return look_at(a.start, a.until, a.fixes, a.jobs)
    if not a.seeds_text:
        p.error("SCENARIO, CIV and SEEDS")
    _, scenario, civ = player_of(a.player)
    a.scenario = scenario if a.scenario == "-" else a.scenario
    a.civ = civ if a.civ == "-" else int(a.civ)
    a.seeds = seeds(a.seeds_text)
    climb(Trials(a), a.fixes, a.least, a.rounds)


if __name__ == "__main__":
    main()
