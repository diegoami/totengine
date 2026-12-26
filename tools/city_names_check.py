#!/usr/bin/env python3
"""The name of a new city: the routine 0x4323af(city) of the unpatched civ2.bak under Unicorn.

Each leader has a counter, byte 0x606f4d + 60 * leader. The routine counts it up, looks for the section of City.txt that
bears the plural of the leader's row and takes that line; past the end it counts on in @EXTRA, and past the end of that
it starts again with the counter at 0.

The city files are written here, never the installation's. The original's own section search 0x486335, line reader 0x4866dc
and trimming run; replaced are the C runtime's file calls below them (chdir, getcwd, fopen, fgets, rewind, fclose), the
index of the text files 0x4b6c61 (it knows none) and the string table, which holds the plurals of this file.

Every file here has an @EXTRA, as the installation's have: without one, a tribe at the end of its list makes the original
read through the null pointer of the file it has just closed (0x48655e). So does a list that ends with the file, without @STOP.

A context is a file in the game's folder, one in the second folder or none, a tribe, a counter, and four to eight new cities of
that civ in a row. Compared are the name in each city's record, written over an old one, and the counter.

  python3 tools/city_names_check.py --write | --check
"""
import argparse
import hashlib
import json
import os
import random
import sys
from collections import Counter
from pathlib import Path

from map_transit_check import Machine

ROOT = Path(__file__).resolve().parent.parent / "docs/evidence"
VECTORS, REPORT = ROOT / "city-names-vectors.txt", ROOT / "city-names.json"
NAME, CITIES, LEADER, ROWS = 0x4323AF, 0x5FD150, 0x5F68AE, 0x606F48
FOLDERS = (0x5F5CF8, 0x606A30)
STRINGS, TEXT, STREAM = 0x5E50E8, 0x200000, 0x210000
TRIBES = ("Romans", "Franks", "Huns", "West Goths")
OLD = b"an old name"
CONTEXTS = 1500


class Original(Machine):
    def __init__(self, binary):
        super().__init__(binary)
        self.files, self.folder, self.lines, self.at, self.opened = [None, None], None, [], 0, 0
        for address, action in ((0x5B3DC0, self.chdir), (0x5B5790, self.getcwd), (0x411E7C, self.fopen), (0x5B44A0, self.fgets),
                                (0x5B4EB0, self.rewind), (0x5B1950, lambda: self.back(0)), (0x4B6C61, lambda: self.back(-1))):
            self.hook(address, lambda *_, action=action: action())

    def text(self, address):
        return bytes(self.cpu.mem_read(address, 300)).split(b"\0")[0].decode("latin1")

    def chdir(self):
        self.folder = self.args(1)[0]
        self.back(0)

    def getcwd(self):
        self.cpu.mem_write(self.args(1)[0], b"\0")
        self.back(1)

    def fopen(self):
        assert self.text(self.args(1)[0]).upper() == "CITY.TXT", self.text(self.args(1)[0])
        found = self.files[FOLDERS.index(self.folder)] if self.folder in FOLDERS else None
        if found is None:
            return self.back(0)
        self.lines, self.at, self.opened = found.split("\n"), 0, self.opened + 1
        self.cpu.mem_write(STREAM, bytes(0x40))
        self.back(STREAM)

    def fgets(self):
        buffer, limit, _ = self.args(3)
        if self.at >= len(self.lines):
            self.w(STREAM + 12, 0x10)
            return self.back(0)
        line = self.lines[self.at].encode("latin1") + b"\n\0"
        self.at += 1
        assert len(line) <= limit
        self.cpu.mem_write(buffer, line)
        self.back(buffer)

    def rewind(self):
        self.at = 0
        self.w(STREAM + 12, 0)
        self.back(0)

    def name_cities(self, c):
        self.reset()
        self.files = c["files"]
        self.w(STRINGS, TEXT, "<I")
        self.cpu.mem_write(TEXT, b"\0".join([b"nil", *(t.encode() for t in TRIBES)]) + b"\0")
        leader = c["leader"]
        for k in range(21):
            self.w(ROWS + 60 * k + 12, k % len(TRIBES) + 1, "<h")
            self.w(ROWS + 60 * k + 5, 77, "<B")
        self.w(ROWS + 60 * leader + 5, c["counter"], "<B")
        self.w(LEADER + 3348 * c["civ"], leader, "<h")
        out = []
        for city in range(c["cities"]):
            at = CITIES + 92 * city
            self.cpu.mem_write(at, bytes(92))
            self.w(at + 10, c["civ"], "<B")
            self.cpu.mem_write(at + 0x22, OLD.ljust(16, b"\0"))
            self.call(NAME, city)
            raw = bytes(self.cpu.mem_read(at + 0x22, 16))
            out.append((raw.split(b"\0")[0].decode("latin1"), self.r(ROWS + 60 * leader + 5, "<B")))
        others = [self.r(ROWS + 60 * k + 5, "<B") for k in range(21) if k != leader]
        assert others == [77] * 20
        return out


