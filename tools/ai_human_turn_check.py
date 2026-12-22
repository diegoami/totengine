#!/usr/bin/env python3
"""The human player's turn `0x47355b` (#114), the caller of the unit loop `0x473127` and the wait loop `0x4734b9`, from the unpatched civ2.bak.

The routine runs whole (`Original.call`) with both loops native inside it, on the harness of `ai_human_loop_check.py`: the same bare unit table, the same script of
answers and effects. Besides that module's scripted callees the choice of the next unit `0x4728c3`, the cursor-mode calls `0x472ada`/`0x472864` take a script step
too; the selected city `0x411c50` answers from the case's list. Every other callee (view, network, city window, log) is recorded with its arguments; the ones whose
purpose is not decoded are recorded by address (`x5346be:1`).
"""

import struct

import ai_human_loop_check as hl
import sea_transport_check as sea

TURN = 0x47355B
NEXT, VIEW_MODE, ACTIVATE, CITY = 0x4728C3, 0x472864, sea.ACTIVATE, 0x411C50
CITY_WINDOW = 0x657848
LOG = 0x58FA3B
PENDING, PENDING_COLUMNS = 0x5D4F80, (0x6287C8, 0x6287A8, 0x628748, 0x628768, None, 0x628788)
# Recorded with this many arguments, no effect: address -> count.
PLAIN = {0x450421: 6, 0x5B0A5C: 1, 0x5346BE: 1, 0x40D7E7: 3, 0x4BF9B6: 0, 0x524466: 1, 0x45A4B0: 4, 0x56E2C3: 3, 0x4EB017: 0, 0x41AF00: 0}
STUBBED = (0x5346BE, 0x40D7E7)
OWNERS = 5  # the owner bytes of city "-1" and cities 0..3
# The state only the turn reads or writes: name -> (address, format). The first eight are inputs only.
TURN_GLOBALS = {
    "humans": (0x60765A, "<B"), "hold": (0x65B857, "<b"), "limit": (0x602D80, "<i"), "paused": (0x5DC360, "<i"), "deadline": (0x5DC364, "<i"),
    "shown": (0x676310, "<i"), "blink": (0x5D157C, "<B"), "window": (0x659250, "<i"),
    "view": (0x60763E, "<H"), "centred": (0x6287F4, "<B"), "advised": (0x5D50D8, "<i"), "x": (0x5F46FC, "<h"), "y": (0x5F46F8, "<h"),
}
TURN_INPUTS = 8


class Original(hl.Original):
    def __init__(self, binary):
        super().__init__(binary)
        self.hook(NEXT, lambda: self.step(f"next:{self._arg(self.cpu, 1)}"))
        self.hook(VIEW_MODE, lambda: self.step(f"viewmode:{self._arg(self.cpu, 1)}"))
        self.hook(CITY, self._city)
        for address in PLAIN:
            if address not in STUBBED:
                self.hook(address, lambda a=address: self._plain(a))

    def _plain(self, address):
        self.log.append(":".join([f"x{address:x}"] + [str(self._arg(self.cpu, k)) for k in range(1, PLAIN[address] + 1)]))

    def _fixed(self, value, pop):
        # The base harness stubs `STUBBED` already; record them there (a second hook would pop a second return address).
        def hook(cpu, address, _size, _):
            if address in STUBBED:
                self._plain(address)
            self._return(cpu, value, pop)
        return hook

    def _city(self):
        from unicorn.x86_const import UC_X86_REG_ECX
        assert self.cpu.reg_read(UC_X86_REG_ECX) == CITY_WINDOW
        self.log.append("city")
        self.city_i += 1
        return self.cities[(self.city_i - 1) % len(self.cities)]

    def _stub(self, pop):
        # The base harness stubs the log `0x58fa3b`; record it there.
        def hook(cpu, address, _size, _):
            if address == LOG:
                self.log.append("log")
            self._return(cpu, 0, pop)
        return hook

    def _activate(self, cpu, _address, _size, _):
        # The base harness's own stub of `0x472ada`.
        self._return(cpu, self.step(f"activate:{self._arg(cpu, 1)}"))


