#!/usr/bin/env python3
"""How the original's Go To ends when its steps are free (#818).

A step along a railroad costs nothing, so movement never ends a walk over railroads, and the step
finder can send a unit round in circles. Two turns of the unpatched civ2.bak run whole under
Unicorn, on synthetic 50 x 34 worlds (the harness of tools/region_check.py), with one unit on Go To
orders 0x0c and nothing else on the map:

* `person`   - 0x47355b, the turn of the person at the screen, with its choice of the next unit 0x4728c3, its
  unit loop 0x473127 (which goes on by itself after a free step only), the order pass 0x4a399a, the Go To
  step 0x4a3369, the step finder 0x48e615 (route search, coarse region maps built by 0x523e40, greedy
  choice) and the whole move routine 0x54c69b under it. The move routine counts a Go To unit's steps in
  record byte +0x10, a step straight back for fifteen more, and at 48 asks "Continue moving unit?"
  (box LONGMOVE, 0x550cbb..0x550dc6). The case answers a few times Yes (0) and then No (1).
* `computer` - 0x51b414, the loop of a computer civ, with the dispatcher 0x51b2bf and the same routines
  under it; the unit AI 0x50ee31 is replaced by "nothing to do" (it answers 0), so the unit only
  follows its Go To. Summary only: the loop itself is tools/ai_loop_check.py's.

Replaced: GetAsyncKeyState by 0; rand() by the C runtime's recurrence from the case's seed; the box by the case's answers; the
message pump 0x40bf70 and the change to view mode 0x472864 by the end of the turn (called when the unit has
no orders, or no movement, left, and the original waits for the person); the view, sound and network calls in QUIET and the harness's list. After the region maps are built the search's cost
cache is emptied, which is how the engine starts a walk.

  python3 tools/goto_loop_check.py --vectors docs/evidence/goto-loop-vectors.txt --report docs/evidence/goto-loop.json
  python3 tools/goto_loop_check.py --check      # run again and compare with the stored files

The vectors hold synthetic maps and numbers only.
"""
import argparse
import collections
import hashlib
import json
import multiprocessing
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import pathfinder_check as pf  # noqa: E402
import region_check as rg  # noqa: E402
import sea_transport_check as sea  # noqa: E402

W, H = rg.W, rg.H
ROOT = Path(__file__).resolve().parent.parent / "docs" / "evidence"
VECTORS, REPORT = ROOT / "goto-loop-vectors.txt", ROOT / "goto-loop.json"
PERSON_TURN, COMPUTER_LOOP = 0x47355B, 0x51B414
PUMP, VIEW, UNIT_AI, DISPATCH = 0x40BF70, 0x472864, 0x50EE31, 0x51B2BF
FINDER_ANSWER, MOVE_ANSWER = 0x4A33C8, 0x4A33EE
TURN_ON, GAME_ON, TUTORIAL, NETWORK, CURRENT, LOCAL = 0x5F5A6C, 0x5D156C, 0x60763B, 0x607652, 0x607655, 0x67A6E0
QUIET = (0x45ABC1, 0x46D7ED, 0x56E2C3, 0x40325C, 0x4BF9B6, 0x41AF00, 0x45A4B0, 0x4EB017)
CITY_WINDOW, MODE = 0x411C50, 0x67A6E8                 # the city shown (none); the cursor's mode, 1 to move units
SLOT = 3
ME, OTHER = 1, 2
# One letter a tile: terrain and improvements (0x10 road, 0x20 railroad).
TILE = {"g": (2, 0), "h": (4, 0), "r": (2, 0x10), "s": (4, 0x10), "G": (2, 0x30), "H": (4, 0x30), "o": (au.OCEAN, 0)}
KINDS = ("net", "lines", "ring", "winding", "roads")
WALKS = 6
# Maps found by running the engine's port over 3,600 of them: on each, one walk goes round three tiles or
# more. Here the original walks them.
LONGER = (("net", 1017), ("net", 1081), ("net", 1090), ("net", 1104), ("lines", 1551), ("ring", 1274), ("net", 1567),
          ("net", 1694), ("net", 1829))
