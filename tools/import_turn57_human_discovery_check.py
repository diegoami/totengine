#!/usr/bin/env python3
"""Measure the prepared Original turn-57 discovery and chooser entry.

The engine supplies the schema-68 city context. Quiet city notifications
are used until either the city returns or the interactive research
boundary is reached. The chooser probe reenables its gate at accumulation
and skips the discovery notice and optional Civilopedia presentation.
Native science, research grant, and chooser entry execute. The tail
controls supply the project write and return value for each legal
choice, then execute the remainder of the Original city pass.
"""
import argparse
from concurrent.futures import ProcessPoolExecutor
from functools import partial
from multiprocessing import get_context
import json
import os
from pathlib import Path
import struct
from collections import Counter
from research_choice_check import model as native_candidates
from import_opponent_combat_view_check import CRT
from import_city_science_entry_check import (
    ADVICE, CHOOSE, CITY_PHASE, CIV, PRESENTATION, RETURN, SCIENCE,
    SCIENCE_BUFFER, SCIENCE_FROM_CITY, STRIDE, UC_HOOK_CODE, UC_X86_REG_EAX,
    UC_X86_REG_EIP, UC_X86_REG_ESP, read,
)
from import_event_tail_check import digest
from import_round_close_check import prepare_round
from import_turn51_civ7_stack_check import install_civ7_boundary, boundary_hashes
from import_turn50_civ5_pair_check import engine_boundary
from import_turn_start_refresh_check import capture, differences
from import_turn52_round_close_check import unit_changes
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules, walk_save_bytes

def run_city(o, start, stops, *, instruction_limit):
    reached = []
    calls = {}
    hosts = Counter()
    draws = []

    def watch(cpu, at, size, _):
        if at in stops:
            reached.append(at)
            cpu.emu_stop()
            return
        instruction = bytes(cpu.mem_read(at, size))
        sp = cpu.reg_read(UC_X86_REG_ESP)
        if at == 0x5B11D0:
            addr = read(o, sp, "<I")
            draws.append([f"{addr:08x}", f"{read(o, CRT, '<I'):08x}"])
        if instruction.startswith(b"\xff\x15"):
            target = struct.unpack("<I", instruction[2:6])[0]
            assert target == 0x691A84, f"unexpected native host import at {at:08x}: {target:08x}"
            # SetRect, also substituted in the pinned round-close probe.
            rect = read(o, sp, "<I")
            cpu.mem_write(rect, bytes(cpu.mem_read(sp + 4, 16)))
            cpu.reg_write(UC_X86_REG_EAX, 1)
            cpu.reg_write(UC_X86_REG_ESP, sp + 20)
            cpu.reg_write(UC_X86_REG_EIP, at + size)
            hosts["SetRect"] += 1
        elif instruction[0] == 0xE8:
            target = at + 5 + struct.unpack("<i", instruction[1:5])[0]
            if target in (0x4A145E, 0x49DEDF):
                calls[f"{target:08x}"] = calls.get(f"{target:08x}", 0) + 1

    hook = o.cpu.hook_add(UC_HOOK_CODE, watch)
    try:
        o.cpu.emu_start(start, 0, count=instruction_limit)
    finally:
        o.cpu.hook_del(hook)
    pc = o.cpu.reg_read(o.ip)
    if not reached and pc in stops:
        reached.append(pc)
    assert len(reached) == 1, hex(pc)
    return reached[0], calls, dict(hosts), draws


