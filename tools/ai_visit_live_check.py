#!/usr/bin/env python3
"""Hold whole unit visits of `original-units-1` games against the unpatched ToT computer unit loop.

The Rust test plays eight games of 520 rounds under the installed Original rules. It keeps the world before every
visit that the 21st run cut off, and before one other visit for each game, unit role and span of ten turns, with the
unit's record after each dispatcher run. The original's loop 0x51b414 then makes the same visit on the same bytes:
its unit AI 0x50ee31, its order work 0x4a399a, its step finder 0x48e615, its move routine 0x54c69b and its battles
0x541425 all run; only the unit slot and the pass are set by the probe.

Compared after every run: place, flags, movement spent, damage, last direction, mission, work, refusals, orders,
destination, the AI's generator 0x5dd53c and the C runtime's rand(). A run that founds or joins a city, takes one, enters
a village, delivers a trade, carries out a mission, disbands an envoy or drops a paratrooper ends the comparison: both
sides must do it in the same run, its results are not compared. When civs meet, both sides must have the same two meet at the
same place of the run; the talk itself is the driver's, held against the original's by tools/civ_talks_check.py.
"""

import argparse
import hashlib
import json
import os
import struct
import subprocess
import sys
import tempfile
from collections import Counter, defaultdict
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import ai_land_whole_check as land
import air_units_check as air
import sea_transport_check as sea
from unicorn import UC_HOOK_CODE, UcError
from unicorn.x86_const import UC_X86_REG_EBP

# The older probes replace this call as an animation. It is the unit's refresh: sight, contact, notes and waking.
sea.STUBS.pop(0x41F704)
EVIDENCE = land.EVIDENCE / "ai-visit-live.json"
SEEDS = [int(s) for s in os.environ.get("TOTENGINE_VISIT_SEEDS", "1 2 3 4 5 6 7 8").split()]
LOOP, PASSES, SLOTS_FROM, AFTER_RUN, CUT, EXTRA_RUN = 0x51B414, 0x51B484, 0x51B4A1, 0x51B5F7, 0x51B65A, 0x51B74C
KEYS, SET_RECT = 0x691A7C, 0x691A84                  # import cells of GetAsyncKeyState and SetRect
BUILD_REGIONS, REGIONS, REGION_MAPS = 0x523E40, (0x5DEAF0, 0x5DEAF4, 0x5DEAF8), sea.HEAP + 0x30000
CITY_WINDOW = 0x659248                                 # the city whose window is open: none
DATA = 0x5C6000                                       # .rdata, .data and what follows the code
BUILD_WATERS, LANDMASSES = 0x49433C, 0x61BCA8
# Locals of 0x50ee31 that a transport's run reads though no path of that run wrote them: what an earlier run or a
# deeper call left on the stack. The engine takes 0. Where they are written, and read.
STALE = {0x11C: ((0x512159, 0x512219), (0x512688, 0x512705)), 0x16C: ((0x513DCE,), (0x513F84,))}
# A civ whose last unit fell: the check, and the restart of its tribe, are left out.
CIV_ENDS = 0x48BB52
# Byte +0x0b of a unit is the civs that have noticed it. The original keeps it from its refreshes; the driver derives it
# (decision 0010): the civs with a unit on the tile or beside it, or with the tile in a city's radius. `held` gives the
# original the derived byte whenever its unit AI or its move routine starts, which shows what that policy changes.
KEPT = "the original's own noticed byte"
TYPES = 0x5F4704
NOTICED, MOVE = sea.UNITS + 11, 0x54C69B
BESIDE = ((0, 0), (1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2))
RADIUS = [(x, y) for y in range(-3, 4) for x in range(-3, 4) if (x + y) % 2 == 0 and abs(x) + abs(y) < 6]
TREATIES = 0x5F68C8
VIEW, REDRAW, TALK, LOCAL = 0x46D7ED, 0x467D9D, 0x526ACA, 0x67A6E0
# What ends a comparison: address and the word the engine's trace has for it.
ENDS = {0x4A3201: "found-city", 0x56C652: "remove", 0x53C765: "capture", 0x54AB80: "hut", 0x4338A8: "route",
        0x4A53AB: "mission", 0x4A88C9: "bribe", 0x4A9014: "drop"}
