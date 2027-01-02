#!/usr/bin/env python3
"""How the standard AI fares in every scenario: plays them and makes docs/play/standard.json and docs/play/standard.md of it.

standard_results.py play HOME GAMES [--seat computer|person] [--level 2] [--seeds 1-4] [--jobs 4] [--only WORD] [--not WORD]
standard_results.py sides HOME GAMES [--idle] [--seeds 1-4] [--at-least 2] [--jobs 4] [--only WORD] [--not WORD]
standard_results.py judge HOME GAMES [--seeds 62001-62024] [--jobs 4]
standard_results.py table HOME GAMES [--idle GAMES]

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
    for path in sorted(found, key=lambda p: (len(p.parts), len(str(p)), str(p))):
        beside = [path, *sorted(p for p in path.parent.iterdir() if p.suffix.lower() == ".txt" and p.stem.lower() in ("rules", "events"))]
        mark = hashlib.sha256(b"".join(p.read_bytes() for p in beside)).hexdigest()
        if mark not in seen:
            seen.add(mark)
            out.append(str(path.relative_to(home)))
    return out


def file_of(games, seat, level, scenario, side=None):
    name = "".join(c if c.isalnum() or c in "-_." else "_" for c in scenario)
    return Path(games) / f"{seat}-{level}" / (name + (f"@{side}" if side else "") + ".jsonl")


def load(path):
    return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []


def one(home, scenario, seat, level, seed, side=None):
    began = time.time()
    program = os.environ.get("RESULTS", str(ROOT / "target/release/examples/results"))
    command = [program, str(Path(home) / scenario), "original-units-1", str(seed), f"difficulty={level}"]
    if seat != "computer":
        # Since 2 January 2027 it may change its government, as `standard.py` does.
        command += [f"seat={seat}"] + ([f"civ={side}"] if side else []) + (["governs"] if seat == "person" else [])
    env = {**os.environ, "CIVTOT_HOME": str(home), "RESULTS_SECONDS": str(MOST)}
    try:
        done = subprocess.run(command, capture_output=True, text=True, env=env, timeout=MOST + 900)
        lines = [line for line in done.stdout.splitlines() if line.startswith("{")]
        if done.returncode == 0 and lines:
            return {**json.loads(lines[-1]), "scenario": scenario, "governs": "governs" in command}
        # The last line says it; a crash has more.
        if done.returncode < 0:  # somebody has stopped it: that says nothing of the scenario
            return None
        fault = (done.stderr.strip().splitlines() or [f"ended with {done.returncode}"])
        panic = next((line for line in fault if "panicked" in line), None)
        fault = f"{panic}: {fault[fault.index(panic) + 1]}" if panic and fault[-1] != panic else fault[-1]
    except subprocess.TimeoutExpired:
        fault = "no answer after an hour and a quarter"
    return {"scenario": scenario, "seed": seed, "fault": fault[-400:], "seconds": round(time.time() - began)}


def chosen(a):
    return [s for s in scenarios(a.home) if (not a.only or a.only.lower() in s.lower()) and not any(w.lower() in s.lower() for w in a.without)]


def run(a, seat, jobs, judged=False):
    """Plays the (scenario, side) of `jobs`, the first seed of all before the second of any."""
    head = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short=8", "HEAD"], capture_output=True, text=True).stdout.strip()
    commit = os.environ.get("RESULTS_BUILD", head)
    kind = "judged" if judged else seat

    def game(job):
        (scenario, who), seed = job
        path = file_of(a.games, kind, a.level, scenario, who)
        there = load(path)
        if judged:
            # Every seed is played, whatever became of the others.
            if any(g["seed"] == seed for g in there):
                return
        elif any(g["seed"] == seed or g.get("fault") for g in there) or len(there) >= 2 and there[0]["seconds"] > LONG:
            return
        g = one(a.home, scenario, seat, a.level, seed, who)
        if g is None:
            return
        g["build"] = commit
        path.parent.mkdir(parents=True, exist_ok=True)
        with open(path, "a") as f:
            f.write(json.dumps(g) + "\n")
        said = g.get("fault") or f"{g['ended']} on turn {g['turn']}, " + " ".join(f"{s['civ']}:{s['points'] if s['points'] is not None else s['cities'][1]}" for s in g["sides"])
        print(f"{scenario} {f'side {who} ' if who else ''}{seed}: {g['seconds']:.0f} s, {said}"[:230], flush=True)

    print(f"{len(jobs)} to play, {kind}", flush=True)
    with ThreadPoolExecutor(a.jobs) as pool:
        list(pool.map(game, [(job, seed) for seed in seeds_of(a.seeds) for job in jobs]))


def play(a):
    run(a, a.seat, [(s, None) for s in chosen(a)])


def won_of(a, kind, scenario, civ):
    """How many games a side won, and of how many: one that broke off is lost."""
    games = load(file_of(a.games, kind, a.level, scenario, civ))
    good = [g for g in games if "fault" not in g]
    return (side(civ, good)["won"] if good else 0), len(games)


def judge(a):
    """The judgement of docs/play/standard-partners.md: who won 3 of 4 in the person's seat and fewer than 5 of 8 by doing nothing."""
    jobs = []
    for s in chosen(a):
        for civ in range(1, 8):
            led, still = won_of(a, "person", s, civ), won_of(a, "idle", s, civ)
            if led[0] >= 3 and led[1] == 4 and still[1] == 8 and still[0] < 5:
                jobs.append((s, civ))
    run(a, "person", jobs, judged=True)
    for s, civ in jobs:
        print(f"RESULT {s} side {civ}: won {won_of(a, 'judged', s, civ)}, doing nothing {won_of(a, 'idle', s, civ)}", flush=True)