LONGEST = 4000                                       # far beyond any walk: a cry for help, not a rule
KEY_STATE = 0x691A7C                                 # imported GetAsyncKeyState


class Original(ap.Original):
    """The harness without the route search's own statistics hooks, which fire on every tile it takes up."""

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        hooks = [(PUMP, self._pump), (VIEW, self._pump), (CITY_WINDOW, self._no_city), (UNIT_AI, self._quiet), (DISPATCH, self._run), (FINDER_ANSWER, self._found),
                 (MOVE_ANSWER, self._moved)] + [(a, self._quiet) for a in QUIET]
        for address, hook in hooks:
            self.cpu.hook_add(UC_HOOK_CODE, hook, begin=address, end=address)
        # GetAsyncKeyState: no key is down (`xor eax, eax; ret 4`).
        self.cpu.mem_write(0x910, bytes.fromhex("31c0c20400"))
        self.cpu.mem_write(KEY_STATE, struct.pack("<I", 0x910))
        self.pristine = bytes(self.cpu.mem_read(0x400000, 0x400000))
        self.cpu.ctl_flush_tb()
        self.start([])

    def call(self, routine, *args):
        """As pathfinder_check's, without its instruction limit (Unicorn then counts every instruction, some
        ten times slower): a walk that does not end is stopped by LONGEST, anything else by the clock."""
        self.popups, self.draws = [], 0
        self.cpu.mem_write(0x10F000, struct.pack("<I", sea.SENTINEL) + b"".join(struct.pack("<i", a) for a in args))
        self.cpu.mem_write(0x10EF00, bytes(0xFC))
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.emu_start(routine, sea.SENTINEL, timeout=120_000_000)
        assert self.cpu.reg_read(self.ip) == sea.SENTINEL, f"{routine:#x} did not return"
        return struct.unpack("<i", struct.pack("<I", self.cpu.reg_read(self.ax)))[0]

    def start(self, answers):
        self.answers, self.steps, self.boxes, self.runs, self.named = list(answers), [], [], 0, None

    def _quiet(self, cpu, _address, _size, _):
        self._return(cpu, 0)

    def _pump(self, cpu, _address, _size, _):
        self.w(TURN_ON, 0, "<B")
        self._return(cpu, 0)

    def _no_city(self, cpu, _address, _size, _):
        self._return(cpu, -1)

    def _run(self, *_):
        self.runs += 1

    def _found(self, cpu, _address, _size, _):
        self.named, self.stood = cpu.reg_read(self.ax), self._place()
        if len(self.steps) > LONGEST:
            raise RuntimeError("the walk does not end")

    def _place(self):
        return self.r(au.UNITS + 40 * SLOT, "<I")

    def _moved(self, cpu, _address, _size, _):
        # A step that fails the partial-move roll answers 1 as well, and the unit stays.
        if cpu.reg_read(self.ax) and self._place() != self.stood:
            self.steps.append(self.named)

    def _choose(self, cpu, _address, _size, _):
        name = self._key(cpu, self._arg(cpu, 1))
        assert name == "LONGMOVE", name
        # The step under way is not in the list yet.
        self.boxes.append(len(self.steps) + 1)
        self._return(cpu, self.answers.pop(0))


