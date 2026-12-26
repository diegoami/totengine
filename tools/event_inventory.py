#!/usr/bin/env python3
"""What the installed event files ask for and the engine lacks (row 23 of docs/codex-goal.md).

Reads every Events.txt below CIVTOT_HOME (files with the same bytes once) and counts, by scenario, the triggers, the actions and the
optional parameters. What the engine does is taken from its own lists, FIRED_TRIGGERS and APPLIED_ACTIONS of
crates/engine/src/scenario.rs, and from the notes below. Evidence label: file. Numbers and keywords only, nothing of the files' text.

  CIVTOT_HOME=... python3 tools/event_inventory.py --report docs/evidence/event-inventory.json
"""
import argparse
import hashlib
import json
import os
import re
from collections import Counter
from pathlib import Path

ACTIONS = ("BESTOWIMPROVEMENT CHANGEMONEY CHANGETERRAIN CREATEUNIT DESTROYACIVILIZATION DONTPLAYWONDERS ENABLETECHNOLOGY ENDGAME ENDGAMEOVERRIDE "
           "FLAG GIVETECHNOLOGY MAKEAGGRESSION MODIFYREPUTATION MOVEUNIT NEGOTIATOR PLAYAVIFILE PLAYCDTRACK PLAYWAVEFILE TAKETECHNOLOGY "
           "TEXT TRANSPORT").split()
MODIFIERS = "JUSTONCE CONTINUOUS RANDOMIZE INCAPITAL COLLAPSE NOCOLLAPSE DELAY".split()
TRIGGERS = ("ALPHACENTAURIARRIVAL BRIBEUNIT CHECKFLAG CITYDESTROYED CITYPRODUCTION CITYTAKEN NEGOTIATION NOSCHISM RANDOMTURN "
            "RECEIVEDTECHNOLOGY SCENARIOLOADED TURN TURNINTERVAL UNITKILLED").split()
ELSEWHERE = {"NEGOTIATION": "forbids the person's peace talks; its actions do not run", "TEXT": "shown by the clients",
             "PLAYCDTRACK": "clients play no CD music", "DONTPLAYWONDERS": "no wonder films to leave out",
             "PLAYWAVEFILE": "no event sounds", "PLAYAVIFILE": "no videos"}


def listed(source, name):
    return set(re.findall(r'"([A-Z]+)"', re.search(rf"const {name}[^=]*=\s*\[(.*?)\];", source, re.S)[1]))


def read(text):
    """(triggers, actions, modifiers, parameters) of one file, each a Counter; a trigger after @AND counts too."""
    out = [Counter() for _ in range(4)]
    part, last, words = None, None, False
    for line in text.splitlines():
        line = line.split(";")[0].strip()
        word = line.upper()
        if words:
            words = word != "ENDTEXT"
            if word == "NO BROADCAST":
                out[3]["TEXT: No Broadcast"] += 1
            continue
        if not line:
            continue
        if word in ("@IF", "@AND", "@THEN", "@ENDIF"):
            part, last = {"@IF": "trigger", "@AND": "trigger", "@THEN": "action"}.get(word), None
            continue
        if word.startswith("@INITFLAG"):
            out[3]["@INITFLAG"] += 1
        if part == "trigger" and last is None:                          # the first line names it, known to Macro.txt or not
            out[0][word] += 1
            last = word
        elif part == "action" and word in ACTIONS:
            last = word
            out[1][word] += 1
            words = word == "TEXT"
        elif part and word in MODIFIERS:
            out[2][word] += 1
        elif part and last:
            key, _, value = (s.strip() for s in word.partition("="))
            wanted = {"MAP": value not in ("", "0"), "UNITTYPE": last == "CITYTAKEN", "DEFENDER ONLY": True, "TALKERMASK": True, "FUTURETECH": True}
            if last == "CREATEUNIT" and re.fullmatch(r"\d+\s*,\s*\d+\s*,\s*[1-3]", word):
                out[3]["CREATEUNIT: places on other maps"] += 1
            if wanted.get(key):
                out[3][f"{last}: {key.lower()}"] += 1
    return out


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--report", type=Path)
    a = p.parse_args()
    home, root = Path(os.environ["CIVTOT_HOME"]), Path(__file__).resolve().parent.parent
    source = (root / "crates/engine/src/scenario.rs").read_text()
    does = {"triggers": listed(source, "FIRED_TRIGGERS"), "actions": listed(source, "APPLIED_ACTIONS")}
    files, seen = {}, {}
    for path in sorted(p for p in home.rglob("*") if p.is_file() and p.name.lower() == "events.txt"):
        data, name = path.read_bytes(), path.relative_to(home).parent.as_posix()
        digest = hashlib.sha256(data).hexdigest()
        if digest in seen:
            files[seen[digest]]["same file"].append(name)
            continue
        seen[digest] = name
        text = data.decode("latin1")
        triggers, actions, modifiers, parameters = read(text)
        blocks = sum(line.split(";")[0].strip().upper() == "@IF" for line in text.splitlines())
        halves = sum(line.split(";")[0].strip().upper() == "@AND" for line in text.splitlines())
        assert sum(triggers.values()) == blocks + halves, (name, sum(triggers.values()), blocks, halves)
        files[name] = {"sha256": digest, "same file": [], "events": blocks, **{k: dict(sorted(v.items())) for k, v in (
            ("triggers", triggers), ("actions", actions), ("modifiers", modifiers), ("parameters", parameters))}}
    lacks = {}
    written = sorted({t for f in files.values() for t in f["triggers"]} - set(TRIGGERS))
    for kind, words in (("triggers", TRIGGERS + written), ("actions", ACTIONS)):
        for word in words:
            if word in does[kind] or word in ELSEWHERE:
                continue
            uses = {name: f[kind][word] for name, f in files.items() if word in f[kind]}
            lacks[f"{word} as a trigger" if word in written else word] = {"kind": kind[:-1], "uses": sum(uses.values()), "by scenario": uses,
                           **({"note": "no trigger of Macro.txt; what the original makes of it is open"} if word in written else {})}
    lacks = dict(sorted(lacks.items(), key=lambda e: (-e[1]["uses"], e[0])))
    report = {"probe": "tools/event_inventory.py", "evidence": "file", "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()),
              "lacking": lacks, "done or shown elsewhere": ELSEWHERE, "files": files}
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    for word, row in lacks.items():
        print(f"{row['uses']:4} {row['kind']:8} {word:22} {row['by scenario']}")
    for name, f in files.items():
        print(name, f["same file"], f["events"], f["triggers"], f["actions"], f["modifiers"], f["parameters"], sep=" | ")


if __name__ == "__main__":
    main()
