#!/usr/bin/env python3
"""The human player's unit loop `0x473127` and the wait loop beside it `0x4734b9` (#114), from the unpatched civ2.bak.

Both routines run whole (`Original.call`). The unit-AI dispatcher `0x51b2bf`, the order pass `0x4a399a`, the message pump `0x40bf70` (the player's turn at the
keyboard), the settler advice `0x472ce8` and the tutorial box `0x477090` are replaced by recorded stubs that take the next step of the case's script: an answer
and one effect on the game's state (movement spent, new orders, another active unit or none, a changed unit count, a cleared gate, ...). A script that has run out
closes the turn (`0x5f5a6c` = 0), so every case ends. The view timer `0x45abc1`, the network calls `0x490851`/`0x468ade` and the animation flush `0x40d510` are recorded.
The unit test `0x56c960`, the moves left `0x568f99` and the spend-all-movement `0x56cddc` run natively.

The world is a bare unit table of 16 slots (slot 0 included; dead slots hold random bytes) and 8 unit types: neither routine reads the map beyond its size.
This module also holds the harness of `ai_human_turn_check.py`, which runs the caller `0x47355b` over the same state.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_ring_common as rc  # noqa: E402
import sea_transport_check as sea  # noqa: E402

LOOP, WAIT = 0x473127, 0x4734B9
UNITS, TYPES = sea.UNITS, sea.TYPES
W = H = 20
SLOTS = 16
KINDS = 8
DISPATCH, JOB, IDLE, ADVICE, BOX, TIMER, POLL = 0x51B2BF, 0x4A399A, 0x40BF70, 0x472CE8, 0x477090, 0x45ABC1, 0x468ADE
FLUSH, MESSAGE, ALLOWANCE = 0x40D510, 0x490851, 0x568DA2
NETWORK_OBJECT = 0x65B668
# The state both routines share: name -> (address, format). The first nine are inputs only.
GLOBALS = {
    "options": (0x60763B, "<B"), "net": (0x607652, "<B"), "civ": (0x607655, "<B"), "player": (0x67A6E0, "<i"),
    "hush": (0x6031B8, "<h"), "map": (0x6762F8, "<i"),
    "active": (0x60764E, "<h"), "count": (0x607666, "<h"), "waiting": (0x5D1574, "<B"), "resume": (0x5DD1C4, "<B"),
    "on": (0x5F5A6C, "<B"), "game": (0x5D156C, "<B"), "present": (0x60765B, "<B"), "tutorial": (0x607644, "<H"),
    "mode": (0x67A6E8, "<i"),
}
INPUTS = 6
# Two more cells the turn's scripts change (`ai_human_turn_check.py`).
EXTRA = {"view": (0x60763E, "<H"), "centred": (0x6287F4, "<B")}


class Original(rc.Original):
    ENTRY = LOOP
    STOPS = {}

    def __init__(self, binary):
        self.log = []
        super().__init__(binary)
        self.hook(DISPATCH, lambda: self.step("dispatch"))
        self.hook(JOB, lambda: self.step(f"job:{self._arg(self.cpu, 1)}"))
        self.hook(IDLE, lambda: self.step("idle"))
        self.hook(ADVICE, lambda: self.step(f"advice:{self._arg(self.cpu, 1)}"))
        self.hook(BOX, lambda: self.step(f"box:{self.text(1)}:{self.text(2)}:{self._arg(self.cpu, 3)}"))
        self.hook(TIMER, lambda: self.log.append("timer"))
        self.hook(POLL, self._poll, 8)

    def hook(self, address, action, pop=0):
        """Replace a routine by a recorded stub; `pop` is what a `stdcall`/`thiscall` callee pops."""
        from unicorn import UC_HOOK_CODE

        def run(cpu, _address, _size, _):
            answer = action()
            self._return(cpu, answer or 0, pop)
        self.cpu.hook_add(UC_HOOK_CODE, run, begin=address, end=address)

    def text(self, n):
        return bytes(self.cpu.mem_read(self._arg(self.cpu, n) & 0xFFFFFFFF, 32)).split(b"\0")[0].decode("latin1")

    def _poll(self):
        from unicorn.x86_const import UC_X86_REG_ECX
        assert self.cpu.reg_read(UC_X86_REG_ECX) == NETWORK_OBJECT
        self.log.append(f"poll:{self._arg(self.cpu, 1)}:{self._arg(self.cpu, 2)}")

    def _value(self, value):
        # The base harness already stubs these two; record them there (a second hook would pop a second return address).
        def hook(cpu, address, _size, _):
            if address == FLUSH:
                self.log.append("flush")
            elif address == MESSAGE:
                self.log.append("message:" + ":".join(str(self._arg(cpu, n)) for n in range(1, 6)))
            self._return(cpu, value)
        return hook

    def g(self, name, value=None):
        address, fmt = GLOBALS[name]
        if value is None:
            return self.r(address, fmt)
        self.w(address, value, fmt)
        return None

    def step(self, name):
        """Record a scripted callee, apply the next step's effect and return its answer."""
        self.log.append(name)
        if self.script_i >= len(self.script):
            self.g("on", 0)
            return 0
        answer, effect, value = self.script[self.script_i]
        self.script_i += 1
        slot = self.g("active")
        base = UNITS + 40 * slot
        if effect in GLOBALS:
            self.g(effect, value)
        elif effect in EXTRA:
            self.w(EXTRA[effect][0], value, EXTRA[effect][1])
        elif effect == "add":
            self.g("count", self.g("count") + value)
        elif slot >= 0:
            if effect == "spend":
                self.w(base + 0x0A, 255, "<B")
            elif effect == "orders":
                self.w(base + 0x11, value, "<B")
            elif effect == "flags":
                self.w(base + 6, value, "<H")
            elif effect == "dead":
                self.w(base + 0x1E, 0, "<I")
        return answer


