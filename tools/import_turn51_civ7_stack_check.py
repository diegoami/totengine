#!/usr/bin/env python3
"""Measure civ 7's slot-33 move from the 60-tile turn-51 replay.

Install the exported engine surface, memories, unit and city records, treaty
rows, city counts, technology ownership and CRT in the prepared native context. Execute the supplied
movement callback after the staged founding and three intervening engine
orders. The surrounding native turn and order selection are outside the probe.
"""
import argparse
import json
import os
from pathlib import Path

from unicorn import UC_HOOK_CODE

from import_event_tail_check import digest
from import_opponent_combat_view_check import CRT, run_attack
from import_phase_check import CIV, STRIDE, read
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ5_exhaustion_check import install_boundary
from import_turn_start_refresh_check import DRAW, capture, differences
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules


FOLLOW_UP_SCOPE = """Measure civ 7's slot-42 move from the 60-tile turn-51 replay.

Install the exported engine surface, memories, unit and city records, treaty
rows, city counts, technology ownership and CRT in the prepared native context.
Execute the supplied movement callback after the staged slot-33 refusal and
slot-40 movement. The surrounding native turn and order selection are outside
the probe.
""".strip()


RETRY_SCOPE = """Measure civ 7's slot-33 retries from the schema-33 replay.

Supply the exported turn-51 state after both first refusals and issue 193
identical southwest movement callbacks in one prepared native context.
The engine chose that many retries before reaching its 200-action cap.
The probe measures native callback effects. Native scheduling and the
round close are outside its scope.
""".strip()


