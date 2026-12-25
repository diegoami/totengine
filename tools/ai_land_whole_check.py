#!/usr/bin/env python3
"""Run the unpatched ToT land-unit AI from 0x50ee31 through its x86 return.

The Rust test exports generated campaign inputs. The native run never uses the
Rust driver's decisions. The default writes the derived evidence, and --check
regenerates it in memory. --image reuses a previously exported scratch image.
"""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess
import tempfile

import sea_transport_check as sea
from unicorn import UC_HOOK_BLOCK, UC_HOOK_CODE, UcError

ROOT = Path(__file__).resolve().parents[1]
EVIDENCE = ROOT / "docs/evidence"
BINARY_SHA256 = "f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14"
ENTRY, RETURN = 0x50EE31, 0x51B2BE
DRAW, DRAW_RETURN, RNG_STATE = 0x554AA0, 0x554B10, 0x5DD53C
PLAN, CIV_STRIDE = 0x5F7532, 3348
TRACKED = {
    0x505A80: ("orders", 3),
    0x505B1F: ("goto", 4),
    0x56CDDC: ("spend", 1),
    0x53FA30: ("defender", 2),
    0x541425: ("odds", 3),
    0x479509: ("note", 5),
    0x4796D0: ("note-write", 6),
    0x4792E5: ("plan-clear", 5),
    0x479AFC: ("plan-write", 6),
    0x4A7EB3: ("capture-stack", 2),
    0x4A35DA: ("pillage", 2),
    0x4A9014: ("paradrop", 3),
}
BLOCKS = (
    0x50EE31, 0x50F377, 0x50F716, 0x50F88E, 0x50FA48, 0x50FC6D, 0x50FD77,
    0x510EE4, 0x5110D3, 0x5115E7, 0x511BC6, 0x511E58, 0x511F4C, 0x512067,
    0x512478, 0x5125A8, 0x515AF3, 0x515D07, 0x5161DA, 0x51696C, 0x517C24,
    0x518349, 0x518588, 0x51890D, 0x518A71, 0x51AADE, 0x51ABEC,
    0x51ACA2, 0x51ADD9, RETURN,
)
HEADER = """# tools/ai_land_whole_check.py, ToT 1.1 civ2.bak, one 0x50ee31 return per row.
# seed/turn:slot answer x,y,flags,spent,damage,last-direction,mission,work,orders,goto-x,goto-y rng-state draws(low,high,value;...)
# | tracked calls in native order | byte changes to other unit orders and the active civ's plans, notes, marks, treaty and attitude rows.
# "-" is an empty sequence.
"""


def csv(values):
    return ",".join(map(str, values))


