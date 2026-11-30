#!/usr/bin/env python3
"""Measure the turn-51 northwest city departure on two prepared input routes.

Select slot 26 directly from anchor (53,9), or reach it from (61,5)
through the verified Wait and Skip. In the second case install the
separately measured selector return as the active slot. Execute the
native movement callback and then call the selector from the exhausted
unit. The complete native turn and Windows input remain outside the probe.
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
from import_turn51_human_check import measure
from import_turn51_skip_check import skip
from import_unit_setup_check import ACTIVE_SLOT, UNIT_RECORDS


def departure(original, player, regions, after_wait_skip):
    prior = None
    if after_wait_skip:
        prior = skip(original, player, regions, True)
        assert prior["selector_result"] == 26
        original.write(ACTIVE_SLOT, prior["selector_result"], "<h")
    assert read(original, ACTIVE_SLOT, "<h") == 26
    crt = read(original, CRT, "<I")
    order = execute(original, player, regions, NORTHWEST, return_address=0x100040)
    assert order["move_arguments"] == [[26, 6, 3]]
    assert order["unit_position_before"] == (53, 9)
    assert order["unit_position_after"] == (52, 8)
    assert order["unit_byte_changes"] == [
        {"slot": slot, "byte": offset, "before": old, "after": new}
        for slot, offset, old, new in [
            (26, 0, 53, 52), (26, 2, 9, 8), (26, 6, 0, 64), (26, 10, 0, 6),
            (26, 13, 5, 6), (26, 26, 36, 255), (26, 27, 0, 255),
            (36, 28, 26, 255), (36, 29, 0, 255),
        ]
    ]
    assert order["tile_byte_changes"] == [(2077, 0, 1), (2081, 240, 64)]
    assert order["cache_byte_changes"] == [[4, 346, 0, 1]]
    assert order["observation_arguments"] == [[26, 1]] and order["explored_tiles"] == 59
    selected = original.call(0x56CB3D, 26, 1)
    assert selected == 18
    assert bool(read(original, UNIT_RECORDS + 40 * 9 + 7, "<B") & 64) == after_wait_skip
    assert read(original, CRT, "<I") == crt
    return {
        "prior_wait_and_skip": prior, "move": order,
        "selector": "0056cb3d", "selector_result": selected, "crt_unchanged": crt,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    reference = json.loads((root / "docs/evidence/import-turn51-skip.json").read_text())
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
            after_handoff=lambda original, player, regions: departure(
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
