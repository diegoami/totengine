#!/usr/bin/env python3
"""The scenario guide: who wins which scenario with which computer players, and the commands that show it.

    python3 tools/scenario_guide.py search HOME OUT [--only PART] [--seeds 1-24] [--jobs N]
    python3 tools/scenario_guide.py gather HOME OUT      facts and counts into docs/scenario-guide.json
    python3 tools/scenario_guide.py replay HOME          plays every game the page names again and notes the commit
    python3 tools/scenario_guide.py page [--check]       writes docs/scenario-guide.md, or says whether it is current

HOME is an installation that has the scenarios in the folders the page tells a reader to use. `search` plays with the
arena (`tools/arena.py`), a file of games for each line-up in OUT, and goes on where it was stopped. In this order: the
original's AI for all, ToTEngine's own for all, and the civ whose objectives decide with the original's AI among ToTEngine's
own; without such a civ, each in turn. Names and numbers only: nothing of a scenario's text or art is kept.
"""

import argparse
import json
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import arena

ROOT = Path(__file__).resolve().parent.parent
DATA, PAGE = ROOT / "docs/scenario-guide.json", ROOT / "docs/scenario-guide.md"
FACTS = ROOT / "target/release/examples/scenario_facts"
ORIGINAL, OWN, SECOND = arena.ORIGINAL, arena.OWN, "builtin-2"
PLAYERS = {ORIGINAL: "the original's", OWN: "ToTEngine's own", SECOND: "ToTEngine's second"}
VERDICTS = ["decisive victory", "marginal victory", "stalemate", "marginal defeat", "decisive defeat"]
AGES = ["Ancient", "Medieval", "Renaissance and discovery", "18th century and Napoleonic", "Industrial", "World wars",
        "Modern", "Fantasy and other"]
