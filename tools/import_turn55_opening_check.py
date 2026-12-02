#!/usr/bin/env python3
"""Compare the turn-55 annual callback and first two opening inputs.

Prepare the Original callbacks from checked engine-policy replay states.
Measure the yearly spent-byte reset, the selector across the whole
surface, and each two-order Wait/Skip prefix on slots 26 and 36.
"""
import argparse
from concurrent.futures import ProcessPoolExecutor
from functools import partial
from itertools import product
import json
from multiprocessing import get_context
import os
from pathlib import Path

from import_event_tail_check import digest
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn53_field_input_check import measure
from import_turn53_opening_check import boundary_identity, measure_focus
from import_turn54_round_close_check import (
    ENTRY, UNIT_RECORDS, capture, explored, install_civ7_boundary, read,
    records, run_hooked, unit_changes,
)
from totctl import parse_rules


def measure_annual(original, viewer, city_region, rules, names, baseline, staged):
    state = baseline["before"]
    assert state == staged["before"]
    area, caches, units, cities = install_civ7_boundary(
        original, viewer, city_region, rules, names, state, active_civ=8, turn=54)
    cpu = original.cpu
    original.write(0x607655, viewer, "<B")
    before = capture(original, caches, area)
    writes, draws, stopped, completed = run_hooked(
        original, cpu, ENTRY, 0xffffffff, area, viewer, stop_on_tiles=False)
    after = capture(original, caches, area)
    native_units = bytes(cpu.mem_read(UNIT_RECORDS, len(units)))
    changes = unit_changes(units, native_units)
    assert completed and not stopped and read(original, 0x607648, "<h") == 55
    assert len(writes) == 128
    assert changes == [[slot, 10, spent, 0] for slot, spent in
                       [(6, 3), (7, 3), (9, 3), (18, 3), (26, 3), (27, 3),
                        (33, 6), (36, 3), (42, 6)]]
    assert records(baseline["after"], "units") == units
    assert records(staged["after"], "units") == native_units
    assert before["tiles"] == after["tiles"]
    assert before["caches"] == after["caches"]
    assert bytes(cpu.mem_read(city_region[0], len(cities))) == cities
    assert explored(after, viewer) == 60
    assert draws == [0xFFF93677] and after["crt"] == 0xD617975E
    assert baseline["annual_only_crt"] == staged["annual_only_crt"] == after["crt"]
    for replay in (baseline, staged):
        engine = replay["after"]
        assert (engine["turn"], engine["active"]) == (55, 1)
        assert before["tiles"] == bytes(engine["tiles"])
        assert b"".join(before["caches"]) == bytes(engine["memory"])
        assert records(engine, "cities") == cities
        assert engine["crt"] == 0x882ED0A9 and engine["crt_draws"] - state["crt_draws"] == 2
    return {
        "engine_boundary": boundary_identity(state), "unit_changes": changes,
        "unit_writes": len(writes), "viewer_tiles": 60,
        "native_crt_draws": draws, "native_crt_after": after["crt"],
        "engine_without_events_crt": staged["annual_only_crt"],
        "engine_with_events_crt": staged["after"]["crt"], "engine_with_events_draws": 2,
    }


def run_case(orders, *, home, binary, path, rules, names, state, annual):
    def probe(original, viewer, city_region):
        if not orders:
            return measure_focus(original, viewer, city_region, rules, names, state, turn=55)
        return measure(original, viewer, city_region, rules, names, state, orders, turn=55)

    prepared, result = prepare_round(home, binary, path, rules, probe)
    assert prepared["annual_update"] == annual
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--jobs", type=int, choices=range(1, 9), default=4)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn54-civ7-arrival.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    tests = "human::staged_round::tests::installed_"
    export = "TOTENGINE_TURN55_OPENING_EVIDENCE"
    baseline = engine_boundary(root, tests + "turn54_civ7_arrival_keeps_saved_observation", export)
    staged = engine_boundary(root, tests + "turn55_annual_and_opening_orders_keep_saved_observation", export)
    prepared, annual_measurement = prepare_round(
        home, binary, prior["source"]["path"], rules,
        lambda original, viewer, city: measure_annual(original, viewer, city, rules, names, baseline, staged),
    )
    assert prepared["annual_update"] == annual["annual_update"]
    state = staged["opening"]
    assert (state["turn"], state["active"], state["human"], state["crt"]) == (55, 4, 4, 0x882ED0A9)
    orders = list(product(("wait", "skip"), repeat=2))
    run = partial(run_case, home=home, binary=binary, path=prior["source"]["path"],
                  rules=rules, names=names, state=state, annual=annual["annual_update"])
    with ProcessPoolExecutor(max_workers=args.jobs, mp_context=get_context("spawn")) as pool:
        focus, *results = pool.map(run, [(), *orders])
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        "annual": annual_measurement, "focus": focus, "cases": {"_".join(key): value for key, value in zip(orders, results, strict=True)},
        "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
