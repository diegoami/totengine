#!/usr/bin/env bash
# Restore Puma's install and saved disassembly to a new private directory.
# Kept for the commands already in the docs; tools/restore_fixtures.py does the work
# from docs/private-artifacts.json (artifact "tot-puma"), verifying every part and the
# joined archive before anything is extracted. For the other artifacts, and for
# several editions at once, use that tool or tools/cloud_setup.sh.
# Cloud setup: supply TOTENGINE_RCLONE_CONFIG as a secret containing an rclone
# config with a [totengine-drive] remote authorized for the private fixture folder.
# A configured [totengine-drive] remote also works without the setup secret.
# Supply a directory of privately transferred parts to restore offline.
set -euo pipefail
umask 077

target=${1:?Usage: restore-private-fixtures.sh NEW_DIRECTORY [PARTS_DIRECTORY]}
if [[ -e "$target" || -L "$target" ]]; then
    echo "Restore destination already exists: $target" >&2
    exit 1
fi
cd "$(dirname "$0")/.."
args=(restore --editions tot --data-root "$target")
if [[ -n "${2:-}" ]]; then args+=(--parts-dir "$2"); fi
python3 tools/restore_fixtures.py "${args[@]}"
printf 'CIVTOT_HOME=%s/CIVTOT\nDisassembly: %s/t14/bak.asm\n' "$target" "$target"