TOT, MGE = "Test of Time", "Multiplayer Gold Edition"
PACK = "Test of Time, made by its players"
LEAGUE = "The Scenario League"
#: Whose archive has the scenario in a folder of its own: that one is copied, not the archive's first.
INNER = ("HundredYrs", "Viking Age", "sengoku", "TAONv1.2")
#: Age, name, edition and file. Names and ages by hand, after
#: `docs/evidence/scenarios-by-age.txt`; the order is the page's.
CATALOGUE = [
    (0, "Bronze Age, Ancient Empires 1200 BC", PACK, "Scenario/ToT_AE-1200BC/ae-1200b.scn"),
    (0, "Alexander the Great", MGE, "Scenario/ALEXANDR/Alexandr.scn"),
    (0, "The Rise of Rome", MGE, "Scenario/ROME/ROME.SCN"),
    (0, "Hannibal", PACK, "Scenario/Hannibal/Hannibal.scn"),
    (0, "Roman Civil Wars", PACK, "Scenario/Roman Civil Wars/RomCivWars.SCN"),
    (0, "Constantine", PACK, "Scenario/ToT_Constantine/Const.scn"),
    (0, "The Fall of Rome", PACK, "FallRome/ROMFALL.scn"),
    (0, "The Fall of Rome, the West Romans' version", PACK, "FallRome/SCN/ROMFALL_WRE.scn"),
    (0, "The Fall of Rome, the Byzantines' version", PACK, "FallRome/SCN/ROMFALL_ERE.scn"),
    (0, "The Fall of Rome, the Huns' version", PACK, "FallRome/SCN/ROMFALL_HUN.scn"),
    (0, "The Fall of Rome, the Vandals' version", PACK, "FallRome/SCN/ROMFALL_VAN.scn"),
    (0, "The Fall of Rome, the Visigoths' version", PACK, "FallRome/SCN/ROMFALL_VIS.scn"),
    (0, "The Fall of Rome, the Francs' version", PACK, "FallRome/SCN/ROMFALL_FRA.scn"),
    (0, "The Fall of Rome, the Anglo-Saxons' version", PACK, "FallRome/SCN/ROMFALL_SAX.scn"),
    (1, "The Fall of Great Kesh", MGE, "Scenario/KESH/KESH.SCN"),
    (1, "Jihad, the Rise of Islam", MGE, "Scenario/JIHAD/jihad.SCN"),
    (1, "Cross and Crescent", MGE, "Scenario/CROSCRES/CROSCRES.SCN"),
    (1, "The Conquest of Britain", MGE, "Scenario/BRIT1011/BRITAIN.SCN"),
    (1, "The Crusades", MGE, "Scenario/CRUSADES/crusades.scn"),
    (1, "The Mongol Horde", MGE, "Scenario/MONGOL/mongol.SCN"),
    (1, "Samurai", MGE, "Scenario/SAMURAI/SAMURAI.SCN"),
    (1, "Hundred Years' War", LEAGUE, "Scenario/HundredYrs/HundredYrs.scn"),
    (1, "The Age of Crusades", LEAGUE, "Scenario/AgeOfCrusades/MEDIEVAL.SCN"),
    (1, "The Viking Age", LEAGUE, "Scenario/Viking Age/Viking Age.scn"),
    (1, "Reconquista", LEAGUE, "Scenario/Reconquista/Reconq.scn"),
    (1, "War of the Roses", LEAGUE, "Scenario/Rosewar/ROSEWAR.SCN"),
    (1, "The Teutonic Knights", LEAGUE, "Scenario/Orden/orden.scn"),
    (2, "The Age of Discovery", MGE, "Scenario/DISCOVER/DISCOVER.SCN"),
    (2, "The Italian Wars", LEAGUE, "Scenario/ItalianWars/Italy.scn"),
    (2, "The Spanish Armada", LEAGUE, "Scenario/Armada/armada.scn"),
    (2, "The Thirty Years' War", LEAGUE, "Scenario/30YearsWar/30years.SCN"),
    (2, "The English Civil War", LEAGUE, "Scenario/EnglishCivilWar/1642-49.scn"),
    (2, "Sengoku Jidai", LEAGUE, "Scenario/sengoku/sengoku.scn"),
    (2, "The Habsburg Bid for Mastery", LEAGUE, "Scenario/Habsburg/habsburg.scn"),
    (3, "Settle Cali.", MGE, "Scenario/REBEL/REBEL.SCN"),
    (3, "The American Revolution", MGE, "Scenario/INDEPEND/independ.scn"),
    (3, "The Age of Napoleon", MGE, "Scenario/NAPOLEON/napoleon.SCN"),
    (3, "The Age of Napoleon, v1.2 of the Scenario League", LEAGUE, "Scenario/TAONv1.2/The Age of Napoleon.scn"),
    (3, "Bonaparte II", LEAGUE, "Scenario/Bonaparte2/bonapart.scn"),
    (3, "War of 1812", LEAGUE, "Scenario/War1812/1812.scn"),
    (4, "The World of Jules Verne", MGE, "Scenario/VERNE/VERNE.SCN"),
    (4, "The American Civil War", MGE, "Scenario/CIVILWAR/civilwar.SCN"),
    (4, "Blood and Iron", LEAGUE, "Scenario/BloodAndIron/blood&iron201.scn"),
    (4, "The Boer War", LEAGUE, "Scenario/BoerWar/BoerWar.scn"),
    (4, "The Great Game, Russia and England in Central Asia", LEAGUE, "Scenario/GreatGame/grtgame.scn"),
    (5, "The Great War", MGE, "Scenario/WW1/WW1.SCN"),
    (5, "World War II, Europe", MGE, "Scenario/WWII/WWII.SCN"),
    (5, "East Wind, Rain", MGE, "Scenario/EASTWIND/EASTWIND.SCN"),
    (5, "The First World War", LEAGUE, "Scenario/WW1v2/WW1V2.SCN"),
    (5, "World War One", LEAGUE, "Scenario/WorldWarOne/worldwarone.scn"),
    (6, "Total War", MGE, "Scenario/WW79/WW79.SCN"),
    (6, "Gulf War", MGE, "Scenario/GULFWAR/GULFWAR.SCN"),
    (6, "The Alien Invasion", MGE, "Scenario/ALIEN/ALIEN.SCN"),
    (6, "X-COM", MGE, "Scenario/X-COM/X-COM.SCN"),
    (6, "USA 2010", MGE, "Scenario/USA2010/USA2010.SCN"),
    (6, "Mammoth", MGE, "Scenario/MAMMOTH/MAMMOTH.SCN"),
    (6, "Paradise World", MGE, "Scenario/PARADISE/PARADISE.SCN"),
    (6, "Iron Curtain", LEAGUE, "Scenario/IronCurtain/Iron Curtain.scn"),
    (6, "The Falklands War", LEAGUE, "Scenario/Falklands/falkland.scn"),
    (6, "Yom Kipur, Day of Treason", LEAGUE, "Scenario/YomKipur/Yom Kipur War.scn"),
    (6, "Six Days and Six Hours", LEAGUE, "Scenario/SixDays/1967.scn"),
    (7, "Atolon", MGE, "Scenario/ATOLON/ATOLON.SCN"),
    (7, "Zeus", MGE, "Scenario/ZEUS/ZEUS.SCN"),
    (7, "Hidden", MGE, "Scenario/HIDDEN/HIDDEN.SCN"),
    (7, "The New World", MGE, "Scenario/NEWWORLD/NEWWORLD.SCN"),
    (7, "Atlantis", MGE, "Scenario/ATLANTIS/ATLANTIS.SCN"),
    (7, "Bears at Play", MGE, "Scenario/BEARS/BEARS.SCN"),
    (7, "Santa is Coming", MGE, "Scenario/SANTA/Santa.scn"),
    (7, "Battle of the Sexes", MGE, "Scenario/BATTLE/BATTLE.SCN"),
    (7, "The Age of Reptiles", MGE, "Scenario/DINOSAUR/DINOSAUR.SCN"),
    (7, "Civ-Life!", MGE, "Scenario/BIO/BIO.SCN"),
    (7, "Midgard, of Fantastic Worlds", MGE, "Scenario/MIDGARD/MIDGARD.SCN"),
    (7, "Master of Magic", MGE, "Scenario/MOMJR/MOM_JR.SCN"),
    (7, "Mars Now!", MGE, "Scenario/MARS/MARS.SCN"),
    (7, "Ice Planet", MGE, "Scenario/ICEPLNET/ICEPLNET.SCN"),
    (7, "Master of Orion", MGE, "Scenario/MOOJR/MOO_JR.SCN"),
    (7, "After the Apocalypse", MGE, "Scenario/APOCALYP/apocalyp.scn"),
    (7, "Midgard, of Test of Time", TOT, "Midgard/Midgard.SCN"),
]
#: Files that write their dates by month leave out the B.C.
BEFORE_CHRIST = ("Alexandr.scn", "Hannibal.scn", "RomCivWars.SCN")