def install_civ7_boundary(original, viewer, city_region, rules, names, state, *, active_civ=7, turn=51):
    cpu = original.cpu
    area, caches, units, cities = install_boundary(
        original, viewer, city_region, rules, names, state, active_civ=active_civ, turn=turn)
    for civ, (count, techs) in enumerate(zip(state["city_counts"], state["techs"], strict=True)):
        original.write(CIV + STRIDE * civ + 112, count, "<h")
        cpu.mem_write(CIV + STRIDE * civ + 96, bytes(techs))
    for advance in range(100):
        owners = sum(((techs[advance // 8] >> (advance % 8)) & 1) << civ
                     for civ, techs in enumerate(state["techs"]))
        original.write(0x6076D2 + advance, owners, "<B")
    return area, caches, units, cities


def boundary_hashes(state, units, cities):
    return {
        "turn": state["turn"], "active_civ": state["active"], "human": state["human"],
        "unit_records_sha256": digest(units), "city_records_sha256": digest(cities),
        "tile_fields_sha256": digest(bytes(state["tiles"])),
        "memory_sha256": digest(bytes(state["memory"])),
    }


def measure(original, viewer, city_region, rules, names, state, slot):
    cpu = original.cpu
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state)
    before = capture(original, caches, area)
    civ_before = bytes(cpu.mem_read(CIV, 8 * STRIDE))
    draws = []
    hook = cpu.hook_add(UC_HOOK_CODE, lambda *_: draws.append(read(original, CRT, "<I")),
                        begin=DRAW, end=DRAW)
    try:
        result, hosts, display, observed = run_attack(original, (slot, 4, 3), memory_rects=True)
    finally:
        cpu.hook_del(hook)
    after = capture(original, caches, area)
    final = bytes(cpu.mem_read(UNIT_RECORDS, len(units)))
    civ_after = bytes(cpu.mem_read(CIV, 8 * STRIDE))
    unit_changes = [[offset // 40, offset % 40, old, new]
                    for offset, old, new in differences(units, final)]
    viewer_tiles = [sum(bool(mask & (1 << viewer)) for mask in view["tiles"][4::6])
                    for view in (before, after)]
    mover, resident = units[slot * 40:(slot + 1) * 40], units[7 * 40:8 * 40]
    assert mover[:4] == bytes([13, 0, 43, 0]) and resident[:4] == bytes([12, 0, 44, 0])
    assert resident[26:30] == bytes([255, 255, 255, 255])
    expected_changes = [[slot, 16, 0, 1]]
    if slot == 33:
        assert (mover[10], mover[17], mover[26:30]) == (3, 28, bytes([42, 0, 255, 255]))
        expected_changes.append([33, 17, 28, 255])
    else:
        assert (mover[10], mover[17], mover[26:30]) == (6, 255, bytes([255, 255, 33, 0]))
        assert units[33 * 40 + 16:33 * 40 + 18] == bytes([1, 255])
    assert result == 0 and unit_changes == expected_changes
    assert viewer_tiles == [60, 60]
    assert before["tiles"] == after["tiles"] and before["caches"] == after["caches"]
    assert before["crt"] == after["crt"] == 0x075B2BB5 and not draws
    assert not observed and civ_before == civ_after
    assert bytes(cpu.mem_read(city_region[0], len(cities))) == cities
    return {
        "engine_boundary": boundary_hashes(state, units, cities),
        "mover_slot": slot, "resident_slot": 7, "direction": 4, "native_return": result,
        "origin": [13, 43], "destination": [12, 44], "origin_head": 42,
        "spent_before": mover[10], "spent_after": final[slot * 40 + 10],
        "unit_changes": unit_changes,
        "civ_changes": [[offset // STRIDE, offset % STRIDE, old, new]
                        for offset, old, new in differences(civ_before, civ_after)],
        "tile_changes": differences(before["tiles"], after["tiles"]),
        "cache_changes": [[seat, *change] for seat, (old, new) in enumerate(
            zip(before["caches"], after["caches"], strict=True), 1)
            for change in differences(old, new)],
        "viewer_explored_tiles": viewer_tiles,
        "viewer_cache_unchanged": before["caches"][viewer - 1] == after["caches"][viewer - 1],
        "crt_before": before["crt"], "crt_after": after["crt"], "crt_draws": draws,
        "observation_calls": observed, "host_substitutes": hosts, "display_substitutes": display,
    }


def measure_retries(original, viewer, city_region, rules, names, state):
    cpu = original.cpu
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state)
    before = capture(original, caches, area)
    civ_records = bytes(cpu.mem_read(CIV, 8 * STRIDE))
    record = units[33 * 40:34 * 40]
    assert record[:4] == bytes([13, 0, 43, 0])
    assert (record[10], record[16], record[17], record[26:30]) == (3, 1, 255, bytes([42, 0, 255, 255]))
    assert units[42 * 40 + 16:42 * 40 + 18] == bytes([1, 255])
    assert units[7 * 40:7 * 40 + 4] == bytes([12, 0, 44, 0])
    assert before["crt"] == 0x075B2BB5
    assert sum(bool(mask & (1 << viewer)) for mask in before["tiles"][4::6]) == 60

    expected = bytearray(units)
    draws = []
    counter_after = []
    hook = cpu.hook_add(UC_HOOK_CODE, lambda *_: draws.append(read(original, CRT, "<I")),
                        begin=DRAW, end=DRAW)
    try:
        for retry in range(1, 194):
            result, hosts, display, observed = run_attack(original, (33, 4, 3), memory_rects=True)
            assert result == 0 and hosts == ["PeekMessageA"] and not display and not observed
            counter = (1 + retry) % 20
            expected[33 * 40 + 16] = counter
            assert bytes(cpu.mem_read(UNIT_RECORDS, len(units))) == expected
            assert capture(original, caches, area) == before
            assert bytes(cpu.mem_read(city_region[0], len(cities))) == cities
            assert bytes(cpu.mem_read(CIV, 8 * STRIDE)) == civ_records
            counter_after.append(counter)
    finally:
        cpu.hook_del(hook)

    assert not draws
    return {
        "engine_boundary": boundary_hashes(state, units, cities),
        "mover_slot": 33, "direction": 4, "destination": [12, 44],
        "native_return_each": 0, "attempt_before": record[16],
        "attempt_after_each_retry": counter_after,
        "reset_retries": [i for i, value in enumerate(counter_after, 1) if value == 0],
        "spent_before": record[10], "spent_after": expected[33 * 40 + 10],
        "viewer_explored_tiles": 60, "surface_memories_cities_and_civ_records_unchanged": True,
        "crt_before": before["crt"], "crt_after": before["crt"], "crt_draws": draws,
        "observation_calls": [], "host_substitutes": ["PeekMessageA"], "display_substitutes": [],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    kind = parser.add_mutually_exclusive_group()
    kind.add_argument("--slot", type=int, choices=(33, 42), default=33)
    kind.add_argument("--retries", action="store_true")
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn51-civ7-founding.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    if args.retries:
        test = "installed_turn51_civ7_slot42_refusal_preserves_saved_view"
        output_env = "TOTENGINE_TURN51_CIV7_RETRIES_EVIDENCE"
        scope = RETRY_SCOPE
    elif args.slot == 33:
        test = "installed_turn51_civ7_founding_remains_hidden_and_replays"
        output_env = "TOTENGINE_TURN51_CIV7_STACK_EVIDENCE"
        scope = __doc__.strip()
    else:
        test = "installed_turn51_civ7_stack_refusal_preserves_saved_view"
        output_env = "TOTENGINE_TURN51_CIV7_SLOT42_EVIDENCE"
        scope = FOLLOW_UP_SCOPE
    state = engine_boundary(root, f"human::staged_round::tests::{test}", output_env)
    def run(original, viewer, city):
        if args.retries:
            return measure_retries(original, viewer, city, rules, names, state)
        return measure(original, viewer, city, rules, names, state, args.slot)

    prepared, result = prepare_round(home, binary, prior["source"]["path"], rules, run)
    assert prepared["annual_update"] == annual["annual_update"]
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        **result, "scope": scope,
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
