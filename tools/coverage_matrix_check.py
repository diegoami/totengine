#!/usr/bin/env python3
"""Check docs/ui/coverage-matrix.md against the installed Menu.txt (#559).

The matrix is the closure record for the complete-client programs. This check
keeps it honest:

* every row has a known status, and every `missing`/`partial` row links an
  issue (always checked, no install needed);
* with an install (``--menu PATH`` or ``$CIVTOT_HOME/Menu.txt``), every
  original menu entry has a row, and no menu row names an entry the install
  does not have.

The install file is only read, never copied. Row keys are ``SECTION/label``
with the ``&`` accelerators and the ``|shortcut`` removed.

Usage: coverage_matrix_check.py [--matrix PATH] [--menu PATH]
Exit status: 0 when consistent (or the menu part skipped), 1 otherwise.
"""

from __future__ import annotations

import argparse
import os
import re
import sys
from pathlib import Path

STATUSES = {"done", "partial", "missing", "out-of-scope"}
NEEDS_ISSUE = {"partial", "missing"}
# Sections of the original's Menu.txt; rows for other keys (CITY/, MECH/ ...)
# are hand-maintained and not compared with the install.
MENU_SECTIONS = {"GAME", "KINGDOM", "VIEW", "ORDERS", "ADVISORS", "WORLD", "CHEAT", "MAP", "PEDIA"}
DEFAULT_MATRIX = Path(__file__).resolve().parent.parent / "docs" / "ui" / "coverage-matrix.md"
KEY = re.compile(r"^`([A-Z-]+)/([^`]+)`$")
ISSUE = re.compile(r"#\d+")


def menu_label(raw: str) -> str:
    """`Build &Road|r` -> `Build Road`."""
    return raw.split("|", 1)[0].replace("&", "").strip()


def parse_menu(text: str) -> dict[str, list[str]]:
    """Section name -> entry labels, in file order.

    The first line after each ``@SECTION`` is the menu's own title and is
    skipped; ``;`` lines are comments.
    """
    sections: dict[str, list[str]] = {}
    current: str | None = None
    title_pending = False
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith(";"):
            continue
        if line.startswith("@"):
            current = line[1:].strip().upper()
            sections[current] = []
            title_pending = True
            continue
        if current is None:
            continue
        if title_pending:
            title_pending = False
            continue
        sections[current].append(menu_label(line))
    return sections


def parse_matrix(text: str) -> list[dict[str, str]]:
    """Every table row whose first cell is a backticked ``SECTION/label`` key.

    Menu tables have the columns Key | Shortcut | Status | ...; the other
    tables Key | Status | ...; the status is the first cell after the key that
    is a known status word.
    """
    rows = []
    for number, line in enumerate(text.splitlines(), 1):
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        match = KEY.match(cells[0]) if cells else None
        if not match:
            continue
        section, label = match.groups()
        status = next((c for c in cells[1:4] if c in STATUSES), "")
        rows.append(
            {
                "line": str(number),
                "section": section,
                "label": label,
                "status": status,
                "issue": cells[-1],
            }
        )
    return rows


def check(matrix_text: str, menu_text: str | None) -> list[str]:
    errors = []
    rows = parse_matrix(matrix_text)
    if not rows:
        return ["the matrix has no keyed rows"]
    seen: set[tuple[str, str]] = set()
    for row in rows:
        where = f"line {row['line']} `{row['section']}/{row['label']}`"
        key = (row["section"], row["label"])
        if key in seen:
            errors.append(f"{where}: duplicate row")
        seen.add(key)
        if not row["status"]:
            errors.append(f"{where}: no status (one of {', '.join(sorted(STATUSES))})")
        elif row["status"] in NEEDS_ISSUE and not ISSUE.search(row["issue"]):
            errors.append(f"{where}: {row['status']} row links no issue")
    if menu_text is None:
        return errors
    menu = parse_menu(menu_text)
    expected = {(s, label) for s, labels in menu.items() for label in labels}
    covered = {k for k in seen if k[0] in MENU_SECTIONS}
    for section, label in sorted(expected - covered):
        errors.append(f"Menu.txt entry `{section}/{label}` has no matrix row")
    for section, label in sorted(covered - expected):
        errors.append(f"matrix row `{section}/{label}` is not in the installed Menu.txt")
    unknown = set(menu) - MENU_SECTIONS
    for section in sorted(unknown):
        errors.append(f"Menu.txt section @{section} is not a known matrix section")
    return errors


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--matrix", type=Path, default=DEFAULT_MATRIX)
    parser.add_argument("--menu", type=Path, help="Menu.txt (default: $CIVTOT_HOME/Menu.txt)")
    args = parser.parse_args(argv)
    menu_path = args.menu
    if menu_path is None and os.environ.get("CIVTOT_HOME"):
        menu_path = Path(os.environ["CIVTOT_HOME"]) / "Menu.txt"
    menu_text = None
    if menu_path is not None:
        # Menu.txt is a 1990s Windows text file.
        menu_text = menu_path.read_text(encoding="latin-1")
    errors = check(args.matrix.read_text(encoding="utf-8"), menu_text)
    for error in errors:
        print(f"coverage matrix: {error}", file=sys.stderr)
    if errors:
        return 1
    rows = parse_matrix(args.matrix.read_text(encoding="utf-8"))
    counts = {s: sum(r["status"] == s for r in rows) for s in sorted(STATUSES)}
    summary = ", ".join(f"{n} {s}" for s, n in counts.items())
    menu_note = f"menu checked against {menu_path}" if menu_text is not None else "menu part skipped (no CIVTOT_HOME)"
    print(f"coverage matrix: {len(rows)} rows ({summary}); {menu_note}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
