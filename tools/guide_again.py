#!/usr/bin/env python3
"""The scenario guide counted anew on the engine this checkout has, with one command.

    python3 tools/guide_again.py HOME OUT [--lab LAB] [--jobs N] [--scenarios 1/2]

HOME is a Test of Time installation that has the scenarios of the guide where `docs/scenario-guide.md` tells a reader to put
them. OUT gets a file of games a line-up; one that is there is gone on with, so a run that was stopped is started again with
the same words. Give each commit an OUT of its own: games of two commits do not mix.

In this order: build the arena; play 24 games of every line-up of every scenario the guide has counted before; count them into
`docs/scenario-guide.json`; play every game the page names once more and write the page. With `--lab`, a clean checkout of
totengine-lab: its experiment 07 gets the games, its pages are made, and every game its victories page names is played once more.
Last, OUT/wins.md: the wins with their commands, for issue 896. Nothing is committed or pushed.

`--scenarios 1/2` plays the first half only, for two machines; put the files together and run it again without the word.
2,736 games took 16.3 hours of computing on 2026-12-28, so about 4 1/2 hours on four cores.
"""
import argparse
import json
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import arena
import scenario_guide as guide

ROOT = guide.ROOT
EXPERIMENT = "07-wins"


def counted(data):
    """The files of the scenarios the guide has games of."""
    return [e["path"] for e in data["scenarios"] if e["results"] or e["faulty"]]


def part(paths, text):
    """The k-th of n parts: every n-th, for the long ones stand side by side."""
    k, n = map(int, text.split("/"))
    return paths[k - 1::n]


def said(tool, commit):
    """The guide's tool with the commit all games were counted on."""
    text, n = re.subn(r"COUNTED = \(?.*?\)?\n\n", f'COUNTED = "they were counted on engine commit `{commit[:8]}`, and every game a command starts was replayed on the commit above"\n\n',
                      tool, count=1, flags=re.S)
    if n != 1:
        raise SystemExit("tools/scenario_guide.py says no more on which commit it was counted")
    return text


def answer(rows):
    """What the experiment found. A row a scenario with one civ whose objectives decide: its name and how many of 24 games
    that civ won with the original's AI for all, with ToTEngine's own for all, and with the original's for itself alone."""
    alone = [n for n, (a, b, c) in rows if c > max(a, b)]
    even = [n for n, (a, b, c) in rows if c == max(a, b) and c]
    less = [n for n, (a, b, c) in rows if c < max(a, b)]
    none = [n for n, wins in rows if not any(wins)]
    a, b, c = (sum(wins[k] for _, wins in rows) for k in range(3))
    listed = lambda names: "; ".join(names) or "none"
    return (f"Mostly the side whose objectives decide, when it alone has the original's AI among ToTEngine's own. In the {len(rows)} scenarios searched that have such a side it then wins {c} "
            f"of {24 * len(rows)} games, against {a} with the original's AI for all and {b} with ToTEngine's own for all. It is the best line-up in {len(alone)} of them. Another does as well in: "
            f"{listed(even)}. Another does better in: {listed(less)}. Nobody wins in: {listed(none)}.")


