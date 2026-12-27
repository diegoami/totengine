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
from pathlib import Path

import arena

ROOT = Path(__file__).resolve().parent.parent
DATA, PAGE = ROOT / "docs/scenario-guide.json", ROOT / "docs/scenario-guide.md"
FACTS = ROOT / "target/release/examples/scenario_facts"
ORIGINAL, OWN = arena.ORIGINAL, arena.OWN
VERDICTS = ["decisive victory", "marginal victory", "stalemate", "marginal defeat", "decisive defeat"]
AGES = ["Ancient", "Medieval", "Renaissance and discovery", "18th century and Napoleonic", "Industrial", "World wars",
        "Modern", "Fantasy and other"]
TOT, MGE = "Test of Time", "Multiplayer Gold Edition"
PACK = "Test of Time, made by its players"
LEAGUE = "The Scenario League"
#: Whose archive has the scenario in a folder of its own: that one is copied, not the archive's first.
INNER = ("HundredYrs", "Viking Age", "sengoku", "TAONv1.2")
#: Age, name, edition, file, and what to copy from the older edition. Names and ages by hand, after
#: `docs/evidence/scenarios-by-age.txt`; the order is the page's.
CATALOGUE = [
    (0, "Bronze Age, Ancient Empires 1200 BC", PACK, "Scenario/ToT_AE-1200BC/ae-1200b.scn", None),
    (0, "Alexander the Great", MGE, "Scenario/ALEXANDR/Alexandr.scn", "SCENARIO/ALEXANDR"),
    (0, "The Rise of Rome", MGE, "Scenario/ROME/ROME.SCN", "ROME.SCN and ROME.TXT"),
    (0, "Hannibal", PACK, "Scenario/Hannibal/Hannibal.scn", None),
    (0, "Roman Civil Wars", PACK, "Scenario/Roman Civil Wars/RomCivWars.SCN", None),
    (0, "Constantine", PACK, "Scenario/ToT_Constantine/Const.scn", None),
    (0, "The Fall of Rome", PACK, "FallRome/ROMFALL.scn", None),
    (0, "The Fall of Rome, the West Romans' version", PACK, "FallRome/SCN/ROMFALL_WRE.scn", None),
    (0, "The Fall of Rome, the Byzantines' version", PACK, "FallRome/SCN/ROMFALL_ERE.scn", None),
    (0, "The Fall of Rome, the Huns' version", PACK, "FallRome/SCN/ROMFALL_HUN.scn", None),
    (0, "The Fall of Rome, the Vandals' version", PACK, "FallRome/SCN/ROMFALL_VAN.scn", None),
    (0, "The Fall of Rome, the Visigoths' version", PACK, "FallRome/SCN/ROMFALL_VIS.scn", None),
    (0, "The Fall of Rome, the Francs' version", PACK, "FallRome/SCN/ROMFALL_FRA.scn", None),
    (0, "The Fall of Rome, the Anglo-Saxons' version", PACK, "FallRome/SCN/ROMFALL_SAX.scn", None),
    (1, "The Fall of Great Kesh", MGE, "Scenario/KESH/KESH.SCN", "SCENARIO/BESTONET/KESH"),
    (1, "Jihad, the Rise of Islam", MGE, "Scenario/JIHAD/jihad.SCN", "SCENARIO/JIHAD"),
    (1, "Cross and Crescent", MGE, "Scenario/CROSCRES/CROSCRES.SCN", "SCENARIO/BESTONET/CROSCRES"),
    (1, "The Conquest of Britain", MGE, "Scenario/BRIT1011/BRITAIN.SCN", "SCENARIO/BESTONET/BRIT1011"),
    (1, "The Crusades", MGE, "Scenario/CRUSADES/crusades.scn", "SCENARIO/CRUSADES"),
    (1, "The Mongol Horde", MGE, "Scenario/MONGOL/mongol.SCN", "SCENARIO/MONGOL"),
    (1, "Samurai", MGE, "Scenario/SAMURAI/SAMURAI.SCN", "SCENARIO/SAMURAI"),
    (1, "Hundred Years' War", LEAGUE, "Scenario/HundredYrs/HundredYrs.scn", "https://sleague.civfanatics.com/index.php/Hundred_Years%27_War"),
    (1, "The Age of Crusades", LEAGUE, "Scenario/AgeOfCrusades/MEDIEVAL.SCN", "https://sleague.civfanatics.com/index.php/The_Age_of_Crusades"),
    (1, "The Viking Age", LEAGUE, "Scenario/Viking Age/Viking Age.scn", "https://sleague.civfanatics.com/index.php/The_Viking_Age"),
    (1, "Reconquista", LEAGUE, "Scenario/Reconquista/Reconq.scn", "https://sleague.civfanatics.com/index.php/Reconquista"),
    (1, "War of the Roses", LEAGUE, "Scenario/Rosewar/ROSEWAR.SCN", "https://sleague.civfanatics.com/index.php/War_of_the_Roses"),
    (1, "The Teutonic Knights", LEAGUE, "Scenario/Orden/orden.scn", "https://sleague.civfanatics.com/index.php/The_Teutonic_Knights_%28Die_Ordensritter%29"),
    (2, "The Age of Discovery", MGE, "Scenario/DISCOVER/DISCOVER.SCN", "SCENARIO/DISCOVER"),
    (2, "The Italian Wars", LEAGUE, "Scenario/ItalianWars/Italy.scn", "https://sleague.civfanatics.com/index.php/The_Italian_Wars"),
    (2, "The Spanish Armada", LEAGUE, "Scenario/Armada/armada.scn", "https://sleague.civfanatics.com/index.php/The_Spanish_Armada_v1.4"),
    (2, "The Thirty Years' War", LEAGUE, "Scenario/30YearsWar/30years.SCN", "https://sleague.civfanatics.com/index.php/The_Thirty_Years%27_War_v2.3"),
    (2, "The English Civil War", LEAGUE, "Scenario/EnglishCivilWar/1642-49.scn", "https://sleague.civfanatics.com/index.php/The_English_Civil_War_v2.3"),
    (2, "Sengoku Jidai", LEAGUE, "Scenario/sengoku/sengoku.scn", "https://sleague.civfanatics.com/index.php/Sengoku_Jidai_v2.0"),
    (2, "The Habsburg Bid for Mastery", LEAGUE, "Scenario/Habsburg/habsburg.scn", "https://sleague.civfanatics.com/index.php/The_Habsburg_Bid_for_Mastery_v2.0"),
    (3, "Settle Cali.", MGE, "Scenario/REBEL/REBEL.SCN", "SCENARIO/BESTONET/REBEL"),
    (3, "The American Revolution", MGE, "Scenario/INDEPEND/independ.scn", "SCENARIO/INDEPEND"),
    (3, "The Age of Napoleon", MGE, "Scenario/NAPOLEON/napoleon.SCN", "SCENARIO/NAPOLEON"),
    (3, "The Age of Napoleon, v1.2 of the Scenario League", LEAGUE, "Scenario/TAONv1.2/The Age of Napoleon.scn", "https://sleague.civfanatics.com/index.php/The_Age_of_Napoleon_v1.2"),
    (3, "Bonaparte II", LEAGUE, "Scenario/Bonaparte2/bonapart.scn", "https://sleague.civfanatics.com/index.php/Bonaparte_II"),
    (3, "War of 1812", LEAGUE, "Scenario/War1812/1812.scn", "https://sleague.civfanatics.com/index.php/War_of_1812_v1.2"),
    (4, "The World of Jules Verne", MGE, "Scenario/VERNE/VERNE.SCN", "SCENARIO/VERNE"),
    (4, "The American Civil War", MGE, "Scenario/CIVILWAR/civilwar.SCN", "SCENARIO/CIVILWAR"),
    (4, "Blood and Iron", LEAGUE, "Scenario/BloodAndIron/blood&iron201.scn", "https://sleague.civfanatics.com/index.php/Blood_and_Iron_v2.01"),
    (4, "The Boer War", LEAGUE, "Scenario/BoerWar/BoerWar.scn", "https://sleague.civfanatics.com/index.php/The_Boer_War_v1.4"),
    (4, "The Great Game, Russia and England in Central Asia", LEAGUE, "Scenario/GreatGame/grtgame.scn", "https://sleague.civfanatics.com/index.php/The_Great_Game_-_Russia_and_England_in_Central_Asia_v2"),
    (5, "The Great War", MGE, "Scenario/WW1/WW1.SCN", "SCENARIO/WW1"),
    (5, "World War II, Europe", MGE, "Scenario/WWII/WWII.SCN", "WWII.SCN and WWII.TXT"),
    (5, "East Wind, Rain", MGE, "Scenario/EASTWIND/EASTWIND.SCN", "SCENARIO/BESTONET/EASTWIND"),
    (5, "The First World War", LEAGUE, "Scenario/WW1v2/WW1V2.SCN", "https://sleague.civfanatics.com/index.php/The_First_World_War_v2.0"),
    (5, "World War One", LEAGUE, "Scenario/WorldWarOne/worldwarone.scn", "https://sleague.civfanatics.com/index.php/World_War_One_v2.0"),
    (6, "Total War", MGE, "Scenario/WW79/WW79.SCN", "SCENARIO/WW79"),
    (6, "Gulf War", MGE, "Scenario/GULFWAR/GULFWAR.SCN", "SCENARIO/BESTONET/GULFWAR"),
    (6, "The Alien Invasion", MGE, "Scenario/ALIEN/ALIEN.SCN", "SCENARIO/ALIEN"),
    (6, "X-COM", MGE, "Scenario/X-COM/X-COM.SCN", "SCENARIO/X-COM"),
    (6, "USA 2010", MGE, "Scenario/USA2010/USA2010.SCN", "SCENARIO/BESTNET2/USA2010"),
    (6, "Mammoth", MGE, "Scenario/MAMMOTH/MAMMOTH.SCN", "SCENARIO/BESTNET2/MAMMOTH"),
    (6, "Paradise World", MGE, "Scenario/PARADISE/PARADISE.SCN", "SCENARIO/BESTNET2/PARADISE"),
    (6, "Iron Curtain", LEAGUE, "Scenario/IronCurtain/Iron Curtain.scn", "https://sleague.civfanatics.com/index.php/Iron_Curtain_v1.2"),
    (6, "The Falklands War", LEAGUE, "Scenario/Falklands/falkland.scn", "https://sleague.civfanatics.com/index.php/The_Falklands_War_v2.1"),
    (6, "Yom Kipur, Day of Treason", LEAGUE, "Scenario/YomKipur/Yom Kipur War.scn", "https://sleague.civfanatics.com/index.php/Yom_Kipur_-Day_of_Treason_v2.0_%2B_Mod"),
    (6, "Six Days and Six Hours", LEAGUE, "Scenario/SixDays/1967.scn", "https://sleague.civfanatics.com/index.php/Six_Days_and_Six_Hours"),
    (7, "Atolon", MGE, "Scenario/ATOLON/ATOLON.SCN", "SCENARIO/BESTONET/ATOLON"),
    (7, "Zeus", MGE, "Scenario/ZEUS/ZEUS.SCN", "SCENARIO/BESTONET/ZEUS"),
    (7, "Hidden", MGE, "Scenario/HIDDEN/HIDDEN.SCN", "SCENARIO/BESTNET2/HIDDEN"),
    (7, "The New World", MGE, "Scenario/NEWWORLD/NEWWORLD.SCN", "SCENARIO/NEWWORLD"),
    (7, "Atlantis", MGE, "Scenario/ATLANTIS/ATLANTIS.SCN", "SCENARIO/ATLANTIS"),
    (7, "Bears at Play", MGE, "Scenario/BEARS/BEARS.SCN", "SCENARIO/BESTNET2/BEARS"),
    (7, "Santa is Coming", MGE, "Scenario/SANTA/Santa.scn", "SCENARIO/BESTNET2/SANTA"),
    (7, "Battle of the Sexes", MGE, "Scenario/BATTLE/BATTLE.SCN", "SCENARIO/BESTNET2/BATTLE"),
    (7, "The Age of Reptiles", MGE, "Scenario/DINOSAUR/DINOSAUR.SCN", "SCENARIO/DINOSAUR"),
    (7, "Civ-Life!", MGE, "Scenario/BIO/BIO.SCN", "SCENARIO/BESTNET2/BIO"),
    (7, "Midgard, of Fantastic Worlds", MGE, "Scenario/MIDGARD/MIDGARD.SCN", "SCENARIO/MIDGARD"),
    (7, "Master of Magic", MGE, "Scenario/MOMJR/MOM_JR.SCN", "SCENARIO/MOMJR"),
    (7, "Mars Now!", MGE, "Scenario/MARS/MARS.SCN", "SCENARIO/MARS"),
    (7, "Ice Planet", MGE, "Scenario/ICEPLNET/ICEPLNET.SCN", "SCENARIO/ICEPLNET"),
    (7, "Master of Orion", MGE, "Scenario/MOOJR/MOO_JR.SCN", "SCENARIO/MOOJR"),
    (7, "After the Apocalypse", MGE, "Scenario/APOCALYP/apocalyp.scn", "SCENARIO/APOCALYP"),
    (7, "Midgard, of Test of Time", TOT, "Midgard/Midgard.SCN", None),
]
#: Files that write their dates by month leave out the B.C.
BEFORE_CHRIST = ("Alexandr.scn", "Hannibal.scn", "RomCivWars.SCN")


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


