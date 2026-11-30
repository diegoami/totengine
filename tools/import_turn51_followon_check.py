#!/usr/bin/env python3
"""Measure two northwest orders after the prepared turn-51 city departure.

Run the previously witnessed slot-26 departure with and without the
preceding Wait and Skip. Install its measured selector result as the
next active unit, then issue Northwest, select again and try the field stack.
This measures the supplied commands in the prepared input context.
"""
import argparse
import json
import os
from pathlib import Path

from import_event_tail_check import digest
from import_first_order_check import NORTHWEST, execute
from import_opponent_combat_view_check import CRT
from import_phase_check import read
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_city_departure_check import departure
from import_turn51_human_check import measure
from import_unit_setup_check import ACTIVE_SLOT, UNIT_RECORDS


def followon(original, player, regions, prior_wait_skip):
    previous = departure(original, player, regions, prior_wait_skip)
    assert previous["selector_result"] == 18
    original.write(ACTIVE_SLOT, previous["selector_result"], "<h")
    crt = read(original, CRT, "<I")
    move = execute(original, player, regions, NORTHWEST, return_address=0x100040)
    assert move["move_arguments"] == [[18, 6, 3]]
    assert move["unit_position_before"] == (51, 9)
    assert move["unit_position_after"] == (50, 8)
    assert move["unit_byte_changes"] == [
        {"slot": 18, "byte": offset, "before": before, "after": after}
        for offset, before, after in [(0, 51, 50), (2, 9, 8), (6, 0, 64), (10, 0, 6), (13, 7, 6)]
    ]
    assert move["tile_byte_changes"] == [(2068, 0, 16), (2071, 0, 1), (2075, 240, 64), (2311, 1, 0)]
    assert move["cache_byte_changes"] == [[4, 345, 0, 1], [4, 385, 1, 0]]
    assert move["observation_arguments"] == [[18, 1]] and move["explored_tiles"] == 60
    selected = original.call(0x56CB3D, 18, 1)
    assert selected == 36 and read(original, CRT, "<I") == crt
    assert bool(read(original, UNIT_RECORDS + 40 * 9 + 7, "<B") & 64) == prior_wait_skip
    original.write(ACTIVE_SLOT, selected, "<h")
    join = execute(original, player, regions, NORTHWEST, return_address=0x100040)
    assert join["move_arguments"] == [[36, 6, 3]]
    assert (join["unit_position_before"], join["unit_position_after"]) == ((53, 9), (52, 8))
    assert join["unit_byte_changes"] == [
        {"slot": slot, "byte": offset, "before": before, "after": after}
        for slot, offset, before, after in [
            (26, 26, 255, 36), (26, 27, 255, 0), (36, 0, 53, 52), (36, 2, 9, 8),
            (36, 6, 0, 64), (36, 10, 0, 6), (36, 13, 0, 6), (36, 28, 255, 26), (36, 29, 255, 0),
        ]
    ]
    assert join["tile_byte_changes"] == [(2317, 3, 2)]
    assert join["cache_byte_changes"] == [[4, 386, 3, 2]]
    assert join["observation_arguments"] == [[36, 1]] and join["explored_tiles"] == 60
    flags_before = [read(original, UNIT_RECORDS + 40 * slot + 7, "<B") for slot in (6, 9, 18, 26, 36)]
    assert original.call(0x56CB3D, 36, 1) == 9
    flags_after = [read(original, UNIT_RECORDS + 40 * slot + 7, "<B") for slot in (6, 9, 18, 26, 36)]
    assert flags_before == [2, 64 if prior_wait_skip else 0, 4, 0, 0]
    assert flags_after == [2, 0, 4, 0, 0]
    assert read(original, CRT, "<I") == crt
    return {
        "prior_wait_and_skip": prior_wait_skip, "active_after_city_departure": 18,
        "move": move, "selector": "0056cb3d", "selector_result": selected,
        "field_stack_join": join, "selector_after_join": 9,
        "ready_order_flag_slots": [6, 9, 18, 26, 36],
        "flags_before_join_selection": flags_before, "flags_after_join_selection": flags_after,
        "crt_unchanged": crt,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    reference = json.loads((root / "docs/evidence/import-turn51-city-departure.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == reference["binary_sha256"]
    for role in ("source", "rules"):
        item = reference[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    state = engine_boundary(
        root, "human::staged_round::tests::installed_turn51_retries_exhaust_and_reach_human_view",
        "TOTENGINE_TURN51_HUMAN_EVIDENCE",
    )
    waits = dict(state["waits"])
    cases = []
    for prior, anchor, actor in [(False, [53, 9], 26), (True, [61, 5], 9)]:
        assert state["focus"][state["anchors"].index(anchor)] == actor
        result = measure(
            home, binary, reference["source"]["path"], state, anchor, actor, waits[actor],
            after_handoff=lambda original, player, regions: followon(
                original, player, regions, prior),
        )
        cases.append({"anchor": anchor, **result})
    report = {
        "schema": 1, **{key: reference[key] for key in ("binary_sha256", "source", "rules")},
        "cases": cases, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
