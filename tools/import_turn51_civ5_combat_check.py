#!/usr/bin/env python3
"""Measure the first civ-5 combat after the witnessed turn-51 exhaustion.

Supply the actual engine pre-order surface, memory, records and treaty rows
to the prepared native context, then issue the northward slot-41 order.
This measures one supplied combat callback and its observation. It omits
the surrounding native turn and AI scheduling.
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


def measure(original, viewer, city_region, rules, names, state):
    cpu = original.cpu
    area, caches, units, cities = install_boundary(original, viewer, city_region, rules, names, state)
    allowance_before = original.call(0x568da2, 41)
    before = capture(original, caches, area)
    civ_before = bytes(cpu.mem_read(CIV, 8 * STRIDE))
    assert before["crt"] == 0x5487CFC0
    draws = []
    treaties_at_observation = []

    def observe_treaties(*_):
        treaties_at_observation.append([
            read(original, CIV + 2 * STRIDE + 40 + 4 * 5, "<I"),
            read(original, CIV + 5 * STRIDE + 40 + 4 * 2, "<I"),
        ])

    hook = cpu.hook_add(UC_HOOK_CODE, lambda *_: draws.append(read(original, CRT, "<I")),
                        begin=DRAW, end=DRAW)
    observer = cpu.hook_add(UC_HOOK_CODE, observe_treaties, begin=0x41f704, end=0x41f704)
    try:
        result, hosts, display, observed = run_attack(original, (41, 7, 3), memory_rects=True)
    finally:
        cpu.hook_del(hook)
        cpu.hook_del(observer)
    after = capture(original, caches, area)
    final = bytes(cpu.mem_read(UNIT_RECORDS, len(units)))
    civ_after = bytes(cpu.mem_read(CIV, 8 * STRIDE))
    civ_changes = [[offset // STRIDE, offset % STRIDE, old, new]
                   for offset, old, new in differences(civ_before, civ_after)]
    allowance_after = original.call(0x568da2, 41)
    spent = final[41 * 40 + 10]
    assert (allowance_before, allowance_after, spent) == (6, 3, 3)
    assert read(original, CRT, "<I") == after["crt"]
    assert treaties_at_observation == [[0x202601, 0x203601]]
    assert civ_changes == [
        [2, 60, 5, 1], [2, 61, 4, 38], [2, 62, 0, 32], [2, 77, 77, 100],
        [2, 110, 6, 5], [2, 240, 1, 0], [2, 320, 0, 1],
        [5, 48, 5, 1], [5, 49, 4, 54], [5, 50, 0, 32], [5, 74, 79, 100],
    ]
    unit_changes = [[offset // 40, offset % 40, old, new]
                    for offset, old, new in differences(units, final)]
    tile_changes = differences(before["tiles"], after["tiles"])
    cache_changes = [[seat, *change] for seat, (old, new) in enumerate(
        zip(before["caches"], after["caches"], strict=True), 1)
        for change in differences(old, new)]
    assert result == 1 and observed == [[41, 1]]
    assert unit_changes == [
        [3, 0, 42, 212], [3, 1, 0, 254], [3, 2, 36, 212], [3, 3, 0, 254],
        [3, 4, 0, 212], [3, 5, 0, 254], [3, 12, 0, 10], [3, 30, 11, 0], [3, 34, 2, 1],
        [41, 7, 0, 32], [41, 10, 0, 3], [41, 12, 0, 7], [41, 13, 1, 7],
    ]
    assert final[41 * 40:41 * 40 + 4] == bytes([42, 0, 38, 0])
    assert final[3 * 40 + 30:3 * 40 + 34] == bytes(4)
    assert bytes(cpu.mem_read(city_region[0], len(cities))) == cities
    assert tile_changes == [[8767, 1, 0]]
    assert cache_changes == [[5, 1461, 1, 0]]
    assert before["caches"][viewer - 1] == after["caches"][viewer - 1]
    assert all(sum(bool(mask & (1 << viewer)) for mask in view["tiles"][4::6]) == 60
               for view in (before, after))
    assert draws and draws[0] == before["crt"] and after["crt"] == 123415477
    return {
        "engine_boundary": {
            "turn": state["turn"], "active_civ": state["active"], "human": state["human"],
            "unit_records_sha256": digest(units), "city_records_sha256": digest(cities),
            "tile_fields_sha256": digest(bytes(state["tiles"])),
            "memory_sha256": digest(bytes(state["memory"])),
        },
        "attacker_slot": 41, "defender_slot": 3, "direction": 7,
        "native_return": result, "attacker_position_after": [42, 38],
        "defender_removed": True, "unit_changes": unit_changes,
        "attacker_allowance_before": allowance_before, "attacker_allowance_after": allowance_after,
        "attacker_spent_after": spent, "attacker_remaining": max(0, allowance_after - spent),
        "treaties_at_observation": treaties_at_observation, "civ_byte_changes": civ_changes,
        "tile_changes": tile_changes, "cache_changes": cache_changes,
        "viewer_explored_tiles": 60, "viewer_cache_unchanged": True,
        "crt_before": before["crt"], "crt_after": after["crt"], "crt_draws": draws,
        "observation_calls": observed, "host_substitutes": hosts, "display_substitutes": display,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn51-civ5-exhaustion.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    state = engine_boundary(
        root, "human::staged_round::tests::installed_turn51_civ5_exhaustion_preserves_60_tiles",
        "TOTENGINE_TURN51_COMBAT_EVIDENCE",
    )
    prepared, result = prepare_round(
        home, binary, prior["source"]["path"], rules,
        lambda original, viewer, city: measure(original, viewer, city, rules, names, state),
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
