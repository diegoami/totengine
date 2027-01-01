"""Why does the standard AI not win here? A page of facts about one side of a scenario, from whole games that it plays by itself.

why_lost.py SCENARIO CIV SEEDS [--lineup original-units-1] [--jobs N] [--keep DIR] [--objectives N]     SEEDS as 1-6,20

It needs CIVTOT_HOME and `cargo build --release -p totui --example whole_game`. The games are those of the arena and of the clients'
"Watch" with the same seed. It says what each game ended with; points, cities, soldiers and gold by turn; each objective that
was lost, when, to whom, and how well it was held; each that was never won, who had it, how far it lies and whether anybody
went there; where soldiers stood idle; with whom there was war; towns in disorder and starving, units lost without a battle, and blows at bad odds.
Under "Try" it names the common fixes for what it measured (docs/play/common-fixes.md).

It looks at the whole board, which no side sees. A tweak must do with what its side sees. --keep DIR keeps the games for the next look: they hold
names of the installation, so leave that folder outside the repository.
"""
import argparse
import json
import os
import subprocess
import sys
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from statistics import mean

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skills import battle

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
IDLE = 10       # so many turns at one place, and a soldier is idle
LAND, WILD = 0, "barbarians"
FORM = 2        # of the kept games: 2 has disorder, food, homes and who is gone
POOR = 0.4      # a blow with less chance than this is one at bad odds


def seeds_of(text):
    out = []
    for part in text.split(","):
        a, _, b = part.partition("-")
        out += range(int(a), int(b or a) + 1)
    return out


def play(scenario, lineup, seed, keep=None, levels=()):
    """The lines of a game, out of the folder `keep` if they are there."""
    name = "".join(c if c.isalnum() else "-" for c in f"{os.path.basename(scenario)}-{lineup}-{seed}-form{FORM}" + "".join("-" + l for l in levels)) + ".jsonl"
    path = keep and os.path.join(keep, name)
    if path and os.path.exists(path):
        with open(path) as f:
            return [json.loads(line) for line in f]
    if not os.path.exists(scenario):
        scenario = os.path.join(os.environ.get("CIVTOT_HOME", ""), scenario)
    program = os.environ.get("WHOLE_GAME", f"{ROOT}/target/release/examples/whole_game")
    if not os.path.exists(program):
        raise SystemExit(f"{program} is missing. Build it: cargo build --release -p totui --example whole_game. If it lies elsewhere, name it in WHOLE_GAME.")
    done = subprocess.run([program, scenario, lineup, str(seed), *levels], capture_output=True, text=True)
    if done.returncode:
        raise SystemExit(f"seed {seed}: {done.stderr.strip()[-600:]}")
    if path:
        os.makedirs(keep, exist_ok=True)
        with open(path + ".part", "w") as f:
            f.write(done.stdout)
        os.replace(path + ".part", path)
    return [json.loads(line) for line in done.stdout.splitlines()]