def sides_of(a):
    """The sides that won at least so many of the games in which the computer played them all: each goes into the person's seat, or
    with --idle those that have won there sit still."""
    jobs = []
    for s in chosen(a):
        e = entry(file_of(a.games, "computer", a.level, s), "computer", a.level)
        for side_ in (e or {}).get("sides", []):
            n = side_["won"]
            if a.idle:
                seated_ = entry(file_of(a.games, "person", a.level, s, side_["civ"]), "person", a.level)
                n = seated_["sides"][0]["won"] if seated_ and seated_["sides"] else 0
            if n >= a.at_least:
                jobs.append((s, side_["civ"]))
    run(a, "idle" if a.idle else "person", jobs)


# What a person is told of a game that could not be played, by a word of what the engine says.
FAULTS = [("cannot be read in this version", "Its scripts are written for a Lua that ToTEngine does not have."),
          ("another map", "Somebody lives on its other maps, and the standard AI plays only the first."),
          ("several maps", "Somebody lives on its other maps, and the standard AI plays only the first."),
          ("no civilization has", "Nobody has a unit or a city in it."),
          ("panicked", "ToTEngine breaks off in it: a fault of ours."),
          ("no answer", "A game takes longer than an hour.")]


# What is known of a scenario whose games nobody has waited for.
SLOW = {"Warring States.scn": ("0f9a04161322a1cb", "A turn takes 2 to 4 seconds: its author's script goes over the whole world.")}


# Where the author's own event ends a game: by a few words of its text, who has won by it, who has lost, and how the table says it. Who is not named
# stands by his points. The results tool gives the text (`told`); the ending is the box before "scenario ENDGAME".
ENDS = {"AHD1861.scn": [("SOUTH HAS WON", (1,), (5,), "the South wins")],
        "FORTRESSv1-3BETA.scn": [("fall of Suez", (3,), (6,), "the Axis wins by Suez"), ("Reichstag", (1, 6), (3,), "Berlin has fallen")],
        "KOREAN WAR ToTPP v1.scn": [("march of Communism", (3,), (4,), "the North wins by Pusan")],
        "Nam65.scn": [("NORTH HAS WON", (1,), (5,), "the North wins"), ("SURRENDERS TO HANOI", (1,), (5,), "the North wins"),
                      ("WINS THE PEACE", (5,), (1,), "the South wins"), ("REUNITED UNDER PRESIDENT THIEU", (5,), (1,), "the South wins")],
        "Burma Campaign.SCN": [("You have lost the game", (2,), (5, 6), "the Japanese win")],
        "SeaLion v2.0.SCN": [("in disgrace", (6,), (3,), "the landing has failed")],
        "kjitsu.SCN": [("you have lost the first part", (), (3, 4), "the Japanese have lost")]}


def ending(game):
    """Who has won and lost by the author's own ending of a game, and in what words; None without one that names them."""
    told = game.get("told") or []
    at = next((n for n, text in enumerate(told) if text and "scenario ENDGAME" in text), None)
    if not at:
        return None
    words = " ".join(told[at - 1].replace("^", " ").split())
    return next((known[1:] for known in ENDS.get(Path(game.get("scenario", "")).name, ()) if known[0] in words), None)