#: Whose rules ask for those of the community's patch (`@COSMIC2`), by folder; see `docs/totpp.md`.
TOTPP = ("Scenario/ToT_AE-1200BC/", "Scenario/Hannibal/", "Scenario/ToT_Constantine/", "FallRome/")
#: Where the author's own event ends the game as lost for the one whose objectives decide, and what sets it off. A game's
#: line says only that it ended early. Hannibal has one more such event, a win: Carthage takes Rome in its fifth part.
#: That one has not happened in the games counted, or it would have to be told apart here.
ENDED = {"Scenario/Hannibal/Hannibal.scn": "Hannibal falls"}


def key_of(path):
    return Path(path).with_suffix("").as_posix().replace("/", "_").replace(" ", "-").lower()


def facts(home):
    text = subprocess.run([FACTS, home], capture_output=True, text=True, check=True).stdout
    return {f["path"]: f for f in map(json.loads, text.splitlines())}


def deciding(fact):
    """The objectives, where they decide anything: some files count them and leave every threshold at 0, some have none."""
    objectives = fact.get("objectives")
    return objectives if objectives and objectives["total"] and any(objectives["thresholds"]) else None


def line_ups(fact):
    """The line-ups to try, in order. Where the original's AI cannot play, ToTEngine's own is alone."""
    if not deciding(fact):
        return []
    if fact["original"]:
        return [OWN]
    chosen = fact["objectives"]["protagonist"]
    alone = [chosen] if chosen else [c["civ"] for c in fact["civs"]]
    return [ORIGINAL, OWN, *(f"{OWN},{civ}={ORIGINAL}" for civ in alone)]


