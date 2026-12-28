#!/usr/bin/env python3
"""What ToTPP mends without being asked, in the original with the library's own patches in it.

`tools/totpp_library.py` maps TOTPP.dll (0.18.4) beside the unpatched civ2.bak. Each line starts with its part:

* pikemen    - battles of tools/battle_modifiers_check.py, other numbers of them, with PikemenFlag;
* warm       - terrain passes 0x46f6a7 of tools/pollution_check.py, from another seed, with GlobalWarming;
* tiles      - which of a city's 20 squares another city works (0x4c13fe to 0x4c1710), near the date line, with CityWorkingTiles:
               `flat city,x,y other,x,y worked before`, then the flags without and with the library;
* take       - an advance taken away, 0x4a2363(civ, advance, 0), with TakeTechnology: the civ's count, its advances and who
               knows the advance, before, without and with the library;
* reputation - what the parser 0x4d3e44 takes from a line of MODIFYREPUTATION (0x4da8b5 to 0x4daa28), without and with
               ModifyReputation: the byte, or `-` where the line is refused;
* ship       - what is left of a square at sea when a ship is disbanded there (tools/ship_disband_check.py), with ShipDisband.

  python3 tools/totpp_unasked_check.py [--check]
"""
import argparse
import collections
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import battle_modifiers_check as modifiers
import pollution_check as pollution
import ship_disband_check as disband
import totpp_library as totpp
import unit_loss_check as loss
from research_check import OriginalCost

EVIDENCE = Path(__file__).resolve().parents[1] / 'docs/evidence'
VECTORS, REPORT = (EVIDENCE / f'totpp-unasked{end}' for end in ('-vectors.txt', '.json'))
CIVS, CITIES, STRIDE, KNOWERS = 0x5F68A0, 0x5FD150, 3348, 0x6076D2
W, H = 20, 20


def machine(make, binary, library, installer):
    """The original of a probe with one mend of the library, and what it restores before a case."""
    o = make(binary)
    totpp.Library(o, library, [installer])
    if hasattr(o, 'pristine'):
        o.pristine = bytes(o.cpu.mem_read(0x400000, 0x400000))
    if hasattr(o, 'window'):
        o.data = bytes(o.cpu.mem_read(*o.window))
    return o


def pikemen(binary, library):
    plain, mended = modifiers.Original(binary), machine(modifiers.Original, binary, library, totpp.PIKEMEN)
    for kind, number in ((k, n) for k in ('pikemen', 'mix-any', 'mix-city') for n in range(120)):
        case = modifiers.context(kind, 8000 + number)
        with_it = modifiers.run(mended, case)
        differs = with_it != modifiers.run(plain, case)
        yield f'pikemen {int(differs)} {with_it}'


def warm(binary, library):
    plain, mended = pollution.Original(binary), machine(pollution.Original, binary, library, totpp.GLOBAL_WARMING)
    rng = random.Random(0x46F769)
    for _ in range(240):
        case, seed = pollution.case_terrain(rng), rng.getrandbits(32)
        out = [pollution.encode('terrain', case, pollution.run_case(o, 'terrain', case, random.Random(seed)))
               for o in (plain, mended)]
        yield f'warm {int(out[0] != out[1])} {out[1]}'


def call(o, routine, *args, end=0x100000):
    o.cpu.mem_write(0x108000, struct.pack(f'<I{len(args)}i', 0x100000, *args))
    o.cpu.reg_write(o.sp, 0x108000)
    o.cpu.emu_start(routine, end, count=1000000)
    assert o.cpu.reg_read(o.ip) == end, hex(o.cpu.reg_read(o.ip))


def tiles(binary, library):
    both = OriginalCost(binary), machine(OriginalCost, binary, library, totpp.WORKING_TILES)
    rng = random.Random(0x4C1645)
    for _ in range(400):
        flat = int(rng.random() < 0.15)
        near = lambda: rng.choice((0, 1, 2, 3, W - 1, W - 2, W - 3, W - 4, rng.randrange(W)))
        y = rng.randrange(4, H - 4)
        places = [(near(), y), (near(), y + rng.randrange(-3, 4))]
        places = [(x - (x + y) % 2 if x else (y & 1), y) for x, y in places]
        if places[0] == places[1]:
            continue
        worked = rng.getrandbits(20)
        out = []
        for o in both:
            for address, value, fmt in ((0x6705A0, W, '<h'), (0x6705A2, H, '<h'), (0x607640, 0, '<H'),
                                        (0x607638, 0x8000 if flat else 0, '<H'), (0x6705A6, flat, '<h'), (0x607668, 2, '<h'),
                                        (0x6762F8, 0, '<i')):
                o.write(address, value, fmt)
            for slot, (x, y) in enumerate(places):
                c = bytearray(92)
                struct.pack_into('<hhh', c, 0, x, y, 0)
                c[10], c[11] = 1 + slot, 5
                struct.pack_into('<I', c, 50, worked if slot else 0)
                struct.pack_into('<I', c, 0x56, 1 + slot)
                o.cpu.mem_write(CITIES + 92 * slot, bytes(c))
            o.cpu.mem_write(0x6537B0, bytes(20))
            call(o, 0x4C13FE, 0, end=0x4C1710)
            out.append(''.join('1' if b & 16 else '0' for b in o.cpu.mem_read(0x6537B0, 20)))
        yield f'tiles {flat} {places[0][0]},{places[0][1]} {places[1][0]},{places[1][1]} {worked} {out[0]} {out[1]}'