def verdict(game, s):
    """As the scenario judges a side: by the author's ending where that names it, else by the points; a people that is gone has lost."""
    won, lost, _ = ending(game) or ((), (), None)
    return 4 if not s["alive"] or s["civ"] in lost else 0 if s["civ"] in won else s["verdict"]


def round1(x):
    x = round(x, 1)
    return int(x) if x == int(x) else x


def side(civ, games):
    """One side over the games of a scenario. A people that is gone has lost, whoever's points decide."""
    mine = [next(s for s in g["sides"] if s["civ"] == civ) for g in games]
    verdicts = [verdict(g, s) for g, s in zip(games, mine)]
    counted = [v for v in verdicts if v is not None]
    points = [s["points"] for s in mine if s["points"] is not None]
    worth = lambda s: (s["alive"], s["score"], s["cities"][1])
    places = [1 + sum(worth(o) > worth(s) for o in g["sides"]) for g, s in zip(games, mine)]
    out = {"civ": civ, "won": sum(v < 2 for v in counted) if points else 0, "drawn": sum(v == 2 for v in counted) if points else 0, "of": len(games)}
    if points:
        out |= {"points": [round1(mean(points)), min(points), max(points)], "best": max(points)}
    return out | {"cities": [mine[0]["cities"][0], round1(mean(s["cities"][1] for s in mine))], "place": round1(mean(places)),
                  "gone": sum(not s["alive"] for s in mine)}


def entry(path, seat, level):
    """The games of a file as an entry of the table, without the scenario's name; None: nothing is played yet."""
    games = load(path)
    good = [g for g in games if not g.get("fault") and (g["ended"] != "stopped" or g["rounds"] >= 600)]
    if not games:
        return None
    out = {"scenario": games[0]["scenario"].replace("Scenario/MGE/", "Scenario/").replace("/BESTNET2/", "/").replace("/BESTONET/", "/")
           .replace("Scenario/League/", "Scenario/").replace("Scenario/Older/", "Scenario/")}
    mark = next((g["mark"] for g in games if g.get("mark")), None)
    if mark:
        out["mark"] = mark
    if not good:
        said = next((g["fault"] for g in games if g.get("fault")), "no answer")
        known = next((text for word, text in FAULTS if word in said), "The standard AI cannot play it here.")
        return out | {"difficulty": level, "barbarians": games[0].get("barbarians", 0), "seat": seat, "fault": known, "sides": []}
    g = good[0]
    for key in ("needed", "decides"):
        if g[key] is not None:
            out[key] = g[key]
    civs = [g["person"]] if seat == "person" else [s["civ"] for s in g["sides"]]
    seeds = sorted(g["seed"] for g in good)
    out |= {"difficulty": level, "barbarians": g["barbarians"], "seat": seat, "build": good[-1]["build"], "day": time.strftime("%d %B %Y").lstrip("0"),
            "seeds": f"{seeds[0]} to {seeds[-1]}" if len(seeds) > 1 else str(seeds[0]), "turns": round(mean(g["rounds"] for g in good))}
    if seat == "person":
        out["of_sides"] = len(g["sides"])
        if all(x.get("governs") for x in good):
            out["governs"] = True
    ends = [e[2] for e in map(ending, good) if e]
    if ends:
        out["ends"] = {word: ends.count(word) for word in sorted(set(ends))}
    return out | {"sides": [side(c, good) for c in civs]}


def ask(home, scenario, word):
    program = os.environ.get("RESULTS", str(ROOT / "target/release/examples/results"))
    done = subprocess.run([program, str(Path(home) / scenario), "original-units-1", "1", word], capture_output=True, text=True, env={**os.environ, "CIVTOT_HOME": str(home)})
    return json.loads(done.stdout) if done.returncode == 0 else {}


def written(table):
    """The table as JSON with a line for each side: it is a part of the clients."""
    line = lambda v: json.dumps(v, ensure_ascii=False)
    head = ",\n".join(f" {line(k)}: {line(v)}" for k, v in table.items() if k != "scenarios")
    rows = []
    for e in table["scenarios"]:
        about = ", ".join(f"{line(k)}: {line(v)}" for k, v in e.items() if k != "sides")
        sides = ",\n".join("   " + line(s) for s in e["sides"])
        rows.append(f'  {{{about}, "sides": [' + (f"\n{sides}]}}" if sides else "]}"))
    return "{\n" + head + ',\n "scenarios": [\n' + ",\n".join(rows) + "\n ]\n}\n"


