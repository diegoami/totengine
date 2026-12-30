#!/usr/bin/env python3
"""Run the unpatched ToT unit AI (0x50ee31 to its return) for land units with the role of a transport.

Campaign positions, changed: each unit has a second of its kind in its stack and a Go To to a square beside it that
another civ holds. There the original breaks the Go To off and returns to 0x5125a8, whose test sends all but ships on to
0x515af3. The Rust test exports the inputs; the native run knows nothing of the port's decisions.
"""

import json
from pathlib import Path

import ai_land_whole_check as land

HEADER = land.HEADER.replace("tools/ai_land_whole_check.py", "tools/ai_porter_whole_check.py")
BROKEN_OFF, CONTEXTS = 0x518492, 258


class Original(land.Original):
    markers = tuple(sorted({*land.BLOCKS, BROKEN_OFF}))


def build(binary, image: Path):
    vectors, report = land.build(binary, image, Original, HEADER, expected_contexts=CONTEXTS)
    report = json.loads(report)
    assert report["contexts_reaching_block"][f"{BROKEN_OFF:#x}"] == CONTEXTS
    report["fixture"] = "campaign positions; a second unit in the stack and a Go To beside, to a square another civ holds"
    return vectors, json.dumps(report, indent=2, sort_keys=True) + "\n"


if __name__ == "__main__":
    land.run_cli(__doc__, "ai-porter-whole", "export_porter_whole_cases", "TOTENGINE_PORTER_EXPORT", build,
                 expected_contexts=CONTEXTS)
