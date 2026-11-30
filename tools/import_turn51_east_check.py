#!/usr/bin/env python3
"""Measure civ 2's first eastward order on a reconstructed turn-51 boundary.

Export the local records, tiles, memory and pre-order CRT from schema 22.
Prepare an independent emulator for each case. Compare the supplied state,
the annual refresh, and the annual refresh plus the bounded civ turn start.
Hold the order's CRT constant across controls. The surrounding native round,
other player actions and later choices are outside this probe.
"""
import argparse
import json
import os
from pathlib import Path

from import_event_tail_check import digest
from import_opponent_combat_view_check import CRT, TILES, run_attack
from import_opponent_trade_contact_check import entry
from import_phase_check import read
from import_round_close_check import ENTRY, prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn_start_refresh_check import TURN_START, capture, differences, run_hooked, write_snapshot_state
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules

SLOTS = (3, 10, 34, 35, 41)


def measure(original, viewer, city, rules, names, boundary, case, after_order=None):
    cpu = original.cpu
    width = read(original, 0x6705A0, "<h")
    area = read(original, 0x6705A4, "<h")

    def tile(x, y):
        return TILES + 6 * (y * (width // 2) + x // 2)

    assert entry(original, viewer, city, rules, names)["explored_tiles"] == 59
    write_snapshot_state(original, cpu, tile)
    original.write(0x607648, 51, "<h")
    assert boundary["unit_slots"] == 43
    original.write(0x607666, boundary["unit_slots"], "<h")
    original.write(CRT, boundary["crt"], "<I")
    for slot, raw in zip(SLOTS, boundary["records"], strict=True):
        cpu.mem_write(UNIT_RECORDS + 40 * slot, bytes(raw))
    caches = [read(original, 0x5DEAD0 + 4 * civ, "<I") for civ in range(1, 8)]
    assert boundary["tile_indices"] == [(tile(x, 36) - TILES) // 6 for x in (42, 44)]
    for index, raw, memory in zip(boundary["tile_indices"], boundary["tiles"],
                                  boundary["memory"], strict=True):
        assert 0 <= index < area and len(raw) == 6
        cpu.mem_write(TILES + 6 * index, bytes(raw))
        for cache, value in zip(caches, memory, strict=True):
            original.write(cache + index, value, "<B")

    def mover():
        return bytes(cpu.mem_read(UNIT_RECORDS + 40 * 3, 40))

    initial = mover()
    annual_writes, annual_draws, start_writes, start_draws, start_stop = [], [], [], [], []
    if case != "unrefreshed":
        original.write(0x607655, viewer, "<B")
        annual_writes, annual_draws, _, completed = run_hooked(
            original, cpu, ENTRY, 0xffffffff, area, viewer, stop_on_tiles=False)
        assert completed and differences(initial, mover()) == [[10, 6, 0]]
    original.write(0x607655, 2, "<B")
    if case == "annual and civ turn start":
        start_writes, start_draws, start_stop, completed = run_hooked(
            original, cpu, TURN_START, 2, area, viewer)
        assert not completed and start_stop
    refreshed = mover()
    refresh_crt = read(original, CRT, "<I")
    original.write(CRT, boundary["crt"], "<I")

    before = capture(original, caches, area)
    result, hosts, display, observations = run_attack(original, (3, 1, 3), memory_rects=True)
    after = capture(original, caches, area)
    order_changes = differences(refreshed, mover())
    assert result == 0 and not observations
    assert before["tiles"] == after["tiles"]
    assert before["caches"] == after["caches"]
    assert before["crt"] == after["crt"]
    assert sum(bool(mask & (1 << viewer)) for mask in before["tiles"][4::6]) == 59
    assert list(mover()[:4]) == [42, 0, 36, 0]
    expected = {
        "unrefreshed": ([], [[16, 0, 1]]),
        "annual": ([[10, 6, 0]], [[16, 0, 1]]),
        "annual and civ turn start": ([[6, 64, 0], [10, 6, 0]], [[6, 0, 64], [16, 0, 1]]),
    }
    refresh_changes = differences(initial, refreshed)
    assert (refresh_changes, order_changes) == expected[case]
    if after_order is not None:
        return after_order(original, viewer, caches, area)
    return {
        "case": case,
        "refresh_changes": refresh_changes,
        "annual_writes_on_mover": [write for write in annual_writes if write[1] == 3],
        "annual_draws": annual_draws,
        "turn_start_writes_on_mover": [write for write in start_writes if write[1] == 3],
        "turn_start_draws": start_draws, "turn_start_first_tile_write": start_stop,
        "crt_after_refresh": refresh_crt,
        "move_result": result, "mover_changes": order_changes,
        "position_after": [42, 36], "tile_fields_unchanged": True,
        "caches_unchanged": True, "viewer_explored_tiles": 59,
        "crt_before_order": before["crt"], "crt_after_order": after["crt"],
        "observation_calls": observations, "host_substitutes": hosts, "display_substitutes": display,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn50-civ7-arrival.json").read_text())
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
        root, "human::staged_round::tests::installed_turn50_off_road_arrival_links_stack_and_replays",
        "TOTENGINE_TURN51_EAST_EVIDENCE",
    )
    cases = []
    for case in ("unrefreshed", "annual", "annual and civ turn start"):
        prepared, result = prepare_round(
            home, binary, prior["source"]["path"], rules,
            lambda original, viewer, city: measure(original, viewer, city, rules, names, boundary, case),
        )
        assert prepared["annual_update"] == annual["annual_update"]
        cases.append(result)
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        "engine_boundary": boundary, "cases": cases, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