def trace(original, player, city_region, *, interactive_science, chosen_project=None):
    cpu = original.cpu
    if not any(start == 0 for start, _, _ in cpu.mem_regions()):
        cpu.mem_map(0, 4096)
    address, length = city_region
    cities = [slot for slot in range(length // 92)
              if read(original, address + 92 * slot + 10, '<B') == player]
    assert cities == [5]
    city = cities[0]
    assert read(original, 0x67A6E0) == player and read(original, 0x6762F8) == 0
    options = read(original, 0x60763A, '<I')
    assert not options & 0x100

    record = CIV + STRIDE * player

    def research():
        return {'target': read(original, record + 18, '<h'),
                'progress': read(original, record + 16, '<h'),
                'acquired': read(original, record + 24, '<B')}

    before = research()
    computed = []
    arguments = []
    substitutes = []

    def observe(emu, at, _size, _data):
        sp = emu.reg_read(UC_X86_REG_ESP)
        if at == SCIENCE_FROM_CITY:
            computed.append(read(original, SCIENCE_BUFFER))
        if at == SCIENCE:
            if interactive_science:
                original.write(0x6031B8, 0, "<I")
            arguments.append({'civ': read(original, sp + 4), 'points': read(original, sp + 8)})
        if at == CHOOSE and chosen_project is not None:
            # Supply the known chooser's project write and return value.
            assert read(original, sp + 4, "<I") == player
            assert chosen_project in (9, 12, 36, 46, 88)
            assert read(original, record + 18, "<h") == -1
            substitutes.append(f"004a1436 project {chosen_project}")
            original.write(record + 18, chosen_project, "<h")
            emu.reg_write(UC_X86_REG_EAX, chosen_project)
            emu.reg_write(UC_X86_REG_ESP, sp + 4)
            emu.reg_write(UC_X86_REG_EIP, read(original, sp, "<I"))
            return
        if interactive_science and at == 0x4A16F3:
            # Skip only the discovery notice and optional Civilopedia
            # display after the grant. Continue with the native chooser gate.
            substitutes.append("004a16f3..004a1829")
            emu.reg_write(UC_X86_REG_EIP, 0x4A1829)
            return
        if at in PRESENTATION:
            substitutes.append(f'{at:08x}')
            emu.reg_write(UC_X86_REG_EAX, PRESENTATION[at] & 0xFFFFFFFF)
            emu.reg_write(UC_X86_REG_ESP, sp + 4)
            emu.reg_write(UC_X86_REG_EIP, read(original, sp, '<I'))

    hook = cpu.hook_add(UC_HOOK_CODE, observe)
    try:
        cpu.mem_write(0x108000, struct.pack('<II', RETURN, city))
        cpu.reg_write(original.sp, 0x108000)
        stops = {RETURN, CHOOSE, ADVICE, 0x4A0AB4}
        if chosen_project is not None:
            stops.remove(CHOOSE)
        stop, calls, host, draws = run_city(
            original, CITY_PHASE, stops, instruction_limit=600000,
        )
    finally:
        cpu.hook_del(hook)
    after = research()
    candidates = None
    if stop == CHOOSE:
        candidates = native_candidates(original, player, read(original, 0x607658, "<B"))
    boundary = {RETURN: 'city-return', CHOOSE: 'choose-project', ADVICE: 'advice-before-choice', 0x4A0AB4: 'project-dialog-entry'}
    assert computed == [1] and arguments == [{"civ": player, "points": 1}]
    return {'city_slot': city, 'computed_science': computed[0],
            'accumulation': arguments[0], 'before': before, 'after': after,
            'stop': f'{stop:08x}', 'boundary': boundary.get(stop, 'host-presentation-entry'), 'substitutes': substitutes, 'calls': calls, 'host': host, 'draws': draws, 'candidates': candidates}


def measure(original, viewer, city_region, rules, names, context, landmass_table, *, interactive_science, chosen_project=None):
    cpu = original.cpu
    state = dict(context["boundary"], active=4)
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=4, turn=57)
    record = CIV + STRIDE * viewer
    city = city_region[0] + 92 * 5
    cpu.mem_write(0x61BCA8, landmass_table)
    original.write(0x67A6E0, viewer, "<I")
    original.write(0x6031B8, 1, "<I")
    cpu.mem_write(city, bytes(context["city_record"]))
    progress, target, acquired, future, adjustment = context["research"]
    for address, value, fmt in [
        (record + 16, progress, "<h"), (record + 18, target, "<h"),
        (record + 24, acquired, "<B"), (record + 25, future, "<B"),
        (record + 26, adjustment, "<B"), (record + 27, context["science_rate"], "<B"),
        (record + 28, context["tax_rate"], "<B"), (record + 29, context["government"], "<B"),
        (record + 10, context["treasury"], "<i"),
    ]:
        original.write(address, value, fmt)
    before = capture(original, caches, area)
    old_city = bytes(cpu.mem_read(city, 92))
    old_techs = bytes(cpu.mem_read(record + 96, 13))
    old_count = read(original, 0x607666, "<h")
    result = trace(
        original, viewer, city_region,
        interactive_science=interactive_science, chosen_project=chosen_project,
    )
    after = capture(original, caches, area)
    new_count = read(original, 0x607666, "<h")
    report = {
        "unit_extent": [old_count, new_count],
        "new_units": [list(cpu.mem_read(UNIT_RECORDS + 40 * i, 40)) for i in range(old_count, new_count)],
        "engine_boundary": boundary_hashes(state, units, cities),
        "normalized_city_sha256": digest(old_city),
        "native_city_science": result,
        "city_changes": differences(old_city, bytes(cpu.mem_read(city, 92))),
        "techs_changes": differences(old_techs, bytes(cpu.mem_read(record + 96, 13))),
        "unit_changes": unit_changes(units, bytes(cpu.mem_read(UNIT_RECORDS, len(units)))),
        "tile_changes": differences(before["tiles"], after["tiles"]),
        "cache_changes": [[seat, *change] for seat, (old, new) in enumerate(
            zip(before["caches"], after["caches"], strict=True), 1)
            for change in differences(old, new)],
        "crt": [before["crt"], after["crt"]],
    }
    assert report["unit_extent"] == [44, 44]
    assert report["city_changes"] == [[28, 18, 20]]
    assert report["techs_changes"] == [[0, 0, 2]]
    assert report["tile_changes"] == [[2807, 240, 64]]
    assert report["unit_changes"] == [[26, 7, 0, 4], [36, 7, 0, 4]]
    assert report["cache_changes"] == []
    assert result["before"] == {"target": 1, "progress": 9, "acquired": 1}
    target = -1 if chosen_project is None else chosen_project
    assert result["after"] == {"target": target, "progress": 0, "acquired": 2}
    assert result["calls"] == {"004a145e": 1, "0049dedf": 1}
    if interactive_science and chosen_project is None:
        assert result["stop"] == "004a1436"
        assert result["candidates"] == [9, 12, 36, 46, 88]
        assert result["draws"] == []
        assert report["crt"] == [0xF70AD490, 0xF70AD490]
    else:
        assert result["stop"] == "00100000"
        assert result["draws"] == [["004ca240", "f70ad490"]]
        assert report["crt"] == [0xF70AD490, 0x792C6113]
    return report