def random_map(rng, kind):
    tiles = list(sea.tiles_on_map())
    text = {}
    if kind == "winding":
        # One long railroad between walls of ocean, open at alternate ends, and side tracks.
        gap, dry = rng.randrange(4, 7), rng.choice((1, 1, 0.9))
        for x, y in tiles:
            lane, wall = divmod(y, gap)
            open_end = x >= W - 6 if lane % 2 else 4 <= x <= 7
            wet = x < 3 or wall >= gap - 2 and not open_end     # two rows: a step north or south is two rows long
            text[(x, y)] = "o" if wet else "G" if rng.random() < dry else "r"
        return text
    share = {"net": rng.choice((0.7, 0.85, 1)), "roads": 0}.get(kind, 0.1)
    water = rng.choice((0, 0.05, 0.15, 0.3))
    for t in tiles:
        hill = rng.random() < 0.2
        rail = rng.random() < share
        road = rng.random() < (0.6 if kind == "roads" else 0.2)
        text[t] = "o" if rng.random() < water else ("gh" if not rail and not road else "GH" if rail else "rs")[hill]
    if rng.random() < 0.6:
        # A wall of ocean with a gap or two: the way on leads away from the destination.
        upright, at = rng.random() < 0.6, rng.randrange(6, (W if rng.random() < 0.6 else H) - 6)
        gaps = [rng.randrange(H if upright else W) for _ in range(rng.choice((0, 1, 2)))]
        for x, y in tiles:
            along, across = (y, x) if upright else (x, y)
            if at <= across <= at + 2 and all(abs(along - g) > 1 for g in gaps):
                text[(x, y)] = "o"
    if kind in ("lines", "ring"):
        for _ in range(rng.randrange(4, 14)):
            # Straight railroads, or closed ones round a rectangle of diagonals.
            x, y = rng.choice(tiles)
            a, b = rng.randrange(2, 10), rng.randrange(2, 10)
            sides = [(rng.randrange(8), rng.randrange(6, 30))] if kind == "lines" else [(0, a), (2, b), (4, a), (6, b)]
            for d, length in sides:
                for _ in range(length):
                    if (x, y) in text:
                        text[(x, y)] = "H" if text[(x, y)] in "hsH" else "G"
                    x, y = (x + sea.DX[d]) % W, y + sea.DY[d]
    return text


def random_case(kind, number):
    """A map and several walks on it."""
    rng = random.Random(f"{kind} {number}")
    text = random_map(rng, kind)
    tiles = list(sea.tiles_on_map())
    inside = [t for t in tiles if 2 <= t[0] <= W - 3 and 2 <= t[1] <= H - 3 and text[t] != "o"]
    rails = [t for t in inside if text[t] in "GH"] or inside
    walks = []
    for _ in range(WALKS):
        at = rng.choice(rails)
        pool = [t for t in tiles if rg.gs_dist(t, at) >= (20 if rng.random() < 0.8 else 2)
                and (text[t] != "o" or rng.random() < 0.1)]
        walks.append({"at": at, "goal": rng.choice(pool), "moves": rng.choice((1, 2, 3)), "spent": rng.choice((0, 0, 0, 1, 2)),
                      "seed": rng.randrange(1 << 31), "answers": [0] * rng.choice((0, 0, 0, 1, 2, 5)) + [1]})
    return {"kind": kind, "text": text, "walks": walks}


def prepare(o, text, v, civ, areas):
    """The world through the region probe's own setup, then the globals of the unit loops. The region maps
    are the same for every walk on a map: `areas` keeps them once built."""
    base = rg.world_case(random.Random(1))
    terrain = {t: TILE[c][0] for t, c in text.items()}
    ids = rg.components(terrain, list(sea.tiles_on_map()))
    unit = {"type": 20, "owner": civ, "at": v["at"], "orders": 0xFF, "spent": 0, "counter": 0, "damage": 0,
            "veteran": 0, "slot": SLOT}
    base.update(terrain=terrain, units=[unit], placement=[SLOT], humans=1 << ME, treaties={},
                tile={t: [*TILE[c], 0, ids[t], civ if t == v["at"] else 15] for t, c in text.items()},
                roles={t: (0, 0, 3 * v["moves"] if t == 20 else None, 0) for t in base["roles"]},
                zoc={t: 0 for t in base["zoc"]})
    rg.prepare(o, base)
    if not areas:
        rg.globals_for(o, 20, -1)
        o.call(rg.BUILD)
        areas.update({area: bytes(o.cpu.mem_read(area, rg.CW * rg.CH)) for area in rg.AREAS.values()})
    for area, content in areas.items():
        o.cpu.mem_write(area, content)
    o.w(pf.CACHE_X, -1, "<i")
    o.w(pf.CACHE_Y, -1, "<i")
    o.cpu.mem_write(pf.COSTS, bytes(4 * pf.CELLS))
    rg.globals_for(o, 20, -1)
    record = au.UNITS + 40 * SLOT
    for offset, value, form in ((0x0A, v["spent"], "<B"), (0x0D, -1, "<b"), (0x10, 0, "<B"), (0x11, 0x0C, "<B"),
                                (0x14, v["goal"][0], "<h"), (0x16, v["goal"][1], "<h")):
        o.w(record + offset, value, form)
    for address, value in ((TURN_ON, 1), (GAME_ON, 1), (TUTORIAL, 0), (NETWORK, 0), (CURRENT, civ)):
        o.w(address, value, "<B")
    o.w(LOCAL, ME, "<i")
    o.w(MODE, 1, "<i")
    o.w(sea.ACTIVE, SLOT, "<h")
    o.seed = v["seed"]