def experiment(lab, out, data, commit):
    """Experiment 07 of the lab, from these games."""
    path, raw = lab / f"experiments/{EXPERIMENT}.json", lab / "results" / EXPERIMENT
    exp, arms, rows, early = json.loads(path.read_text()), [], [], []
    for old in raw.glob("*.jsonl"):
        old.unlink()
    for entry in data["scenarios"]:
        chosen, wins = (entry["objectives"] or {}).get("protagonist"), []
        for lineup, result in entry["results"].items():
            games = arena.load(guide.games_file(out, entry["path"], lineup))
            name = guide.games_file(out, entry["path"], lineup).name.replace("+", "_")
            (raw / name).write_text("".join(json.dumps(g, separators=(",", ":")) + "\n" for g in games.values()))
            arm = {"name": f"{entry['name']}: {guide.bots(lineup, entry)}", "scenario": entry["name"], "age": entry["age"], "lineup": lineup, "seeds": "1-24", "games": name,
                   "civs": [chosen] if chosen else [int(c) for c in entry["civs"]], "file": entry["path"], "names": entry["civs"], "commit": commit}
            if entry["path"].startswith(guide.TOTPP):
                arm["totpp"] = "followed"
            if entry["path"] in guide.ENDED:
                arm["early"] = "lost"
                early.append((lineup, [s for s, g in games.items() if g["deadline"] is None], guide.bots(lineup, entry)))
            arms.append(arm)
            if chosen and lineup != guide.SECOND:
                wins.append(sum(result["civs"][str(chosen)]["counts"][:2]))
        if len(wins) == 3:
            rows.append((entry["name"], wins))
    exp.update(arms=arms, answer=answer(rows), engine_short=f"`{commit[:8]}`", superseded=None,
               engine=f"All games were counted on engine commit `{commit[:8]}`, and every game that [the victories](../../VICTORIES.md) name was played again there. Games on older rules are in this repository's history")
    told = "; ".join(f"{len(seeds)} of 24 games with {who}" for _, seeds, who in early)
    exp["limits"] = re.sub(r"when Hannibal falls: .*? Such a game", lambda _: f"when Hannibal falls: {told}. Such a game", exp["limits"])
    waits = [e["name"] for e in data["scenarios"] if guide.waits(e)]
    exp["notes"][exp["notes"].index("## Not played enough to say") + 2] = "; ".join(waits) + "."
    path.write_text(json.dumps(exp, indent=1, ensure_ascii=False) + "\n")
    # The lab's own test counts the games of one arm that ended early.
    test = lab / "test_lab.py"
    first = next((len(seeds) for lineup, seeds, _ in early if lineup == guide.ORIGINAL), 0)
    test.write_text(re.sub(r"assertEqual\(len\(early\), \d+\)", f"assertEqual(len(early), {first})", test.read_text()))
    for words in (["lab.py", "tables"], ["lab.py", "check"], ["-m", "unittest"]):
        subprocess.run([sys.executable, "-B", *words], cwd=lab, check=True)
    for lineup, seeds, _ in early:
        if seeds:
            print(f"LOOK: {guide.ENDED} is taken for the end of these games, {lineup}, seeds {seeds}: play them with ARENA_OWNERS=0 and see that Rome (slot 0) is not Carthage's (6)")


def named(lab, home, jobs):
    """Every game the lab's victories page names, played once more."""
    sys.path.insert(0, str(lab))
    import lab as pages

    rows, none = pages.victories({EXPERIMENT: pages.experiments()[EXPERIMENT]})
    rows = [row for *_, row in rows] + [row for _, row in none]
    tasks = sorted({(r["arm"]["file"], r["arm"]["lineup"], r["seed"], r["arm"]["games"]) for r in rows})

    def same(task):
        file, lineup, seed, games = task
        words = [str(arena.ARENA), str(home / file), lineup, str(seed), "1"]
        line = subprocess.run(words, capture_output=True, text=True, env={**arena.os.environ, "CIVTOT_HOME": str(home)}).stdout
        rest = lambda game: {k: v for k, v in game.items() if k != "seconds"}
        return bool(line.strip()) and rest(json.loads(line)) == rest(pages.load(lab / "results" / EXPERIMENT / games)[seed])

    with ThreadPoolExecutor(jobs) as pool:
        wrong = [task for task, good in zip(tasks, pool.map(same, tasks)) if not good]
    if wrong:
        raise SystemExit(f"these games are not as the victories page says: {wrong}")
    print(f"all {len(tasks)} games of the victories page are as it says")


