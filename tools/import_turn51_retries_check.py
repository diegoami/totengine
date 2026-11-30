#!/usr/bin/env python3
"""Measure repeated eastward orders after the first turn-51 refusal.

Replay the verified annual refresh, bounded civ turn start and first refusal.
Check that the five local records, two tiles, memory and CRT agree with the
engine before the next attempt. Supplying repeated native orders isolates
the refusal counter. It does not replay the intervening AI orders or claim
that native AI would choose the same retries.
"""
import argparse
import json
import os
from pathlib import Path

from import_event_tail_check import digest
from import_opponent_combat_view_check import run_attack
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_east_check import SLOTS, measure
from import_turn_start_refresh_check import capture, differences
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules


def retries(original, viewer, caches, area, boundary):
    cpu = original.cpu

    def record(slot):
        return bytes(cpu.mem_read(UNIT_RECORDS + 40 * slot, 40))

    before_retry = capture(original, caches, area)
    assert list(boundary["tile_indices"]) == [1461, 1462]
    assert boundary["crt"] == before_retry["crt"]
    assert [list(record(slot)) for slot in SLOTS] == boundary["records"]
    for index, raw, memory in zip(boundary["tile_indices"], boundary["tiles"],
                                  boundary["memory"], strict=True):
        assert before_retry["tiles"][6 * index:6 * index + 6] == bytes(raw)
        assert [cache[index] for cache in before_retry["caches"]] == memory

    attempts = []
    for number in range(2, 23):
        before = record(3)
        outcome, hosts, display, observations = run_attack(original, (3, 1, 3), memory_rects=True)
        after = record(3)
        state = capture(original, caches, area)
        assert state == before_retry
        assert outcome == 0 and not observations and not display
        assert after[:4] == bytes([42, 0, 36, 0]) and after[6] == 64
        changes = differences(before, after)
        if number == 20:
            assert changes == [[10, 0, 6], [16, 19, 0]]
        else:
            assert changes == [[16, (number - 1) % 20, number % 20]]
        attempts.append({
            "attempt": number, "return": outcome, "mover_changes": changes,
            "spent_after": after[10], "counter_after": after[16],
            "host_substitutes": hosts,
        })
    assert sum(bool(mask & (1 << viewer)) for mask in before_retry["tiles"][4::6]) == 59
    return {
        "attempts": attempts,
        "position_after": [42, 36],
        "viewer_explored_tiles": 59,
        "tile_fields_unchanged": True, "caches_unchanged": True,
        "observation_calls": [], "crt": before_retry["crt"],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    east = json.loads((evidence / "import-turn51-east.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == east["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = east[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / east["rules"]["path"])
    names = (home / east["city_names"]["path"]).read_bytes().splitlines()
    boundary = engine_boundary(
        root, "human::staged_round::tests::installed_turn51_refresh_and_first_refusal_preserve_saved_view",
        "TOTENGINE_TURN51_RETRY_EVIDENCE",
    )

    def retry_after_first(original, viewer, city):
        return measure(
            original, viewer, city, rules, names, east["engine_boundary"], "annual and civ turn start",
            after_order=lambda original, viewer, caches, area: retries(
                original, viewer, caches, area, boundary),
        )

    prepared, result = prepare_round(home, binary, east["source"]["path"], rules, retry_after_first)
    assert prepared["annual_update"] == annual["annual_update"]
    report = {
        "schema": 1, **{key: east[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        "engine_retry_boundary": boundary, **result, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
