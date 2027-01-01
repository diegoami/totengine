"""What becomes of the towns that a side wins: how many men stand in each as the turn ends, whether and when it is lost again, and what it was worth.

holding.py SCENARIO CIV SEEDS '["guard_objectives", "take_objectives"]' [--difficulty 2]     the standard AI with these fixes; a line of JSON a game, and a summary

A town counts as won when it is ours at the end of a turn and was not before: taken, taken back, bought or founded.
"""
import argparse
import json
import statistics
from concurrent.futures import ProcessPoolExecutor

import standard
from judge import seeds
from tactics import View, at


def game(job):
    scenario, civ, seed, use, levels = job
    open_, done = {}, []

    class Watched(standard.led(use=use)):
        held = None

        def end_turn(self):
            view, turn = View(self), self.state["turn"]
            if self.held is not None:
                self.gone(self.held - set(view.home), turn)
                for p in set(view.home) - self.held:
                    men = [u for u in view.ours.get(p, []) if view.kind(u)["domain"] == 0 and view.kind(u)["role"] < 5]
                    open_[p] = dict(town=view.home[p]["name"], points=view.points.get(p, 0), turn=turn, men=len(men),
                                    guards=sum(view.defender(view.kind(u)) for u in men), near=len(view.nearby(p)), lost=None)
            self.held = set(view.home)
            result = super().end_turn()
            if not self.over:
                lost = self.held - {at(c) for c in self.state["cities"]}
                self.gone(lost, self.state["turn"])
                self.held -= lost
            return result

        def gone(self, places, turn):
            for p in places:
                if p in open_:
                    done.append({**open_.pop(p), "lost": turn})

    p = Watched(scenario, civ, seed, **levels)
    end = p.play()
    p.close()
    return dict(seed=seed, own=end.get("own"), last=end.get("turn"), towns=done + list(open_.values()))


def summary(games):
    towns = [t for g in games for t in g["towns"]]
    worth = [t for t in towns if t["points"]]
    each = lambda n: f"{n / len(games):.1f}"
    out = [f"{len(games)} games. Won a game: {each(len(towns))} towns, {each(len(worth))} of them with points; lost again {each(sum(bool(t['lost']) for t in worth))} of these; "
           f"points still held at the end: {each(sum(t['points'] for t in worth if not t['lost']))}."]
    days = [t["lost"] - t["turn"] for t in towns if t["lost"]]
    if days:
        out.append(f"Turns from winning to losing: {min(days)} to {max(days)}, median {statistics.median(days):.0f}.")
    for name, few, many in (("no man", 0, 0), ("one man", 1, 1), ("two men", 2, 2), ("three and more", 3, 10 ** 6)):
        these = [t for t in towns if few <= t["men"] <= many]
        if these:
            out.append(f"{name} in it that evening: {len(these)} towns, {sum(bool(t['lost']) and t['lost'] - t['turn'] <= 5 for t in these)} lost within five turns, {sum(bool(t['lost']) for t in these)} ever.")
    return out


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("scenario")
    p.add_argument("civ", type=int)
    p.add_argument("seeds")
    p.add_argument("use", type=json.loads)
    p.add_argument("--difficulty", type=int)
    a = p.parse_args()
    levels = {} if a.difficulty is None else {"difficulty": a.difficulty}
    with ProcessPoolExecutor() as pool:
        games = list(pool.map(game, [(a.scenario, a.civ, s, a.use, levels) for s in seeds(a.seeds)]))
    print("\n".join([json.dumps(g) for g in games] + summary(games)))


if __name__ == "__main__":
    main()
