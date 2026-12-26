#!/usr/bin/env python3
"""Have the original's person's turn work 2,400 automated Settlers, for the Rust replay `native_automated_visits`.

The Rust test stages situations on small generated worlds in which one civ is a person's: an automated Settlers unit in
its city, aboard a ship, on open land, at work, on its way near and far, among rivals, on railroads, with movement gone. Most have the mark
that the strategy pass gives a person's Settlers each turn (word +6 bit 0x200, 0x506850). The
person's other units have no movement left. The unpatched turn 0x47355b then runs: it chooses the unit (0x4728c3, which has it look about), and its unit loop
0x473127 runs the unit AI's dispatcher 0x51b2bf with the unit AI 0x50ee31, the order work 0x4a399a, the step finder
0x48e615 and the move routine 0x54c69b under it, until the turn waits for the person or has no unit.

As tools/ai_visit_staged_check.py, with whose harness it runs: byte +0x0b, who has noticed a unit, is derived by the
driver and kept by the original, so each turn is played twice. The box LONGMOVE ("Continue moving unit?") gets the case's answers:
so many times Yes, then No.

A line holds the key, the unit's record after each dispatcher run, how the turn ended (`cut` when a loop came to its
21st run, or the call at which the comparison stops), how often the box came up and whether the unit is automated still,
and a hash (FNV-1a, 64 bits) of what the turn left elsewhere.
"""

import argparse
import hashlib
import json
import os
import struct
import subprocess
import tempfile
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import ai_land_whole_check as land
import ai_visit_live_check as live
import ai_visit_staged_check as staged
import sea_transport_check as sea
from unicorn import UC_HOOK_CODE, UcError

VECTORS, REPORT = (land.EVIDENCE / f"automate-visit{end}" for end in ("-vectors.txt", ".json"))
SEEDS = range(1, 7)
TURN, AFTER_RUN, CUT = 0x47355B, 0x47344A, 0x473457
PUMP, VIEW_MODE, CITY_WINDOW = 0x40BF70, 0x472864, 0x411C50
TURN_ON, GAME_ON, TUTORIAL, NETWORK, CURRENT, MODE = 0x5F5A6C, 0x5D156C, 0x60763B, 0x607652, 0x607655, 0x67A6E8
AUTOMATED = 0x8000
# View, sound, network and drawing calls of a person's turn, answered 0.
QUIET = (0x45ABC1, 0x56E2C3, 0x4BF9B6, 0x41AF00, 0x45A4B0, 0x4EB017, 0x45A815, 0x468ADE, 0x40D7E7, 0x5346BE)
HEADER = "# tools/automate_visit_check.py, ToT 1.1 civ2.bak, one person's turn 0x47355b a line.\n" \
    "# seed/number-kind:unit:yes-answers:rand [stale|noticed] run / run / ... | end | boxes,still-automated | hash of the rest\n" \
    f"# run: {','.join(live.FIELDS)} ai-generator crt-rand, or gone\n" \
    "# stale, noticed: as in ai-visit-staged-vectors.txt\n"


class Original(live.Original):
    def __init__(self, binary, regions=bytes(0x4000)):
        super().__init__(binary, regions)
        hook = lambda address, call: self.cpu.hook_add(UC_HOOK_CODE, call, begin=address, end=address)
        for address in QUIET:
            hook(address, self._value(0))
        hook(CITY_WINDOW, self._value(-1))
        hook(PUMP, self.at_wait)
        hook(VIEW_MODE, self.at_wait)
        hook(AFTER_RUN, lambda *_: self.trace_runs.append(self.record()))
        hook(CUT, self.at_cut)
        self.cpu.ctl_flush_tb()

    def at_wait(self, cpu, *_):
        """The turn waits for the person, who ends it."""
        self.w(TURN_ON, 0, "<B")
        self._return(cpu, 0)

    def _choose(self, cpu, *_):
        key = bytes(cpu.mem_read(self.r(cpu.reg_read(self.sp) + 4, "<I"), 32)).split(b"\0")[0].decode("latin1")
        if key != "LONGMOVE":
            self.end = f"box:{key}"
            cpu.emu_stop()
            return
        self.boxes += 1
        self._return(cpu, int(self.boxes > self.yes))

    def turn(self, overlays, key, civ, slot, meetings, held):
        self.load(overlays)
        self.cpu.mem_write(live.REGION_MAPS, self.regions[:0x2000])
        for i in range(256):
            self.cpu.mem_write(live.LANDMASSES + 40 * i + 7, self.regions[0x2000 + 32 * i:0x2000 + 32 * i + 32])
        _, _, yes, seed = key.split(":")
        self.slot, self.yes, self.boxes, self.seed = slot, int(yes), 0, int(seed, 16)
        self.w(live.LOCAL, civ, "<i")
        for address, value in ((CURRENT, civ), (GAME_ON, 1), (TUTORIAL, 0), (NETWORK, 0)):
            self.w(address, value, "<B")
        self.w(MODE, 1, "<i")
        self.w(sea.ACTIVE, -1, "<h")
        self.unit_id = self.r(sea.UNITS + 40 * slot + 0x1E, "<I")
        self.held, self.meetings = held, [m for m in meetings.split(";") if m]
        self.begun = self.visited = self.cut = self.extra = False
        self.written, self.stale = set(), set()
        self.trace_runs, self.end, self.popups = [], None, []
        self.cpu.mem_write(0x10C000, bytes(0x3000))
        self.cpu.mem_write(0x10F000, struct.pack("<I", sea.SENTINEL))
        self.cpu.reg_write(self.sp, 0x10F000)
        try:
            self.cpu.emu_start(TURN, sea.SENTINEL, timeout=300_000_000)
        except UcError as err:
            return self.trace_runs, f"error {err} at {self.cpu.reg_read(self.ip):#x}"
        if self.end is None and self.cpu.reg_read(self.ip) != sea.SENTINEL:
            return self.trace_runs, f"stopped at {self.cpu.reg_read(self.ip):#x}"
        base = sea.UNITS + 40 * slot
        still = self.r(base + 0x1E, "<I") == self.unit_id and self.r(base + 6, "<H") & AUTOMATED != 0
        self.after = f"{self.boxes},{int(still)}"
        return self.trace_runs, self.end or f"{'cut' if self.cut else ''}|{self.rest(civ)}"


