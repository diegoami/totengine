#!/usr/bin/env python3
"""Which pixels of a picture the original leaves out (#878), executed from the unpatched civ2.bak under Unicorn.

The original cuts every picture of a sheet out of a 16-bit (555) surface:

* **Cut `0x58c632`** (thiscall on a sprite object; surface, flags, rectangle). The transparent colour, kept at
  the sprite's `+0x40`, is the pixel at the rectangle's top left corner when `flags <= 0xff` (the loaders
  pass 7 or 9), the value `flags` when it is larger, and none when `flags` is -2. Rows and columns of that
  colour around the picture are trimmed.
* **Magenta `0x58bad1`**: every pixel `0x7c1f` (`0x5a5970(255, 0, 255)`) becomes the transparent colour.
* **Recolour `0x58bc6d(0x4150, key)`**, units only (`0x43dff5`): the purple `0x4150` becomes it too.

The blitter is given that colour (`0x58d6b8`, static reading), so it is left out wherever it stands in the
picture. A case here builds a small surface, runs the routines in the loaders' order and reports the colour
and the pixels that are not drawn: outside the trimmed rows, or equal to the colour.

Run unchanged: `0x58c632`, `0x58bad1`, `0x58bc6d`, `0x5a5970` and the small surface accessors. Replaced:
`SetRect`, `IntersectRect`, the allocator, lock and copy calls and the log. The pictures are synthetic.
"""

import argparse
import hashlib
import json
import os
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from palette_selector_check import Lcg  # noqa: E402

SURFACE = 0x800000
SPRITE = 0x801000
RECT = 0x802000
ROWS = 0x803000
PIXELS = 0x810000
HEAP = 0x900000
STUBS = 0x700000
SETRECT_IAT = 0x691A84
INTERSECT_IAT = 0x691A50
MAGENTA = 0x7C1F
PURPLE = 0x4150
# The colours a case is drawn from: magenta, the units' purple, a neighbour of each, black, white, grey.
COLOURS = [MAGENTA, PURPLE, 0x7C1E, 0x4151, 0x0000, 0x7FFF, 0x4210, 0x03E0]


def case(seed):
    g = Lcg(seed)
    width = 2 + g.below(7)
    height = 1 + g.below(6)
    left = g.below(3)
    top = g.below(3)
    kind = g.below(6)  # 0..2 key from the corner, 3 explicit colour, 4 none, 5 corner, mostly background
    unit = g.below(2)
    explicit = 0x100 + g.below(8) * 0x841  # drawn for every case
    flags = (7, 9, 0xFFFFFFFF, explicit, 0xFFFFFFFE, 7)[kind]
    surface_w = left + width + g.below(2)
    surface_h = top + height + g.below(2)
    base = COLOURS[g.below(len(COLOURS))]
    pixels = []
    for _ in range(surface_w * surface_h):
        if kind == 5 and g.below(8) != 0:
            pixels.append(base)
        elif g.below(2) == 0:
            pixels.append(base)
        else:
            pixels.append(COLOURS[g.below(len(COLOURS))])
    return {"seed": seed, "width": width, "height": height, "left": left, "top": top, "flags": flags,
            "unit": unit, "surface_w": surface_w, "surface_h": surface_h, "pixels": pixels}