def later(fact):
    """Line-ups of players that came after the first search. The page takes each up once it is played and does without it before."""
    return [SECOND] if deciding(fact) else []


def games_file(out, path, lineup):
    return Path(out) / f"{key_of(path)}.{lineup.replace(',', '+')}.jsonl"


def search(args):
    known = facts(args.home)
    for _, name, _, path in CATALOGUE:
        if args.only and args.only.lower() not in path.lower():
            continue
        for lineup in (later if args.later else line_ups)(known[path]):
            arena.run(argparse.Namespace(scenario=str(Path(args.home) / path), lineup=lineup, seeds=args.seeds, jobs=args.jobs,
                                         out=games_file(args.out, path, lineup), binary=str(arena.ARENA), home=args.home))
            print(name, lineup, flush=True)


def seats(fact):
    """The civs whose verdict counts: the one the file names, else all."""
    chosen = fact["objectives"]["protagonist"]
    return [chosen] if chosen else [c["civ"] for c in fact["civs"]]


def conqueror(game):
    """Who alone was left when the game ended before its last turn."""
    left = [civ for civ in range(1, 8) if game["end_cities"][civ]]
    return left[0] if game["deadline"] is None and len(left) == 1 else None


def judged(game, path=None):
    """The game with a verdict for everybody: who conquers all others has won decisively, and they have lost.
    An event can also remove every civilization; then all have lost."""
    if None not in game["verdict"][1:]:
        return game
    if not any(game["end_cities"][1:]):
        return {**game, "verdict": [4] * 8, "nobody": True}
    winner = conqueror(game)
    if winner is None and path in ENDED:
        return {**game, "verdict": [4] * 8, "ended": True}
    if winner is None:
        raise SystemExit(f"seed {game['seed']}: the game ended before its last turn and nobody conquered it")
    return {**game, "verdict": [0 if civ == winner else 4 for civ in range(8)], "conquest": game["rounds"]}


def shown_as(game, civ):
    show = {"seed": game["seed"], "points": game["end"][civ], "verdict": game["verdict"][civ]}
    return {**show, "conquest": game["conquest"]} if game.get("conquest") and show["verdict"] == 0 else show


def counted(games, fact, path=None):
    """How often each civ that counts won with this line-up, and the game to show: a decisive victory before a marginal
    one, then the earliest seed. Only sound games count; how many were not is kept."""
    played = len(games)
    games = {seed: judged(g, path) for seed, g in games.items() if not g["gaps"]}
    row = {"games": len(games), "faulty": played - len(games), "seconds": round(sum(g["seconds"] for g in games.values()) / len(games)), "civs": {}}
    if gone := sum(g.get("nobody", False) for g in games.values()):
        row["nobody"] = gone
    if early := sum(g.get("ended", False) for g in games.values()):
        row["ended"] = early
    for civ in seats(fact):
        verdicts = [g["verdict"][civ] for g in games.values()]
        best = min(games.values(), key=lambda g: (g["verdict"][civ], 0 if g["verdict"][civ] < 2 else -g["end"][civ], g["seed"]))
        row["civs"][str(civ)] = {
            "counts": [verdicts.count(k) for k in range(5)],
            "show": shown_as(best, civ),
            "conquests": sum(conqueror(g) == civ for g in games.values()),
        }
    return row


def finished(entry, tried, wanted):
    """Without every line-up and all its games the page says nothing of a scenario: a win may be still to come."""
    games = [r["games"] + r["faulty"] for r in entry["results"].values()] + list(entry["faulty"].values())
    return len(games) == tried and all(n >= wanted for n in games)