def random_case(rng):
    case = hl.random_case(rng)
    g = case["globals"]
    civ = g["civ"]
    case["entry"] = TURN
    g["mode"] = rng.choice((1, 1, 1, 1, 0, 2))
    slots = [i for i, u in enumerate(case["units"][:g["count"]]) if u["alive"] and u["owner"] == civ] or [0]
    for u in case["units"]:
        u["map"] = int(rng.random() < 0.08)
    g["map"] = rng.choice((0, 0, 0, 0, 1))
    script = []
    for _ in range(rng.choice((2, 5, 9, 14, 24))):
        script.append((rng.choice((0, 0, 1, 7)), *hl.random_effect(rng, slots, turn=True)))
        if rng.random() < 0.35:
            script.append((0, "active", rng.choice(slots)))
        if rng.random() < 0.12:
            script.append((0, *rng.choice((("centred", 1), ("view", 2), ("view", 0x103), ("view", 0)))))
    if rng.random() < 0.3:
        # The unit loop hands back a unit that can go on: the next round shows it, unless it is on its way.
        k = rng.randrange(len(script) + 1)
        script[k:k] = [(1, "orders", rng.choice((0x0C, 0x0C, 0xFF))), (1, "resume", rng.choice((0, 1, 1))), (1, "waiting", 0)]
    if rng.random() < 0.8:
        script[rng.randrange(2)] = (0, "active", rng.choice(slots))
    case["script"] = script
    case["turn"] = {
        "humans": rng.choice((0xFF, 1, 1, 0xFE, 3)), "hold": rng.choice((0, 0, 0, 1, -1)), "limit": rng.choice((0, 30000, 30000, -1)), "paused": rng.choice((0, 0, 1)),
        "deadline": rng.choice((1, 5, 0, -1)), "shown": rng.choice((0, 0, 1)), "blink": rng.randrange(2), "window": rng.choice((0, 0, 1)),
        "view": rng.choice((0, 1, 2, 3, 0x104, 0x106)), "centred": rng.choice((0, 0, 0, 1)), "advised": 1, "x": -7, "y": -7}
    if rng.random() < 0.5:
        g["present"] &= ~1
        g["net"] = rng.choice((3, 4, g["net"]))
        if g["player"] & 31 == 0:
            g["present"] |= 1
    case["pending"] = [[rng.choice((0, 0, 1, 2, 0x100 + k)) for k in range(8)]] + [[rng.randrange(-9, 1000) for _ in range(8)] for _ in range(5)]
    case["cities"] = [rng.choice((-1, 0, 1, 2, 3)) for _ in range(4)]
    case["owners"] = [rng.choice((civ, civ, rng.randrange(8), -1)) for _ in range(OWNERS)]
    return case


def run_case(o, case):
    hl.setup(o, case)
    for name, value in case["turn"].items():
        o.w(TURN_GLOBALS[name][0], value, TURN_GLOBALS[name][1])
    for column, values in zip([PENDING] + [a for a in PENDING_COLUMNS if a], case["pending"]):
        o.cpu.mem_write(column, struct.pack("<8i", *values))
    for k, owner in enumerate(case["owners"]):
        o.w(sea.CITIES + 92 * (k - 1) + 0x0A, owner, "<b")
    hl.measure(o, case)
    o.cities, o.city_i = case["cities"], 0
    before = ",".join(str(case["turn"][k]) for k in TURN_GLOBALS)
    pending = "/".join(":".join(map(str, column)) for column in case["pending"])
    o.call(TURN)
    after = ",".join(str(o.r(*TURN_GLOBALS[k])) for k in list(TURN_GLOBALS)[TURN_INPUTS:])
    left = ":".join(str(o.r(PENDING + 4 * k, "<i")) for k in range(8))
    return (f"{hl.enc_case(case)} {before} {pending} {','.join(map(str, case['cities']))} {','.join(map(str, case['owners']))} -> "
            f"{after} {left} {hl.enc_after(o)}")


if __name__ == "__main__":
    hl.run_probe("tools/ai_human_turn_check.py", [hex(TURN)], Original, random_case, run_case, "ai-human-turn", 5990)