SAME = {"remove": ("join", "disband")}
FIELDS = ("x", "y", "flags", "spent", "damage", "step", "mission", "work", "wait", "orders", "goto-x", "goto-y")
RECORD = ((0, "h"), (2, "h"), (6, "H"), (10, "B"), (12, "B"), (13, "B"), (14, "B"), (15, "B"), (16, "B"), (17, "B"),
          (20, "h"), (22, "h"))
ROLES = {0: "0 attack", 1: "1 defend", 2: "2 warship", 3: "3 air", 4: "4 transport", 5: "5 Settlers", 6: "6 Diplomat",
         7: "7 caravan", 8: "aircraft", 9: "none"}


class Original(air.Original):
    def __init__(self, binary, regions=bytes(0x4000)):
        super().__init__(binary)
        self.regions = regions
        hook = lambda address, call: self.cpu.hook_add(UC_HOOK_CODE, call, begin=address, end=address)
        for address in (VIEW, REDRAW, CIV_ENDS):
            hook(address, self._value(0))
        hook(TALK, self.at_talk)
        hook(0x4A7EB3, self._value(0))
        hook(0x40325C, self._value(0))                     # the builder's message pump
        hook(PASSES, self.at_pass)
        hook(SLOTS_FROM, self.at_slot)
        hook(AFTER_RUN, self.after_run)
        hook(CUT, self.at_cut)
        hook(EXTRA_RUN, self.at_extra)
        hook(EXTRA_RUN + 5, self.after_run)
        for address in ENDS:
            hook(address, self.at_end)
        hook(land.ENTRY, self.at_decision)
        for address in (land.ENTRY, MOVE):
            hook(address, self.hold_noticed)
        for offset, (writers, readers) in STALE.items():
            for address in writers:
                hook(address, lambda *_, offset=offset: self.written.add(offset))
            for address in readers:
                hook(address, lambda *_, offset=offset: self.read_local(offset))
        # Imports the move routine calls: no key is down, no mouse button, no time is wasted.
        self.cpu.mem_write(0x910, bytes.fromhex("31c0c20400"))
        self.cpu.mem_write(0x920, bytes.fromhex("31c0c21400"))
        self.cpu.mem_write(0x930, bytes.fromhex("31c0c20400"))
        self.w(KEYS, 0x910, "<I")
        self.w(SET_RECT, 0x920, "<I")
        self.pristine = bytes(self.cpu.mem_read(0x400000, 0x400000))
        self.cpu.ctl_flush_tb()

    def at_talk(self, cpu, *_):
        """Two civs meet. The talk has a probe of its own (tools/civ_talks_check.py); here it leaves what the driver's
        left, if the driver has the same two meet now."""
        sp = cpu.reg_read(self.sp)
        civ, other = self.r(sp + 4, "<i"), self.r(sp + 8, "<i")
        if 0 <= civ < 8 and 0 <= other < 8:
            told = self.meetings.pop(0).split(",") if self.meetings else ["", ""]
            if told[:2] != [str(civ), str(other)]:
                self.end = "meeting"
                cpu.emu_stop()
                return
            self.w(land.RNG_STATE, int(told[2], 16), "<I")
            for k, word in enumerate(told[3].split(".")):
                self.w(TREATIES + land.CIV_STRIDE * (k // 8) + 4 * (k % 8), int(word, 16), "<I")
        self._value(0)(cpu, 0, 0, None)

    def local(self, offset, value):
        self.w(self.cpu.reg_read(UC_X86_REG_EBP) - offset, value, "<i")

    def at_pass(self, *_):
        self.local(8, 2 if self.begun else self.passed)
        self.begun = True

    def at_slot(self, *_):
        self.local(0x14, -1 if self.visited else self.slot)
        self.visited = True

    def at_extra(self, *_):
        self.extra = True

    def after_run(self, _cpu, address, *_):
        """The dispatcher is back, from the loop's call or from the one more run that a transport gets."""
        if address == AFTER_RUN or self.extra:
            self.trace_runs.append(self.record())
        self.extra = False

    def hold_noticed(self, *_):
        if not self.held:
            return
        wide, seen = self.r(sea.MAP_W, "<h"), defaultdict(int)
        units = self.cpu.mem_read(sea.UNITS, 40 * self.r(0x607666, "<h"))
        live = []
        for slot in range(len(units) // 40):
            x, y, owner = *struct.unpack_from("<hh", units, 40 * slot), units[40 * slot + 9]
            if struct.unpack_from("<I", units, 40 * slot + 0x1E)[0]:
                live.append((slot, x, y, owner))
                for dx, dy in BESIDE:
                    seen[(x + dx) % wide, y + dy] |= 1 << owner
        cities = self.cpu.mem_read(sea.CITIES, 92 * self.r(sea.CITY_COUNT, "<h"))
        for at in range(0, len(cities), 92):
            x, y, owner = *struct.unpack_from("<hh", cities, at), cities[at + 10] & 15
            if struct.unpack_from("<I", cities, at + 0x56)[0]:
                for dx, dy in RADIUS:
                    seen[(x + dx) % wide, y + dy] |= 1 << owner
        for slot, x, y, owner in live:
            self.w(NOTICED + 40 * slot, seen[x, y] & 0xFE & ~(1 << owner), "<B")

    def at_decision(self, *_):
        self.written = set()

    def read_local(self, offset):
        if offset not in self.written and self.r(self.cpu.reg_read(UC_X86_REG_EBP) - offset, "<i") != 0:
            self.stale.add(f"-{offset:#x}")

    def at_cut(self, *_):
        self.cut = True

    def at_end(self, cpu, address, _size, _):
        if ENDS[address] == "remove" and not land.ENTRY < self.r(cpu.reg_read(self.sp), "<I") < land.RETURN:
            return                                          # a unit lost in battle, not one the unit AI gives up
        self.end = ENDS[address]
        cpu.emu_stop()

    def record(self):
        base = sea.UNITS + 40 * self.slot
        state = f"{self.r(land.RNG_STATE, '<I'):08x} {self.seed:08x}"
        if self.r(base + 0x1E, "<I") != self.unit_id:
            return f"gone {state}"
        return f"{land.csv(self.r(base + off, f'<{kind}') for off, kind in RECORD)} {state}"

    def rest(self, civ):
        """Every unit's place, orders and damage, the civ's plans, notes and marks, the tiles it has seen, treaties."""
        units = []
        for slot in range(self.r(0x607666, "<h")):
            base = sea.UNITS + 40 * slot
            fields = (self.r(base, "<h"), self.r(base + 2, "<h"), self.r(base + 17, "<B"), self.r(base + 12, "<B"))
            units.append(land.csv(fields) if self.r(base + 0x1E, "<I") else "-")
        while units[-1] == "-":                             # the count of slots ends at the last unit, or later
            units.pop()
        row = land.CIV_STRIDE * civ
        tables = ((land.PLAN + row, 128), (0x5F73B2 + row, 384), (0x5F7170 + row, 256))
        tiles = self.cpu.mem_read(sea.TILE_BASE, 6 * self.r(sea.MAP_AREA, "<h"))
        seen = "".join(str(byte >> civ & 1) for byte in tiles[4::6])
        words = (self.r(TREATIES + land.CIV_STRIDE * a + 4 * b, "<I") for a in range(8) for b in range(8))
        return " ".join([";".join(units), *(bytes(self.cpu.mem_read(a, n)).hex() for a, n in tables), seen,
                         ".".join(f"{word:x}" for word in words)])

    def load(self, overlays):
        # The program's data anew; its code never changes, and writing it would throw away the translation.
        self.cpu.mem_write(DATA, self.pristine[DATA - 0x400000:])
        self.cpu.mem_write(sea.HEAP, bytes(0x40000))
        for address, data in overlays:
            self.cpu.mem_write(address, data)
        self.w(0x6705AA, (self.r(sea.MAP_W, "<h") + 3) // 4, "<h")
        self.w(0x6705AC, (self.r(sea.MAP_H, "<h") + 3) // 4, "<h")
        self.w(CITY_WINDOW, -1, "<i")
        for k, pointer in enumerate(REGIONS):
            self.w(pointer, REGION_MAPS + 0x1000 * k, "<I")

    def whole_map(self, routine):
        """A routine without arguments that walks a whole map: more than call()'s five million steps."""
        self.cpu.mem_write(0x10F000, struct.pack("<I", sea.SENTINEL))
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.emu_start(routine, sea.SENTINEL)

    def build_regions(self, overlays):
        """The original's own coarse maps of the land and the sea, and which waters each land touches, as it
        makes them when a game starts."""
        self.load(overlays)
        self.whole_map(BUILD_WATERS)
        records = bytes(self.cpu.mem_read(LANDMASSES, 40 * 256))
        waters = b"".join(records[40 * i + 7:40 * i + 39] for i in range(256))
        self.w(0x5D5850, -1, "<i")
        self.whole_map(BUILD_REGIONS)
        return bytes(self.cpu.mem_read(REGION_MAPS, 0x2000)) + waters

    def visit(self, overlays, key, civ, slot, meetings, held=False):
        self.load(overlays)
        self.cpu.mem_write(REGION_MAPS, self.regions[:0x2000])
        for i in range(256):
            self.cpu.mem_write(LANDMASSES + 40 * i + 7, self.regions[0x2000 + 32 * i:0x2000 + 32 * i + 32])
        _, _, passed, seed = key.split(":")
        self.slot, self.passed, self.seed = slot, int(passed), int(seed, 16)
        self.w(sea.ACTIVE, slot, "<h")
        self.w(0x607655, civ, "<B")
        self.w(LOCAL, 0, "<i")
        self.unit_id = self.r(sea.UNITS + 40 * slot + 0x1E, "<I")
        self.held, self.meetings = held, [m for m in meetings.split(";") if m]
        self.begun = self.visited = self.cut = self.extra = False
        self.written, self.stale = set(), set()
        self.trace_runs, self.end, self.popups = [], None, []
        self.cpu.mem_write(0x10C000, bytes(0x3000))
        before = self.record()
        frame = struct.pack("<I", sea.SENTINEL)
        self.cpu.mem_write(0x10F000, frame)
        self.cpu.reg_write(self.sp, 0x10F000)
        try:
            self.cpu.emu_start(LOOP, sea.SENTINEL, timeout=300_000_000)       # microseconds; a count is slow
        except UcError as err:
            return before, self.trace_runs, f"error {err} at {self.cpu.reg_read(self.ip):#x}"
        if self.end is None and self.cpu.reg_read(self.ip) != sea.SENTINEL:
            return before, self.trace_runs, f"stopped at {self.cpu.reg_read(self.ip):#x}"
        return before, self.trace_runs, self.end or f"{'cut' if self.cut else ''}|{self.rest(civ)}"


def contexts(path, mine):
    """The visits of a file whose number `mine` accepts; other worlds are not decoded."""
    rules, world, n = [], [], 0
    decode = lambda lines: [(int(a, 16), bytes.fromhex(b)) for a, b in (line.split() for line in lines)]
    with open(path) as stream:
        for line in stream:
            if line.startswith("rules"):
                rules, world = decode(world), []
            elif line.startswith("world"):
                world = []
            elif line.startswith("unit"):
                _, key, civ, slot = line.split()
                if mine(n):
                    yield n, rules + decode(world), key, int(civ), int(slot)
                n += 1
            else:
                world.append(line)


def regions_of(job):
    """The coarse maps of a file's game; no terrain turns from land to sea in these games."""
    binary, path = job
    return Original(binary).build_regions(next(contexts(path, lambda n: n == 0))[1])


def native(job):
    binary, path, regions, part, parts, only = job
    original = Original(binary, regions)
    engine = Path(f"{path}.engine").read_text().splitlines()
    accept = (lambda n: n == only) if only is not None else (lambda n: n % parts == part)
    rows = []
    for n, world, key, civ, slot in contexts(path, accept):
        _, begin, ours, left, meetings = engine[n].split("|")
        ours = ours.split("/")
        before, runs, end = original.visit(world, key, civ, slot, meetings)
        assert before == begin, (path, n, before, begin)
        agree, differs = judge(runs, end, ours, left)
        stale = ",".join(sorted(original.stale))
        cause = f"after a read of stack garbage ({stale})" if stale else None
        if differs and not stale:
            _, *held = original.visit(world, key, civ, slot, meetings, True)
            cause = KEPT if judge(*held, ours, left)[1] is None else None
        domain = original.r(TYPES + 40 * original.r(sea.UNITS + 40 * slot + 8, "<B") + 5, "<B")
        rows.append((path, n, key, before, runs, end, agree, differs, cause, domain))
    return rows


def judge(theirs, end, ours, left):
    end, _, rest = end.partition("|")
    agree, differs = compare(theirs, end, ours)
    if differs is None and rest:
        beside = elsewhere(rest, left)
        if beside:
            return agree - 1, (len(ours) - 1, "elsewhere: " + ", ".join(b[0] for b in beside), str(beside), "")
    return agree, differs


def repeats(before, runs):
    """What the unit does over and over until it is cut off: what most of its runs come to (a step that costs nothing, as
    on a railroad; a refusal; a step that costs something), where the last ten leave it, whether it has goals, and
    its last mission byte."""
    split = [r.split(" ")[0].split(",") for r in [before, *runs] if not r.startswith("gone")]
    did = Counter()
    for a, b in zip(split, split[1:]):
        if a[:2] != b[:2]:
            did["free steps" if a[3] == b[3] else "paid steps"] += 1
        else:
            did["refusals"] += 1
    split = split[-11:]
    tiles = len({(r[0], r[1]) for r in split})
    where = "on one tile" if tiles == 1 else "to and fro" if tiles <= 4 else "along a way"
    count = len({(r[10], r[11]) for r in split[1:] if r[9] in ("11", "12", "27")})
    goal = "no go-to" if not count else "one goal" if count == 1 else "changing goals"
    mission = int(split[-1][6])
    return f"{did.most_common(1)[0][0]} {where}, {goal}, mission {chr(mission) if 32 < mission < 127 else '-'}"


def elsewhere(theirs, ours):
    """What a visit that agrees run by run left different elsewhere."""
    out = []
    for name, a, b in zip(("other units", "plans", "notes", "marks", "seen tiles", "treaties"), theirs.split(" "), ours.split(" ")):
        if a != b:
            pairs = [(i, x, y) for i, (x, y) in enumerate(zip(a.split(";"), b.split(";"))) if x != y]
            out.append((name, pairs if name == "other units" else (a, b)))
    return out


def compare(theirs, end, ours):
    """How many runs agree, and what differs first: None, or (run, fields, native, engine)."""
    for k, line in enumerate(ours):
        record, left, did = line.rsplit(" ", 2)
        did = did.split("+")
        if k >= len(theirs):
            if any(w in did for w in SAME.get(end, (end,))):
                return k, None
            return k, (k, "ends " + (end or "earlier"), end, line)
        if any(w in did for w in ("found-city", "join", "route", "mission", "disband", "drop", "capture", "hut")):
            return k, (k, "only the engine: " + "+".join(did), theirs[k], line)
        if theirs[k] != record:
            a, b = theirs[k].split(" "), record.split(" ")
            if left == "0" and "gone" not in (a[0], b[0]):
                # The original's spent movement goes past the allowance; the engine counts what is left.
                x, y = a[0].split(","), b[0].split(",")
                if int(x[3]) > int(y[3]):
                    a[0] = ",".join(x[:3] + y[3:4] + x[4:])
            if a == b:
                continue
            if (a[0] == "gone") != (b[0] == "gone"):
                fields = ["gone"]
            else:
                fields = [f for f, x, y in zip(FIELDS, a[0].split(","), b[0].split(",")) if x != y]
            fields += [f for f, x, y in zip(("draws", "rand"), a[1:], b[1:]) if x != y]
            return k, (k, ",".join(fields), theirs[k], line)
    if len(theirs) != len(ours) or end not in ("", "cut"):
        return len(ours), (len(ours), "goes on: " + (end or "runs"), theirs[len(ours):][:1], "")
    return len(ours), None


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true", help="fail unless the committed report regenerates")
    p.add_argument("--image", help="reuse (or keep) an export: the path its files begin with")
    p.add_argument("--list", metavar="FILE", help="write every difference to FILE")
    p.add_argument("--only", metavar="SEED:N", help="one visit, run by run")
    a = p.parse_args()
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert hashlib.sha256(binary).hexdigest() == land.BINARY_SHA256
    scratch = land.ROOT / "target"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="visit-live-", dir=scratch) as directory:
        image = a.image or f"{directory}/worlds"
        if not Path(f"{image}.{SEEDS[0]}").exists():
            subprocess.run(["cargo", "test", "--release", "-p", "engine", "--lib", "export_visits_live", "--",
                            "--ignored"], cwd=land.ROOT, check=True, stdout=subprocess.DEVNULL,
                           env={**os.environ, "TOTENGINE_VISIT_EXPORT": str(image),
                                "TOTENGINE_LIVE_RULES": str(home / "Original/Rules.txt")})
        ours = {f"{image}.{s}": Path(f"{image}.{s}.engine").read_text().splitlines() for s in SEEDS}
        if a.only:
            seed, n = a.only.split(":")
            path = f"{image}.{seed}"
            _, _, key, before, runs, end, _, _, cause, _ = native((binary, path, regions_of((binary, path)), 0, 1, int(n)))[0]
            head, begin, trace, *_ = ours[path][int(n)].split("|")
            print(key, head, "\n start ", before, "\n engine", begin)
            trace = trace.split("/")
            for k in range(max(len(runs), len(trace))):
                print(k, "native", runs[k] if k < len(runs) else end, "\n  engine", trace[k] if k < len(trace) else "-")
            print("end:", end.split("|")[0], cause)
            return
        parts = os.cpu_count() or 1
        with ProcessPoolExecutor(parts) as pool:
            maps = dict(zip(ours, pool.map(regions_of, [(binary, path) for path in ours])))
            jobs = [(binary, path, maps[path], i, parts, None) for path in ours for i in range(parts)]
            rows = sorted((r for part in pool.map(native, jobs) for r in part), key=lambda r: r[:2])
    report = summary(rows, ours, a.list)
    text = json.dumps(report, indent=2) + "\n"
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}, indent=1))
    if a.check:
        if EVIDENCE.read_text() != text:
            sys.exit(f"{EVIDENCE.name}: does not regenerate")
    elif not a.list:
        EVIDENCE.write_text(text)


def summary(rows, ours, listing):
    assert len(rows) == sum(map(len, ours.values()))
    visits, runs, classes = defaultdict(Counter), defaultdict(Counter), defaultdict(Counter)
    causes = Counter()
    out = open(listing, "w") if listing else None
    for path, n, key, before, trace, end, agree, differs, cause, domain in rows:
        head, begin, mine, *_ = ours[path][n].split("|")
        end, mine = end.partition("|")[0], mine.split("/")
        kind, role, typ = head.split()
        name = f"{kind} {ROLES[int(role)]}"
        verdict = "equal" if differs is None else "equal but for the kept noticed byte" if cause == KEPT else "different"
        visits[name][verdict] += 1
        runs[name]["equal"] += agree
        why = cause and differs and f"{cause}: {differs[1]}" or differs and differs[1]
        if kind == "cut":
            again = "cut off by the original too" if end == "cut" else f"the original's visit ends: {end or 'by itself'}"
            classes[f"{ROLES[int(role)][2:] if role != '8' else 'aircraft'}, {('land', 'air', 'sea')[domain]}: "
                    f"{repeats(begin, mine)}"][f"{verdict}; {again}"] += 1
        if differs:
            runs[name]["different"] += 1
            causes[f"{name}: {why}"] += 1
            if out:
                print(path.rsplit(".", 1)[1], n, key, head, differs[0], why, "\n   before", mine[differs[0] - 1]
                      if differs[0] else begin, "\n   native", differs[2], "\n   engine", differs[3], file=out)
        elif kind == "cut":
            assert end == "cut" or end, (path, n, end)
    return {"source": "native probe against the driver", "binary_sha256": land.BINARY_SHA256,
            "declaration": " ".join(__doc__.split()), "visits": len(rows),
            "visits_by_role": {k: dict(v) for k, v in sorted(visits.items())},
            "runs_by_role": {k: dict(v) for k, v in sorted(runs.items())},
            "cut_off_visits": {k: dict(v) for k, v in sorted(classes.items(), key=lambda c: (-sum(c[1].values()), c[0]))},
            "first_differences": dict(causes.most_common())}


if __name__ == "__main__":
    main()
