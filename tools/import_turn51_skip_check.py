#!/usr/bin/env python3
"""Measure turn-51 Skip before and after the first checked Wait.

Use the prepared input handoff at anchor (61,5). In one case issue Skip
immediately and in the other issue the witnessed first Wait before Skip.
Execute the native selector from the exhausted slot separately after the
Skip callback. The surrounding native turn and Windows input are outside
this measurement.
"""
import argparse
import json
import os
from pathlib import Path

from import_event_tail_check import digest
from import_first_order_check import execute
from import_opponent_combat_view_check import CRT
from import_phase_check import read
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_human_check import measure
from import_unit_setup_check import ACTIVE_SLOT, UNIT_RECORDS


def skip(original, player, regions, after_wait):
    if after_wait:
        wait = execute(original, player, regions, ord("w"), return_address=0x100040)
        assert (wait["before"]["active_slot"], wait["after"]["active_slot"]) == (9, 6)
        assert wait["tile_byte_changes"] == wait["cache_byte_changes"] == []
    actor, next_slot, direction = (6, 26, 1) if after_wait else (9, 6, 7)
    before_crt = read(original, CRT, "<I")
    result = execute(original, player, regions, ord(" "), return_address=0x100040)
    assert result["before"]["active_slot"] == result["after"]["active_slot"] == actor
    assert result["unit_position_before"] == result["unit_position_after"]
    assert result["unit_byte_changes"] == [
        {"slot": actor, "byte": 10, "before": 0, "after": 3},
        {"slot": actor, "byte": 13, "before": direction, "after": 255},
    ]
    assert result["observation_arguments"] == [[actor, 1]]
    assert result["explored_tiles"] == 59
    assert result["tile_byte_changes"] == result["cache_byte_changes"] == []
    selected = original.call(0x56CB3D, actor, 1)
    assert selected == next_slot and read(original, ACTIVE_SLOT, "<h") == actor
    assert read(original, CRT, "<I") == before_crt
    assert bool(read(original, UNIT_RECORDS + 40 * 9 + 7, "<B") & 64) == after_wait
    return {
        "prior_wait": after_wait, "skip": result,
        "selector": "0056cb3d", "selector_result": selected,
        "slot_9_still_deferred": after_wait, "crt_unchanged": before_crt,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    reference = json.loads((root / "docs/evidence/import-turn51-human.json").read_text())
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
    anchor = [61, 5]
    assert state["focus"][state["anchors"].index(anchor)] == 9
    cases = [
        measure(
            home, binary, reference["source"]["path"], state, anchor, 9, dict(state["waits"])[9],
            after_handoff=lambda original, player, regions: skip(original, player, regions, prior),
        )
        for prior in (False, True)
    ]
    report = {
        "schema": 1, **{key: reference[key] for key in ("binary_sha256", "source", "rules")},
        "anchor": anchor, "cases": cases, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