def by_scenario(folder):
    """The files of games in a folder by the scenario they are of: in the person's seat there is one for each side."""
    out = {}
    for path in sorted(folder.glob("*.jsonl")) if folder.is_dir() else ():
        games = load(path)
        if games:
            out.setdefault(games[0]["scenario"], []).append(path)
    return out


def together(entries):
    """The entries of the sides of one scenario as one; the side that its author means comes first, as its file does."""
    good = [e for e in entries if e and e["sides"]]
    if not good:
        return next((e for e in entries if e), None)
    sides = {}
    for e in good:
        for s in e["sides"]:
            # A side may have been played twice, as the author's and by its number.
            if s["civ"] not in sides or sides[s["civ"]]["of"] < s["of"]:
                sides[s["civ"]] = s
    return {**good[0], "sides": list(sides.values())}


def merged(old, new, same):
    """The older rows and then the new. Of two counts of one side at one level and seat the one with more games stays, the new one if they have
    as many, or if the old one is of the AI that never changed its government in a person's seat."""
    fresh = {}
    for e in new:
        fresh.setdefault(same(e), {}).update({s["civ"]: s["of"] for s in e["sides"]})
    governs = {same(e) for e in new if e.get("governs")}
    kept, held = [], set()
    for e in old:
        if same(e) not in fresh:
            kept.append(e)
            continue
        more = [s for s in e["sides"] if s["of"] > fresh[same(e)].get(s["civ"], 0)]
        if same(e) in governs and not e.get("governs"):
            more = [s for s in more if s["civ"] not in fresh[same(e)]]
        if more:
            kept.append({**e, "sides": more})
            held |= {(same(e), s["civ"]) for s in more}
    out = [{**e, "sides": [s for s in e["sides"] if (same(e), s["civ"]) not in held]} for e in new]
    return kept + [e for e in out if e["sides"] or "fault" in e]


def table(a):
    old = json.loads(TABLE.read_text())
    new, about = [], {}
    titles = ask(a.home, scenarios(a.home)[0], "titles")
    for folder in sorted(Path(a.games).iterdir()):
        seat, level = folder.name.split("-")
        if seat in ("idle", "judged"):
            continue  # the first stands beside the side that it is compared with, the second in standard-partners.md
        for file, paths in sorted(by_scenario(folder).items()):
            e = together([entry(p, seat, int(level)) for p in paths])
            if not e:
                continue
            for side_ in e["sides"] if seat == "person" else ():
                # The seeds of a judgement instead, if the seat without orders has played them: they are more.
                folders = [Path(a.games), *map(Path, a.idle)]
                counts = [[g for p in by_scenario(d / f"idle-{level}").get(file, []) for g in load(p) if g.get("person") == side_["civ"]] for d in folders]
                still = max(counts, key=len)
                if still:
                    side_["idle"] = [side(side_["civ"], still)["won"], len(still)]
            if e["scenario"] not in about:
                about[e["scenario"]] = {"title": titles.get(file) or Path(file).stem, **ask(a.home, file, "names")}
            if seat == "person" and "why" in about[e["scenario"]]:
                e["meant_by"] = about[e["scenario"]]["why"]
            new.append(e)
    for file in scenarios(a.home):
        if Path(file).name in SLOW and file not in about:
            about[file] = {"title": titles.get(file) or Path(file).stem, **ask(a.home, file, "names")}
            new.append({"scenario": file, "mark": SLOW[Path(file).name][0], "difficulty": 2, "barbarians": 0, "seat": "computer", "fault": SLOW[Path(file).name][1], "sides": []})
    same = lambda e: (e["scenario"], e["difficulty"], e.get("seat", "computer"))
    old["scenarios"] = merged(old["scenarios"], new, same)
    TABLE.write_text(written(old))
    # Counted where that scenario is at hand: its peoples' names are not known here.
    others = sorted({e["scenario"] for e in old["scenarios"] if "seat" in e and e["scenario"] not in about})
    more = "\nCounted elsewhere, with the figures in [standard.json](standard.json): " + ", ".join(f"`{o}`" for o in others) + ".\n" if others else ""
    PAGE.write_text(page(new, about) + more)
    print(f"{len(new)} entries, {sum('fault' in e for e in new)} of them faults")


