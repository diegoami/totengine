#!/usr/bin/env python3
"""Compare the prepared turn-51 selector, input poll and first Wait.

Supply schema-24 unit and city records, tile fields, remembered improvements,
research fields and CRT to an isolated native input preparation. Test explicit
map anchors. Only observed selection and input results are published. The input
export is private and the surrounding native turns and city pass are outside
this comparison.
"""
import argparse
import json
import os
from pathlib import Path

from import_event_tail_check import digest
from import_first_order_check import execute
from import_input_handoff_check import measure_handoff
from import_opponent_combat_view_check import CRT, TILES
from import_phase_check import CIV, FRAME, STRIDE, frame, read
from import_turn50_civ5_pair_check import engine_boundary
from import_unit_setup_check import ACTIVE_SLOT, UNIT_RECORDS, prepare


def measure(home, binary, path, state, anchor, expected, expected_wait, *,
            after_handoff=None, after_wait=None):
    original, player, _, original_regions, _ = prepare(home, binary, path, exhaust=False)
    assert player == state["human"] == 4
    cpu = original.cpu
    width = read(original, 0x6705A0, "<h")
    height = read(original, 0x6705A2, "<h")
    area = width * height // 2
    assert len(state["tiles"]) == 6 * area and len(state["memory"]) == 7 * area
    cpu.mem_write(TILES, bytes(state["tiles"]))
    memory = bytes(state["memory"])
    for civ in range(1, 8):
        pointer = read(original, 0x5DEAD0 + 4 * civ, "<I")
        cpu.mem_write(pointer, memory[(civ - 1) * area:civ * area])
    units = b"".join(map(bytes, state["units"]))
    cities = b"".join(map(bytes, state["cities"]))
    city_address = original_regions[2][0]
    cpu.mem_write(UNIT_RECORDS, units)
    cpu.mem_write(city_address, cities)
    for address, value, fmt in (
        (0x607648, state["turn"], "<h"),
        (0x607666, len(state["units"]), "<h"),
        (0x607668, len(state["cities"]), "<h"),
        (CRT, state["crt"], "<I"),
        (0x607655, player, "<B"),
        (ACTIVE_SLOT, -1, "<h"),
    ):
        original.write(address, value, fmt)

    civ_row = CIV + STRIDE * player
    target, progress = state["research"]
    original.write(civ_row + 29, state["government"], "<B")
    original.write(civ_row + 18, target, "<h")
    original.write(civ_row + 16, progress, "<h")
    for address, value in zip((0x5F46FC, 0x5F46F8), anchor, strict=True):
        original.write(address, value, "<h")
    selected = original.call(0x56CB3D, 0xffffffff, 1)
    assert selected == expected
    assert read(original, ACTIVE_SLOT, "<h") == -1

    frame(original)
    original.write(FRAME - 0x6AC, player, "<I")
    regions = [original_regions[0], (UNIT_RECORDS, len(units)), (city_address, len(cities))]
    handoff = measure_handoff(original, player, regions, observation=True,
                              entry=0x474BC8, extra_calls=(0x570169,))
    poll = handoff["observation_to_input"]["first_poll"]
    assert handoff["active_slot"] == poll["active_slot"] == selected
    assert (poll["research_target"], poll["research_progress"]) == (target, progress)
    assert handoff["explored_tiles_before"] == handoff["explored_tiles_after"] == 59
    assert not any(handoff[key] for key in (
        "tile_bytes_changed", "human_memory_bytes_changed",
        "unit_masks_changed", "city_knowledge_records_changed",
    ))
    assert read(original, CRT, "<I") == state["crt"]
    if after_handoff is not None:
        return after_handoff(original, player, regions)

    wait = execute(original, player, regions, ord("w"), return_address=0x100040)
    next_slot = wait["after"]["active_slot"]
    assert wait["before"]["active_slot"] == selected
    assert next_slot == {6: 9, 9: 6, 18: 26, 26: 36}[selected]
    assert expected_wait == -1
    assert wait["unit_byte_changes"] == [{
        "slot": selected, "byte": 7, "before": state["units"][selected][7],
        "after": state["units"][selected][7] | 64,
    }]
    assert wait["tile_byte_changes"] == wait["cache_byte_changes"] == []
    assert wait["observation_arguments"] == [[next_slot, 1]]
    assert wait["explored_tiles"] == 59 and read(original, CRT, "<I") == state["crt"]
    if after_wait is not None:
        return after_wait(original, player, regions, wait)
    return {
        "anchor": anchor, "selector": "0056cb3d", "selected": selected,
        "engine_selected": expected,
        "engine_wait_accepted": expected_wait >= 0,
        "engine_wait_next": expected_wait if expected_wait >= 0 else None,
        "engine_wait_blocker": "next-unit observation" if selected == 26 else "unrelated city stack",
        "handoff": handoff, "wait": wait,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    reference = json.loads((root / "docs/evidence/import-turn51-retries.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == reference["binary_sha256"]
    for key in ("source", "rules"):
        item = reference[key]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]

    state = engine_boundary(
        root, "human::staged_round::tests::installed_turn51_retries_exhaust_and_reach_human_view",
        "TOTENGINE_TURN51_HUMAN_EVIDENCE",
    )
    assert state["turn"] == 51 and state["research"] == [1, 4]
    assert state["own"] == [[6, 3], [9, 3], [18, 3], [26, 3], [36, 3]]
    waits = dict(state["waits"])
    results = [
        measure(home, binary, reference["source"]["path"], state, anchor, selected, waits[selected])
        for anchor, selected in zip(state["anchors"], state["focus"], strict=True)
    ]
    report = {
        "schema": 1, **{key: reference[key] for key in ("binary_sha256", "source", "rules")},
        "engine_boundary": {key: state[key] for key in ("turn", "human", "government", "research", "crt", "own")},
        "cases": results,
        "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