def random_effect(rng, slots, turn=False):
    """One scripted effect as (name, value); the turn's probe adds the globals only it reads."""
    pool = [("none", 0)] * 8 + [("spend", 0)] * 4 + [
        ("orders", rng.choice((0xFF, 0x0C, 0x0C, 1, 2, 3))), ("orders", 0x0C), ("active", rng.choice(slots)), ("active", rng.choice(slots)),
        ("active", rng.choice((-1, rng.randrange(SLOTS)))), ("add", rng.choice((1, -1))), ("dead", 0),
        ("flags", rng.choice((0x8000, 0, 2, 0x8002, 0x40))), ("waiting", rng.randrange(2)), ("resume", rng.choice((1, 2, 2))), ("resume", 2),
        ("on", 0), ("game", 0), ("present", rng.randrange(256))]
    if turn:
        pool += [("mode", 0), ("mode", 0), ("mode", 1)]
    return rng.choice(pool)


def random_case(rng):
    case = {"entry": LOOP if rng.random() < 0.85 else WAIT}
    civ = rng.randrange(1, 8)
    case["types"] = {t: {"domain": rng.choice((0, 0, 1, 2)), "moves": rng.choice((0, 3, 3, 6, 9, 30)), "range": rng.choice((0, 0, 0, 1, 2)),
                         "attack": rng.choice((0, 1, 4, 12)), "hp": rng.choice((10, 10, 20, 20, 30, 40, 1, 0, -10)),
                         "role": rng.choice((0, 1, 2, 5, 5, 5, 6))} for t in range(KINDS)}
    units = []
    for slot in range(SLOTS):
        units.append({
            "alive": int(rng.random() < 0.8), "x": rng.randrange(W), "y": rng.randrange(H), "map": 0,
            "flags": rng.choice((0, 0, 0, 0x8000, 0x8000, 0x40, 0x8040, 2)), "type": rng.randrange(KINDS),
            "owner": civ if rng.random() < 0.85 else rng.randrange(8), "spent": rng.choice((0, 0, 0, 1, 3, 9)),
            "damage": rng.choice((0, 0, 3, 4, 5, 6, 7, 9, 10, 12, 13, 14, 30, 200)), "orders": rng.choice((0xFF,) * 7 + (0x0C, 0x0C, 1, 2, 3))})
    case["units"] = units
    count = rng.choice((SLOTS, SLOTS, SLOTS, rng.randrange(4, SLOTS)))
    slots = [i for i, u in enumerate(units[:count]) if u["alive"] and u["owner"] == civ] or [0]
    active = rng.choice(slots) if rng.random() < 0.93 else rng.randrange(SLOTS)
    if rng.random() < 0.15:
        active = 0
    u = units[active]
    if rng.random() < 0.8:
        u.update(alive=1, owner=civ, flags=rng.choice((0, 0, 0x8000)), spent=0)
        case["types"][u["type"]]["moves"] = rng.choice((3, 6, 30))
        if rng.random() < 0.7:
            u["orders"] = 0xFF
    if rng.random() < 0.08:
        # A unit off the map: both the unit test's column and row gates.
        u["x"], u["y"] = rng.choice(((-1, 4), (W, 4), (W - 1, 5), (5, -1), (5, H), (5, H - 1), (0, 0)))
    player = civ if rng.random() < 0.9 else rng.choice((rng.randrange(8), civ + 8, civ + 32))
    case["globals"] = {
        "options": rng.choice((0, 1, 1, 0x41, 0x40)), "net": rng.choice((0, 0, 1, 2, 3, 4)), "civ": civ, "player": player,
        "hush": rng.choice((0, 0, 0, 1, -1)), "map": 0, "active": active, "count": count, "waiting": rng.randrange(2),
        "resume": rng.choice((0, 0, 0, 1, 2)), "on": int(rng.random() < 0.95), "game": int(rng.random() < 0.95),
        "present": (rng.randrange(256) | (1 << civ if rng.random() < 0.95 else 0)) & 0xFF,
        "tutorial": rng.choice((0, 0, 0x40, 0x80, 0xC0, 0x0F3F)), "mode": rng.choice((0, 0, 1)) if case["entry"] == WAIT else 1}
    length = rng.choice((1, 3, 6, 10, 20))
    case["script"] = [(rng.choice((0, 0, 1, 7)), *random_effect(rng, slots)) for _ in range(length)]
    if rng.random() < 0.15:
        # A unit on its way stops waiting and is resumed in one round (the order pass, then the message pump).
        k = 2 * rng.randrange(len(case["script"]) // 2 + 1)
        case["script"][k:k] = [(1, "orders", 0x0C), (0, "resume", 2), (1, "waiting", 0)]
    if u["flags"] & 0x8000 and rng.random() < 0.3:
        # A dispatcher that changes nothing: the twenty-first run spends the unit's movement.
        case["script"] = [(0, "none", 0)] * rng.choice((20, 40))
        if rng.random() < 0.4:
            # Another unit becomes active on the way: the loop goes on testing, counting and spending the unit it started with.
            case["script"][rng.randrange(19)] = (0, "active", rng.choice(slots))
    return case


def setup(o, case):
    o.reset()
    o.w(0x5F5EB8, 3, "<B")
    o.w(0x607638, 0x10, "<H")
    o.w(sea.MAP_W, W, "<h")
    o.w(sea.MAP_H, H, "<h")
    for t, s in case["types"].items():
        base = TYPES + 40 * t
        for offset, name in ((0x09, "domain"), (0x0A, "moves"), (0x0B, "range"), (0x0C, "attack"), (0x0E, "hp"), (0x12, "role")):
            o.w(base + offset, s[name], "<b")
    for slot, u in enumerate(case["units"]):
        base = UNITS + 40 * slot
        o.w(base, u["x"], "<h")
        o.w(base + 2, u["y"], "<h")
        o.w(base + 4, u["map"], "<h")
        o.w(base + 6, u["flags"], "<H")
        o.w(base + 8, u["type"], "<B")
        o.w(base + 9, u["owner"], "<B")
        o.w(base + 0x0A, u["spent"], "<B")
        o.w(base + 0x0C, u["damage"], "<B")
        o.w(base + 0x11, u["orders"], "<B")
        o.w(base + 0x1E, 0x100 + slot if u["alive"] else 0, "<I")
    for name, value in case["globals"].items():
        o.g(name, value)
    o.script, o.script_i = case["script"], 0


def measure(o, case):
    """The whole movement allowance of every unit, once the world is complete (a ship's depends on the wonders' cities)."""
    case["allowance"] = [o.call(ALLOWANCE, slot) for slot in range(SLOTS)]
    o.log = []


def enc_case(case):
    """Globals, unit types, units and script; the unit's whole movement allowance is the original's own answer."""
    types = "/".join(f"{s['range']}:{s['attack']}:{s['hp']}:{s['role']}" for _, s in sorted(case["types"].items()))
    units = "/".join(f"{u['alive']}:{u['x']}:{u['y']}:{u['map']}:{u['flags']}:{u['type']}:{u['owner']}:{u['spent']}:{u['damage']}:{u['orders']}:{a}"
                     for u, a in zip(case["units"], case["allowance"]))
    script = "/".join(f"{a}:{e}:{v}" for a, e, v in case["script"])
    return " ".join((",".join(str(case["globals"][k]) for k in GLOBALS), types, units, script))


def enc_after(o):
    values = ",".join(str(o.g(k)) for k in list(GLOBALS)[INPUTS:])
    units = "/".join(f"{o.r(UNITS + 40 * s + 0x0A, '<B')}:{o.r(UNITS + 40 * s + 0x11, '<B')}" for s in range(SLOTS))
    return f"{values} {units} {'+'.join(o.log) or '-'}"


def run_case(o, case):
    setup(o, case)
    measure(o, case)
    answer = o.call(case["entry"])
    loop = case["entry"] == LOOP
    # The wait loop returns nothing (its `eax` is left over).
    return f"{'loop' if loop else 'wait'} {enc_case(case)} -> {answer if loop else '-'} {enc_after(o)}"


def run_probe(probe, entries, original, case_of, run, name, seed):
    here = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser()
    parser.add_argument("--count", type=int, default=2000)
    parser.add_argument("--seed", type=int, default=seed)
    parser.add_argument("--out", default=str(here / f"docs/evidence/{name}.json"))
    parser.add_argument("--vectors", default=str(here / f"docs/evidence/{name}-vectors.txt"))
    args = parser.parse_args()
    o = original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes())
    rng = random.Random(args.seed)
    lines = [run(o, case_of(rng)) for _ in range(args.count)]
    calls: dict[str, int] = {}
    for line in lines:
        for call in line.rsplit(" ", 1)[1].split("+"):
            key = call.split(":")[0]
            calls[key] = calls.get(key, 0) + 1
    text = "\n".join(lines) + "\n"
    report = {"probe": probe, "entries": entries, "count": args.count, "seed": args.seed, "calls": dict(sorted(calls.items())),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    Path(args.out).write_text(json.dumps(report, indent=2) + "\n")
    Path(args.vectors).write_text(text)
    print(json.dumps(report))


if __name__ == "__main__":
    run_probe("tools/ai_human_loop_check.py", [hex(LOOP), hex(WAIT)], Original, random_case, run_case, "ai-human-loop", 5989)