def said(s):
    """How a side came out, in a few words."""
    if "points" in s:
        low, high = s["points"][1:]
        return f"{low} to {high}" if low != high else str(low)
    return f"place {s['place']}, {s['cities'][1]} cities"


WHY = {"rules": "the rules name it", "text": "its text says so", "file": "only set so in the file", "first": "nothing says it: the first side"}


def sides_said(entry, call, most):
    if not entry:
        return "not played"
    if "fault" in entry:
        return entry["fault"]
    # Of the others one reads only how many points they hold: they win when the deciding side loses.
    decides, person = entry.get("decides"), entry["seat"] == "person"
    best = sorted(entry["sides"], key=lambda s: (s["civ"] != decides, 0 if decides else -s["won"], -s["drawn"], -(s["points"][0] if "points" in s else 0), s["place"]))[:most]
    words = []
    for s in best:
        text = f"{call(s['civ'])} {said(s)}"
        if "points" in s and (person or decides in (None, s["civ"])):
            text += f", won {s['won']} of {s['of']}" if s["won"] else f", drew {s['drawn']} of {s['of']}" if s["drawn"] else f", lost all {s['of']}"
        words.append(text + (f", wiped out in {s['gone']}" if s["gone"] else ""))
    few = entry["sides"][0]["of"]
    if entry.get("ends"):
        words.append("ends by the author's event: " + ", ".join(f"{word} in {n}" for word, n in entry["ends"].items()))
    return "; ".join(words) + (f" ({few} game{'s' * (few > 1)})" if few != 4 else "")


def without_order(s):
    """What the same side wins when nobody gives an order; from 5 of 8 the win is not the AI's."""
    if "idle" not in s:
        return ""
    won, of = s["idle"]
    return f" ({'wins by itself: ' if won * 8 >= 5 * of else 'doing nothing '}{won} of {of})"


def is_near(s, share):
    """Worth a player's work: the AI wins now and then, or comes to 60 of 100 of the points."""
    return s["won"] > 0 or share is not None and share >= 0.6