class Game:
    """One game as one side had it."""

    def __init__(self, lines, civ):
        self.head, self.rounds, self.end = lines[0], lines[1:-1], lines[-1]
        self.civ, self.names = civ, {0: WILD, **{c: n for c, n in self.head["civs"]}}
        self.kinds = self.head["kinds"]
        self.boards = [self.head["begins"], *self.rounds]
        self.cities = dict(map(tuple, self.head["cities"]))
        self.place = {c[0]: (c[2], c[3]) for c in self.boards[0]["cities"]}
        self.goals = dict(map(tuple, self.head["objectives"]))
        self.verdict = ((self.end.get("verdicts") or [None] * 8)[civ] or [None, None])[1]
        self.points = [b["points"][civ] for b in self.boards]
        t = self.head["thresholds"] or {}
        self.won = "Victory" in (self.verdict or "")
        # Where another side's objectives decide for everybody, one's own points are not what was missing.
        own = t.get("protagonist") in (None, 0, civ)
        self.short = 0 if self.won or not own else max(t.get("marginal_victory", 0) - self.points[-1], 0)

    def points_of(self, civ):
        return self.rounds[-1]["points"][civ]

    def apart(self, a, b):
        dx, dy = abs(a[0] - b[0]), abs(a[1] - b[1])
        if not self.head["flat"]:
            dx = min(dx, self.head["width"] - dx)
        return (dx + dy) // 2

    def soldier(self, kind):
        """A land unit that is made for fighting."""
        k = self.kinds[kind]
        return k["domain"] == LAND and (k["attack"] or 0) > 0 and (k["role"] or 0) < 5

    def guards(self, board, at):
        """The land units of whoever they are that stand there."""
        return [u for u in board["units"] if (u[3], u[4]) == at and self.kinds[u[2]]["domain"] == LAND and (self.kinds[u[2]]["role"] or 0) < 5]

    def owners(self, slot):
        """Who has the city as each turn ends; None when it is gone."""
        return [next((c[1] for c in b["cities"] if c[0] == slot), None) for b in self.boards]

    def losses(self):
        """Objectives that were ours and then not: slot, turn, to whom, and how many held it the turn before."""
        for slot in self.goals:
            had = self.owners(slot)
            for i in range(1, len(had)):
                if had[i - 1] == self.civ != had[i]:
                    yield slot, self.boards[i]["turn"], had[i], len(self.guards(self.boards[i - 1], self.place[slot]))

    def attacks(self, slot):
        """Our blows at who stands there: turn and whether it was won."""
        x, y = self.place[slot]
        return [(r["turn"], f[6]) for r in self.rounds for f in r["fights"] if f[0] == self.civ and (f[4], f[5]) == (x, y)]

    def idle(self):
        """The soldiers of each turn that have stood at one place for long, and how many there are in all."""
        since, out = {}, []
        for b in self.boards:
            now = {(u[5], u[0]): (u[3], u[4]) for u in b["units"] if u[1] == self.civ and self.soldier(u[2])}
            since = {i: (at, since[i][1] + 1 if i in since and since[i][0] == at else 0) for i, at in now.items()}
            out.append((Counter(at for at, n in since.values() if n >= IDLE), len(now)))
        return out

    # Trouble at home: what the boards and the news of each round say of it.

    def troubled(self):
        """Turn by turn our towns in disorder, those that starve, and all."""
        mine = [[c for c in b["cities"] if c[1] == self.civ and len(c) > 7] for b in self.boards]
        return [(sum(bool(c[6]) for c in cs), sum(c[7] < 0 for c in cs), len(cs)) for cs in mine]

    def chance(self, a, d):
        """A blow of one kind at another as the rules have them: both whole, no veterans, flat ground, the other dug in."""
        a, d = self.kinds[a], self.kinds[d]
        if "hp" not in a or not a["attack"]:
            return None
        whole = lambda k: k["hp"] if k["hp"] >= 10 else k["hp"] * 10
        return battle(a["attack"] * 8, (d["defense"] or 0) * 12, -(-whole(d) // max(a["firepower"], 1)), -(-whole(a) // max(d["firepower"], 1)))

    def blows(self):
        """Our soldiers' attacks on soldiers: how many, how many lost, how many at bad odds, and how many of those lost."""
        out = [0, 0, 0, 0]
        for r in self.rounds:
            for f in r["fights"]:
                if f[0] != self.civ or self.kinds[f[1]]["domain"] != LAND or self.kinds[f[3]]["domain"] != LAND:
                    continue
                p = self.chance(f[1], f[3])
                poor = p is not None and p < POOR
                for k, yes in enumerate((True, not f[6], poor, poor and not f[6])):
                    out[k] += yes
        return out

    def vanished(self):
        """Soldiers of ours that went without a battle: (with their home town, from a town whose units cost more shields than it makes,
        otherwise: used up or disbanded by choice). The game does not say why; the second is read from the town's shields that day."""
        with_home = short = other = 0
        for before, now in zip(self.boards, self.rounds):
            if "gone" not in now:
                continue
            fought = {(f[4], f[5]) for f in now["fights"]}
            fell = Counter(f[1] for f in now["fights"] if f[0] == self.civ and not f[6])
            away = {(g[2], g[3], g[1]) for g in now["gone"] if g[0] == self.civ and g[4] is None}
            here = {(u[5], u[0]) for u in now["units"]}
            poor = {c[0] for b in (before, now) for c in b["cities"] if c[1] == self.civ and len(c) > 8 and c[8] < 0}
            held = {c[0] for c in now["cities"] if c[1] == self.civ}
            owned = {c[0] for c in before["cities"] if c[1] == self.civ}
            for u in before["units"]:
                if u[1] != self.civ or (u[5], u[0]) in here or not self.soldier(u[2]) or (u[3], u[4]) in fought:
                    continue
                if u[6] in owned and u[6] not in held:
                    with_home += 1
                elif fell[u[2]]:
                    fell[u[2]] -= 1
                elif (u[3], u[4], u[2]) in away:
                    short, other = short + (u[6] in poor), other + (u[6] not in poor)
        return with_home, short, other

    def war(self):
        """With whom there was war, and on which turns it began and ended."""
        bonds, out = list(self.head["bonds"][self.civ]), defaultdict(list)
        for c, bond in enumerate(bonds):
            if bond and c in self.names:
                out[c].append((self.boards[0]["turn"], bond))
        for r in self.rounds:
            for by, other, now in r["pacts"]:
                if self.civ in (by, other):
                    told = out[other if by == self.civ else by]
                    if not told or told[-1][1] != now:
                        told.append((r["turn"], now))
        return out


def at_turns(game, every):
    """Indexes of the boards to be told of: the first, every so many, and the last."""
    n = len(game.boards)
    return sorted({0, n - 1, *range(every, n, every)})


def some(values, fmt="{:.0f}"):
    values = list(values)
    return fmt.format(mean(values)) if values else "-"


def page(games, most=40):
    """The page as lines."""
    g, n = games[0], len(games)
    civ, name = g.civ, g.names.get(g.civ, f"civilization {g.civ}")
    t = g.head["thresholds"] or {}
    out = [f"{name} (civ {civ}), {n} games, {g.head['lineup']}, seeds {', '.join(str(x.head['seed']) for x in games)}",
           f"Difficulty {g.head['difficulty']}, barbarians {g.head['barbarian_level']}; the boards of turn {g.boards[0]['turn']} to {g.boards[-1]['turn']}"]
    if t.get("protagonist") not in (None, 0, civ):
        holder = t["protagonist"]
        out += [f"NOTE: {name} is not the side whose objectives decide. Those of {g.names.get(holder)} (civ {holder}) decide for everybody, and {name} wins by keeping them low:",
                f"at the end {g.names.get(holder)} must have {t['marginal_defeat']} points or fewer (a marginal victory for {name}), or {t['decisive_defeat']} or fewer (a decisive one); "
                f"they begin with {g.boards[0]['points'][holder]} and had {', '.join(str(x.points_of(holder)) for x in games)} at the end of these games."]
    if not g.goals:
        return out + ["No objectives decide this scenario."]
    need = t.get("marginal_victory", 0)
    whose = "this side" if t.get("protagonist") in (None, 0, civ) else g.names.get(t["protagonist"])
    out.append(f"For {whose} a marginal victory needs {need} points, a decisive one {t.get('decisive_victory')}; there are {sum(g.goals.values())}, and {name} begins with {g.points[0]}.")

    if g.head.get("wonders_count"):
        mine = sum(n for slot, n in g.head["wonders"] if slot in {c[0] for c in g.boards[0]["cities"] if c[1] == civ})
        out.append(f"POINTS MAY ALSO COME FROM WONDERS: each is a point for whoever has its city. {sum(n for _, n in g.head['wonders'])} stand as it begins, {mine} of them ours; up to 28 can be.")

    out += ["", "== How they ended =="]
    for x in games:
        best = max(range(len(x.points)), key=x.points.__getitem__)
        out.append(f"seed {x.head['seed']:6}: {x.points[-1]:3} points, {x.verdict or 'no verdict'}" + (f", {x.short} short of a victory" if x.short else "")
                   + f"; at best {x.points[best]} on turn {x.boards[best]['turn']}")

    out += ["", "== By turn, means ==", "turn points cities soldiers idle   gold"]
    idle = {id(x): x.idle() for x in games}
    for i in at_turns(g, max(len(g.boards) // 12, 1)):
        with_it = [x for x in games if len(x.boards) > i]
        count = lambda x: sum(c[1] == civ for c in x.boards[i]["cities"])
        out.append(f"{g.boards[i]['turn']:4} {some((x.points[i] for x in with_it), '{:.1f}'):>6} {some(map(count, with_it)):>6} "
                   f"{some(idle[id(x)][i][1] for x in with_it):>8} {some(sum(idle[id(x)][i][0].values()) for x in with_it):>4} "
                   f"{some(x.boards[i]['gold'][civ] for x in with_it):>6}")
    half = [b["gold"][civ] for x in games for b in x.boards[len(x.boards) // 2:]]
    out.append(f"Gold of the second half: {some(half)} on average, never below {min(half)}.")

    lost = defaultdict(list)
    for x in games:
        for slot, turn, to, guards in x.losses():
            lost[slot].append((turn, to, guards))
    out += ["", "== Objectives that were ours and were lost ==", "city                 points  lost in games  turns (to whom, land units in it the turn before); held at the end"]
    last = {slot: sum(x.owners(slot)[-1] == civ for x in games) for slot in g.goals}
    for slot, all_ in sorted(lost.items(), key=lambda p: -g.goals[p[0]] * (n - last[p[0]])):
        in_games = sum(any(s == slot for s, *_ in x.losses()) for x in games)
        told = ", ".join(f"{turn} ({g.names.get(to, 'destroyed')}, {guards})" for turn, to, guards in sorted(all_, key=lambda x: x[0])[:6])
        out.append(f"{g.cities[slot]:20} {g.goals[slot]:6} {in_games:8} of {n}    {told}{' ...' if len(all_) > 6 else ''}; {last[slot]} of {n}")
    if not lost:
        out.append("none")
    kept = [slot for slot in g.goals if g.owners(slot)[0] == civ and slot not in lost]
    out.append("Never lost: " + (", ".join(g.cities[s] for s in kept) or "none"))

    out += ["", "== Objectives that are somebody else's, the nearest first ==",
            "city                 points  from ours  has it at the end   bond then   we attacked it (games, blows, won, first turn)   its land units, mean; ours at the end"]
    home = [g.place[c[0]] for c in g.boards[0]["cities"] if c[1] == civ] or [(0, 0)]
    others = [s for s in g.goals if g.owners(s)[0] != civ]
    untried = []
    for slot in sorted(others, key=lambda s: min(g.apart(g.place[s], h) for h in home))[:most]:
        far = min(g.apart(g.place[slot], h) for h in home)
        holders = Counter(x.owners(slot)[-1] for x in games)
        blows = [(x, x.attacks(slot)) for x in games]
        there = [b for _, b in blows if b]
        holder = holders.most_common(1)[0][0]
        bonds = Counter((x.war()[holder] or [(0, "no contact")])[-1][1] for x in games) if holder not in (None, civ, 0) else Counter(["-"])
        guards = [len(x.guards(x.boards[i], x.place[slot])) for x in games for i in range(0, len(x.boards), 10) if x.owners(slot)[i] != civ]
        tried = f"{len(there)}, {sum(map(len, there))}, {sum(w for b in there for _, w in b)}, {min((b[0][0] for b in there))}" if there else "never"
        if not there and not any(civ in x.owners(slot) for x in games):
            untried.append((far, slot, holder))
        who = ", ".join(f"{g.names.get(c, 'destroyed')} {k}" for c, k in holders.most_common(2))
        out.append(f"{g.cities[slot]:20} {g.goals[slot]:6} {far:10}  {who:30} {bonds.most_common(1)[0][0]:10}  {tried:24} {some(guards, '{:.1f}'):>5}; {last[slot]} of {n}")

    out += ["", f"== Where soldiers stood {IDLE} turns and longer, in the second half =="]
    stands = Counter()
    for x in games:
        rows = idle[id(x)][len(x.boards) // 2:]
        for c, _ in rows:
            for at, k in c.items():
                stands[at] += k / len(rows) / n
    city = {g.place[s]: g.cities[s] for s in g.place}
    for at, k in stands.most_common(12):
        out.append(f"{k:5.1f} at {city.get(at, f'{at[0]},{at[1]}')}{' (objective)' if any(g.place[s] == at for s in g.goals) else ''}")

    trouble = [x.troubled() for x in games]
    knows = bool(g.rounds) and "gone" in g.rounds[0]
    if knows:
        out += ["", "== Trouble at home, means of a game =="]
        days = mean(len(t) for t in trouble)
        riots, hungry, towns = (mean(sum(row[k] for row in t) for t in trouble) for k in range(3))
        gone = [x.vanished() for x in games]
        home, short_of, other = (mean(v[k] for v in gone) for k in range(3))
        blows = [mean(b[k] for b in map(Game.blows, games)) for k in range(4)]
        out.append(f"Towns in disorder: {riots / days:.1f} each turn of {towns / days:.0f}.")
        out.append(f"Towns that starve: {hungry / days:.1f} each turn.")
        out.append(f"Soldiers gone without a battle: {home:.1f} with their home town, {short_of:.1f} of towns with fewer shields than their units cost, {other:.1f} otherwise (used up, or disbanded by choice).")
        out.append(f"Attacks by land: {blows[0]:.0f}, {blows[1]:.0f} lost; {blows[2]:.0f} of them at odds under {POOR} by the rules alone (both whole, flat ground, dug in), {blows[3]:.0f} of these lost.")

    out += ["", "== War and peace, a line a game =="]
    for x in games:
        told = [f"{x.names.get(c, c)}: " + ", ".join(f"{bond} from {turn}" for turn, bond in all_[:6]) + (" ..." if len(all_) > 6 else "") for c, all_ in sorted(x.war().items())]
        out.append(f"seed {x.head['seed']}: " + ("; ".join(told) or "no contact"))

    out += ["", "== What stands out =="]
    out.append(f"- {sum(x.won for x in games)} of {n} games were won.")
    short = [x.short for x in games if x.short]
    if short:
        out.append(f"- Short of a victory in {len(short)}: by {min(short)} points at the least, by {some(short, '{:.1f}')} on average.")
    weak = [(s, [q for _, _, q in all_]) for s, all_ in lost.items() if last[s] < n]
    empty = [g.cities[s] for s, q in weak if min(q) <= 1]
    if empty:
        out.append(f"- Lost with one land unit or none in it: {', '.join(empty)}. A bigger garrison there is the first thing to try.")
    near = [f"{g.cities[s]} ({g.goals[s]} point{'s' * (g.goals[s] > 1)}, {far} from ours, {g.names.get(h, 'nobody')})" for far, s, h in sorted(untried)[:6]]
    if near:
        out.append(f"- Never attacked and never ours: {', '.join(near)}.")
    still = mean(sum(idle[id(x)][-1][0].values()) for x in games)
    if still >= 5:
        out.append(f"- {still:.0f} soldiers stand idle at the end, of {some(idle[id(x)][-1][1] for x in games)}.")
    if half and mean(half) > 1000:
        out.append(f"- {some(half)} gold lie unused in the second half.")

    tries = []      # the first measures the most, and is the first to try
    if empty:
        tries.append(("guard_objectives", "point towns fell with one unit or none in them"))
    won_and_lost = sum(any(o != civ for o in x.owners(slot)[: [b["turn"] for b in x.boards].index(turn)]) for x in games for slot, turn, _, _ in x.losses())
    if won_and_lost >= max(1, n // 2):
        tries.append(("hold_conquered", f"{won_and_lost / n:.1f} point towns a game were won and lost again"))
    if still >= 5:
        tries.append(("use_idle", f"{still:.0f} soldiers stand idle at the end"))
    if half and mean(half) > 1000:
        tries.append(("spend_gold", f"{some(half)} gold unused"))
    if knows:
        if riots / days >= 0.5:
            tries += [("calm_cities", f"{riots / days:.1f} towns in disorder each turn"), ("brake_growth", "the same, before it begins")]
        if home + short_of >= 3:
            tries.append(("rehome", f"{home + short_of:.0f} soldiers a game gone with their town or for want of shields"))
        if blows[2] >= 10 and blows[3] > blows[2] / 2:
            tries.append(("good_odds", f"{blows[3]:.0f} blows a game lost at bad odds"))
        if hungry / days >= 0.5:
            tries.append(("no_starving", f"{hungry / days:.1f} starving towns each turn"))
    near_miss = [x for x in games if x.short and max(x.points) >= x.points[-1] + x.short]
    if near_miss:
        tries.append(("last_days", f"{len(near_miss)} games had enough points once and not at the end"))
    there = fixes_there()
    tries = [(name + ("" if name in there else " (not written yet)"), why) for name, why in tries]
    out += ["", "== Try ==", "try: " + (", ".join(name for name, _ in tries) or "no common fix fits what was measured")]
    out += [f"- {name}: {why}" for name, why in tries]
    if tries:
        out.append("What each does, and how to try them on the same seeds: docs/play/common-fixes.md.")
    return out


def fixes_there():
    here = os.path.join(os.path.dirname(os.path.abspath(__file__)), "fixes")
    return {f[:-3] for f in os.listdir(here) if f.endswith(".py")}


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("scenario")
    p.add_argument("civ", type=int)
    p.add_argument("seeds")
    p.add_argument("--lineup", default="original-units-1")
    p.add_argument("--jobs", type=int, default=os.cpu_count() or 1)
    p.add_argument("--keep")
    p.add_argument("--difficulty", type=int, help="0 to 5, in place of the scenario's own")
    p.add_argument("--barbarians", type=int, help="0 to 3, likewise")
    p.add_argument("--objectives", type=int, default=40, help="so many of the others' at most")
    a = p.parse_args()
    levels = [f"{name}={level}" for name, level in (("difficulty", a.difficulty), ("barbarians", a.barbarians)) if level is not None]
    with ThreadPoolExecutor(a.jobs) as pool:
        games = list(pool.map(lambda s: Game(play(a.scenario, a.lineup, s, a.keep, levels), a.civ), seeds_of(a.seeds)))
    if a.civ not in games[0].names:
        sys.exit(f"civilization {a.civ} is not there: {games[0].names}")
    print("\n".join(page(games, a.objectives)))


if __name__ == "__main__":
    main()