def section(rng, title, size, prefix):
    lines = []
    for i in range(size):
        name = f"{prefix}{i + 1}"
        form = rng.random()
        lines.append(name + "  " if form < 0.1 else name + " on the long river" if form < 0.2 else
                     "New " + name if form < 0.4 else name + "; a note" if form < 0.45 else "" if form < 0.48 else name)
    return [title, *lines, "@STOP", ""]


def context(number):
    rng = random.Random(f"city names {number}")
    leader = rng.randrange(21)
    tribe = TRIBES[leader % len(TRIBES)]

    def city_file(letter):
        lines = ["; a list", ""]
        for t in rng.sample(TRIBES, len(TRIBES)):
            if rng.random() < 0.8:
                title = "@" + (t if rng.random() < 0.15 else t.upper())
                lines += section(rng, title, rng.choice((0, 1, 2, 3, 6)), letter + t[0])
        extra = section(rng, "@EXTRA", rng.choice((0, 0, 1, 2, 4)), letter + "x")
        last = rng.random() < 0.8
        lines = lines + extra if last else lines[:2] + extra + lines[2:]
        if last and rng.random() < 0.1:                 # cut off
            while lines and lines[-1] in ("", "@STOP"):
                lines.pop()
        return "\n".join(lines)

    form = rng.random()
    files = [city_file("a") if form < 0.85 else None, city_file("b") if form > 0.5 else None]
    counter = rng.choice((0, 0, 0, 1, 2, 5, 8, 254, 255))
    return {"files": files, "leader": leader, "tribe": tribe, "civ": rng.randrange(1, 8), "counter": counter,
            "cities": rng.randint(4, 8)}


def quoted(text):
    return "-" if text is None else text.replace(" ", "_").replace("\n", "|") + "|"


HEADER = """# tools/city_names_check.py: 0x4323af for several new cities of one civ. City.txt of the game's folder and of the second one (- for none;
# | ends a line, _ is a space), the plural of the tribe, the leader, the counter before -> name:counter after for each city; ~ is the
# old name of the record, which the routine left alone.
"""


def build():
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    original = Original(binary)
    lines, seen = [], Counter()
    for number in range(CONTEXTS):
        c = context(number)
        out = original.name_cities(c)
        told = " ".join(f"{'~' if name == OLD.decode() else quoted(name)[:-1]}:{count}" for name, count in out)
        lines.append(f"{quoted(c['files'][0])} {quoted(c['files'][1])} {quoted(c['tribe'])[:-1]} {c['leader']} {c['counter']} -> {told}")
        title = "@" + c["tribe"].upper()
        listed = [f is not None and title in f.upper().split("\n") for f in c["files"]]
        kind = "a list in the first folder" if listed[0] else "a list in the second folder only" if listed[1] else "no list"
        for name, count in out:
            seen[f"{kind}: {'left alone' if name == OLD.decode() else 'from @EXTRA' if name.lstrip('New ')[1:2] == 'x' else 'an empty name' if not name else 'from the list'}"] += 1
    body = HEADER + "\n".join(lines) + "\n"
    report = {"command": "python3 tools/city_names_check.py --check", "source": "native probe",
              "binary_sha256": hashlib.sha256(binary).hexdigest(), "contexts": CONTEXTS, "names": dict(sorted(seen.items())),
              "vectors_sha256": hashlib.sha256(body.encode()).hexdigest(), "scope": __doc__.strip()}
    return body, json.dumps(report, indent=2) + "\n"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--write", action="store_true")
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    body, report = build()
    print(json.dumps(json.loads(report)["names"], indent=1))
    if a.write:
        VECTORS.write_text(body)
        REPORT.write_text(report)
    if a.check and (VECTORS.read_text(), REPORT.read_text()) != (body, report):
        sys.exit("does not regenerate")


if __name__ == "__main__":
    main()