def gather(args):
    known, scenarios = facts(args.home), []
    for age, name, edition, path in CATALOGUE:
        fact = known[path]
        entry = {"age": AGES[age], "name": name, "edition": edition, "path": path}
        entry |= {k: fact[k] for k in ("from", "to", "turn", "limit", "objectives", "original")}
        entry["civs"] = {str(c["civ"]): c["name"] for c in fact["civs"]}
        entry["results"], entry["faulty"] = {}, {}
        for lineup in line_ups(fact):
            file = games_file(args.out, path, lineup)
            if not file.exists() or not file.stat().st_size:
                continue
            games = arena.load(file)
            if any(not g["gaps"] for g in games.values()):
                entry["results"][lineup] = counted(games, fact, path)
            else:
                entry["faulty"][lineup] = len(games)
        if not finished(entry, len(line_ups(fact)), args.games):
            entry["results"], entry["faulty"] = {}, {}
        else:
            for lineup in later(fact):
                file = games_file(args.out, path, lineup)
                games = arena.load(file) if file.exists() else {}
                if len(games) >= args.games and any(not g["gaps"] for g in games.values()):
                    entry["results"][lineup] = counted(games, fact, path)
        scenarios.append(entry)
    DATA.write_text(json.dumps({"commit": None, "scenarios": scenarios}, indent=1, ensure_ascii=False) + "\n")


def shown(entry):
    """The games the page names, `(lineup, civ, row)`: the wins, the likeliest first. Without a win, the best game."""
    rows = [(lineup, civ, row) for lineup, result in entry["results"].items() for civ, row in result["civs"].items()]
    # The civ that wins most often first; of each its likeliest line-up, between equals the one with more decisive wins, then the closest contest among its others.
    share = lambda row: (sum(row[2]["counts"][:2]) / sum(row[2]["counts"]), row[2]["counts"][0] / sum(row[2]["counts"]))
    winners = {}
    for row in rows:
        if row[2]["show"]["verdict"] < 2:
            winners.setdefault(row[1], []).append(row)
    wins = []
    for won in sorted(winners.values(), key=lambda won: max(map(share, won)), reverse=True):
        likeliest = max(won, key=share)
        others = [row for row in won if row is not likeliest]
        wins += [likeliest, *sorted(others, key=lambda row: abs(share(row)[0] - 0.5))[:1]]
    if wins:
        return wins
    return sorted(rows, key=lambda r: (r[2]["show"]["verdict"], -r[2]["show"]["points"]))[:1]


def replay(args):
    data = json.loads(DATA.read_text())
    commit = arena.git("rev-parse", "HEAD")
    if arena.git("status", "--porcelain", "--", "crates"):
        raise SystemExit("crates/ has changes that no commit names")
    wrong = 0

    def play(task):
        entry, lineup, civ, want = task
        words = argparse.Namespace(binary=str(arena.ARENA), scenario=str(Path(args.home) / entry["path"]), lineup=lineup, jobs=1)
        env = {**arena.os.environ, "CIVTOT_HOME": str(args.home)}
        line = subprocess.run(arena.command(words, [want["seed"]]), capture_output=True, text=True, env=env).stdout
        game = json.loads(line) if line.strip() else None
        got = shown_as(judged(game, entry["path"]), int(civ)) if game else {}
        return {**got, "faulty": True} if game and game["gaps"] else got

    tasks = [(entry, lineup, civ, row["show"]) for entry in data["scenarios"] for lineup, civ, row in shown(entry)]
    with ThreadPoolExecutor(args.jobs) as pool:
        for (entry, lineup, civ, want), got in zip(tasks, pool.map(play, tasks)):
            if got != want:
                wrong += 1
                print(f"CHANGED {entry['name']}, {lineup}, seed {want['seed']}, civ {civ}: {want} is now {got}")
    if wrong:
        raise SystemExit(f"{wrong} games are not as the page says: search and gather again")
    data["commit"] = commit
    data.pop("superseded", None)
    DATA.write_text(json.dumps(data, indent=1, ensure_ascii=False) + "\n")
    print(f"all {len(tasks)} games are as the page says")