def walk(o, text, v, civ, areas):
    prepare(o, text, v, civ, areas)
    o.start(v["answers"])
    o.call(PERSON_TURN if civ == ME else COMPUTER_LOOP)
    record = au.UNITS + 40 * SLOT
    return {"steps": o.steps, "boxes": o.boxes, "runs": o.runs, "at": (o.r(record, "<h"), o.r(record + 2, "<h")),
            "spent": o.r(record + 0x0A, "<B"), "orders": o.r(record + 0x11, "<B"), "counter": o.r(record + 0x10, "<B"),
            "seed": o.seed}


def encode(case, results):
    lines = ["map %s %s" % (case["kind"], "".join(case["text"][t] for t in sea.tiles_on_map()))]
    for v, r in zip(case["walks"], results):
        lines.append(" ".join(map(str, [
            "%d,%d" % v["at"], "%d,%d" % v["goal"], v["moves"], v["spent"], v["seed"], "".join(map(str, v["answers"])),
            "".join(map(str, r["steps"])) or "-", "+".join(map(str, r["boxes"])) or "-", "%d,%d" % r["at"], r["spent"],
            "%x" % r["orders"], r["counter"], r["seed"]])))
    return "\n".join(lines)


HEADER = """# tools/goto_loop_check.py: a person's unit on Go To orders, run by the original's turn 0x47355b until the unit waits or is spent.
# map kind tiles(50 x 34, rows of x = y%2, y%2+2, ..; g grassland, h hills, r s the same with a road, G H with a railroad, o ocean)
# then the walks on it, one a line: x,y goal moves spent(thirds) seed answers(to each box: 0 go on, 1 stop)
# -> steps(directions) boxes(LONGMOVE came up at the step) x,y spent orders counter(+0x10) seed
"""


def binary():
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    return (Path(home) / "civ2.bak").read_bytes()


def work(jobs):
    o = Original(binary())
    out = []
    for kind, number in jobs:
        case = random_case(kind, number)
        areas = {}
        out.append(((kind, number), case, [walk(o, case["text"], v, ME, areas) for v in case["walks"]],
                    [walk(o, case["text"], v, OTHER, areas) for v in case["walks"]]))
    return out