def games_file(out, path, lineup):
    return Path(out) / f"{key_of(path)}.{lineup.replace(',', '+')}.jsonl"


def search(args):
    known = facts(args.home)
    for _, name, _, path, _ in CATALOGUE:
        if args.only and args.only.lower() not in path.lower():
            continue
        for lineup in line_ups(known[path]):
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


def judged(game):
    """The game with a verdict for everybody: who conquers all others has won decisively, and they have lost."""
    if None not in game["verdict"][1:]:
        return game
    winner = conqueror(game)
    if winner is None:
        raise SystemExit(f"seed {game['seed']}: the game ended before its last turn and nobody conquered it")
    return {**game, "verdict": [0 if civ == winner else 4 for civ in range(8)], "conquest": game["rounds"]}


def shown_as(game, civ):
    show = {"seed": game["seed"], "points": game["end"][civ], "verdict": game["verdict"][civ]}
    return {**show, "conquest": game["conquest"]} if game.get("conquest") and show["verdict"] == 0 else show


def counted(games, fact):
    """How often each civ that counts won with this line-up, and the game to show: a decisive victory before a marginal
    one, then the earliest seed. Only sound games count; how many were not is kept."""
    played = len(games)
    games = {seed: judged(g) for seed, g in games.items() if not g["gaps"]}
    row = {"games": len(games), "faulty": played - len(games), "seconds": round(sum(g["seconds"] for g in games.values()) / len(games)), "civs": {}}
    for civ in seats(fact):
        verdicts = [g["verdict"][civ] for g in games.values()]
        best = min(games.values(), key=lambda g: (g["verdict"][civ], 0 if g["verdict"][civ] < 2 else -g["end"][civ], g["seed"]))
        row["civs"][str(civ)] = {
            "counts": [verdicts.count(k) for k in range(5)],
            "show": shown_as(best, civ),
            "conquests": sum(conqueror(g) == civ for g in games.values()),
        }
    return row