def bots(lineup, entry):
    """A line-up in words: one player for all, or one for the others and a civ with its own."""
    others, *seats = lineup.split(",")
    if not seats:
        return f"{PLAYERS[others]}{' AI' if others == ORIGINAL else ''} for all"
    civ, player = seats[0].split("=")
    return f"{PLAYERS[player]} for the {entry['civs'][civ]}, {PLAYERS[others]} for the others"


def words(entry, lineup, seed, civ=None):
    file = f"--watch={entry['path']}"
    if " " in file or "&" in file:
        file = f'"{file}"'
    # The camera goes with the civ named, and where each is judged for itself so does the result.
    follow = f" --follow={civ}" if civ else ""
    return f"{file} --seed={seed} --bots={lineup}{follow}"


def told(entry, lineup, civ, counts):
    """Whether the table has this row: where each civ is judged for itself only the winners and the one with a bot of its own."""
    alone = lineup.partition(",")[2].partition("=")[0]
    return bool(entry["objectives"]["protagonist"] or counts[0] + counts[1] or civ == alone)


def section(entry):
    out = [f"### {entry['name']}", ""]
    years = " to ".join(filter(None, (entry["from"], entry["to"])))
    folder = Path(entry["path"]).parent.as_posix()
    if entry["path"].endswith(BEFORE_CHRIST):
        years += " B.C."
    years = years.rstrip(".")
    if entry["edition"] in (LEAGUE, MGE):
        # The archive of some holds the scenario in a folder of its own.
        what = "The folder inside its archive goes" if folder.endswith(INNER) else "It goes"
        out.append(f"{years}. {entry['edition']}. {what} into `{folder}` of your Test of Time installation; [where to get it](scenarios.md).")
    else:
        out.append(f"{years}. {entry['edition']}, in `{folder}`.")
    o = deciding(entry)
    if not o:
        return out + ["", "The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can "
                      "be watched all the same:", "", *commands(entry, OWN if entry["original"] else ORIGINAL, 1), ""]
    decisive, marginal, bad, worst = o["thresholds"]
    whose = f"The objectives of the {entry['civs'][str(o['protagonist'])]} decide" if o["protagonist"] else "Each civilization is judged by its own objectives"
    out.append(f"{whose}: {marginal} of {o['total']} points are a marginal victory, {decisive} a decisive one; {bad} or fewer a "
               f"marginal defeat, {worst} or fewer a decisive one.")
    if entry["path"].startswith(TOTPP):
        out.append("† Its author asks for rules of the community's patch ToTPP, such as no stack kills. These games follow them; "
                   "with `--totpp=off` the same seed plays another game.")
    if entry["original"]:
        out.append(f"The original's AI cannot play it yet: {entry['original']}.")
    for lineup, games in entry["faulty"].items():
        out.append(f"Not counted: {bots(lineup, entry)}. All {games} games were faulty.")
    rows = shown(entry)
    if not rows:
        return [*out, ""]
    out += ["", "| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |", "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"]
    for lineup, result in entry["results"].items():
        for civ, row in result["civs"].items():
            c = row["counts"]
            if not told(entry, lineup, civ, c):
                continue
            out.append(f"| {bots(lineup, entry)} | {entry['civs'][civ]} | {c[0] + c[1]} | {c[0]} | {c[2]} | {c[3] + c[4]} | "
                       f"{result['games']} | {result['faulty']} | {result['seconds']} s |")
    gone = [f"{r['nobody']} of {r['games']} with {bots(l, entry)}" for l, r in entry["results"].items() if r.get("nobody")]
    if gone:
        out += ["", f"In some games an event of the scenario removes every civilization before the last date, and they count as lost for all: {'; '.join(gone)}."]
    early = [f"{r['ended']} of {r['games']} with {bots(l, entry)}" for l, r in entry["results"].items() if r.get("ended")]
    if early:
        out += ["", f"In some games {ENDED[entry['path']]}, and an event of the author ends the game as lost for the "
                    f"{entry['civs'][str(o['protagonist'])]} before the last date: {'; '.join(early)}."]
    silent = [bots(l, entry) for l, r in entry["results"].items() if not any(told(entry, l, c, x["counts"]) for c, x in r["civs"].items())]
    if silent:
        out += ["", f"No civilization won with {' or with '.join(silent)}, {result['games']} games each."]
    out.append("")
    named = set()
    for lineup, civ, row in rows:
        s = row["show"]
        name, verdict = entry["civs"][civ], VERDICTS[s["verdict"]]
        close = ", the closest contest" if civ in named else ""
        named.add(civ)
        by = f", {row['conquests']} of them by conquest" if row.get("conquests") else ""
        often = f" They win {sum(row['counts'][:2])} of {sum(row['counts'])} games so{by}." if s["verdict"] < 2 else ""
        if s.get("conquest"):
            verdict = f"conquest of everybody after {s['conquest']} turns,"
        lead = f"**{name}{close}: {verdict}** with {s['points']} points" if s["verdict"] < 2 else f"Nobody wins. The best game: the {name}, {verdict} with {s['points']} points"
        out += [f"{lead}, {bots(lineup, entry)}, seed {s['seed']}.{often}", "", *commands(entry, lineup, s["seed"], civ), ""]
    return out


