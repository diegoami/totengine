#!/usr/bin/env python3
"""Measure turn-52 focus, Wait and Skip with the supplied schema-35 field stack.

Run the native selector at each map anchor. For two separate prepared input
callbacks, supply the selected slot as active and set the display mode.
The native turn scheduler and live input handoff are outside this probe.
"""
import argparse
import json
import os
from collections import Counter
from pathlib import Path

from import_event_tail_check import digest
from import_first_order_check import execute
from import_phase_check import CIV, STRIDE, read
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ7_stack_check import boundary_hashes, install_civ7_boundary
from import_turn_start_refresh_check import capture
from import_unit_setup_check import ACTIVE_SLOT, UNIT_RECORDS
from totctl import parse_rules


FOLLOW_UP_SCOPE = """Measure slot 36's first input after either turn-52 slot-26 input.

Use the supplied turn-52 schema-36 boundaries after Wait and Skip.
Select slot 36, set it active and supply the Moving Units display mode.
Run separate prepared Wait and Skip callbacks for each boundary.
The native turn scheduler and live input handoff are outside this probe.
""".strip()


def measure(original, viewer, city_region, rules, names, state, key, *, follow_up=False):
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=4, turn=52)
    original.write(ACTIVE_SLOT, -1, "<h")
    before = capture(original, caches, area)

    def select(x, y):
        original.write(0x5F46FC, x, "<h")
        original.write(0x5F46F8, y, "<h")
        return original.call(0x56CB3D, 0xffffffff, 1)

    if key is None:
        assert select(53, 9) == 26
        width, height = (read(original, at, "<h") for at in (0x6705A0, 0x6705A2))
        raster = 0xcbf29ce484222325
        counts = Counter()
        for y in range(height):
            for x in range(y % 2, width, 2):
                slot = select(x, y)
                counts[slot] += 1
                raster = ((raster ^ slot) * 0x100000001b3) & 0xffffffffffffffff
        assert (width, height, raster) == (80, 50, 0xe25712065c3cbbaa)
        assert counts == {6: 880, 9: 49, 18: 962, 26: 109}
        assert before == capture(original, caches, area)
        assert bytes(original.cpu.mem_read(UNIT_RECORDS, len(units))) == units
        return {"anchor": [53, 9], "selected": 26, "width": width, "height": height,
                "raster_fnv64": f"{raster:016x}", "slot_counts": dict(sorted(counts.items()))}

    selected = select(53, 9)
    assert selected == (36 if follow_up else 26)
    original.write(ACTIVE_SLOT, selected, "<h")
    original.write(0x67A6E8, 1, "<I")
    regions = [(CIV, STRIDE * 8), (UNIT_RECORDS, len(units)), (city_region[0], len(cities))]
    result = execute(original, viewer, regions, key, return_address=0x100040)
    next_slot = original.call(0x56CB3D, selected, 1)
    assert next_slot == (18 if follow_up else 36) and result["explored_tiles"] == 60
    assert before == capture(original, caches, area)
    assert result["before"]["active_slot"] == selected
    if key == ord("w"):
        assert result["after"]["active_slot"] == next_slot
        assert result["observation_arguments"] == [[next_slot, 1]]
        expected = [(7, 0, 64)]
    else:
        assert result["after"]["active_slot"] == selected
        assert result["observation_arguments"] == [[selected, 1]]
        expected = [(10, 0, 3), (13, 6, 255)]
    assert result["unit_byte_changes"] == [
        {"slot": selected, "byte": offset, "before": old, "after": new}
        for offset, old, new in expected
    ]
    return {"selected_after_callback": next_slot, **result}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--follow-up", action="store_true")
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn52-round-close.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    if args.follow_up:
        boundary = engine_boundary(
            root, "human::staged_round::tests::installed_turn52_field_stack_focus_wait_and_skip",
            "TOTENGINE_TURN52_SLOT36_EVIDENCE",
        )
        report = {"schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")}}
        for prefix, state in boundary.items():
            raw = state["units"][26]
            expected = (64, 0, 6) if prefix == "after_wait" else (0, 3, 255)
            assert (raw[7], raw[10], raw[13]) == expected
            cases = {"engine_boundary": boundary_hashes(
                state, b"".join(map(bytes, state["units"])), b"".join(map(bytes, state["cities"])))}
            for case, key in (("wait", ord("w")), ("skip", ord(" "))):
                prepared, cases[case] = prepare_round(
                    home, binary, prior["source"]["path"], rules,
                    lambda original, viewer, city: measure(
                        original, viewer, city, rules, names, state, key, follow_up=True),
                )
                assert prepared["annual_update"] == annual["annual_update"]
            report[prefix] = cases
        report["scope"] = FOLLOW_UP_SCOPE
    else:
        state = engine_boundary(
            root, "human::staged_round::tests::installed_turn52_round_close_refreshes_saved_movement",
            "TOTENGINE_TURN52_HUMAN_EVIDENCE",
        )
        cases = {}
        for case, key in (("focus", None), ("wait", ord("w")), ("skip", ord(" "))):
            prepared, cases[case] = prepare_round(
                home, binary, prior["source"]["path"], rules,
                lambda original, viewer, city: measure(original, viewer, city, rules, names, state, key),
            )
            assert prepared["annual_update"] == annual["annual_update"]
        report = {
            "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
            "engine_boundary": boundary_hashes(state, b"".join(map(bytes, state["units"])),
                                                b"".join(map(bytes, state["cities"]))),
            **cases, "scope": __doc__.strip(),
        }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