def gather(args):
    known, scenarios = facts(args.home), []
    for age, name, edition, path, source in CATALOGUE:
        fact = known[path]
        entry = {"age": AGES[age], "name": name, "edition": edition, "path": path, "source": source}
        entry |= {k: fact[k] for k in ("from", "to", "turn", "limit", "objectives", "original")}
        entry["civs"] = {str(c["civ"]): c["name"] for c in fact["civs"]}
        entry["results"], entry["faulty"] = {}, {}
        for lineup in line_ups(fact):
            file = games_file(args.out, path, lineup)
            if not file.exists() or not file.stat().st_size:
                continue
            games = arena.load(file)
            if any(not g["gaps"] for g in games.values()):
                entry["results"][lineup] = counted(games, fact)
            else:
                entry["faulty"][lineup] = len(games)
        scenarios.append(entry)
    DATA.write_text(json.dumps({"commit": None, "scenarios": scenarios}, indent=1, ensure_ascii=False) + "\n")


def shown(entry):
    """The games the page names, `(lineup, civ, row)`: the wins, the likeliest first. Without a win, the best game."""
    rows = [(lineup, civ, row) for lineup, result in entry["results"].items() for civ, row in result["civs"].items()]
    # The civ that wins most often first; of each its likeliest line-up, then the closest contest among its others.
    share = lambda row: sum(row[2]["counts"][:2]) / sum(row[2]["counts"])
    winners = {}
    for row in rows:
        if row[2]["show"]["verdict"] < 2:
            winners.setdefault(row[1], []).append(row)
    wins = []
    for won in sorted(winners.values(), key=lambda won: -max(map(share, won))):
        likeliest = max(won, key=share)
        others = [row for row in won if row is not likeliest]
        wins += [likeliest, *sorted(others, key=lambda row: abs(share(row) - 0.5))[:1]]
    if wins:
        return wins
    return sorted(rows, key=lambda r: (r[2]["show"]["verdict"], -r[2]["show"]["points"]))[:1]