class Original(sea.Original):
    tracked = TRACKED
    markers = BLOCKS

    def __init__(self, binary):
        super().__init__(binary)
        for address in self.tracked:
            self.cpu.hook_add(UC_HOOK_CODE, self.track_call, begin=address, end=address)
        self.cpu.hook_add(UC_HOOK_CODE, self.draw_enter, begin=DRAW, end=DRAW)
        self.cpu.hook_add(UC_HOOK_CODE, self.draw_return, begin=DRAW_RETURN, end=DRAW_RETURN)
        for address in self.markers:
            self.cpu.hook_add(UC_HOOK_CODE, self.marker, begin=address, end=address)
        self.cpu.hook_add(UC_HOOK_BLOCK, self.block, begin=ENTRY, end=RETURN)
        self.cpu.ctl_flush_tb()

    def block(self, _cpu, address, _size, _):
        self.last = address

    def marker(self, _cpu, address, _size, _):
        self.blocks.add(address)

    def signed(self, register):
        value = self.cpu.reg_read(register)
        return value if value < 2**31 else value - 2**32

    def arg(self, index):
        return self.r(self.cpu.reg_read(self.sp) + 4 * index, "<i")

    def draw_enter(self, _cpu, _address, _size, _):
        assert self.pending_draw is None
        self.pending_draw = (self.arg(1), self.arg(2))

    def draw_return(self, _cpu, _address, _size, _):
        self.random.append((*self.pending_draw, self.signed(self.ax)))
        self.pending_draw = None

    def track_call(self, cpu, address, _size, _):
        name, count = self.tracked[address]
        args = tuple(self.arg(i) for i in range(1, count + 1))
        self.calls.append(f"{name}:{csv(args)}")
        if address == 0x4A7EB3:
            # E1 records the unported lone-stack capture and leaves the stack in place.
            self._return(cpu, 0)

    def _stub(self, pop):
        def hook(cpu, address, _size, _):
            self.calls.append(f"stub-{address:x}")
            self._return(cpu, 0, pop)
        return hook

    def _rand(self, _cpu, address, _size, _):
        raise AssertionError(f"unexpected CRT rand at {address:#x}")

    def _popup(self, _cpu, address, _size, _):
        raise AssertionError(f"unexpected popup at {address:#x}")

    def _choose(self, _cpu, address, _size, _):
        raise AssertionError(f"unexpected dialog at {address:#x}")

    def _activate(self, _cpu, address, _size, _):
        raise AssertionError(f"unexpected active-unit update at {address:#x}")

    def run(self, overlays, key, civ, slot, slots):
        self.reset()
        self.cpu.mem_write(sea.HEAP, bytes(0x40000))
        for address, data in overlays:
            self.cpu.mem_write(address, data)
        self.w(sea.ACTIVE, slot, "<h")
        self.w(0x607655, civ, "<B")
        base = sea.UNITS + 40 * slot
        self.unit_type = self.r(base + 8, "<B")
        self.role = self.r(sea.TYPES + 40 * self.unit_type + 0x12, "<B")
        self.input_orders = self.r(base + 0x11, "<B")
        self.calls, self.random, self.blocks = [], [], set()
        self.pending_draw = None
        self.last = ENTRY
        # The only observed stale locals in E1's composed tail are initialized
        # to zero there. Start both sides with zeroed scratch stack storage.
        self.cpu.mem_write(0x10C000, bytes(0x3000))
        watched = self.watched(civ, slot, slots)
        before = {name: bytes(self.cpu.mem_read(addr, size)) for name, addr, size in watched}
        try:
            answer = self.call(ENTRY)
        except (UcError, AssertionError) as err:
            raise RuntimeError(f"{key}: eip={self.cpu.reg_read(self.ip):#x}, block={self.last:#x}, calls={self.calls}") from err
        assert self.pending_draw is None and RETURN in self.blocks, key
        fields = ((0, "h"), (2, "h"), (6, "H"), (10, "B"), (12, "B"),
                  (13, "B"), (14, "B"), (15, "B"), (17, "B"), (20, "h"), (22, "h"))
        record = [self.r(base + off, f"<{kind}") for off, kind in fields]
        draws = ";".join(csv(draw) for draw in self.random) or "-"
        changes = []
        for name, addr, size in watched:
            after = self.cpu.mem_read(addr, size)
            for i, (old, value) in enumerate(zip(before[name], after)):
                if old != value:
                    changes.append(f"{name}:{i}:{old}>{value}")
        self.changed = {change.split(":")[0].split("-")[0] for change in changes}
        row = f"{key} {answer} {csv(record)} {self.r(RNG_STATE, '<I'):08x} {draws}"
        return f"{row} | {';'.join(self.calls) or '-'} | {';'.join(changes) or '-'}", answer, record

    @staticmethod
    def watched(civ, slot, slots):
        # The mover is in the primary record. Watch other units' orders plus
        # the active civ's table rows that the land path can update.
        other_orders = ((f"order-{i}", sea.UNITS + 40 * i + 17, 1)
                        for i in range(slots) if i != slot)
        base = CIV_STRIDE * civ
        return [*other_orders, ("plans", PLAN + base, 16 * 8), ("notes", 0x5F73B2 + base, 48 * 8),
                ("marks", 0x5F7170 + base, 256), ("treaty", 0x5F68C8 + base, 8 * 4),
                ("attitude", 0x5F68E8 + base, 8)]


