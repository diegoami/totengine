"""Writes docs/scenarios.md, the list of all scenarios used here: where each comes from, its file, its sides and which AI plays it.

    python3 tools/scenario_reference.py            write the page
    python3 tools/scenario_reference.py --check    fail if the page is not what the data gives

The data: docs/evidence/scenarios-by-age.txt (the installed ones and those of the older editions) and
docs/scenario-data/scenarios-by-age.tsv with docs/scenario-data/older-scenarios.tsv (the Scenario League's). Names and numbers only.
"""

import argparse
import csv
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/scenarios.md"
INSTALLED = ROOT / "docs/evidence/scenarios-by-age.txt"
LEAGUE = ROOT / "docs/scenario-data/scenarios-by-age.tsv"
OLDER = ROOT / "docs/scenario-data/older-scenarios.tsv"

AGES = ["Ancient", "Middle Ages", "Renaissance to 18th century", "Napoleonic", "Industrial", "First World War", "Second World War",
        "Cold War and after", "Modern and near future", "Long spans of history", "Fictional"]
# The data's own words for the ages; the wiki files everything from the Renaissance to 1800 under "Age of Discovery".
WORDS = {"Ancient Ages": "Ancient", "Medieval": "Middle Ages", "Early modern": "Renaissance to 18th century", "Age of Discovery": "Renaissance to 18th century",
         "Renaissance and early modern": "Renaissance to 18th century", "World War II": "Second World War", "Atomic": "Cold War and after", "Cold War": "Cold War and after", "Other worlds": "Fictional"}
# Where the data's age is too coarse.
SINGLE = {"The Great War": "First World War", "World War II, Europe": "Second World War", "East Wind, Rain": "Second World War", "Napoléon I": "Napoleonic",
          "Red October - The Russian Civil War": "First World War", "Red October": "First World War"}

# Listed with the older editions in the data, but it is the Scenario League's: its page there.
FROM_LEAGUE = {"Ancient Empires 3500 BC": "https://sleague.civfanatics.com/index.php?title=Ancient_Empires_3500_BC_-_Seeds_of_Greatness_v1.1"}

HEAD = """# The scenarios we use

*Made by `tools/scenario_reference.py` from the measured data; do not edit by hand.*

Every scenario ToTEngine was tried on, where it comes from and which computer players play it. None of the files is in this repository: they belong to their authors and publishers.

- **How to start one**, to watch it or to play it: [issue 905](https://github.com/diegoami/totengine/issues/905).
- **Who wins which**, with the AI, the seed and the command: [the guide](scenario-guide.md), and in short [issue 896](https://github.com/diegoami/totengine/issues/896).
- **How far each one plays, and what is missing in it**: [scenarios-by-age.md](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/scenarios-by-age.md) (archived).

**Original's AI** and **own AI** say whether that computer player plays every side of the scenario here. *First map only* means that the scenario has more maps with somebody on them, and ToTEngine plays the first alone.
"""


def age(name, word):
    place = SINGLE.get(name, WORDS.get(word, word))
    if place not in AGES:
        raise SystemExit(f"{name}: no place for the age {word!r}")
    return place


def cell(text):
    return text.replace("|", "\\|").strip() or "-"


def table(columns, rows):
    return ["| " + " | ".join(columns) + " |", "| " + " | ".join("---" for _ in columns) + " |"] + ["| " + " | ".join(map(cell, r)) + " |" for r in rows] + [""]


def by_age(rows):
    return sorted(rows, key=lambda r: (AGES.index(r[1]), r[0].casefold()))


def years(begins, ends):
    return begins if ends in ("-", "") else f"{begins} to {ends}"


def plays(told, maps=False):
    """What an entry about an AI comes to in a word."""
    if told.startswith(("not offered", "it has", "no game")):
        return "no"
    return "first map only" if maps else "yes"