def loop_length(steps):
    """The tiles of the loop a walk ends in, or 0."""
    for length in range(2, len(steps) // 2 + 1):
        tail = steps[-length:]
        if tail == steps[-2 * length:-length] and not sum(sea.DX[d] for d in tail) and not sum(sea.DY[d] for d in tail):
            return length
    return 0


def revisits(v, steps):
    x, y = v["at"]
    seen = {(x, y)}
    for d in steps:
        x, y = (x + sea.DX[d]) % W, y + sea.DY[d]
        if (x, y) in seen:
            return True
        seen.add((x, y))
    return False


def build(count):
    jobs = [(kind, i) for i in range(count // len(KINDS)) for kind in KINDS] + list(LONGER)
    parts = max(1, min(os.cpu_count() or 1, 8))
    with multiprocessing.Pool(parts) as pool:
        done = [r for part in pool.map(work, [jobs[i::parts] for i in range(parts)]) for r in part]
    order = {job: i for i, job in enumerate(jobs)}
    done.sort(key=lambda r: order[r[0]])
    text = HEADER + "\n".join(encode(case, r) for _, case, r, _ in done) + "\n"
    person, computer = collections.Counter(), collections.Counter()
    first, loops = collections.Counter(), collections.Counter()
    walks = [(v, p, c) for _, case, ps, cs in done for v, p, c in zip(case["walks"], ps, cs)]
    for case, p, c in walks:
        circles = revisits(case, p["steps"])
        person["walks"] += 1
        person["came back to a tile"] += circles
        person["asked"] += bool(p["boxes"])
        person["asked, never on a tile twice"] += bool(p["boxes"]) and not circles
        person["boxes"] += len(p["boxes"])
        person["ended by the answer No"] += len(p["boxes"]) == len(case["answers"])
        person["arrived"] += p["at"] == case["goal"]
        person["most steps"] = max(person["most steps"], len(p["steps"]))
        if p["boxes"] and circles:
            loops[loop_length(p["steps"])] += 1
        if p["boxes"]:
            first[p["boxes"][0]] += 1
        computer["walks"] += 1
        computer["came back to a tile"] += revisits(case, c["steps"])
        computer["ended by the twenty-first run"] += c["runs"] == 21
        computer["most runs"] = max(computer["most runs"], c["runs"])
        computer["boxes"] += len(c["boxes"])
        computer["movement left at the end"] += c["spent"] < 3 * case["moves"]
    report = {
        "command": "python3 tools/goto_loop_check.py --check", "source": "native probe",
        "binary_sha256": hashlib.sha256(binary()).hexdigest(), "edition": "ToT 1.1 (civ2.bak, unpatched)",
        "routines": {"person's turn": "0x47355b", "choice of the unit": "0x4728c3", "person's unit loop": "0x473127", "computer civ's unit loop": "0x51b414", "order pass": "0x4a399a",
                     "Go To step": "0x4a3369", "step finder": "0x48e615", "move": "0x54c69b",
                     "count of steps and box": "0x550cbb..0x550dc6"},
        "replaced": {"0x5b11d0": "rand: the C runtime recurrence from the case's seed", "0x436000": "the box: name checked, the case's answer",
                     "0x40bf70, 0x472864": "message pump, change to view mode: end the turn", "0x50ee31": "unit AI: answers 0 (computer walks)",
                     "0x411c50": "the city window: none", " ".join(hex(a) for a in QUIET): "view, sound, network, map choice: answer 0", "others": "the UI list of tools/region_check.py's harness"},
        "maps": len(done), "person": dict(sorted(person.items())), "computer": dict(sorted(computer.items())),
        "step of the first box": {str(k): v for k, v in sorted(first.items())},
        "tiles of the loop, walks asked in one (0: stopped before its second round)": {str(k): v for k, v in sorted(loops.items())},
        "not_reached": ["other units, cities and villages on the way", "Go To orders 0x1c", "a step onto another map (0x57273d, static: the same rule)",
                        "a second person at the machine", "ships and aircraft", "an automated unit (bit 0x8000; static: the same count)"],
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    return text, json.dumps(report, indent=1) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--report", type=Path)
    parser.add_argument("--maps", type=int, default=45, help="random maps, besides the chosen ones")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    text, report = build(args.maps)
    for path, content in ((args.vectors, text), (args.report, report)):
        if path:
            path.write_text(content)
    print(report)
    if args.check:
        same = [VECTORS.read_text() == text, REPORT.read_text() == report]
        print("ok" if all(same) else "FAIL", same)
        return 0 if all(same) else 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
