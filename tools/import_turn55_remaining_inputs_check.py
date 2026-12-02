#!/usr/bin/env python3
"""Measure the remaining turn-55 Wait/Skip callbacks and selector reset.

Prepare the Original callbacks from the schema-59 human opening.
Exercise all 32 prefixes through slots 26, 36, 18, 9 and 6.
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
from import_turn50_civ5_pair_check import engine_boundary
from import_turn53_opening_check import boundary_identity
from import_turn54_remaining_inputs_check import run_case
from totctl import parse_rules


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--jobs", type=int, choices=range(1, 9), default=4)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn55-opening.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ("source", "rules", "city_names"):
        item = prior[role]
        assert digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes().splitlines()
    state = engine_boundary(
        root, "human::staged_round::tests::installed_turn55_annual_and_opening_orders_keep_saved_observation",
        "TOTENGINE_TURN55_OPENING_EVIDENCE",
    )["opening"]
    assert (state["turn"], state["active"], state["human"], state["crt"]) == (55, 4, 4, 0x882ED0A9)
    boundary = boundary_identity(state)
    assert boundary == prior["focus"]["engine_boundary"]
    run = partial(run_case, home=home, binary=binary, path=prior["source"]["path"],
                  rules=rules, names=names, state=state, annual=annual["annual_update"], turn=55)
    with ProcessPoolExecutor(max_workers=args.jobs, mp_context=get_context("spawn")) as pool:
        cases = dict(pool.map(run, product(("wait", "skip"), repeat=5)))
    report = {
        "schema": 1, **{key: prior[key] for key in ("binary_sha256", "source", "rules", "city_names")},
        "engine_boundary": boundary, "cases": cases, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
