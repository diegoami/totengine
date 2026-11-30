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


def measure(original, viewer, city_region, rules, names, state, slot):
    cpu = original.cpu
    area, caches, units, cities = install_boundary(
        original, viewer, city_region, rules, names, state, active_civ=7)
    for civ, (count, techs) in enumerate(zip(state["city_counts"], state["techs"], strict=True)):
        original.write(CIV + STRIDE * civ + 112, count, "<h")
        cpu.mem_write(CIV + STRIDE * civ + 96, bytes(techs))
    for advance in range(100):
        owners = sum(((techs[advance // 8] >> (advance % 8)) & 1) << civ
                     for civ, techs in enumerate(state["techs"]))
        original.write(0x6076D2 + advance, owners, "<B")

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
        "engine_boundary": {
            "turn": state["turn"], "active_civ": state["active"], "human": state["human"],
            "unit_records_sha256": digest(units), "city_records_sha256": digest(cities),
            "tile_fields_sha256": digest(bytes(state["tiles"])),
            "memory_sha256": digest(bytes(state["memory"])),
        },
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--slot", type=int, choices=(33, 42), default=33)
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
    if args.slot == 33:
        test = "installed_turn51_civ7_founding_remains_hidden_and_replays"
        output_env = "TOTENGINE_TURN51_CIV7_STACK_EVIDENCE"
        scope = __doc__.strip()
    else:
        test = "installed_turn51_civ7_stack_refusal_preserves_saved_view"
        output_env = "TOTENGINE_TURN51_CIV7_SLOT42_EVIDENCE"
        scope = FOLLOW_UP_SCOPE
    state = engine_boundary(root, f"human::staged_round::tests::{test}", output_env)
    prepared, result = prepare_round(
        home, binary, prior["source"]["path"], rules,
        lambda original, viewer, city: measure(original, viewer, city, rules, names, state, args.slot),
    )
    assert prepared["annual_update"] == annual["annual_update"]
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        **result, "scope": scope,
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
