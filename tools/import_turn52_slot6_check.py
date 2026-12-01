#!/usr/bin/env python3
"""Measure the last initially ready unit's Wait and Skip on turn 52.

Supply 16 actual schema-39 engine states after the four preceding human
inputs. Execute separate prepared native callbacks with slot 6 active.
For Skip, record the subsequent selection separately from the input. Two
Skip controls replace slot 6's initial direction with 1.
Native scheduling and the live input handoff are outside this probe.
"""
import argparse
import json
import os
from concurrent.futures import ProcessPoolExecutor
from copy import deepcopy
from functools import partial
from itertools import product
from multiprocessing import get_context
from pathlib import Path

from import_event_tail_check import digest
from import_first_order_check import execute
from import_phase_check import CIV, STRIDE
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn51_civ7_stack_check import boundary_hashes, install_civ7_boundary
from import_turn52_round_close_check import unit_changes
from import_turn_start_refresh_check import capture
from import_unit_setup_check import ACTIVE_SLOT, UNIT_RECORDS
from totctl import parse_rules


def measure(original, viewer, city_region, rules, names, state, action):
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=4, turn=52)
    original.write(ACTIVE_SLOT, -1, "<h")
    original.write(0x5F46FC, 61, "<h")
    original.write(0x5F46F8, 5, "<h")
    assert original.call(0x56CB3D, 0xffffffff, 1) == 6
    assert bytes(original.cpu.mem_read(UNIT_RECORDS, len(units))) == units
    original.write(ACTIVE_SLOT, 6, "<h")
    original.write(0x67A6E8, 1, "<I")
    regions = [(CIV, STRIDE * 8), (UNIT_RECORDS, len(units)), (city_region[0], len(cities))]
    before = capture(original, caches, area)
    result = execute(original, viewer, regions, ord("w" if action == "wait" else " "),
                     return_address=0x100040)
    after_callback = bytes(original.cpu.mem_read(UNIT_RECORDS, len(units)))
    if action == "wait":
        next_slot = result["after"]["active_slot"]
    else:
        assert result["after"]["active_slot"] == 6
        next_slot = original.call(0x56CB3D, 6, 1)
    after_selection = bytes(original.cpu.mem_read(UNIT_RECORDS, len(units)))
    assert result["explored_tiles"] == 60 and before == capture(original, caches, area)
    return {
        "focus": next_slot,
        "callback": unit_changes(units, after_callback),
        "selector": unit_changes(after_callback, after_selection),
        "observations": result["observation_arguments"],
    }


def run_case(case, *, home, binary, path, rules, names, annual):
    prefix, state, action = case
    if action == "skip_direction_1":
        state = deepcopy(state)
        state["units"][6][13] = 1
    prepared, result = prepare_round(
        home, binary, path, rules,
        lambda original, viewer, city: measure(original, viewer, city, rules, names, state, action),
    )
    assert prepared["annual_update"] == annual
    deferred = [slot for slot, order in zip((26, 36, 18, 9), prefix.split("_"), strict=True)
                if order == "wait"]
    resets = [[slot, 7, state["units"][slot][7], state["units"][slot][7] & ~64]
              for slot in sorted(deferred)]
    next_slot = next((slot for slot in (9, 26, 36, 18) if slot in deferred), None)
    if action == "wait":
        changes = [[6, 7, 2, 66], *resets] if deferred else []
        expected = {"focus": next_slot if deferred else 6, "callback": changes,
                    "selector": [], "observations": [[next_slot if deferred else 6, 1]]}
    else:
        changes = [[6, 10, 0, 3]]
        if action == "skip_direction_1":
            changes.append([6, 13, 1, 255])
        expected = {"focus": next_slot if deferred else -1, "callback": changes,
                    "selector": resets, "observations": [[6, 1]]}
    assert result == expected, (prefix, action, result, expected)
    return prefix, action, result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--jobs", type=int, choices=range(1, 9), default=4)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn52-slot9.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    states = engine_boundary(
        root, "human::staged_round::tests::installed_turn52_slot9_wait_and_skip",
        "TOTENGINE_TURN52_SLOT6_EVIDENCE",
    )
    assert tuple(states) == tuple("_".join(orders) for orders in product(("wait", "skip"), repeat=4))
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        "prefixes": {}, "scope": __doc__.strip(),
    }
    for prefix, state in states.items():
        for slot, order, status, direction in zip((26, 36, 18, 9), prefix.split("_"),
                                                  (0, 0, 4, 0), (6, 6, 6, 7), strict=True):
            raw = state["units"][slot]
            expected = (status | 64, 0, direction) if order == "wait" else (status, 3, 255)
            assert (raw[7], raw[10], raw[13]) == expected
        assert state["units"][6][7:14] == [2, 0, 4, 0, 0, 0, 255]
        assert state["crt"] == 0xED499FD7
        hashes = boundary_hashes(state, b"".join(map(bytes, state["units"])),
                                 b"".join(map(bytes, state["cities"])))
        report["prefixes"][prefix] = {"engine_boundary": hashes}

    cases = [(prefix, state, action) for prefix, state in states.items() for action in ("wait", "skip")]
    cases.extend((prefix, states[prefix], "skip_direction_1")
                 for prefix in ("wait_wait_wait_wait", "skip_skip_skip_skip"))
    run = partial(run_case, home=home, binary=binary, path=prior["source"]["path"],
                  rules=rules, names=names, annual=annual["annual_update"])
    with ProcessPoolExecutor(max_workers=args.jobs, mp_context=get_context("spawn")) as executor:
        for prefix, action, result in executor.map(run, cases):
            report["prefixes"][prefix][action] = result
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