def turns(job):
    binary, path, regions, part, parts = job
    original = Original(binary, regions)
    engine = Path(f"{path}.engine").read_text().splitlines()
    out = []
    for n, world, key, civ, slot in live.contexts(path, lambda n: n % parts == part):
        meetings = engine[n].rsplit("|", 1)[1]
        made = lambda held: (*original.turn(world, key, civ, slot, meetings, held), original.stale)
        kept = made(False)
        runs, end, stale = made(True)
        assert not (end + kept[1]).startswith(("error", "stopped")), (key, end[:60], kept[1][:60])
        mark = "stale " if stale or kept[2] else "noticed " if (runs, end) != kept[:2] else ""
        end, _, rest = end.partition("|")
        after = original.after if original.end is None else "-"
        out.append((path, n, f"{key} {mark}{' / '.join(runs) or '-'} | {end or '-'} | {after} | "
                    f"{staged.fnv64(rest) if rest else '-'}"))
    return out


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true", help="compare with the stored files")
    p.add_argument("--image", help="reuse (or keep) an export: the path its files begin with")
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    assert hashlib.sha256(binary).hexdigest() == land.BINARY_SHA256
    scratch = land.ROOT / "target"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="automate-visit-", dir=scratch) as directory:
        image = a.image or f"{directory}/worlds"
        if not Path(f"{image}.1").exists():
            subprocess.run(["cargo", "test", "-p", "engine", "--lib", "export_automated_visits", "--", "--ignored"],
                           cwd=land.ROOT, check=True, stdout=subprocess.DEVNULL,
                           env={**os.environ, "TOTENGINE_AUTOMATED_EXPORT": str(image)})
        paths, parts = [f"{image}.{s}" for s in SEEDS], os.cpu_count() or 1
        with ProcessPoolExecutor(parts) as pool:
            maps = dict(zip(paths, pool.map(live.regions_of, [(binary, path) for path in paths])))
            jobs = [(binary, path, maps[path], i, parts) for path in paths for i in range(parts)]
            lines = [line for *_, line in sorted(r for part in pool.map(turns, jobs) for r in part)]
    text = HEADER + "\n".join(lines) + "\n"
    fields = [line.split(" | ") for line in lines]
    report = json.dumps({
        "source": "native probe", "edition": "Test of Time 1.1 (civ2.bak, unpatched)",
        "binary_sha256": land.BINARY_SHA256, "declaration": " ".join(__doc__.split()), "turns": len(lines),
        "runs": sum(line.count(" / ") + 1 for line in lines),
        "by_kind": dict(sorted(Counter(line.split("-", 1)[1].split(":")[0] for line in lines).items())),
        "ends": dict(sorted(Counter(f[1] for f in fields).items())),
        "turns_ended_that_were_asked_continue_moving": sum(f[2][0] not in "0-" for f in fields),
        "the_mark_is_gone": sum(f[2].endswith(",0") for f in fields),
        "read_stack_garbage": sum(" stale " in line for line in lines),
        "changed_by_the_kept_noticed_byte": sum(" noticed " in line for line in lines),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}, indent=2) + "\n"
    for path, content in ((VECTORS, text), (REPORT, report)):
        if a.check:
            if path.read_text() != content:
                p.exit(1, f"{path.name}: does not regenerate\n")
        else:
            path.write_text(content)
    print(report)


if __name__ == "__main__":
    main()
