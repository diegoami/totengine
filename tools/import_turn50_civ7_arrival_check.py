#!/usr/bin/env python3
"""Measure civ 7's later stack arrival from the checked turn-50 continuation.

Replay the two witnessed slot-33 orders, then align slot 42 and its origin
tile with the local engine export. Require the native resident, destination
tile and local destination memories to match the export before executing the
westward move. The prepared context omits the intervening slot-40 order and
the rest of the native turn sequence.
"""
import argparse
import json
import os
from pathlib import Path

from import_event_tail_check import digest
from import_opponent_combat_view_check import TILES, run_attack
from import_phase_check import read
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn50_civ7_road_check import measure
from import_turn_start_refresh_check import capture, differences
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules


def arrival(original, viewer, caches, area, boundary):
    cpu = original.cpu
    width = read(original, 0x6705A0, "<h")
    origin, dest = boundary["tile_indices"]
    assert (origin, dest) == (43 * (width // 2) + 15 // 2, 43 * (width // 2) + 13 // 2)
    assert 0 <= dest < origin < area

    def record(slot):
        return bytes(cpu.mem_read(UNIT_RECORDS + 40 * slot, 40))

    resident, mover = boundary["records"]
    prepared = capture(original, caches, area)
    assert prepared["crt"] == boundary["crt"]
    assert record(33) == bytes(resident)
    assert prepared["tiles"][6 * dest:6 * dest + 6] == bytes(boundary["tiles"][1])
    assert [cache[dest] for cache in prepared["caches"]] == boundary["memory"][1]
    prepared_slots = read(original, 0x607666, "<h")
    assert prepared_slots == 39 and boundary["unit_slots"] == 43
    # Extend the count only to include the exported mover. The additional
    # intervening slots in the engine roster are outside this local probe.
    original.write(0x607666, boundary["unit_slots"], "<h")
    cpu.mem_write(UNIT_RECORDS + 40 * 42, bytes(mover))
    cpu.mem_write(TILES + 6 * origin, bytes(boundary["tiles"][0]))
    for cache, value in zip(caches, boundary["memory"][0], strict=True):
        original.write(cache + origin, value, "<B")

    before = capture(original, caches, area)
    result, hosts, display, observations = run_attack(original, (42, 5, 3), memory_rects=True)
    after = capture(original, caches, area)
    mover_changes = differences(mover, record(42))
    resident_changes = differences(resident, record(33))
    tile_changes = differences(before["tiles"], after["tiles"])
    cache_changes = [[seat, *change] for seat, (old, new) in enumerate(
        zip(before["caches"], after["caches"], strict=True), 1)
        for change in differences(old, new)]
    viewer_tiles = [sum(bool(mask & (1 << viewer)) for mask in data["tiles"][4::6])
                    for data in (before, after)]
    assert result == 1 and observations == [[42, 1]]
    assert mover_changes == [[0, 15, 13], [10, 0, 3], [13, 0, 5], [28, 255, 33], [29, 255, 0]]
    assert resident_changes == [[26, 255, 42], [27, 255, 0]]
    assert tile_changes == [[10363, 1, 0]]
    assert cache_changes == [[7, 1727, 1, 0]]
    assert before["crt"] == after["crt"] == 0xA2731C3C
    assert viewer_tiles == [59, 59]
    assert before["caches"][viewer - 1] == after["caches"][viewer - 1]
    return {
        "native_prepared_unit_slots": prepared_slots,
        "move_result": result, "observation_calls": observations,
        "mover_changes": mover_changes, "resident_changes": resident_changes,
        "tile_changes": tile_changes, "cache_changes": cache_changes,
        "viewer_explored_tiles": viewer_tiles,
        "viewer_cache_unchanged": True, "crt_after": after["crt"],
        "host_substitutes": hosts, "display_substitutes": display,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    road = json.loads((evidence / "import-turn50-civ7-road.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == road["binary_sha256"] == annual["binary_sha256"]
    for role in ["source", "rules", "city_names"]:
        item = road[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / road["rules"]["path"])
    names = (home / road["city_names"]["path"]).read_bytes().splitlines()
    boundary = engine_boundary(
        root, "human::staged_round::tests::installed_turn50_road_attempt_exhausts_in_place_and_replays",
        "TOTENGINE_TURN50_ARRIVAL_EVIDENCE",
    )

    def measure_arrival(original, viewer, city_region):
        return measure(
            original, viewer, city_region, rules, names, road["engine_boundary"],
            after_steps=lambda original, viewer, caches, area: arrival(
                original, viewer, caches, area, boundary),
        )

    prepared, result = prepare_round(home, binary, road["source"]["path"], rules, measure_arrival)
    assert prepared["annual_update"] == annual["annual_update"]
    report = {
        "schema": 1, **{key: road[key] for key in ["binary_sha256", "source", "rules", "city_names"]},
        "engine_boundary": boundary, "native_move": result, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
