#!/usr/bin/env python3
"""Measure Wait and Skip at the turn-53 field stack.

Supply the schema-44 human-entry projection. Run the four two-order
sequences on native slots 26 and 36 using the prepared character callback.
For Space, run the separate selector because the callback leaves the spent
actor active. The native input dispatcher and surrounding turn are outside
this probe.
"""
import argparse
import json
import os
from itertools import product
from pathlib import Path

from import_event_tail_check import digest
from import_first_order_check import execute
from import_phase_check import CIV, STRIDE
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ7_stack_check import install_civ7_boundary
from import_turn53_opening_check import boundary_identity
from import_turn_start_refresh_check import capture
from import_unit_setup_check import ACTIVE_SLOT, UNIT_RECORDS
from totctl import parse_rules


def measure(original, viewer, city_region, rules, names, state, orders, *, turn=53):
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=4, turn=turn)
    original.write(ACTIVE_SLOT, -1, "<h")
    original.write(0x5F46FC, 52, "<h")
    original.write(0x5F46F8, 8, "<h")
    assert original.call(0x56CB3D, 0xffffffff, 1) == 26
    regions = [(CIV, STRIDE * 8), (UNIT_RECORDS, len(units)), (city_region[0], len(cities))]
    before = capture(original, caches, area)
    expected_units = bytearray(units)
    outcomes = []
    for order, actor, following in zip(orders, (26, 36), (36, 18), strict=True):
        original.write(ACTIVE_SLOT, actor, "<h")
        original.write(0x67A6E8, 1, "<I")
        wait = order == "wait"
        result = execute(original, viewer, regions, ord("w" if wait else " "),
                         return_address=0x100040)
        if wait:
            assert result["after"]["active_slot"] == following
            selected = following
            offset, value = 7, 64
        else:
            assert result["after"]["active_slot"] == actor
            selected = original.call(0x56CB3D, actor, 1)
            offset, value = 10, 3
        assert selected == following
        assert result["before"]["active_slot"] == actor
        assert result["observation_arguments"] == [[following if wait else actor, 1]]
        assert result["unit_byte_changes"] == [
            {"slot": actor, "byte": offset, "before": 0, "after": value}]
        assert result["explored_tiles"] == 60
        expected_units[40 * actor + offset] = value
        assert bytes(original.cpu.mem_read(UNIT_RECORDS, len(units))) == expected_units
        assert before == capture(original, caches, area)
        outcomes.append({"order": order, "selected_after_callback_or_selector": selected, **result})
    return outcomes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn53-opening.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    replay = engine_boundary(
        root, "human::staged_round::tests::installed_turn53_annual_refresh_and_opening_focus",
        "TOTENGINE_TURN53_OPENING_EVIDENCE",
    )
    state = replay["human"]
    identity = boundary_identity(state)
    assert identity == prior["focus"]["engine_boundary"]
    cases = {}
    for orders in product(("wait", "skip"), repeat=2):
        prepared, cases["_".join(orders)] = prepare_round(
            home, binary, prior["source"]["path"], rules,
            lambda original, viewer, city: measure(original, viewer, city, rules, names, state, orders),
        )
        assert prepared["annual_update"] == annual["annual_update"]
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        "engine_boundary": identity, "cases": cases, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