def replay(args):
    data = json.loads(DATA.read_text())
    commit = arena.git("rev-parse", "HEAD")
    if arena.git("status", "--porcelain", "--", "crates"):
        raise SystemExit("crates/ has changes that no commit names")
    wrong = 0
    for entry in data["scenarios"]:
        for lineup, civ, row in shown(entry):
            want = row["show"]
            words = argparse.Namespace(binary=str(arena.ARENA), scenario=str(Path(args.home) / entry["path"]), lineup=lineup, jobs=1)
            env = {**arena.os.environ, "CIVTOT_HOME": str(args.home)}
            line = subprocess.run(arena.command(words, [want["seed"]]), capture_output=True, text=True, env=env).stdout
            game = json.loads(line) if line.strip() else None
            got = shown_as(judged(game), int(civ)) if game else {}
            if game and game["gaps"]:
                got["faulty"] = True
            if got != want:
                wrong += 1
                print(f"CHANGED {entry['name']}, {lineup}, seed {want['seed']}, civ {civ}: {want} is now {got}")
    if wrong:
        raise SystemExit(f"{wrong} games are not as the page says: search and gather again")
    data["commit"] = commit
    DATA.write_text(json.dumps(data, indent=1, ensure_ascii=False) + "\n")
    print("every game is as the page says")


