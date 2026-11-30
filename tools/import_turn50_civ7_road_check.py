#!/usr/bin/env python3
"""Measure two civ-7 orders from the checked turn-50 road approach.

Export the three local tiles, their caches, the mover and resident, and the
relocated earlier mover from the experimental replay. Substitute those fields
into a prepared native context and execute both orders in sequence. This
measures the movement callback and its CRT draw. The rest of the native
round and its turn-start reconciliation are outside this probe.
"""
import argparse
import json
import os
from pathlib import Path

from unicorn import UC_HOOK_CODE

from import_event_tail_check import digest
from import_opponent_combat_view_check import CRT, TILES, run_attack
from import_opponent_trade_contact_check import entry
from import_phase_check import read
from import_round_close_check import prepare_round
from import_turn50_civ5_pair_check import engine_boundary
from import_turn_start_refresh_check import DRAW, capture, differences, write_snapshot_state
from import_unit_setup_check import UNIT_RECORDS
from totctl import parse_rules

SLOTS = (7, 28, 33)


def measure(original, viewer, city, rules, names, boundary, after_steps=None):
    cpu = original.cpu
    width = read(original, 0x6705A0, "<h")
    area = read(original, 0x6705A4, "<h")

    def tile(x, y):
        return TILES + 6 * (y * (width // 2) + x // 2)

    assert entry(original, viewer, city, rules, names)["explored_tiles"] == 59
    write_snapshot_state(original, cpu, tile)
    original.write(0x607655, 7, "<B")
    original.write(CRT, boundary["crt"], "<I")
    native_slots = read(original, 0x607666, "<h")
    assert native_slots > max(SLOTS), native_slots
    # Slot 28 has already moved on the engine route. Its prepared record
    # would otherwise leave an unrelated unit on the intermediate tile.
    for slot, raw in zip(SLOTS, boundary["records"], strict=True):
        cpu.mem_write(UNIT_RECORDS + 40 * slot, bytes(raw))
    caches = [read(original, 0x5DEAD0 + 4 * civ, "<I") for civ in range(1, 8)]
    points = [(14, 42), (13, 43), (12, 42)]
    assert boundary["tile_indices"] == [(tile(*point) - TILES) // 6 for point in points]
    for index, raw, memory in zip(boundary["tile_indices"], boundary["tiles"],
                                  boundary["memory"], strict=True):
        assert 0 <= index < area and len(raw) == 6
        cpu.mem_write(TILES + 6 * index, bytes(raw))
        for cache, value in zip(caches, memory, strict=True):
            original.write(cache + index, value, "<B")

    def records():
        return [bytes(cpu.mem_read(UNIT_RECORDS + 40 * slot, 40)) for slot in SLOTS]

    reports = []
    for direction in (4, 6):
        before = capture(original, caches, area)
        previous = records()
        draws = []
        hook = cpu.hook_add(UC_HOOK_CODE, lambda *_: draws.append(read(original, CRT, "<I")),
                            begin=DRAW, end=DRAW)
        try:
            result, hosts, display, observations = run_attack(
                original, (33, direction, 3), memory_rects=True)
        finally:
            cpu.hook_del(hook)
        after = capture(original, caches, area)
        current = records()
        assert previous[:2] == current[:2]
        assert before["caches"][viewer - 1] == after["caches"][viewer - 1]
        assert sum(bool(mask & (1 << viewer)) for mask in after["tiles"][4::6]) == 59
        reports.append({
            "direction": direction,
            "position_after": [int.from_bytes(current[2][i:i + 2], "little") for i in (0, 2)],
            "mover_changes": differences(previous[2], current[2]),
            "tile_changes": differences(before["tiles"], after["tiles"]),
            "cache_changes": [[seat, *change] for seat, (old, new) in enumerate(
                zip(before["caches"], after["caches"], strict=True), 1)
                for change in differences(old, new)],
            "return": result, "observations": observations,
            "crt_before": before["crt"], "crt_after": after["crt"], "crt_draws": draws,
            "viewer_cache_unchanged": True, "viewer_explored_tiles": 59,
            "host_substitutes": hosts, "display_substitutes": display,
        })
    road, attempted_stack = reports
    assert road["position_after"] == attempted_stack["position_after"] == [13, 43]
    assert road["return"] == attempted_stack["return"] == 1
    assert road["mover_changes"] == [[0, 14, 13], [2, 42, 43], [10, 0, 1], [13, 5, 4]]
    assert road["tile_changes"] == [[10123, 21, 20], [10357, 20, 21]]
    assert road["cache_changes"] == [[7, 1687, 21, 20], [7, 1726, 20, 21]]
    assert road["observations"] == [[33, 1]] and not road["crt_draws"]
    assert road["crt_before"] == road["crt_after"] == 0xB404D22D
    assert attempted_stack["mover_changes"] == [[10, 1, 3]]
    assert not any(attempted_stack[key] for key in ["tile_changes", "cache_changes", "observations"])
    assert attempted_stack["crt_draws"] == [0xB404D22D]
    assert attempted_stack["crt_after"] == 0xA2731C3C
    if after_steps is not None:
        return after_steps(original, viewer, caches, area)
    return {"native_unit_slots": native_slots, "steps": reports}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    evidence = root / "docs/evidence"
    prior = json.loads((evidence / "import-turn50-civ5-pair.json").read_text())
    annual = json.loads((evidence / "import-round-close.json").read_text())
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    assert digest(binary) == prior["binary_sha256"] == annual["binary_sha256"]
    for role in ["source", "rules"]:
        item = prior[role]
        assert item == annual[role] and digest((home / item["path"]).read_bytes()) == item["sha256"]
    rules = parse_rules(home / prior["rules"]["path"])
    names = (home / prior["city_names"]["path"]).read_bytes()
    assert digest(names) == prior["city_names"]["sha256"]
    boundary = engine_boundary(
        root, "human::staged_round::tests::installed_turn50_linked_city_entry_preserves_view_and_checkpoint",
        "TOTENGINE_TURN50_CIV7_EVIDENCE",
    )
    prepared, results = prepare_round(
        home, binary, prior["source"]["path"], rules,
        lambda original, viewer, city: measure(original, viewer, city, rules, names.splitlines(), boundary),
    )
    assert prepared["annual_update"] == annual["annual_update"]
    report = {
        "schema": 1, **{key: prior[key] for key in ["binary_sha256", "source", "rules", "city_names"]},
        "engine_boundary": boundary, **results, "scope": __doc__.strip(),
    }
    with args.out.open("x") as output:
        output.write(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