class Original:
    def __init__(self, binary):
        from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX, UC_X86_REG_ECX
        self.sp, self.ip, self.ax, self.cx = UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX, UC_X86_REG_ECX
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0x100000, 0x10000)
        cpu.mem_map(0x400000, 0x400000)
        cpu.mem_map(SURFACE, 0x200000)
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count = struct.unpack_from("<H", binary, pe + 6)[0]
        optional = struct.unpack_from("<H", binary, pe + 20)[0]
        for i in range(count):
            offset = pe + 24 + optional + 40 * i
            _, address, size, raw = struct.unpack_from("<IIII", binary, offset + 8)
            if size and address < 0x400000:
                cpu.mem_write(0x400000 + address, binary[raw:raw + size])
        # address: (arguments popped by the callee in bytes, handler)
        self.heap = HEAP
        self.stubs = {
            STUBS: (20, self.set_rect), STUBS + 0x10: (12, self.intersect_rect),
            0x5B13C0: (0, self.alloc), 0x59A05F: (0, self.alloc), 0x59A009: (0, lambda a: a[0]),
            0x59A039: (0, lambda a: 0), 0x59A0A6: (0, lambda a: 0), 0x5B1310: (0, lambda a: 0),
            0x59A0E3: (0, self.copy), 0x58FA3B: (0, lambda a: 0),
        }
        for address in self.stubs:
            cpu.hook_add(UC_HOOK_CODE, self.stub, begin=address, end=address)

    def u32(self, address, value=None):
        if value is None:
            return struct.unpack("<I", self.cpu.mem_read(address, 4))[0]
        self.cpu.mem_write(address, struct.pack("<I", value & 0xFFFFFFFF))

    def stub(self, cpu, address, _size, _):
        esp = cpu.reg_read(self.sp)
        args = struct.unpack("<5I", cpu.mem_read(esp + 4, 20))
        pop, handler = self.stubs[address]
        cpu.reg_write(self.ax, handler(args) & 0xFFFFFFFF)
        cpu.reg_write(self.ip, self.u32(esp))
        cpu.reg_write(self.sp, esp + 4 + pop)

    def set_rect(self, a):
        self.cpu.mem_write(a[0], struct.pack("<4I", a[1], a[2], a[3], a[4]))
        return 1

    def intersect_rect(self, a):
        x = struct.unpack("<4i", self.cpu.mem_read(a[1], 16))
        y = struct.unpack("<4i", self.cpu.mem_read(a[2], 16))
        r = (max(x[0], y[0]), max(x[1], y[1]), min(x[2], y[2]), min(x[3], y[3]))
        if r[0] >= r[2] or r[1] >= r[3]:
            r = (0, 0, 0, 0)
        self.cpu.mem_write(a[0], struct.pack("<4i", *r))
        return int(r != (0, 0, 0, 0))

    def alloc(self, a):
        address = self.heap
        self.heap += (a[0] + 15) & ~15
        self.cpu.mem_write(address, b"\xcd" * a[0])
        return address

    def copy(self, a):
        self.cpu.mem_write(a[1], bytes(self.cpu.mem_read(a[0], a[2])))
        return a[1]

    def call(self, address, *args):
        esp = 0x10F000
        self.cpu.mem_write(esp, struct.pack(f"<{len(args) + 1}I", 0x100000, *[a & 0xFFFFFFFF for a in args]))
        self.cpu.reg_write(self.sp, esp)
        self.cpu.reg_write(self.cx, SPRITE)
        self.cpu.emu_start(address, 0x100000, count=2_000_000)
        assert self.cpu.reg_read(self.ip) == 0x100000, f"{address:x} did not return"
        return self.cpu.reg_read(self.ax)

    def run(self, c):
        self.heap = HEAP
        cpu = self.cpu
        cpu.mem_write(SPRITE, bytes(0x80))
        cpu.mem_write(SURFACE, bytes(0x80))
        self.u32(SETRECT_IAT, STUBS)
        self.u32(INTERSECT_IAT, STUBS + 0x10)
        stride = c["surface_w"] * 2
        cpu.mem_write(PIXELS, struct.pack(f"<{len(c['pixels'])}H", *c["pixels"]))
        for y in range(c["surface_h"]):
            self.u32(ROWS + 4 * y, y * stride)
        self.u32(SURFACE + 0x10, stride)
        cpu.mem_write(SURFACE + 0x14, struct.pack("<4I", 0, 0, c["surface_w"], c["surface_h"]))
        self.u32(SURFACE + 0x34, PIXELS)
        self.u32(SURFACE + 0x38, ROWS)
        self.u32(SURFACE + 0x44, 2)
        cpu.mem_write(RECT, struct.pack("<4I", c["left"], c["top"], c["left"] + c["width"],
                                        c["top"] + c["height"]))
        data = self.call(0x58C632, SURFACE, c["flags"], RECT)  # the loaders store the handle at +0x34
        self.u32(SPRITE + 0x34, data)
        key = self.u32(SPRITE + 0x40) & 0xFFFF
        if c["flags"] != 0xFFFFFFFE and data:
            self.call(0x58BAD1, 9, 7)
            if c["unit"]:
                self.call(0x58BC6D, PURPLE, key)
        # The trimmed box `left, top, right, bottom` at +0x10, then per row: the offset and the length in bytes, the pixels.
        _, top, _, bottom = struct.unpack("<4i", cpu.mem_read(SPRITE + 0x10, 16))
        hidden = [[1] * c["width"] for _ in range(c["height"])]
        at = data
        for y in range(top, bottom) if data else ():
            skip, length = struct.unpack("<II", cpu.mem_read(at, 8))
            at += 8
            for x in range(length // 2):
                pixel = struct.unpack("<H", cpu.mem_read(at + 2 * x, 2))[0]
                hidden[y][skip // 2 + x] = int(c["flags"] != 0xFFFFFFFE and pixel == key)
            at += length
        return key, "".join(str(v) for row in hidden for v in row)


def colour_case(seed):
    g = Lcg(seed)
    return g.below(256), g.below(256), g.below(256)


HEADER = ("# C seed -> 0x5a5970(red, green, blue) | seed -> key hidden | the seed draws the whole case (tools/sprite_key_check.py, replayed by "
          "engine::palette); hidden has one digit per pixel of the rectangle, 1 = not drawn\n")


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=3000)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    original = Original(binary)
    lines = []
    for i in range(a.count):
        c = case(61000 + 17 * i)
        key, hidden = original.run(c)
        lines.append(f"{c['seed']} -> {key:x} {hidden}")
    for i in range(1000):
        seed = 71000 + 17 * i
        lines.append(f"C {seed} -> {original.call(0x5A5970, *colour_case(seed)) & 0xFFFF:x}")
    text = HEADER + "\n".join(lines) + "\n"
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x58c632 cut, 0x58bad1 magenta, 0x58bc6d recolour, 0x5a5970", "cases": a.count,
              "colour_cases": 1000,
              "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
