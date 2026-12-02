#!/usr/bin/env python3
"""Measure turn-53 slot 18 after the field-stack units have acted.

Use the four schema-45 checkpoint projections after slots 26 and 36
have each used Wait or Skip. Run both prepared input callbacks for slot 18.
Space leaves the spent actor active, so its selector is measured separately.
"""
import argparse
import json
import os
from concurrent.futures import ProcessPoolExecutor
from functools import partial
from itertools import product
from multiprocessing import get_context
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


def measure(original, viewer, city_region, rules, names, state, order, actor, following, anchor, status):
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=4, turn=53)
    original.write(ACTIVE_SLOT, -1, "<h")
    original.write(0x5F46FC, anchor[0], "<h")
    original.write(0x5F46F8, anchor[1], "<h")
    assert original.call(0x56CB3D, 0xffffffff, 1) == actor
    original.write(ACTIVE_SLOT, actor, "<h")
    original.write(0x67A6E8, 1, "<I")
    regions = [(CIV, STRIDE * 8), (UNIT_RECORDS, len(units)), (city_region[0], len(cities))]
    before = capture(original, caches, area)
    wait = order == "wait"
    result = execute(original, viewer, regions, ord("w" if wait else " "),
                     return_address=0x100040)
    if wait:
        selected = result["after"]["active_slot"]
        offset, old, value = 7, status, status | 64
    else:
        assert result["after"]["active_slot"] == actor
        selected = original.call(0x56CB3D, actor, 1)
        offset, old, value = 10, 0, 3
    assert selected == following
    assert result["before"]["active_slot"] == actor
    assert result["observation_arguments"] == [[following if wait else actor, 1]]
    assert result["unit_byte_changes"] == [
        {"slot": actor, "byte": offset, "before": old, "after": value}]
    assert result["explored_tiles"] == 60
    expected_units = bytearray(units)
    expected_units[40 * actor + offset] = value
    assert bytes(original.cpu.mem_read(UNIT_RECORDS, len(units))) == expected_units
    assert before == capture(original, caches, area)
    return {"selected_after_callback_or_selector": selected, **result}


def measure_case(case, *, home, binary, path, rules, names, context, annual):
    prefix, state, order = case
    prepared, result = prepare_round(
        home, binary, path, rules,
        lambda original, viewer, city: measure(
            original, viewer, city, rules, names, state, order, *context),
    )
    assert prepared["annual_update"] == annual
    return prefix, order, result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--slot9", action="store_true", help="Measure the next input after slot 18")
    parser.add_argument("--jobs", type=int, choices=range(1, 9), default=4)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn53-field-input.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    if args.slot9:
        test = "installed_turn53_slot18_wait_and_skip"
        export = "TOTENGINE_TURN53_SLOT9_EVIDENCE"
        prefix_actors = (26, 36, 18)
        context = (9, 6, (61, 5), 0)
        scope = ("Measure Wait and Skip for slot 9 in all eight prepared schema-46 "
                 "projections after slots 26, 36 and 18. Space leaves slot 9 active "
                 "until the measured selector call.")
    else:
        test = "installed_turn53_field_stack_wait_and_skip"
        export = "TOTENGINE_TURN53_SLOT18_EVIDENCE"
        prefix_actors = (26, 36)
        context = (18, 9, (50, 8), 4)
        scope = __doc__.strip()
    endpoints = engine_boundary(root, f"human::staged_round::tests::{test}", export)
    cases = {}
    work = []
    for previous in product(("wait", "skip"), repeat=len(prefix_actors)):
        prefix = "_".join(previous)
        state = endpoints[prefix]
        for actor, order in zip(prefix_actors, previous, strict=True):
            raw = state["units"][actor]
            status = 4 if actor == 18 else 0
            assert (raw[7], raw[10], raw[13]) == (
                (status | 64, 0, 255) if order == "wait" else (status, 3, 255))
        cases[prefix] = {"engine_boundary": boundary_identity(state)}
        work.extend((prefix, state, order) for order in ("wait", "skip"))
    run = partial(measure_case, home=home, binary=binary, path=prior["source"]["path"],
                  rules=rules, names=names, context=context, annual=annual["annual_update"])
    with ProcessPoolExecutor(max_workers=args.jobs, mp_context=get_context("spawn")) as pool:
        for prefix, order, result in pool.map(run, work):
            cases[prefix][order] = result
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        "cases": cases, "scope": scope,
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