def commands(entry, lineup, seed, civ=None):
    w = words(entry, lineup, seed, civ)
    return ["```bash", f"cargo run --release -p totui --bin totplay -- {w}",
            f"cargo run --release -p totui --features desktop --bin totdesktop -- {w}", "```"]


#: On which commits the games were counted. The replay names its own.
COUNTED = ("most were counted on engine commit `4d5b8244`, the four scenarios that a later correction changed on `a3dc3a50`, "
           "and every game a command starts was replayed on the commit above")

HEAD = """# Scenarios to watch, and who comes out ahead

**These are games of computer players among themselves.** They show which side comes out ahead with which AI. They are not a way to win: nobody plays to a plan here, and a seed only starts the same game again.

{state}

Each scenario plays itself: a computer player for every civilization, and you look on. The first command of a pair opens your browser, the second a window of its own. What to do once and each time before it, and how to play one yourself: [step by step](https://github.com/diegoami/totengine/issues/905). The commands for Windows and the other choices: [the user guide](manual.md#watching-from-the-command-line). While it plays, **Space** holds it, **1** to **4** set the speed, **F** follows another civilization, **V** shows the whole map, **H** shows only the map with the list and the messages lying on it, and **L** and **M** hide those two.

**Two kinds of computer player.** "The original's AI" is the original game's, ported; "ToTEngine's own" is ours and weaker.{second} The same file, players and seed play the same game until computer play changes.

**What a win is.** Points are the scenario's objectives, a major one three points, as ToTPP counts them with `[MajorObjective]` on. Without that in your `TOTPP.ini` the clients count each ordinary objective once and the major ones not at all, and may show another verdict. The tables say how a civilization fared by the scenario's own thresholds at its last turn. Where the objectives of one civilization decide, its defeat is a victory of the others; the tables count its own. Where each is judged by its own, they name the winners and whoever has a computer player of its own. *Games* are the sound ones; {counted}. *Faulty* ones, in which the original's AI came to something ToTEngine does not have yet, are left out of everything else. *About a game* is roughly how long one took without pictures on a small server that played four at a time; alone it is quicker.

**Scenarios of the older editions and of the Scenario League** are not part of Test of Time. [The list of all scenarios](scenarios.md) says where each comes from; put it into the folder named here, with everything that lay beside it. ToTEngine converts an older file when it opens it, and plays it by Test of Time's rules.

These are games of our engine. They do not say how the original would end them.
"""


def waits(entry):
    """Whether it can be won and has not been played enough to say by whom."""
    return bool(deciding(entry)) and not entry["results"] and not entry["faulty"]


def anchor(name):
    """The link to a heading, as GitHub makes it."""
    return "#" + "".join(c for c in name.lower().replace(" ", "-") if c.isalnum() or c in "-_")