def bots(lineup, entry):
    if lineup == ORIGINAL:
        return "the original's AI for all"
    if lineup == OWN:
        return "ToTEngine's own for all"
    civ = lineup.split(",")[1].split("=")[0]
    return f"the original's for the {entry['civs'][civ]}, ToTEngine's own for the others"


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
    if entry["edition"] == LEAGUE:
        what = "the folder inside it" if folder.endswith(INNER) else "it"
        out.append(f"{years}. For the older editions: [its page at the Scenario League]({entry['source']}) has the archive; unpack {what} into `{folder}` in "
                   "your Test of Time installation. Programs in it are not needed.")
    elif entry["source"]:
        out.append(f"{years}. {entry['edition']}: copy `{entry['source']}` from there to `{folder}` in your Test of Time installation.")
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


HEAD = """# Scenarios to watch, and who wins them

{state}

Each scenario plays itself here: a computer player for every civilization, and you look on. The first command of a pair opens your browser, the second a window of its own. What to do once and each time before it, and how to play one yourself: [step by step](https://github.com/diegoami/totengine/issues/905). The commands for Windows and the other choices: [the user guide](manual.md#watching-from-the-command-line).

**Two kinds of computer player.** "The original's AI" is the original game's, ported; "ToTEngine's own" is ours and weaker. The same file, players and seed play the same game until computer play changes.

**What a win is.** Points are the scenario's objectives, a major one three points, as ToTPP counts them with `[MajorObjective]` on. Without that in your `TOTPP.ini` the clients count each ordinary objective once and the major ones not at all, and may show another verdict. The tables say how a civilization fared by the scenario's own thresholds at its last turn. Where the objectives of one civilization decide, its defeat is a victory of the others; the tables count its own. Where each is judged by its own, they name the winners and whoever has a computer player of its own. *Games* are the sound ones. *Faulty* ones, in which the original's AI came to something ToTEngine does not have yet, are left out of everything else. *About a game* is how long one took without pictures, four at a time on a small server.

**Older editions.** A scenario of the Multiplayer Gold Edition goes into the folder named with it, with everything that lay beside it there. ToTEngine converts it when it opens it, and plays by Test of Time's rules.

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
    lines = ["## At a glance", "", "Who wins most often, and with whom at the controls. The commands are under each scenario.", "",
             "| Age | Scenario | Winner | Who plays | Won |", "| --- | --- | --- | --- | ---: |"]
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
            lines.append(f"| {entry['age']} | {link} | {who} | {bots(lineup, entry)} | {f'{sum(c[:2])} of {sum(c)}' if row['show']['verdict'] < 2 else ''} |")
    lines += ["", f"**Nobody can win these**, for they set no objectives; they can be watched all the same: {', '.join(none)}.", ""]
    if later:
        lines += [f"**Still to be played**: {', '.join(later)}.", ""]
    return lines


def render(data):
    commit = data["commit"]
    state = f"Every game named here was replayed on engine commit `{commit[:8]}`." if commit else "**Not replayed yet**: the games named here may not be current."
    lines = [HEAD.format(state=state), *glance(data)]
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
    p.add_argument("--jobs", type=int)
    p.set_defaults(go=search)
    p = parts.add_parser("gather")
    p.add_argument("home")
    p.add_argument("out")
    p.set_defaults(go=gather)
    p = parts.add_parser("replay")
    p.add_argument("home")
    p.set_defaults(go=replay)
    p = parts.add_parser("page")
    p.add_argument("--check", action="store_true")
    p.set_defaults(go=page)
    args = parser.parse_args()
    args.go(args)


if __name__ == "__main__":
    main()
