#!/usr/bin/env python3
"""Asks the example `scenario_survey` about many scenario files: what they are, and how far each bot plays them.

    python3 tools/scenario_survey.py LIST OUT.jsonl [--bots original-units-1,builtin-1] [--seconds 120] [--jobs 4]
    python3 tools/scenario_survey.py --table OUT.jsonl

LIST has a scenario a line: a name, its ages (comma between them) and the path of the file, with tabs between
them; a path "-" and a fourth field say why there is no file. A path without a leading "/" is inside the
installation of CIVTOT_HOME, where the files have to lie. OUT gets a line of JSON a scenario, with names and
numbers only. A scenario that OUT holds already is not asked again. Nothing of a scenario is run but its board.
"""

import argparse
import json
import os
import re
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

SURVEY = Path(__file__).resolve().parent.parent / "target/release/examples/scenario_survey"
NO_ACTIONS = {"MAPRECT", "MOVETO", "ENDTEXT", "ENDIF", "@THEN", "@ENDI", "HASTRIGGERED", "ANYUNIT", "UNIT", "TURN", "TURNTURN"}
SHORT = {"original-units-1": "original's AI", "builtin-1": "own bot"}


def ask(*args, wait):
    """The example's line, or what stopped it."""
    try:
        path, *rest = map(str, args)
        path = Path(os.environ["CIVTOT_HOME"]) / path
        run = subprocess.run([SURVEY, path, *rest], capture_output=True, text=True, timeout=wait)
    except subprocess.TimeoutExpired:
        return {"error": f"hangs: no answer in {wait} s"}
    if run.returncode or not run.stdout.strip():
        lines = [line for line in run.stderr.splitlines() if line.strip()]
        why = next((b for a, b in zip(lines, lines[1:]) if "panicked at" in a), lines[-1] if lines else "no answer")
        where = next((line for line in lines if "panicked at" in line), "").split("panicked at ")[-1]
        return {"error": f"crash: {why.strip()} {where.strip()}".strip()}
    return json.loads(run.stdout)


def survey(line, bots, seconds):
    name, ages, path, *why = line.rstrip("\n").split("\t")
    entry = {"name": name, "ages": [a for a in ages.split(",") if a], "file": Path(path).name}
    if path == "-":
        return {**entry, "file": None, "none": why[0] if why else "no file"}
    entry["what"] = ask(path, wait=60)
    if "error" not in entry["what"]:
        # A single order can outlast the budget: three times as long is a hang.
        entry["games"] = {bot: ask(path, bot, seconds, wait=3 * seconds + 30) for bot in bots}
    return entry


def game(entry, bot):
    g = entry.get("games", {}).get(bot)
    if not g:
        return ""
    if "error" in g:
        return g["error"].removeprefix(f"{bot} cannot play this scenario: ").removesuffix(", and the original's AI moves on one here")
    how = {"deadline": "to its end, turn", "no limit": "no limit, stopped at turn", "over": "ended by its own event, turn"}
    if g["end"] in how:
        return f"{how[g['end']]} {g['reached']}, {g['seconds']:.0f} s"
    return f"only turn {g['reached']} in {g['seconds']:.0f} s"


def missing(gaps):
    """The preflight's gaps in short: what the scenario asks for and does not get. The gaps every scenario has are left out."""
    out = []
    for gap in gaps:
        if "Lua" in gap:
            out.append("Lua")
        if "could not be read" in gap:
            out.append("all events (unreadable)")
        if gap.startswith("Only the first of"):
            out.append("the other maps")
        if gap.startswith(("Event actions that do nothing", "Events that never fire")):
            # Coordinates and the lines of a block that was cut off are no actions.
            names = dict.fromkeys(w for w in re.findall(r"@?[A-Z]{4,}", gap.split(":", 1)[1]))
            out += [n for n in names if n not in NO_ACTIONS and n not in out]
            if "@IF" in gap:
                out.append("events not closed")
    return ", ".join(dict.fromkeys(out))


def table(entries, bots):
    print("| Scenario | Age | Version | Maps | Limit | " + " | ".join(SHORT.get(b, b) for b in bots) + " | Missing |")
    print("| --- | --- | --- | ---: | ---: |" + " --- |" * (len(bots) + 1))
    for e in sorted(entries, key=lambda e: (e["ages"] or ["~"], e["name"])):
        what = e.get("what", {})
        row = [e["name"], ", ".join(e["ages"]).replace("_", " ")]
        if e["file"] is None or "error" in what:
            row += [e.get("none") or what["error"]] + [""] * (3 + len(bots))
        else:
            row += [hex(what["version"]), str(what["maps"]), str(what["limit"])]
            row += [game(e, b) for b in bots] + [missing(what["gaps"])]
        print("| " + " | ".join(cell.replace("|", "/") for cell in row) + " |")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("list", nargs="?")
    parser.add_argument("out")
    parser.add_argument("--table", action="store_true")
    parser.add_argument("--bots", default="original-units-1,builtin-1")
    parser.add_argument("--seconds", type=int, default=120)
    parser.add_argument("--jobs", type=int, default=4)
    args = parser.parse_args()
    out, bots = Path(args.out), args.bots.split(",")
    held = [json.loads(line) for line in out.read_text().splitlines()] if out.exists() else []
    if not args.table:
        known = {(e["name"], e["file"]) for e in held}
        lines = [x for x in Path(args.list).read_text().splitlines() if x.strip()]
        key = lambda x: (x.split("\t")[0], None if x.split("\t")[2] == "-" else Path(x.split("\t")[2]).name)
        todo = [x for x in lines if key(x) not in known]
        with ThreadPoolExecutor(args.jobs) as pool, open(out, "a") as file:
            for entry in pool.map(lambda x: survey(x, bots, args.seconds), todo):
                file.write(json.dumps(entry, separators=(",", ":")) + "\n")
                file.flush()
                held.append(entry)
    table(held, bots)


if __name__ == "__main__":
    main()