def run_case(variant, *, home, binary, path, rules, names, context, landmass_table, annual):
    label, interactive, project = variant
    prepared, report = prepare_round(
        home, binary, path, rules,
        lambda original, viewer, city: measure(
            original, viewer, city, rules, names, context, landmass_table,
            interactive_science=interactive, chosen_project=project,
        ),
    )
    assert prepared["annual_update"] == annual
    return label, report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--jobs", type=int, choices=range(1, 9), default=4)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn57-annual.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    source = (home / prior["source"]["path"]).read_bytes()
    region = walk_save_bytes(source)["sections_derived"]["blob_10240"]
    offset, size = region["offset"], region["size"]
    landmass_table = source[offset:offset+size]
    context = engine_boundary(
        root, "human::staged_round::tests::installed_turn57_annual_refresh_keeps_saved_observation",
        "TOTENGINE_TURN57_CITY_EVIDENCE",
    )
    report = {"schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")}}
    report["engine_schema_68"] = context["engine_after"]
    run = partial(
        run_case, home=home, binary=binary, path=prior["source"]["path"],
        rules=rules, names=names, context=context["prepared_input"],
        landmass_table=landmass_table, annual=annual["annual_update"],
    )
    choices = (9, 12, 36, 46, 88)
    variants = [("chooser_entry", True, None), ("quiet_city_return", False, None)]
    variants.extend((str(project), True, project) for project in choices)
    with ProcessPoolExecutor(max_workers=args.jobs, mp_context=get_context("spawn")) as pool:
        cases = dict(pool.map(run, variants))
    report["chooser_entry"] = cases["chooser_entry"]
    report["quiet_city_return"] = cases["quiet_city_return"]
    report["after_project_choices"] = {str(project): cases[str(project)] for project in choices}
    assert report["engine_schema_68"]["choices"] == report["chooser_entry"]["native_city_science"]["candidates"]
    report["scope"] = __doc__.strip()
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
