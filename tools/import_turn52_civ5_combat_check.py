#!/usr/bin/env python3
"""Measure the first combat boundary after five Skips and End Turn on turn 52.

Export the schema-40 replay before civ 5's slot-30 attack and install its
saved surface, memories, records, treaties, city counts, technologies and
CRT in the prepared native context. Execute the supplied diagonal attack
and compare the saved projection with the engine's full-state outcome.
The surrounding native turn and native order selection are outside the probe.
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
from import_turn51_civ7_stack_check import boundary_hashes, install_civ7_boundary
from import_turn52_round_close_check import unit_changes
from import_turn_start_refresh_check import DRAW, capture, differences
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules


def measure(original, viewer, city_region, rules, names, boundary):
    state = boundary["before"]
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=5, turn=52)
    cpu = original.cpu
    before = capture(original, caches, area)
    civ_before = bytes(cpu.mem_read(CIV, 8 * STRIDE))
    assert units[30 * 40:30 * 40 + 4] == bytes([44, 0, 40, 0])
    assert units[15 * 40:15 * 40 + 4] == bytes([45, 0, 41, 0])
    draws, treaties = [], []

    def observe(*_):
        treaties.append([
            read(original, CIV + 5 * STRIDE + 40 + 4 * 6, "<I"),
            read(original, CIV + 6 * STRIDE + 40 + 4 * 5, "<I"),
        ])

    hooks = [
        cpu.hook_add(UC_HOOK_CODE, lambda *_: draws.append(read(original, CRT, "<I")),
                     begin=DRAW, end=DRAW),
        cpu.hook_add(UC_HOOK_CODE, observe, begin=0x41F704, end=0x41F704),
    ]
    try:
        result, hosts, display, observed = run_attack(original, (30, 2, 3), memory_rects=True)
    finally:
        for hook in hooks:
            cpu.hook_del(hook)
    after = capture(original, caches, area)
    final = bytes(cpu.mem_read(UNIT_RECORDS, len(units)))
    changes = unit_changes(units, final)
    assert result == 1 and observed == [[30, 1]]
    assert len(draws) == 27 and before["crt"] == 0xED499FD7
    assert after["crt"] == 0xD4771200
    assert changes == [
        [15, 0, 45, 68], [15, 1, 0, 253], [15, 2, 41, 68], [15, 3, 0, 253],
        [15, 4, 0, 68], [15, 5, 0, 253], [15, 12, 0, 10], [15, 30, 21, 0],
        [15, 34, 2, 1], [30, 10, 0, 3], [30, 12, 0, 3], [30, 13, 0, 2],
    ]
    tile_changes = differences(before["tiles"], after["tiles"])
    assert tile_changes == [[9973, 1, 0]]
    assert before["caches"][viewer - 1] == after["caches"][viewer - 1]
    assert all(sum(bool(mask & (1 << viewer)) for mask in view["tiles"][4::6]) == 60
               for view in (before, after))
    assert bytes(cpu.mem_read(city_region[0], len(cities))) == cities
    cache_changes = [[seat, *change] for seat, (old, new) in enumerate(
        zip(before["caches"], after["caches"], strict=True), 1)
        for change in differences(old, new)]
    assert cache_changes == [[5, 1662, 1, 0]]
    assert treaties == [[0x207601, 0x206601]]
    assert boundary["world_units_before"] == [[40, 44, 40, 3, 0, False], [21, 45, 41, 0, 0, False]]
    assert boundary["world_units_after"] == [[40, 44, 40, 0, 3, False], [0, 65436, 65436, 0, 10, False]]
    assert boundary["engine_crt_after"] == after["crt"] and boundary["engine_draws"] == len(draws)
    civ_after = bytes(cpu.mem_read(CIV, 8 * STRIDE))
    return {
        "engine_boundary": boundary_hashes(state, units, cities),
        "engine": {name: value for name, value in boundary.items() if name != "before"},
        "native": {
            "attacker": 30, "defender": 15, "direction": 2, "return": result,
            "unit_changes": changes, "tile_changes": tile_changes,
            "cache_changes": cache_changes,
            "civ_record_changes": [[offset // STRIDE, offset % STRIDE, old, new]
                                   for offset, old, new in differences(civ_before, civ_after)],
            "treaties_at_observation": treaties,
            "viewer_tiles": 60, "viewer_memory_unchanged": True, "city_records_unchanged": True,
            "crt_before": before["crt"], "crt_after": after["crt"], "crt_draws": draws,
            "observation_calls": observed, "host_substitutes": hosts, "display_substitutes": display,
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn52-slot6.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    boundary = engine_boundary(
        root, "human::staged_round::tests::installed_turn52_slot6_wait_skip_and_selector_reset",
        "TOTENGINE_TURN52_CIV5_COMBAT_EVIDENCE",
    )
    prepared, result = prepare_round(
        home, binary, prior["source"]["path"], rules,
        lambda original, viewer, city: measure(original, viewer, city, rules, names, boundary),
    )
    assert prepared["annual_update"] == annual["annual_update"]
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        **result, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
