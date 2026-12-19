#!/usr/bin/env bash
# Cloud-session bootstrap for ToTEngine: restore the private fixtures (verified
# archive), prepare the probe Python environment, write a sourceable env file
# and run the golden smoke check. Idempotent: an already-complete fixture tree
# and venv are reused. Never prints the rclone configuration or secrets and
# never writes fixtures inside the checkout.
set -euo pipefail

cd "$(dirname "$0")/.."

root="${TOTENGINE_DATA_DIR:-$HOME/totengine-data}"
if [[ -n "${CIVTOT_HOME:-}" && -s "$CIVTOT_HOME/civ2.bak" && -s "$(dirname "$CIVTOT_HOME")/t14/bak.asm" ]]; then
    root="$(dirname "$CIVTOT_HOME")"
fi
venv="${TOTENGINE_PROBES_VENV:-$HOME/totengine-probes}"
envfile="${TOTENGINE_CLOUD_ENV_FILE:-$HOME/.config/totengine-cloud.env}"

fixture_ok() {
    local r="$1"
    [[ -s "$r/CIVTOT/civ2.bak" && -s "$r/CIVTOT/civ2.exe" ]]
    [[ -s "$r/CIVTOT/TOTPP.ini" && -d "$r/CIVTOT/Original" ]]
    [[ -d "$r/CIVTOT/Scenario" && -s "$r/t14/bak.asm" ]]
}

if ! fixture_ok "$root"; then
    if [[ -e "$root" ]]; then
        echo "cloud setup: $root exists but is incomplete; remove it or set TOTENGINE_DATA_DIR to a new path" >&2
        exit 1
    fi
    if ! command -v rclone >/dev/null 2>&1; then
        if [[ -x "$HOME/.local/bin/rclone" ]]; then
            export PATH="$HOME/.local/bin:$PATH"
        else
            echo "cloud setup: installing rclone into $HOME/.local/bin" >&2
            arch="$(uname -m)"
            case "$arch" in
                x86_64|amd64) rclone_arch=amd64 ;;
                aarch64|arm64) rclone_arch=arm64 ;;
                *) echo "cloud setup: unsupported architecture $arch for automatic rclone install" >&2; exit 1 ;;
            esac
            tmp="$(mktemp -d)"
            mkdir -p "$HOME/.local/bin"
            if ! curl -fsSL "https://downloads.rclone.org/rclone-current-linux-${rclone_arch}.zip" -o "$tmp/rclone.zip"; then
                rm -rf "$tmp"
                echo "cloud setup: rclone download failed; install rclone and rerun" >&2
                exit 1
            fi
            python3 - "$tmp/rclone.zip" "$tmp/out" "$HOME/.local/bin/rclone" <<'PY'
import pathlib, sys, zipfile
zipfile.ZipFile(sys.argv[1]).extractall(sys.argv[2])
out = pathlib.Path(sys.argv[2])
src = next(out.glob("rclone-*/rclone"))
dst = pathlib.Path(sys.argv[3])
dst.write_bytes(src.read_bytes())
dst.chmod(0o755)
PY
            rm -rf "$tmp"
            export PATH="$HOME/.local/bin:$PATH"
        fi
    fi
    if [[ -z "${TOTENGINE_RCLONE_CONFIG:-}" ]] && ! rclone listremotes 2>/dev/null | grep -qx 'totengine-drive:'; then
        echo "cloud setup: no TOTENGINE_RCLONE_CONFIG and no totengine-drive rclone remote; set the cloud environment secret or configure the fixture remote" >&2
        exit 1
    fi
    bash tools/restore-private-fixtures.sh "$root"
fi

export CIVTOT_HOME="$root/CIVTOT"
if [[ ! -x "$venv/bin/python" ]]; then
    python3 -m venv "$venv"
fi
if ! "$venv/bin/python" -c 'import unicorn, capstone' >/dev/null 2>&1; then
    "$venv/bin/python" -m pip install --quiet --disable-pip-version-check unicorn capstone
fi

mkdir -p "$(dirname "$envfile")"
umask 077
{
    printf 'export CIVTOT_HOME=%q\n' "$CIVTOT_HOME"
    printf 'export TOTENGINE_PROBES_VENV=%q\n' "$venv"
    printf 'export PATH=%q:"$PATH"\n' "$HOME/.local/bin"
} > "$envfile"

if [[ "${TOTENGINE_CLOUD_SKIP_GOLDEN:-0}" != 1 ]]; then
    bash tools/golden.sh check >/dev/null
fi

echo "cloud setup ready"
echo "  CIVTOT_HOME=$CIVTOT_HOME"
echo "  probe python=$venv/bin/python"
echo "  env file=$envfile"
echo "  source '$envfile' in each shell before native probes or golden checks"
