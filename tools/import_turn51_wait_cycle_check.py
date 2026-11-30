#!/usr/bin/env python3
"""Measure the prepared turn-51 Wait sequence from anchor (61,5).

Use the first-Wait probe's private engine export and native input handoff.
Issue further Wait inputs from the successive native selections until the
selection and complete captured records repeat. This measures one supplied
anchor and command sequence in the prepared state.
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

READY = [6, 9, 18, 26, 36]
# First Wait is returned by the shared handoff. The recurrence is between
# steps 5 and 13, through two resets of the deferred flags.
EXPECTED = [
    (9, 6, [9]), (6, 26, [6, 9]), (26, 36, [6, 9, 26]),
    (36, 18, [6, 9, 26, 36]), (18, 26, [18]), (26, 36, [18, 26]),
    (36, 9, [18, 26, 36]), (9, 6, [9, 18, 26, 36]), (6, 9, [6]),
    (9, 26, [6, 9]), (26, 36, [6, 9, 26]), (36, 18, [6, 9, 26, 36]),
    (18, 26, [18]),
]


def trace_cycle(original, player, regions, first):
    crt = read(original, CRT, "<I")
    cases = []
    snapshots = {}
    for number, (actor, next_slot, deferred) in enumerate(EXPECTED, 1):
        wait = first if number == 1 else execute(
            original, player, regions, ord("w"), return_address=0x100040)
        assert wait["before"]["active_slot"] == actor
        assert read(original, ACTIVE_SLOT, "<h") == wait["after"]["active_slot"] == next_slot
        assert [slot for slot in READY
                if read(original, UNIT_RECORDS + 40 * slot + 7, "<B") & 64] == deferred
        assert wait["tile_byte_changes"] == wait["cache_byte_changes"] == []
        assert wait["explored_tiles"] == 59 and read(original, CRT, "<I") == crt
        assert wait["observation_arguments"] == [[next_slot, 1]]
        assert all(delta["slot"] in READY and delta["byte"] == 7
                   and delta["before"] ^ delta["after"] == 64
                   for delta in wait["unit_byte_changes"])
        if number in (5, 13):
            snapshots[number] = tuple(
                bytes(original.cpu.mem_read(address, length)) for address, length in regions
            )
        cases.append({
            "wait": number, "actor": actor, "next": next_slot, "deferred_after": deferred,
            "unit_byte_changes": wait["unit_byte_changes"],
            "observation_arguments": wait["observation_arguments"],
            "presentation_substitutes": wait["presentation_substitutes"],
            "host_substitutes": wait["host_substitutes"],
        })
    assert snapshots[5] == snapshots[13]
    return {
        "cases": cases,
        "repeated_captured_state": [5, 13],
        "explored_tiles": 59,
        "tile_and_cache_bytes_unchanged": True,
        "crt_unchanged": crt,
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
    result = measure(
        home, binary, reference["source"]["path"], state, anchor, 9, dict(state["waits"])[9],
        after_wait=trace_cycle,
    )
    report = {
        "schema": 1, **{key: reference[key] for key in ("binary_sha256", "source", "rules")},
        "anchor": anchor, **result, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