def installed():
    own, older, fans = [], [], []
    for line in INSTALLED.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        name, word, path = (f := line.split("|"))[1], f[0], f[2]
        test_of_time = f[3] in ("0x32", "0x33")
        several = f[-2].startswith(("not offered", "no game"))
        file = f"`{path.removeprefix('Scenario/') if path.startswith('Scenario/FallRome/') else path}`"
        row = (name, age(name, word), years(f[4], f[5]), file, f[6], plays(f[-2]), plays(f[-1], several))
        if name in FROM_LEAGUE:
            fans.append((f"[{name}]({FROM_LEAGUE[name]})", row[1], "older editions", f"`{Path(path).name}`", *row[4:]))
        else:
            (own if test_of_time else older).append(row)
    return by_age(own), by_age(older), fans


def league():
    with open(OLDER, encoding="utf-8", newline="") as file:
        pages = {row["title"]: row["wiki page"] for row in csv.DictReader(file, delimiter="\t", quoting=csv.QUOTE_NONE)}
    rows, missing = [], []
    with open(LEAGUE, encoding="utf-8", newline="") as file:
        for r in csv.DictReader(file, delimiter="\t", quoting=csv.QUOTE_NONE):
            if r["list"] == "Multiplayer Gold":
                continue
            old = r["list"] == "older"
            page = pages[r["scenario"]] if old else r["wiki_page"]
            name = f"[{r['scenario']}]({page})"
            if not r["version"].startswith("0x"):
                missing.append((name, "the file does not open: for ToTEngine no living civilization in it has a city or a unit" if r["file"] != "-" else "no file on the wiki that could be had"))
                continue
            several = r["original_ai"].startswith("it has")
            rows.append((name, age(r["scenario"], r["ages"]), "older editions" if old else "Test of Time", f"`{r['file']}`", r["civs"], plays(r["original_ai"]), plays(r["own_bot"], several)))
    return rows, sorted(missing, key=lambda r: r[0].casefold())


def page():
    own, older, fans = installed()
    wiki, missing = league()
    wiki = by_age(wiki + fans)
    out = [HEAD, "| Where from | Scenario files | Original's AI plays | Own AI plays |", "| --- | ---: | ---: | ---: |"]
    for title, rows in (("Test of Time installation", own), ("Multiplayer Gold and its scenario discs", older), ("Scenario League", wiki)):
        out.append(f"| {title} | {len(rows)} | {sum(r[-2] == 'yes' for r in rows)} | {sum(r[-1] != 'no' for r in rows)} |")
    out += ["", "## In the Test of Time installation", "", "The file is written as `--watch=` wants it. Your installation may lack some: several of these were made by fans and added to it later.", ""]
    head = ["Scenario", "Age", "Time", "File", "Sides", "Original's AI", "Own AI"]
    out += table(head, own)
    out += ["## From Multiplayer Gold and its scenario discs", "",
            "The file is written from Multiplayer Gold's folder `SCENARIO`. Copy the scenario's own folder into `Scenario` of the Test of Time installation and start it from there: `ALEXANDR/Alexandr.scn` becomes `--watch=Scenario/ALEXANDR/Alexandr.scn`. "
            "The Rise of Rome and World War II, Europe lie in Multiplayer Gold's main folder instead; make the folder for them yourself and copy the `.scn` file with the `.txt` file of the same name.", ""]
    out += table(head, older)
    out += ["## From the Scenario League", "",
            "The name links to the scenario's page on the [Scenario League's wiki](https://sleague.civfanatics.com), with its download. Unpack it into a folder of its own in `Scenario`. "
            "The addresses of all files: [scenarios-by-age.tsv](scenario-data/scenarios-by-age.tsv) for those made for Test of Time, [older-scenarios.tsv](scenario-data/older-scenarios.tsv) for the older ones.", ""]
    out += table(["Scenario", "Age", "Made for", "File", "Sides", "Original's AI", "Own AI"], wiki)
    out += ["## Looked for and not used", ""] + table(["Scenario", "Why"], missing)
    return "\n".join(out).rstrip() + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true")
    text = page()
    if parser.parse_args().check:
        if not PAGE.exists() or PAGE.read_text(encoding="utf-8") != text:
            sys.exit("docs/scenarios.md is not what the data gives: run tools/scenario_reference.py")
        return
    PAGE.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
