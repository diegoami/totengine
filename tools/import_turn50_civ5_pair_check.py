#!/usr/bin/env python3
"""Measure civ 5's turn-50 move with the linked pair from the checked replay.

Export the local pre-order records, tile fields, memories and CRT state from
the installed engine route. Apply those fields to the prepared native context
and execute one southward order. The remaining state comes from the earlier
witness preparation. This measures the move callback with those inputs, not
the native turn sequence or the required civ-5 turn-start reconciliation.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from import_event_tail_check import digest
from import_opponent_combat_view_check import CRT, TILES, run_attack
from import_opponent_trade_contact_check import entry
from import_phase_check import read
from import_round_close_check import prepare_round
from import_turn_start_refresh_check import capture, differences, write_snapshot_state
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules


def engine_boundary(root, test, output_env):
    cargo = shutil.which("cargo") or str(Path.home() / ".cargo/bin/cargo")
    with tempfile.TemporaryDirectory(prefix="totengine-turn50-boundary-") as folder:
        output = Path(folder) / "boundary.json"
        env = {**os.environ, output_env: str(output)}
        subprocess.run([cargo, "test", "-p", "engine", "--lib", test, "--", "--exact"],
                       check=True, cwd=root, env=env)
        return json.loads(output.read_text())


def measure(original, viewer, city_region, rules, city_lines, boundary):
    cpu = original.cpu
    width = read(original, 0x6705A0, "<h")
    area = read(original, 0x6705A4, "<h")

    def tile(x, y):
        return TILES + 6 * (y * (width // 2) + x // 2)

    assert entry(original, viewer, city_region, rules, city_lines)["explored_tiles"] == 59
    write_snapshot_state(original, cpu, tile)
    original.write(0x607655, 5, "<B")
    # Ensure the native count covers the linked pair. Other added engine
    # slots are not imported and their contents are not part of this probe.
    original.write(0x607666, 42, "<h")
    original.write(CRT, boundary["crt"], "<I")
    city = city_region[0] + 92 * 9
    cpu.mem_write(city, bytes(boundary["city"]))
    units = {19: boundary["mover"], 41: boundary["resident"]}
    for slot, raw in units.items():
        cpu.mem_write(UNIT_RECORDS + 40 * slot, bytes(raw))
    caches = [read(original, 0x5DEAD0 + 4 * civ, "<I") for civ in range(1, 8)]
    assert boundary["tile_indices"] == [(tile(*point) - TILES) // 6
                                         for point in [(44, 40), (44, 42)]]
    for index, raw, memory in zip(boundary["tile_indices"], boundary["tiles"],
                                  boundary["memory"], strict=True):
        assert 0 <= index < area and len(raw) == 6
        cpu.mem_write(TILES + 6 * index, bytes(raw))
        for cache, value in zip(caches, memory, strict=True):
            original.write(cache + index, value, "<B")

    before = capture(original, caches, area)
    result, hosts, display, observations = run_attack(original, (19, 3, 3), memory_rects=True)
    after = capture(original, caches, area)
    unit_changes = {slot: differences(raw, bytes(cpu.mem_read(UNIT_RECORDS + 40 * slot, 40)))
                    for slot, raw in units.items()}
    tile_changes = differences(before["tiles"], after["tiles"])
    caches_changed = [[seat, *change] for seat, (old, new) in enumerate(
        zip(before["caches"], after["caches"], strict=True), 1)
        for change in differences(old, new)]
    city_changes = differences(boundary["city"], bytes(cpu.mem_read(city, 92)))
    viewer_tiles = [sum(bool(mask & (1 << viewer)) for mask in state["tiles"][4::6])
                    for state in [before, after]]
    assert result == 1 and observations == [[19, 1]]
    assert unit_changes == {
        19: [[2, 40, 42], [7, 1, 0], [10, 0, 3], [13, 255, 3],
             [26, 41, 255], [27, 0, 255]],
        41: [[28, 19, 255], [29, 0, 255]],
    }
    assert tile_changes == [[10213, 2, 3]]
    assert caches_changed == [[5, 1702, 2, 3]]
    assert not city_changes and viewer_tiles == [59, 59]
    assert before["caches"][viewer - 1] == after["caches"][viewer - 1]
    assert before["crt"] == after["crt"]
    return {
        "move_result": result, "observation_calls": observations,
        "units": unit_changes, "tile_changes": tile_changes, "cache_changes": caches_changed,
        "city_changes": city_changes, "viewer_explored_tiles": viewer_tiles,
        "viewer_cache_unchanged": before["caches"][viewer - 1] == after["caches"][viewer - 1],
        "crt_after": after["crt"], "host_substitutes": hosts, "display_substitutes": display,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    reference = json.loads((root / "docs/evidence/import-turn50-civ5.json").read_text())
    annual = json.loads((root / "docs/evidence/import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == reference["binary_sha256"] == annual["binary_sha256"]
    for role in ["source", "rules"]:
        item = reference[role]
        assert item == annual[role] and digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / reference["rules"]["path"])
    city_path = "Original/City.txt"
    city_names = (home / city_path).read_bytes()
    boundary = engine_boundary(
        root, "human::staged_round::tests::installed_turn49_exchange_approach_writes_the_witnessed_direction",
        "TOTENGINE_TURN50_PAIR_EVIDENCE",
    )
    assert boundary["unit_slots"] >= 42
    prepared, result = prepare_round(
        home, binary, reference["source"]["path"], rules,
        lambda original, viewer, city: measure(original, viewer, city, rules,
                                               city_names.splitlines(), boundary),
    )
    assert prepared["annual_update"] == annual["annual_update"]
    report = {
        "schema": 1, **{key: reference[key] for key in ["binary_sha256", "source", "rules"]},
        "city_names": {"path": city_path, "sha256": digest(city_names)},
        "engine_boundary": boundary, "native_move": result, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