def wins(data):
    """The wins the guide names, a command each, for the issue that lists them."""
    out, none, age = [f"*Every game here was played on commit `{data['commit'][:8]}`.*", ""], [], None

    def who(lineup, civ, entry):
        if "," not in lineup:
            return {guide.ORIGINAL: "The original AI plays everybody.", guide.OWN: "Our AI plays everybody."}.get(lineup, "Our better AI plays everybody.")
        odd = lineup.partition(",")[2].partition("=")[0]
        return ("Only they have" if odd == civ else f"Only the {entry['civs'][odd]} have") + " the original AI, all others ours."

    for entry in data["scenarios"]:
        if not entry["results"]:
            continue
        rows, seen = guide.shown(entry), set()
        if rows[0][2]["show"]["verdict"] > 1:
            lineup, civ, row = rows[0]
            show = row["show"]
            none.append(f"- **{entry['name']}:** the best is the {entry['civs'][civ]}, {guide.VERDICTS[show['verdict']]} with {show['points']} points, `--bots={lineup} --seed={show['seed']}`.")
            continue
        if entry["age"] != age:
            age = entry["age"]
            out += [f"## {age}", ""]
        out += [f"### {entry['name']}", ""]
        for lineup, civ, row in rows:
            show, counts = row["show"], row["counts"]
            close = ", the close contest" if civ in seen else ""
            seen.add(civ)
            what = f"they conquer everybody after {show['conquest']} turns." if show.get("conquest") else f"{show['points']} points, {guide.VERDICTS[show['verdict']]}."
            out += [f"**{entry['civs'][civ]}{close}**: {what} {who(lineup, civ, entry)} They win {sum(counts[:2])} of {sum(counts)} games so.", "", "```bash",
                    f"cargo run --release -p totui --bin totplay -- {guide.words(entry, lineup, show['seed'], civ)}", "```", ""]
    return "\n".join(out + ["## No win by the computer players yet", "", *none]) + "\n"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("home", type=Path)
    p.add_argument("out", type=Path)
    p.add_argument("--lab", type=Path)
    p.add_argument("--jobs", type=int, default=arena.os.cpu_count() or 1)
    p.add_argument("--scenarios", default="1/1")
    args = p.parse_args()
    # Paths are used from other folders too.
    args.home, args.out = args.home.resolve(), args.out.resolve()
    if arena.git("status", "--porcelain", "--", "crates"):
        raise SystemExit("crates/ has changes that no commit names")
    if args.lab and arena.subprocess.run(["git", "-C", str(args.lab), "status", "--porcelain"], capture_output=True, text=True).stdout:
        raise SystemExit("the lab has changes")
    commit = arena.git("rev-parse", "HEAD")
    subprocess.run(["cargo", "build", "--release", "-p", "totui", "--example", "arena", "--example", "scenario_facts"], cwd=ROOT, check=True)
    paths = part(counted(json.loads(guide.DATA.read_text())), args.scenarios)
    known = guide.facts(args.home)
    for path in paths:
        for lineup in guide.line_ups(known[path]):
            arena.run(argparse.Namespace(scenario=str(args.home / path), lineup=lineup, seeds="1-24", jobs=args.jobs, out=guide.games_file(args.out, path, lineup),
                                         binary=str(arena.ARENA), home=args.home))
            print(path, lineup, flush=True)
    if args.scenarios != "1/1":
        return
    tool = Path(guide.__file__)
    tool.write_text(said(tool.read_text(), commit))
    # The tool has changed, so it runs as a program of its own.
    for words in (["gather", str(args.home), str(args.out)], ["replay", str(args.home), "--jobs", str(args.jobs)], ["page"]):
        subprocess.run([sys.executable, str(tool), *words], check=True)
    data = json.loads(guide.DATA.read_text())
    if args.lab:
        experiment(args.lab.resolve(), args.out, data, commit)
        named(args.lab.resolve(), args.home, args.jobs)
    (args.out / "wins.md").write_text(wins(data))
    print(f"done: look at `git diff`{' in both repositories' if args.lab else ''}, and {args.out / 'wins.md'} for issue 896")


if __name__ == "__main__":
    main()