def contexts(path):
    rules, world, data = [], [], []
    with path.open() as stream:
        for line in stream:
            kind, *args = line.split()
            if kind == "rules":
                rules, data = data, []
            elif kind == "world":
                slots = int(args[0])
                world, data = [], []
            elif kind == "unit":
                if data:
                    assert not world
                    world, data = rules + data, []
                key, civ, slot = args
                yield world, key, int(civ), int(slot), slots
            else:
                data.append((int(kind, 16), bytes.fromhex(args[0])))


def build(binary, image, probe=Original, header=HEADER, *, expected_contexts=2000):
    original = probe(binary)
    lines = []
    calls, blocks, answers, orders, draws = (Counter() for _ in range(5))
    roles, orders_before, changed = (Counter() for _ in range(3))
    snapshots = set()
    for world, key, civ, slot, slots in contexts(image):
        row, answer, record = original.run(world, key, civ, slot, slots)
        lines.append(row)
        calls.update(call.split(":")[0] for call in original.calls)
        blocks.update(f"0x{block:x}" for block in original.blocks)
        answers[answer] += 1
        orders[record[8]] += 1
        draws[len(original.random)] += 1
        roles[original.role] += 1
        orders_before[original.input_orders] += 1
        changed.update(original.changed)
        snapshots.add(key.split(":")[0])
    assert len(lines) == expected_contexts, len(lines)
    vectors = header + "\n".join(lines) + "\n"
    report = {
        "source": "native probe",
        "edition": "Test of Time 1.1 (civ2.bak, unpatched)",
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "entry": f"0x{ENTRY:x}",
        "ret": f"0x{RETURN:x}",
        "contexts": len(lines),
        "campaign_snapshots": len(snapshots),
        "input_sha256": hashlib.sha256(image.read_bytes()).hexdigest(),
        "vectors_sha256": hashlib.sha256(vectors.encode()).hexdigest(),
        "returns": dict(answers),
        "unit_roles": dict(roles),
        "input_orders": dict(orders_before),
        "output_orders": dict(orders),
        "draws_per_context": dict(draws),
        "draws_total": sum(count * draws[count] for count in draws),
        "contexts_with_side_effects": dict(changed),
        "contexts_reaching_block": dict(sorted(blocks.items())),
        "unreached_block_markers": sorted(f"0x{a:x}" for a in original.markers if f"0x{a:x}" not in blocks),
        "tracked_calls": dict(sorted(calls.items())),
        "stubbed": {"capture-stack": "0x4a7eb3; record call, return 0 without changing the stack",
                    "presentation": [f"0x{a:x}" for a in sorted(sea.STUBS)]},
    }
    return vectors, json.dumps(report, indent=2, sort_keys=True) + "\n"


def run_cli(description, evidence_name, exporter, export_var, build_evidence, *, expected_contexts=2000):
    parser = argparse.ArgumentParser(description=description)
    parser.add_argument("--check", action="store_true", help="compare regenerated evidence byte for byte")
    parser.add_argument("--image", type=Path, help=f"reuse the scratch input from {export_var}")
    args = parser.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    if hashlib.sha256(binary).hexdigest() != BINARY_SHA256:
        parser.exit(1, "civ2.bak does not match the pinned unpatched ToT 1.1 image\n")
    if args.image:
        result = build_evidence(binary, args.image)
    else:
        scratch = ROOT / "target"
        scratch.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(prefix=f"{evidence_name}-", dir=scratch) as directory:
            image = Path(directory) / "campaign-inputs.txt"
            subprocess.run(["cargo", "test", "-p", "engine", "--lib",
                            exporter, "--", "--ignored"],
                           cwd=ROOT, check=True, env={**os.environ, export_var: str(image)})
            result = build_evidence(binary, image)
    for name, content in zip((f"{evidence_name}-vectors.txt", f"{evidence_name}.json"), result):
        path = EVIDENCE / name
        if args.check:
            if path.read_text() != content:
                parser.exit(1, f"{path.name}: native evidence differs\n")
        else:
            path.write_text(content)
    print(f"{expected_contexts:,} native returns; " + ("evidence matches" if args.check else "evidence written"))


if __name__ == "__main__":
    run_cli(__doc__, "ai-land-whole", "export_land_whole_campaign_worlds", "TOTENGINE_E2_EXPORT", build)