def glance(data):
    """A row a scenario: who wins it most often, and how often."""
    lines = ["## At a glance", "", "Which side comes out ahead most often, and with which computer players. The commands are under each scenario.", "",
             "| Age | Scenario | Comes out ahead | Who plays | Won |", "| --- | --- | --- | --- | ---: |"]
    none, later = [], []
    for entry in data["scenarios"]:
        link = f"[{entry['name']}]({anchor(entry['name'])})"
        if waits(entry):
            later.append(entry["name"])
        elif not deciding(entry):
            none.append(link)
        elif entry["results"]:
            lineup, civ, row = shown(entry)[0]
            c = row["counts"]
            who = entry["civs"][civ] if row["show"]["verdict"] < 2 else "nobody"
            lines.append(f"| {entry['age']} | {link}{' †' if entry['path'].startswith(TOTPP) else ''} | {who} | {bots(lineup, entry)} | {f'{sum(c[:2])} of {sum(c)}' if row['show']['verdict'] < 2 else ''} |")
    lines += ["", "† Its author asks for [rules of the community's patch ToTPP](totpp.md), and these games follow them."]
    lines += ["", f"**Nobody can win these**, for they set no objectives; they can be watched all the same: {'; '.join(none)}.", ""]
    if later:
        lines += [f"**Not played enough to say**: {'; '.join(later)}.", ""]
    return lines


def render(data):
    commit = data["commit"]
    state = f"Every game named here was replayed on engine commit `{commit[:8]}`." if commit else "**Not replayed yet**: the games named here may not be current."
    if commit and data.get("superseded"):
        state += (" Computer play changes after that commit: on a newer version the same seed plays another game. To see the games of this page, "
                  f"`git checkout {commit[:8]}` first.")
    # What has changed since, in words: it stands before everything else.
    if isinstance(data.get("superseded"), str):
        state = (f"**These games were counted before {data['superseded']}.** On newer play they are others, and so may be who wins: "
                 f"`python3 tools/guide_again.py HOME OUT` counts them anew ([how](play/handover/characters.md#the-guide-and-how-it-is-counted-anew)).\n\n{state}")
    second = f' "ToTEngine\'s second" is ours as well and newer, `{SECOND}` in the commands.' if any(SECOND in e["results"] for e in data["scenarios"]) else ""
    lines = [HEAD.format(state=state, second=second, counted=COUNTED), *glance(data)]
    for age in AGES:
        entries = [e for e in data["scenarios"] if e["age"] == age and not waits(e)]
        if entries:
            lines += [f"## {age}", ""]
            for entry in entries:
                lines += section(entry)
    return "\n".join(lines).rstrip() + "\n"


def page(args):
    text = render(json.loads(DATA.read_text()))
    if args.check:
        if not PAGE.exists() or PAGE.read_text() != text:
            raise SystemExit(f"{PAGE.name} is not what {DATA.name} says: run `tools/scenario_guide.py page`")
        return
    PAGE.write_text(text)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parts = parser.add_subparsers(required=True)
    p = parts.add_parser("search")
    p.add_argument("home")
    p.add_argument("out")
    p.add_argument("--only")
    p.add_argument("--seeds", default="1-24")
    p.add_argument("--later", action="store_true", help=f"the line-ups with {SECOND} instead")
    p.add_argument("--jobs", type=int)
    p.set_defaults(go=search)
    p = parts.add_parser("gather")
    p.add_argument("home")
    p.add_argument("out")
    p.add_argument("--games", type=int, default=24, help="how many a line-up needs")
    p.set_defaults(go=gather)
    p = parts.add_parser("replay")
    p.add_argument("home")
    p.add_argument("--jobs", type=int, default=arena.os.cpu_count() or 1)
    p.set_defaults(go=replay)
    p = parts.add_parser("page")
    p.add_argument("--check", action="store_true")
    p.set_defaults(go=page)
    args = parser.parse_args()
    args.go(args)


if __name__ == "__main__":
    main()