def take(binary, library):
    both = OriginalCost(binary), machine(OriginalCost, binary, library, totpp.TAKE_TECHNOLOGY)
    rng = random.Random(0x4A23FE)
    for _ in range(200):
        civ, advance = rng.randrange(1, 8), rng.randrange(100)
        known, count, knowers = rng.getrandbits(100), rng.choice((0, 1, 30, 100, 255)), rng.getrandbits(8)
        out = []
        for o in both:
            base = CIVS + STRIDE * civ
            o.cpu.mem_write(base + 0x60, known.to_bytes(13, 'little'))
            o.write(base + 0x18, count, '<B')
            o.write(KNOWERS + advance, knowers, '<B')
            call(o, 0x4A2363, civ, advance, 0)
            bits = int.from_bytes(o.cpu.mem_read(base + 0x60, 13), 'little')
            assert bits == known & ~(1 << advance)
            out.append(f'{o.cpu.mem_read(base + 0x18, 1)[0]},{o.cpu.mem_read(KNOWERS + advance, 1)[0]}')
        yield f'take {civ} {advance} {known >> advance & 1} {count},{knowers} {out[0]} {out[1]}'


def reputation(binary, library):
    from unicorn.x86_const import UC_X86_REG_EBP
    both = OriginalCost(binary), machine(OriginalCost, binary, library, totpp.MODIFY_REPUTATION)
    for text in ('modifier=0', 'modifier=5', 'modifier=99', 'modifier=300', 'modifier=-1', 'modifier=-5', 'modifier=-128',
                 'modifier=-300', 'modifier=--5', 'modifier=-', 'modifier=x', 'modifier=+5', 'betray=3', 'betray=-3'):
        out = []
        for o in both:
            frame, record, line = 0x108000, 0x10A000, 0x10B000
            o.cpu.mem_write(record, bytes(0x200))
            o.cpu.mem_write(line, text.encode() + b'\0')
            for offset, value in ((-0x38, line), (-0x168, record), (-0x220, 0), (-0x224, 0)):
                o.cpu.mem_write(frame + offset, struct.pack('<i', value))
            o.write(0x5D78D8, 0, '<I')
            o.cpu.reg_write(UC_X86_REG_EBP, frame)
            o.cpu.reg_write(o.sp, frame - 0x900)
            o.cpu.emu_start(0x4DA8B5, 0x4DAA28, count=100000)
            assert o.cpu.reg_read(o.ip) == 0x4DAA28
            taken = any(struct.unpack('<i', o.cpu.mem_read(frame + at, 4))[0] for at in (-0x220, -0x224))
            out.append(str(o.cpu.mem_read(record + 0x10C, 1)[0]) if taken else '-')
        yield f'reputation {text} {out[0]} {out[1]}'


def ships(binary, library):
    o = machine(loss.Original, binary, library, totpp.SHIP_DISBAND)
    rng, made = random.Random(0x56C5B7), 0
    while made < 300:
        case, slot, ashore = disband.context(rng, 1 if made % 3 else 0)
        mover = next(u for u in case['units'] if u['slot'] == slot)
        if mover['type'] in loss.LAND:
            continue
        loss.setup(o, case)
        here = {u['slot']: u for u in case['units'] if u['at'] == mover['at']}
        stack = loss.sea.stack(o, mover['at'])
        o.call(disband.DISBAND, slot, 1)
        left = [s for s in sorted(here) if loss.unit_state(o, s)[0]]
        text = ' '.join(f"{s},{here[s]['type']},{here[s]['orders']},{here[s]['word14']}" for s in stack)
        yield f"ship {slot} {text} -> {','.join(map(str, left)) or '-'}"
        made += 1


def build(home):
    binary, library = (Path(home) / 'civ2.bak').read_bytes(), totpp.read(home)
    lines = [line for part in (pikemen, warm, tiles, take, reputation, ships) for line in part(binary, library)]
    parts = collections.Counter(line.split(' ')[0] for line in lines)
    text = '# tools/totpp_unasked_check.py; what each part means stands there and in totpp-unasked.json\n' + '\n'.join(lines) + '\n'
    changed = {
        'pikemen': sum(line.startswith('pikemen 1') for line in lines), 'warm': sum(line.startswith('warm 1') for line in lines),
        **{part: sum(line.startswith(part) and line.split(' ')[-1] != line.split(' ')[-2] for line in lines)
           for part in ('tiles', 'take', 'reputation')}}
    return text, json.dumps({
        'source': 'native probe', 'command': 'python3 tools/totpp_unasked_check.py --check',
        'binary_sha256': hashlib.sha256(binary).hexdigest(),
        'library': {'name': 'TOTPP.dll 0.18.4, by TheNamelessOne', 'sha256': totpp.SHA256}, 'contexts': dict(parts),
        'other than the original': changed, 'vectors_sha256': hashlib.sha256(text.encode()).hexdigest(),
        'scope': __doc__.strip()}, indent=1) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--check', action='store_true')
    check, made = parser.parse_args().check, build(os.environ['CIVTOT_HOME'])
    for path, text in zip((VECTORS, REPORT), made):
        if not check:
            path.write_text(text)
        elif path.read_text() != text:
            raise SystemExit(f'{path.name} differs')
    print('ToTPP unasked evidence ' + ('matches' if check else 'written'))


if __name__ == '__main__':
    main()
