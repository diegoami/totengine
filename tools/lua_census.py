#!/usr/bin/env python3
"""Which parts of ToTPP's Lua interface the scripts of scenarios use, and how often.

    python3 -I tools/lua_census.py NAME=ENTRY.lua[:DIR...] ... [--tsv OUT]

ENTRY is a scenario's events.lua; the DIRs are where its `require` looks besides ENTRY's own folder. Files are read as
text and never run. Only files reached by `require` count, comments and strings do not. What is an object's member is
told by its name alone (`~.x`, `~:x`), so a script's own table field of the same name counts too.
"""
import os
import re
import sys
from collections import Counter

API = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../docs/refs/totpp-api-zerobrane.lua")
KINDS = "tribe improvement tech leader wonder unit unittype tile map baseterrain terrain city traderoute".split()
# The vendored description has no section on dialogs; these are the names in TOTPP.dll and in the scripts.
DIALOG = ["addText", "addOption", "addCheckbox", "addImage", "getCheckboxState", "show"]
LANGUAGE = r"(?<![.:\w])((?:io|os|debug|package|coroutine)\.\w+|math\.random(?:seed)?|load|loadstring|dofile|loadfile)\b"


def bare(text):
    """The text without comments and with empty strings, except the names after `require`."""
    out, i = [], 0
    long_open = re.compile(r"\[(=*)\[")
    while i < len(text):
        comment = text.startswith("--", i)
        opened = long_open.match(text, i + 2 if comment else i)
        if opened:
            end = text.find("]" + opened[1] + "]", i)
            i = len(text) if end < 0 else end + 2 + len(opened[1])
            out.append("" if comment else '""')
        elif comment:
            end = text.find("\n", i)
            i = len(text) if end < 0 else end
        elif text[i] in "\"'":
            j = i + 1
            while j < len(text) and text[j] not in (text[i], "\n"):
                j += 2 if text[j] == "\\" else 1
            wanted = re.search(r"require\s*\(?\s*$", "".join(out[-14:]))
            out.append(text[i : j + 1] if wanted else '""')
            i = j + 1
        else:
            out.append(text[i])
            i += 1
    return "".join(out)


def find(module, folders):
    want = module.replace(".", "/").lower() + ".lua"
    for folder in folders:
        for name in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
            if name.lower() == want:
                return os.path.join(folder, name)
    return None


def count(entry, folders, members):
    todo, seen, missing, uses = [entry], set(), set(), Counter()
    while todo:
        path = todo.pop()
        if path in seen:
            continue
        seen.add(path)
        with open(path, encoding="latin1") as f:
            text = bare(f.read())
        for module in re.findall(r"require\s*\(?\s*[\"']([^\"']+)", text):
            other = find(module, folders)
            if other:
                todo.append(other)
            else:
                missing.add(module)
        uses.update(re.findall(r"\b((?:civ|totpp|civlua)(?:\.\w+)+)", text))
        uses.update(f"~{a}{b}" for a, b in re.findall(r"(?<!\.)([.:])(\w+)\b", text) if b in members)
        uses.update(re.findall(LANGUAGE, text))
    return uses, sorted(seen), sorted(missing)


def main(argv):
    out = argv[argv.index("--tsv") + 1] if "--tsv" in argv else None
    with open(API, encoding="utf8", errors="replace") as f:
        members = set(re.findall(rf"^(?:{'|'.join(KINDS)})[.:](\w+)", f.read(), re.M)) | set(DIALOG)
    table = {}
    for given in (a for a in argv if "=" in a):
        name, places = given.split("=", 1)
        entry, *folders = places.split(":")
        table[name], files, missing = count(entry, [os.path.dirname(entry), *folders], members)
        print(f"{name}: {len(files)} files, {sum(1 for p in files for _ in open(p, 'rb'))} lines, not found: {missing or 'none'}")
    lines = ["\t".join(["name", *table])]
    for use in sorted(set().union(*table.values())):
        lines.append("\t".join([use, *(str(t[use] or "") for t in table.values())]))
    text = "\n".join(lines) + "\n"
    if out:
        with open(out, "w", encoding="utf8") as f:
            f.write(text)
    else:
        print(text, end="")


if __name__ == "__main__":
    main(sys.argv[1:])