def page(entries, about):
    sheets = {}
    for e in entries:
        sheets.setdefault(e["scenario"], {})[e["seat"]] = e
    known = [v["title"] for v in about.values()]

    def title(path):
        """As the start page has it, with the file where several have that one; a title without a letter is an ornament."""
        name = about[path]["title"]
        if not any(c.isalpha() for c in name):
            return Path(path).parent.name.replace("_", " ")
        return name if known.count(name) == 1 else f"{name} ({Path(path).stem})"

    call_in = lambda path: (lambda c, names=dict(map(tuple, about[path].get("names", []))): names.get(c, f"side {c}"))
    out = ["# How the standard AI fares in every scenario", "", "*Made by `tools/standard_results.py`; do not edit by hand.*", "",
           "The standard AI is the original's (`original-units-1`). **Computer's seat**: it plays every side. **Person's seat**: it leads the side that the author means to be played, by a person's rules, against itself; "
           "that is the harder seat ([why](levels.md)). Since 2 January 2027 it may change its government there (`governs` in the entries); before, it never did. Each at the level that stands there and the author's barbarians, four games if nothing else is said. The figures of all sides: [standard.json](standard.json).", "",
           "Where one side's points decide for everybody, the others win when it loses, so only their points are given. In \"Who wins there\" the other sides have been led too; \"doing nothing\" is a seat that only ends its turns: from 5 of 8 on the side \"wins by itself\": the other side fails, whoever sits here, and it is no proof of the AI. \"Place\" is by score, where no points decide. A scenario whose file knows no end, or only one that a player has to bring about, is looked at after 600 turns.", "", "@@NEAREST@@", "## All scenarios", "",
           "| Scenario | File | Level | Needed | Computer's seat: the best sides | The author's side | Person's seat, that side | Who wins there |", "| --- | --- | --- | ---: | --- | --- | --- | --- |"]
    near = []
    partners = {(p["scenario"].split("/")[-1].lower(), p["civ"]) for p in json.loads((ROOT / "docs/play/players.json").read_text())["programs"] if "plays_with_me" in p["uses"] and "scenario" in p}
    for path, sheet in sorted(sheets.items(), key=lambda s: (title(s[0]).lower(), s[0])):
        call, person = call_in(path), sheet.get("person")
        e = sheet.get("computer") or person
        decides = f" ({call(e['decides'])} decide)" if e.get("decides") else ""
        side = about[path].get("meant")
        meant = f"{call(side)}: {WHY[about[path]['why']]}" if side else "–"
        own = person and {**person, "sides": [s for s in person["sides"] if s["civ"] == side] or person["sides"][:1]}
        winners = [f"{call(s['civ'])} {s['won']} of {s['of']}" + without_order(s)
                   for s in (person or {}).get("sides", ()) if s["won"]]
        out.append(f"| {title(path)} | `{path.removeprefix('Scenario/')}` | {LEVELS[e['difficulty']]} | {e.get('needed', '–')}{decides} | {sides_said(sheet.get('computer'), call, 3)} | {meant} | {sides_said(own, call, 1)} | {"; ".join(winners) or "–"} |")
        if not person or "needed" not in person:
            continue
        for s in person["sides"]:
            civ, theirs = s["civ"], s["civ"] == own["sides"][0]["civ"]
            if (path.split("/")[-1].lower(), civ) in partners or "idle" in s and s["idle"][0] * 8 >= 5 * s["idle"][1]:
                continue  # a partner is there, or it wins by itself
            share = s["points"][0] / person["needed"] if person.get("decides") in (None, civ) and person["needed"] else None
            close = is_near(s, share)
            if not theirs and not close:
                continue
            what = f"{said(s)} of {person['needed']} points" if share is not None else f"wins when {call(person['decides'])} fall to {about[path].get('defeat')} points or fewer"
            near.append((share, s["won"] / s["of"], title(path), call(civ), what, s, WHY[about[path]["why"]] if theirs else "another side", close))
    lines = ["## Nearest to a win in the person's seat", "",
             "Where no program of ours is a partner yet: by the share of the needed points that the standard AI reaches there by itself, mean of its games. Left out: sides that win as well when nobody gives an order. A side whose opponent's points decide has no such share and stands by its wins. \"Only set so in the file\": the side its author had last, perhaps for a test; another may be the better choice.", "",
             "**● is near**: the AI wins there now and then, or reaches 60 % of the points; those come first, and are the ones most worth a plan.", "",
             "| ● | Scenario | Side | Why this side | Reached | Share | Won | Without an order |", "| --- | --- | --- | --- | --- | ---: | ---: | ---: |"]
    for share, _, name, who, what, s, why, close in sorted(near, key=lambda n: (not n[7], -max(n[0] or 0, n[1]), n[2])):
        gone = f", wiped out in {s['gone']}" if s["gone"] else ""
        still = f"{s['idle'][0]} of {s['idle'][1]}" if "idle" in s else "–"
        lines.append(f"| {'●' if close else ''} | {name} | {who} | {why} | {what}{gone} | {f'{share:.0%}' if share is not None else '–'} | {s['won']} of {s['of']} | {still} |")
    return "\n".join(out).replace("@@NEAREST@@\n", "\n".join(lines) + "\n\n" if near else "") + "\n"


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
    q = does.add_parser("sides", help=sides_of.__doc__)
    q.add_argument("home")
    q.add_argument("games")
    q.add_argument("--idle", action="store_true")
    q.add_argument("--level", type=int, default=2)
    q.add_argument("--seeds", default="1-4")
    q.add_argument("--at-least", type=int, default=2, dest="at_least")
    q.add_argument("--jobs", type=int, default=4)
    q.add_argument("--only")
    q.add_argument("--not", dest="without", action="append", default=[])
    q = does.add_parser("judge", help=judge.__doc__)
    q.add_argument("home")
    q.add_argument("games")
    q.add_argument("--level", type=int, default=2)
    q.add_argument("--seeds", default="62001-62024")
    q.add_argument("--jobs", type=int, default=4)
    q.add_argument("--only")
    q.add_argument("--not", dest="without", action="append", default=[])
    q = does.add_parser("table")
    q.add_argument("home")
    q.add_argument("games")
    q.add_argument("--idle", action="append", default=[], help="another folder with games of the seat without orders")
    a = p.parse_args()
    {"play": play, "sides": sides_of, "judge": judge, "table": table}[a.does](a)


if __name__ == "__main__":
    main()
